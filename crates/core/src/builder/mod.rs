//! AST → Mitosis IR. Belongs to lane E.
//!
//! Seam: `build(&source) -> Result<serde_json::Value, String>`
//! The return value structurally matches what Mitosis' parseJsx returns
//! (see testdata/golden/*.ir.json).
use std::collections::{BTreeMap, HashMap};

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use serde_json::{Map, Value};

use crate::ir::{
    Binding, Component, Context, Hooks, Meta, Node, PropField, PropType, Scope, StateProperty, Types,
};

/// Filename when the caller does not know one (e.g. direct core use).
const DEFAULT_FILE: &str = "<input>";

pub fn build(source: &str) -> Result<Value, String> {
    build_with_file(source, DEFAULT_FILE)
}

/// Compatibility parse: newer IR extensions such as `<For key>` stay hidden so
/// the IR matches the original compiler byte-for-byte.
pub fn build_compat(source: &str) -> Result<Value, String> {
    build_with_file_mode(source, DEFAULT_FILE, true)
}

/// Like [`build`], but includes the filename in every error message.
pub fn build_with_file(source: &str, file: &str) -> Result<Value, String> {
    build_with_file_mode(source, file, false)
}

fn build_with_file_mode(source: &str, file: &str, compat: bool) -> Result<Value, String> {
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, SourceType::tsx()).parse();
    if let Some(err) = ret.diagnostics.first() {
        return Err(build_error(file, "parse", &format!("parse error: {err}")));
    }

    let program = &ret.program;
    if let Some(context) = parse_context_module(source, file, program)? {
        return Ok(context);
    }
    let component_fn = find_component_function(program, file).map_err(|reason| {
        build_error(file, "component", &reason)
    })?;
    let name = component_fn.name.clone();
    let body = component_fn.body;
    let forward_ref = component_fn.forward_ref;
    let props_params = component_fn.params;

    let imports = collect_imports(program);

    let (use_target_calls, target_blocks) = scan_use_targets(source, body.span())
        .map_err(|reason| build_error(file, "useTarget", &reason))?;

    let empty_statements: &[Statement] = &[];
    let statements = match body {
        ComponentBody::Block(block) => block.statements.as_slice(),
        ComponentBody::Expr(_) => empty_statements,
    };

    let mut ctx = Ctx {
        source,
        file,
        state: HashMap::new(),
        setters: HashMap::new(),
        state_json: BTreeMap::new(),
        default_props: Map::new(),
        imports: imports.clone(),
        context_get: BTreeMap::new(),
        context_set: BTreeMap::new(),
        meta: Map::new(),
        refs: Map::new(),
        style: None,
        compat,
        use_target_calls,
        target_blocks,
    };

    for stmt in &program.body {
        ctx.collect_metadata(stmt)?;
        ctx.collect_style(stmt)?;
        ctx.collect_default_props(stmt)?;
    }
    for stmt in statements {
        if is_standalone_use_target_statement(stmt) {
            return Err(build_error(
                file,
                "useTarget",
                "standalone top-level useTarget expression statement is not supported; assign the result or call it inside a hook",
            ));
        }
        ctx.collect_state(stmt)?;
        ctx.collect_default_props(stmt)?;
        ctx.collect_context(stmt)?;
        ctx.collect_metadata(stmt)?;
        ctx.collect_style(stmt)?;
    }
    let hooks = ctx.collect_hooks(statements)?;

    let mut children = Vec::new();
    let mut found_return = false;
    match body {
        ComponentBody::Block(_) => {
            for stmt in statements {
                if let Statement::ReturnStatement(ret) = stmt
                    && let Some(arg) = &ret.argument
                {
                    ctx.collect_jsx_expression(arg, &mut children)?;
                    found_return = true;
                }
            }
        }
        ComponentBody::Expr(expr) => {
            ctx.collect_jsx_expression(expr, &mut children)?;
            found_return = true;
        }
    }
    if !found_return {
        return Err(build_error(file, "return", "component without return JSX"));
    }

    // The public prop surface. Types are a newer IR extension: compatibility mode must
    // reproduce the original IR exactly, so it records nothing there.
    let types = if compat {
        None
    } else {
        let mut props = types_from_params(props_params)
            .map(|types| types.props)
            .unwrap_or_default();
        // `useMetadata({ props })` fills what the annotation did not name.
        for (prop_name, field) in types_from_metadata(&ctx.meta) {
            props.entry(prop_name).or_insert(field);
        }
        (!props.is_empty()).then_some(Types { props })
    };

    let component = Component {
        r#type: "@builder.io/mitosis/component".to_string(),
        name,
        imports,
        exports: Map::new(),
        meta: Meta {
            extra: ctx.meta,
        },
        refs: ctx.refs,
        state: ctx.state_json,
        context: Context {
            get: ctx.context_get,
            set: ctx.context_set,
            extra: Map::new(),
        },
        hooks,
        inputs: Vec::new(),
        children,
        sub_components: Vec::new(),
        target_blocks: ctx.target_blocks,
        forward_ref,
        style: ctx.style.map(Value::String),
        default_props: if ctx.default_props.is_empty() {
            None
        } else {
            Some(Value::Object(ctx.default_props))
        },
        types,
        extra: Map::new(),
    };

    serde_json::to_value(&component).map_err(|e| format!("IR not serializable: {e}"))
}

enum ComponentBody<'a> {
    Block(&'a FunctionBody<'a>),
    Expr(&'a Expression<'a>),
}

impl ComponentBody<'_> {
    fn span(&self) -> Span {
        match self {
            ComponentBody::Block(block) => block.span,
            ComponentBody::Expr(expr) => expr.span(),
        }
    }
}

struct ComponentFunction<'a> {
    name: String,
    body: ComponentBody<'a>,
    forward_ref: bool,
    /// Formal parameters of the component function, so the props annotation is
    /// reachable after extraction. `None` when the function has none.
    params: Option<&'a FormalParameters<'a>>,
}

fn find_component_function<'a>(
    program: &'a Program<'a>,
    file: &str,
) -> Result<ComponentFunction<'a>, String> {
    for stmt in &program.body {
        if let Statement::ExportDefaultDeclaration(decl) = stmt {
            if let ExportDefaultDeclarationKind::FunctionDeclaration(f) = &decl.declaration {
                let name = f
                    .id
                    .as_ref()
                    .map(|id| id.name.to_string())
                    .ok_or_else(|| "anonymous component function is not supported".to_string())?;
                let body = f
                    .body
                    .as_ref()
                    .ok_or_else(|| "component function without body".to_string())?;
                return Ok(ComponentFunction {
                    name,
                    body: ComponentBody::Block(body),
                    forward_ref: false,
                    params: Some(&f.params),
                });
            }
            if let Some(expr) = decl.declaration.as_expression()
                && let Some(extracted) = forward_ref_component(expr, file)?
            {
                return Ok(extracted);
            }
        }
    }
    for stmt in &program.body {
        if let Statement::VariableDeclaration(decl) = stmt
            && let Some(found) = forward_ref_variable(decl)?
        {
            return Ok(found);
        }
        if let Statement::ExportDeclaration(decl) = stmt
            && let Declaration::VariableDeclaration(vars) = &decl.declaration
            && let Some(found) = forward_ref_variable(vars)?
        {
            return Ok(found);
        }
    }
    for stmt in &program.body {
        if let Statement::ExportDeclaration(decl) = stmt
            && let Declaration::FunctionDeclaration(f) = &decl.declaration
        {
            let name = f
                .id
                .as_ref()
                .map(|id| id.name.to_string())
                .ok_or_else(|| "anonymous component function is not supported".to_string())?;
            let body = f
                .body
                .as_ref()
                .ok_or_else(|| "component function without body".to_string())?;
            return Ok(ComponentFunction {
                name,
                body: ComponentBody::Block(body),
                forward_ref: false,
                params: Some(&f.params),
            });
        }
    }
    for stmt in &program.body {
        if let Statement::FunctionDeclaration(f) = stmt {
            let name = f
                .id
                .as_ref()
                .map(|id| id.name.to_string())
                .ok_or_else(|| "anonymous component function is not supported".to_string())?;
            let body = f
                .body
                .as_ref()
                .ok_or_else(|| "component function without body".to_string())?;
            return Ok(ComponentFunction {
                name,
                body: ComponentBody::Block(body),
                forward_ref: false,
                params: Some(&f.params),
            });
        }
    }
    Err("no component function found".to_string())
}

fn forward_ref_variable<'a>(
    decl: &'a VariableDeclaration<'a>,
) -> Result<Option<ComponentFunction<'a>>, String> {
    for d in &decl.declarations {
        let Some(init) = &d.init else { continue };
        let Some(found) = forward_ref_body(init)? else {
            continue;
        };
        let BindingPattern::BindingIdentifier(id) = &d.id else {
            return Err("forwardRef binding must be an identifier".to_string());
        };
        return Ok(Some(ComponentFunction {
            name: found.name.unwrap_or_else(|| id.name.to_string()),
            body: found.body,
            forward_ref: true,
            params: found.params,
        }));
    }
    Ok(None)
}

fn forward_ref_component<'a>(
    expr: &'a Expression<'a>,
    file: &str,
) -> Result<Option<ComponentFunction<'a>>, String> {
    let Some(found) = forward_ref_body(expr)? else {
        return Ok(None);
    };
    let name = found.name.unwrap_or_else(|| {
        if file == DEFAULT_FILE || file.starts_with('<') {
            "ForwardedComponent".to_string()
        } else {
            context_name_from_file(file)
        }
    });
    Ok(Some(ComponentFunction {
        name,
        body: found.body,
        forward_ref: true,
        params: found.params,
    }))
}

struct ForwardRefBody<'a> {
    body: ComponentBody<'a>,
    name: Option<String>,
    params: Option<&'a FormalParameters<'a>>,
}

fn forward_ref_body<'a>(
    expr: &'a Expression<'a>,
) -> Result<Option<ForwardRefBody<'a>>, String> {
    let Expression::CallExpression(call) = unwrap_paren(expr) else {
        return Ok(None);
    };
    let is_forward_ref = match &call.callee {
        Expression::Identifier(id) => id.name == "forwardRef",
        Expression::StaticMemberExpression(member) => member.property.name == "forwardRef",
        _ => false,
    };
    if !is_forward_ref {
        return Ok(None);
    }
    let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
        return Err("forwardRef without function argument is not supported".to_string());
    };
    match unwrap_paren(arg) {
        Expression::FunctionExpression(f) => {
            let Some(body) = &f.body else {
                return Err("forwardRef function without body is not supported".to_string());
            };
            let name = f.id.as_ref().map(|id| id.name.to_string());
            Ok(Some(ForwardRefBody {
                body: ComponentBody::Block(body),
                name,
                params: Some(&f.params),
            }))
        }
        Expression::ArrowFunctionExpression(f) => match &f.body {
            ArrowFunctionBody::FunctionBody(body) => Ok(Some(ForwardRefBody {
                body: ComponentBody::Block(body),
                name: None,
                params: Some(&f.params),
            })),
            other => match other.as_expression() {
                Some(expr) => Ok(Some(ForwardRefBody {
                    body: ComponentBody::Expr(expr),
                    name: None,
                    params: Some(&f.params),
                })),
                None => Err("forwardRef arrow function without body is not supported".to_string()),
            },
        },
        _ => Err("forwardRef without function argument is not supported".to_string()),
    }
}

fn build_error(file: &str, field: &str, reason: &str) -> String {
    format!("{file}: {field}: {reason}")
}

/// The public prop surface from a component's parameters.
///
/// Only the first parameter is considered: that is the props object in every
/// supported component form. An annotation that is not an object literal type (a
/// named interface, a generic, an intersection) yields no props — the names are not
/// knowable without type resolution, and inventing them would be worse than absent.
fn types_from_params(params: Option<&FormalParameters>) -> Option<Types> {
    let annotation = params?.items.first()?.type_annotation.as_ref()?;
    let TSType::TSTypeLiteral(literal) = unwrap_paren_type(&annotation.type_annotation) else {
        return None;
    };
    let mut props = BTreeMap::new();
    for member in &literal.members {
        let TSSignature::TSPropertySignature(p) = member else {
            continue;
        };
        if p.computed {
            continue;
        }
        let name = match &p.key {
            PropertyKey::StaticIdentifier(id) => id.name.to_string(),
            PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
            PropertyKey::NumericLiteral(n) => {
                n.raw.map(|raw| raw.as_str().to_string()).unwrap_or_default()
            }
            _ => continue,
        };
        let ty = p
            .type_annotation
            .as_ref()
            .map(|a| prop_type(&a.type_annotation))
            .unwrap_or(PropType::Any);
        // `x: string | undefined` is as optional as `x?: string` for a consumer.
        let optional = p.optional
            || p.type_annotation
                .as_ref()
                .is_some_and(|a| allows_undefined(&a.type_annotation));
        props.insert(
            name,
            PropField {
                ty,
                optional,
            },
        );
    }
    (!props.is_empty()).then_some(Types { props })
}

/// Whether `undefined`/`void` is part of the type, which makes the prop optional for
/// a consumer even without a `?`.
fn allows_undefined(ty: &TSType) -> bool {
    match unwrap_paren_type(ty) {
        TSType::TSUndefinedKeyword(_) | TSType::TSVoidKeyword(_) => true,
        TSType::TSUnionType(union) => union.types.iter().any(|item| allows_undefined(item)),
        _ => false,
    }
}

fn unwrap_paren_type<'a>(ty: &'a TSType<'a>) -> &'a TSType<'a> {
    match ty {
        TSType::TSParenthesizedType(p) => unwrap_paren_type(&p.type_annotation),
        other => other,
    }
}

/// Maps one TypeScript type to the small IR vocabulary.
///
/// Anything that is not one of the listed forms is [`PropType::Any`]: an honest
/// "we do not carry this", never a build failure and never an invented shape.
fn prop_type(ty: &TSType) -> PropType {
    match unwrap_paren_type(ty) {
        TSType::TSStringKeyword(_) => PropType::String,
        TSType::TSNumberKeyword(_) => PropType::Number,
        TSType::TSBooleanKeyword(_) => PropType::Boolean,
        TSType::TSFunctionType(_) | TSType::TSConstructorType(_) => PropType::Function,
        TSType::TSArrayType(array) => PropType::Array(Box::new(prop_type(&array.element_type))),
        TSType::TSObjectKeyword(_) | TSType::TSTypeLiteral(_) => PropType::Object,
        TSType::TSUnionType(union) => union_prop_type(union),
        TSType::TSLiteralType(literal) => match literal_source(&literal.literal) {
            Some(source) => PropType::Literal(vec![source]),
            None => PropType::Any,
        },
        TSType::TSTypeReference(reference) => reference_prop_type(reference),
        // `any` and `unknown` are both "we carry nothing more specific".
        TSType::TSAnyKeyword(_) | TSType::TSUnknownKeyword(_) => PropType::Any,
        _ => PropType::Any,
    }
}

/// A union keeps only what it can express: literal unions become [`PropType::Literal`],
/// `T | undefined` / `T | void` collapse to `T` (the optionality is carried on the prop
/// itself). `null` is not part of the vocabulary and dropping it would claim a narrower
/// type than declared, so any union containing `null` is [`PropType::Any`]; so is every
/// other shape the vocabulary cannot express.
fn union_prop_type(union: &TSUnionType) -> PropType {
    let mut literals = Vec::new();
    let mut others = Vec::new();
    let mut has_null = false;
    for member in &union.types {
        match unwrap_paren_type(member) {
            TSType::TSLiteralType(literal) => match literal_source(&literal.literal) {
                Some(source) => literals.push(source),
                None => return PropType::Any,
            },
            TSType::TSNullKeyword(_) => has_null = true,
            TSType::TSUndefinedKeyword(_) | TSType::TSVoidKeyword(_) => {}
            other => others.push(other),
        }
    }
    if has_null {
        return PropType::Any;
    }
    if !others.is_empty() {
        if literals.is_empty() && others.len() == 1 {
            return prop_type(others[0]);
        }
        return PropType::Any;
    }
    if literals.is_empty() {
        return PropType::Any;
    }
    PropType::Literal(literals)
}

/// `ReactNode`/`ReactElement`/`JSX.Element` are nodes, `Ref`-like names are refs,
/// `Array<T>`/`ReadonlyArray<T>` are arrays. Every other named type (including
/// generics and polymorphic components) is `Any`: its definition is not in the file.
fn reference_prop_type(reference: &TSTypeReference) -> PropType {
    let TSTypeName::IdentifierReference(id) = &reference.type_name else {
        return PropType::Any;
    };
    match id.name.as_str() {
        "ReactNode" | "ReactElement" | "ReactChild" | "ReactFragment" | "Element" => PropType::Node,
        "Ref" | "RefObject" | "MutableRefObject" => PropType::Ref,
        "Array" | "ReadonlyArray" => reference
            .type_arguments
            .as_ref()
            .and_then(|args| args.params.first())
            .map(|arg| PropType::Array(Box::new(prop_type(arg))))
            .unwrap_or_else(|| PropType::Array(Box::new(PropType::Any))),
        _ => PropType::Any,
    }
}

/// TypeScript literal source, quoted for string/bigint, bare for numbers/booleans.
/// `None` for forms a literal union cannot express (templates, unary expressions).
fn literal_source(literal: &TSLiteral) -> Option<String> {
    match literal {
        TSLiteral::StringLiteral(s) => {
            serde_json::to_string(s.value.as_str().unwrap_or("")).ok()
        }
        TSLiteral::BooleanLiteral(b) => Some(b.value.to_string()),
        TSLiteral::NumericLiteral(n) => Some(
            n.raw
                .map(|raw| raw.as_str().to_string())
                .unwrap_or_else(|| "0".to_string()),
        ),
        TSLiteral::BigIntLiteral(b) => Some(format!(
            "{}n",
            b.raw
                .map(|raw| raw.as_str().to_string())
                .unwrap_or_else(|| "0".to_string())
        )),
        _ => None,
    }
}

/// Prop declarations carried by `useMetadata({ props: { ... } })`.
///
/// The values there are type *descriptions*, not TypeScript types (`'string'`,
/// `'number'`, `'event'`, ...). They fill the props the annotation did not name;
/// a value that is not a recognised description is `Any`.
fn types_from_metadata(meta: &Map<String, Value>) -> BTreeMap<String, PropField> {
    let mut props = BTreeMap::new();
    let Some(Value::Object(declared)) = meta.get("useMetadata").and_then(|m| m.get("props")) else {
        return props;
    };
    for (name, value) in declared {
        let ty = match value.as_str().map(str::to_ascii_lowercase).as_deref() {
            Some("string") => PropType::String,
            Some("number") => PropType::Number,
            Some("boolean" | "bool") => PropType::Boolean,
            Some("event" | "eventhandler" | "function" | "handler") => PropType::Function,
            Some("node" | "reactnode" | "children" | "slot") => PropType::Node,
            Some("ref" | "refobject") => PropType::Ref,
            Some("object") => PropType::Object,
            Some("array") => PropType::Array(Box::new(PropType::Any)),
            _ => PropType::Any,
        };
        // Metadata has no way to say "required", so every declared prop is optional:
        // the annotation (which wins on conflicts) is the only place that can.
        props.insert(
            name.clone(),
            PropField {
                ty,
                optional: true,
            },
        );
    }
    props
}


fn context_name_from_file(file: &str) -> String {
    if file == DEFAULT_FILE || file.starts_with('<') {
        return "Context".to_string();
    }
    let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let stem = base.split('.').next().unwrap_or("");
    let mut out = String::new();
    let mut upper = true;
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() {
            if upper {
                out.push(c.to_ascii_uppercase());
                upper = false;
            } else {
                out.push(c);
            }
        } else {
            upper = true;
        }
    }
    if out.is_empty() {
        "Context".to_string()
    } else {
        out
    }
}

fn parse_context_module(
    source: &str,
    file: &str,
    program: &Program,
) -> Result<Option<Value>, String> {
    let mut found: Option<&CallExpression> = None;
    for stmt in &program.body {
        let Statement::ExportDefaultDeclaration(decl) = stmt else {
            continue;
        };
        let ExportDefaultDeclarationKind::CallExpression(call) = &decl.declaration else {
            continue;
        };
        let Expression::Identifier(callee) = unwrap_paren(&call.callee) else {
            continue;
        };
        if callee.name == "createContext" {
            found = Some(call);
            break;
        }
    }
    let Some(call) = found else {
        return Ok(None);
    };
    for stmt in &program.body {
        match stmt {
            Statement::ImportDeclaration(decl) => {
                let path = decl.source.value.as_str().unwrap_or("");
                if !matches!(path, "@builder.io/mitosis" | "@builder.io/components") {
                    return Err(build_error(
                        file,
                        "context",
                        &format!(
                            "top-level imports in createContext module are not supported (import \"{path}\")"
                        ),
                    ));
                }
            }
            Statement::ExportDefaultDeclaration(decl) => {
                let is_create_context = match &decl.declaration {
                    ExportDefaultDeclarationKind::CallExpression(inner) => {
                        matches!(
                            unwrap_paren(&inner.callee),
                            Expression::Identifier(callee) if callee.name == "createContext"
                        )
                    }
                    _ => false,
                };
                if !is_create_context {
                    return Err(build_error(
                        file,
                        "context",
                        "top-level declarations in createContext module are not supported",
                    ));
                }
            }
            _ => {
                return Err(build_error(
                    file,
                    "context",
                    "top-level declarations in createContext module are not supported; only imports from @builder.io/mitosis and the default createContext call are allowed",
                ));
            }
        }
    }
    let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
        return Err(build_error(
            file,
            "context",
            "createContext without an object argument is not supported",
        ));
    };
    let Expression::ObjectExpression(obj) = unwrap_paren(arg) else {
        return Err(build_error(
            file,
            "context",
            "createContext without an object argument is not supported",
        ));
    };
    let ctx = Ctx {
        source,
        file,
        state: HashMap::new(),
        setters: HashMap::new(),
        state_json: BTreeMap::new(),
        default_props: Map::new(),
        imports: Vec::new(),
        context_get: BTreeMap::new(),
        context_set: BTreeMap::new(),
        meta: Map::new(),
        refs: Map::new(),
        style: None,
        compat: false,
        use_target_calls: Vec::new(),
        target_blocks: BTreeMap::new(),
    };
    let mut value = Map::new();
    for prop in &obj.properties {
        match prop {
            ObjectPropertyKind::ObjectProperty(p) => {
                if matches!(p.key, PropertyKey::PrivateIdentifier(_)) {
                    return Err(build_error(
                        file,
                        "context",
                        "private keys in createContext object are not supported",
                    ));
                }
                let key = match &p.key {
                    PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                    PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
                    PropertyKey::NumericLiteral(_) | PropertyKey::BigIntLiteral(_) => {
                        ctx.print_property_key(&p.key)?
                    }
                    _ => {
                        return Err(build_error(
                            file,
                            "context",
                            "computed keys in createContext object are not supported",
                        ));
                    }
                };
                let entry = if p.method || p.kind != PropertyKind::Init {
                    let kind = match p.kind {
                        PropertyKind::Get => "getter",
                        PropertyKind::Set => "setter",
                        _ => "method",
                    };
                    let raw = ctx.code_from_span(p.span)?;
                    let code = strip_context_function_types(source, &raw, p.span.start, &p.value);
                    StateProperty {
                        code: code.trim().to_string(),
                        property_type: kind.to_string(),
                        r#type: kind.to_string(),
                        extra: Map::new(),
                    }
                } else {
                    let code = match unwrap_paren(&p.value) {
                        Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) => {
                            let span = p.value.span();
                            let raw = ctx.code_from_span(span)?;
                            strip_context_function_types(source, &raw, span.start, &p.value)
                        }
                        _ => ctx.print_expr(&p.value)?,
                    };
                    StateProperty {
                        code,
                        property_type: "normal".to_string(),
                        r#type: "property".to_string(),
                        extra: Map::new(),
                    }
                };
                let serialized = serde_json::to_value(entry)
                    .map_err(|e| build_error(file, "context", &format!("not serializable: {e}")))?;
                value.insert(key, serialized);
            }
            ObjectPropertyKind::SpreadProperty(_) => {
                return Err(build_error(
                    file,
                    "context",
                    "spread properties in createContext object are not supported",
                ));
            }
        }
    }
    if let Some(options) = call.arguments.get(1).and_then(|a| a.as_expression()) {
        let Expression::ObjectExpression(options) = unwrap_paren(options) else {
            return Err(build_error(
                file,
                "context",
                "createContext options must be an object literal",
            ));
        };
        for prop in &options.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                return Err(build_error(
                    file,
                    "context",
                    "spread properties in createContext options are not supported",
                ));
            };
            let key = match &p.key {
                PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
                _ => {
                    return Err(build_error(
                        file,
                        "context",
                        "computed keys in createContext options are not supported",
                    ));
                }
            };
            if key == "reactive" {
                let Expression::BooleanLiteral(b) = unwrap_paren(&p.value) else {
                    return Err(build_error(
                        file,
                        "context",
                        "createContext option reactive must be a boolean literal",
                    ));
                };
                if b.value {
                    return Err(build_error(
                        file,
                        "context",
                        "createContext option reactive: true is not supported: reactive context stores are not emitted consistently across targets",
                    ));
                }
            }
        }
    }
    let mut root = Map::new();
    root.insert(
        "@type".to_string(),
        Value::String("@builder.io/mitosis/context".to_string()),
    );
    root.insert(
        "name".to_string(),
        Value::String(context_name_from_file(file)),
    );
    root.insert("value".to_string(), Value::Object(value));
    Ok(Some(Value::Object(root)))
}

fn collect_formal_param_spans(source: &str, params: &FormalParameters, spans: &mut Vec<Span>) {
    for item in &params.items {
        if let Some(type_annotation) = &item.type_annotation {
            spans.push(type_annotation.span);
        }
        if item.optional {
            let start = item.pattern.span().end as usize;
            let end = item
                .type_annotation
                .as_ref()
                .map(|t| t.span.start as usize)
                .or_else(|| item.initializer.as_ref().map(|i| i.span().start as usize))
                .unwrap_or(item.span.end as usize);
            if let Some(offset) = source
                .get(start..end)
                .and_then(|slice| slice.find('?'))
            {
                let pos = (start + offset) as u32;
                spans.push(Span::new(pos, pos + 1));
            }
        }
    }
    if let Some(rest) = &params.rest
        && let Some(type_annotation) = &rest.type_annotation
    {
        spans.push(type_annotation.span);
    }
}

fn strip_context_function_types(
    source: &str,
    raw: &str,
    base: u32,
    expr: &Expression,
) -> String {
    let mut spans = Vec::new();
    match unwrap_paren(expr) {
        Expression::FunctionExpression(f) => {
            if let Some(type_params) = &f.type_parameters {
                spans.push(type_params.span);
            }
            if let Some(this_param) = &f.this_param {
                spans.push(this_param.span);
            }
            collect_formal_param_spans(source, &f.params, &mut spans);
            if let Some(return_type) = &f.return_type {
                spans.push(return_type.span);
            }
        }
        Expression::ArrowFunctionExpression(a) => {
            if let Some(type_params) = &a.type_parameters {
                spans.push(type_params.span);
            }
            collect_formal_param_spans(source, &a.params, &mut spans);
            if let Some(return_type) = &a.return_type {
                spans.push(return_type.span);
            }
        }
        _ => return raw.to_string(),
    }
    let base_usize = base as usize;
    let mut relative: Vec<(usize, usize)> = spans
        .iter()
        .filter_map(|span| {
            let start = (span.start as usize).checked_sub(base_usize)?;
            let end = (span.end as usize).checked_sub(base_usize)?;
            (start < end && end <= raw.len()).then_some((start, end))
        })
        .collect();
    relative.sort_unstable();
    let mut out = String::with_capacity(raw.len());
    let mut cursor = 0usize;
    for (start, end) in relative {
        let start = start.max(cursor);
        if start >= end {
            continue;
        }
        if start > cursor {
            out.push_str(&raw[cursor..start]);
        }
        cursor = end;
    }
    if cursor < raw.len() {
        out.push_str(&raw[cursor..]);
    }
    out
}

#[derive(Debug, Clone)]
struct UseTargetCall {
    start: u32,
    end: u32,
    id: String,
}

fn is_js_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_js_ident_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn skip_js_quote(bytes: &[u8], start: usize, end: usize) -> usize {
    let quote = bytes[start];
    let mut i = start + 1;
    while i < end {
        if bytes[i] == b'\\' && i + 1 < end {
            i += 2;
        } else if bytes[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    end
}

fn skip_js_trivia(bytes: &[u8], mut i: usize, end: usize) -> usize {
    loop {
        while i < end && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i + 1 < end && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
            while i < end && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < end && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(end);
            continue;
        }
        break;
    }
    i
}

const REGEX_PREFIX_KEYWORDS: &[&str] = &[
    "return",
    "throw",
    "case",
    "delete",
    "void",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "yield",
    "await",
    "else",
    "do",
];

/// Find a `//` comment start on the line before `pos`, ignoring strings,
/// templates and block comments so a regex after a comment line is not
/// mistaken for a division after the comment's last identifier character.
fn line_comment_start(bytes: &[u8], min: usize, pos: usize) -> Option<usize> {
    let line_start = bytes[min..pos]
        .iter()
        .rposition(|&b| b == b'\n')
        .map(|offset| min + offset + 1)
        .unwrap_or(min);
    let mut i = line_start;
    while i + 1 < pos {
        match bytes[i] {
            b'\'' | b'"' => i = skip_js_quote(bytes, i, pos),
            b'`' => {
                i += 1;
                while i < pos {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'`' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            b'/' if bytes[i + 1] == b'/' => return Some(i),
            b'/' if bytes[i + 1] == b'*' => {
                i += 2;
                while i + 1 < pos && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(pos);
            }
            _ => i += 1,
        }
    }
    None
}

/// Best-effort lexical check for whether `/` at `slash` starts a regex literal
/// rather than a division operator. It looks backwards for the previous
/// significant token and uses the usual JavaScript regex-vs-division heuristic.
fn slash_starts_regex(bytes: &[u8], slash: usize, min: usize) -> bool {
    let mut i = slash;
    loop {
        while i > min && (bytes[i - 1] as char).is_whitespace() {
            i -= 1;
        }
        if i == min {
            return true;
        }
        if i >= min + 2 && bytes[i - 1] == b'/' && bytes[i - 2] == b'*' {
            let mut k = i - 2;
            let mut found = None;
            while k > min {
                if bytes[k - 1] == b'/' && bytes[k] == b'*' {
                    found = Some(k - 1);
                    break;
                }
                k -= 1;
            }
            match found {
                Some(start) => {
                    i = start;
                    continue;
                }
                None => return true,
            }
        }
        if let Some(comment_start) = line_comment_start(bytes, min, i) {
            i = comment_start;
            continue;
        }
        if i >= min + 2 && bytes[i - 1] == b'/' && bytes[i - 2] == b'/' {
            let mut k = i - 2;
            while k > min && bytes[k - 1] != b'\n' {
                k -= 1;
            }
            i = k;
            continue;
        }
        break;
    }
    let prev = bytes[i - 1];
    match prev {
        b')' | b']' | b'}' | b'"' | b'\'' | b'`' => false,
        c if (c as char).is_ascii_alphanumeric() || c == b'_' || c == b'$' => {
            let mut start = i - 1;
            while start > min {
                let p = bytes[start - 1];
                if (p as char).is_ascii_alphanumeric() || p == b'_' || p == b'$' {
                    start -= 1;
                } else {
                    break;
                }
            }
            let word = std::str::from_utf8(&bytes[start..i]).unwrap_or("");
            REGEX_PREFIX_KEYWORDS.contains(&word)
        }
        b'+' | b'-' => !(i >= min + 2 && bytes[i - 2] == prev),
        _ => true,
    }
}

/// Skip a regex literal starting at `start` (`/`). Returns the position after
/// the closing `/` and flags, or `None` when this is not a complete regex.
fn skip_js_regex(bytes: &[u8], start: usize, end: usize) -> Option<usize> {
    let mut i = start + 1;
    let mut in_class = false;
    while i < end {
        match bytes[i] {
            b'\\' => i += 2,
            b'[' if !in_class => {
                in_class = true;
                i += 1;
            }
            b']' if in_class => {
                in_class = false;
                i += 1;
            }
            b'/' if !in_class => {
                i += 1;
                while i < end {
                    let b = bytes[i];
                    if (b as char).is_ascii_alphabetic() || b == b'_' || b == b'$' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                return Some(i);
            }
            b'\n' | b'\r' => return None,
            _ => i += 1,
        }
    }
    None
}

fn skip_js_template(bytes: &[u8], start: usize, end: usize) -> Option<usize> {
    let mut i = start + 1;
    while i < end {
        match bytes[i] {
            b'\\' => i += 2,
            b'`' => return Some(i + 1),
            b'$' if i + 1 < end && bytes[i + 1] == b'{' => {
                let close = find_matching_brace(bytes, i + 1, end)?;
                i = close + 1;
            }
            _ => i += 1,
        }
    }
    None
}

fn find_matching_brace(bytes: &[u8], open: usize, end: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < end {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'\'' | b'"' => i = skip_js_quote(bytes, i, end).saturating_sub(1),
            b'`' => i = skip_js_template(bytes, i, end)?.saturating_sub(1),
            b'/' if i + 1 < end && bytes[i + 1] == b'/' => {
                i += 2;
                while i < end && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < end && bytes[i + 1] == b'*' => {
                i += 2;
                while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i += 1;
            }
            b'/' => {
                if slash_starts_regex(bytes, i, open)
                    && let Some(after) = skip_js_regex(bytes, i, end)
                {
                    i = after - 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn find_matching_paren(bytes: &[u8], open: usize, end: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < end {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'\'' | b'"' => i = skip_js_quote(bytes, i, end).saturating_sub(1),
            b'`' => i = skip_js_template(bytes, i, end)?.saturating_sub(1),
            b'/' if i + 1 < end && bytes[i + 1] == b'/' => {
                i += 2;
                while i < end && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < end && bytes[i + 1] == b'*' => {
                i += 2;
                while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i += 1;
            }
            b'/' => {
                if slash_starts_regex(bytes, i, open)
                    && let Some(after) = skip_js_regex(bytes, i, end)
                {
                    i = after - 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn is_standalone_use_target_statement(stmt: &Statement) -> bool {
    let Statement::ExpressionStatement(expr_stmt) = stmt else {
        return false;
    };
    let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
        return false;
    };
    let Expression::Identifier(callee) = &call.callee else {
        return false;
    };
    callee.name == "useTarget"
}

fn is_statement_call(source: &str, start: usize, end: usize) -> bool {
    let before = source[..start].trim_end();
    let after = source[end..].trim_start();
    let before_ok = before.is_empty()
        || before.ends_with('{')
        || before.ends_with(';')
        || before.ends_with('}');
    let after_ok = after.starts_with(';') || after.starts_with('}');
    before_ok && after_ok
}

fn slice_span(source: &str, span: Span) -> Result<&str, String> {
    source
        .get(span.start as usize..span.end as usize)
        .ok_or_else(|| "span lies outside the source".to_string())
}

fn strip_block(raw: &str) -> String {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('{')
        .and_then(|inner| inner.strip_suffix('}'))
        .map(|inner| inner.trim().to_string())
        .unwrap_or_else(|| trimmed.to_string())
}

fn branch_code(expr: &Expression, wrapped: &str, statement: bool) -> Result<String, String> {
    if !statement || !is_function_expr(expr) {
        return Ok(slice_span(wrapped, expr.span())?.trim().to_string());
    }
    match unwrap_paren(expr) {
        Expression::ArrowFunctionExpression(arrow) => {
            if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                Ok(strip_block(slice_span(wrapped, body.span())?))
            } else if let Some(expr) = arrow.body.as_expression() {
                Ok(slice_span(wrapped, expr.span())?.trim().to_string())
            } else {
                Err("useTarget function branch without body".to_string())
            }
        }
        Expression::FunctionExpression(f) => {
            let body = f
                .body
                .as_ref()
                .ok_or_else(|| "useTarget function branch without body".to_string())?;
            Ok(strip_block(slice_span(wrapped, body.span())?))
        }
        _ => Ok(slice_span(wrapped, expr.span())?.trim().to_string()),
    }
}

fn parse_use_target_branches(
    arg: &str,
    statement: bool,
) -> Result<Vec<(String, String)>, String> {
    let prefix = "const __use_target = (";
    let suffix = ");";
    let wrapped = format!("{prefix}{arg}{suffix}");
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, &wrapped, SourceType::tsx()).parse();
    if let Some(diag) = ret.diagnostics.first() {
        return Err(format!("invalid useTarget options: {diag}"));
    }
    let Some(Statement::VariableDeclaration(decl)) = ret.program.body.first() else {
        return Err("useTarget expects an object literal".to_string());
    };
    let Some(init) = decl
        .declarations
        .first()
        .and_then(|declaration| declaration.init.as_ref())
    else {
        return Err("useTarget expects an object literal".to_string());
    };
    let Expression::ObjectExpression(obj) = unwrap_paren(init) else {
        return Err("useTarget expects an object literal".to_string());
    };
    let mut branches = Vec::new();
    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(p) = prop else {
            return Err("spread properties in useTarget are not supported".to_string());
        };
        if p.method || p.kind != PropertyKind::Init {
            return Err("methods in useTarget are not supported".to_string());
        }
        let key = match &p.key {
            PropertyKey::StaticIdentifier(id) => id.name.to_string(),
            PropertyKey::StringLiteral(key) => key.value.as_str().unwrap_or("").to_string(),
            _ => return Err("useTarget target keys must be identifiers".to_string()),
        };
        let code = branch_code(&p.value, &wrapped, statement)?;
        branches.push((key, code));
    }
    Ok(branches)
}

fn scan_use_targets(
    source: &str,
    region: Span,
) -> Result<(Vec<UseTargetCall>, BTreeMap<String, Value>), String> {
    let mut calls = Vec::new();
    let mut blocks = BTreeMap::new();
    let mut next_id = 1usize;
    scan_use_targets_into(source, region, &mut calls, &mut blocks, &mut next_id)?;
    Ok((calls, blocks))
}

fn scan_use_targets_into(
    source: &str,
    region: Span,
    calls: &mut Vec<UseTargetCall>,
    blocks: &mut BTreeMap<String, Value>,
    next_id: &mut usize,
) -> Result<(), String> {
    let bytes = source.as_bytes();
    let end = (region.end as usize).min(bytes.len());
    let mut i = region.start as usize;
    while i < end {
        let b = bytes[i];
        if b == b'/' && i + 1 < end && bytes[i + 1] == b'/' {
            i += 2;
            while i < end && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < end && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(end);
            continue;
        }
        if b == b'\'' || b == b'"' {
            i = skip_js_quote(bytes, i, end);
            continue;
        }
        if b == b'`' {
            let mut j = i + 1;
            while j < end {
                match bytes[j] {
                    b'\\' => j = (j + 2).min(end),
                    b'`' => {
                        j += 1;
                        break;
                    }
                    b'$' if j + 1 < end && bytes[j + 1] == b'{' => {
                        let close = find_matching_brace(bytes, j + 1, end).ok_or_else(|| {
                            "unterminated template literal interpolation".to_string()
                        })?;
                        scan_use_targets_into(
                            source,
                            Span::new((j + 2) as u32, close as u32),
                            calls,
                            blocks,
                            next_id,
                        )?;
                        j = close + 1;
                    }
                    _ => j += 1,
                }
            }
            i = j;
            continue;
        }
        if b == b'/' {
            if slash_starts_regex(bytes, i, region.start as usize)
                && let Some(after) = skip_js_regex(bytes, i, end)
            {
                i = after;
                continue;
            }
            i += 1;
            continue;
        }
        if is_js_ident_start(b as char) {
            let start = i;
            i += 1;
            while i < end && is_js_ident_part(bytes[i] as char) {
                i += 1;
            }
            if &source[start..i] == "useTarget" {
                let prev = source[..start].trim_end().chars().last();
                let mut j = skip_js_trivia(bytes, i, end);
                if j < end && bytes[j] == b'<' {
                    let mut depth = 0i32;
                    while j < end {
                        match bytes[j] {
                            b'<' => {
                                depth += 1;
                                j += 1;
                            }
                            b'>' => {
                                depth -= 1;
                                j += 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            b'\'' | b'"' => j = skip_js_quote(bytes, j, end),
                            _ => j += 1,
                        }
                    }
                    j = skip_js_trivia(bytes, j, end);
                }
                if prev != Some('.') && j < end && bytes[j] == b'(' {
                    let open = j;
                    let close = find_matching_paren(bytes, open, end)
                        .ok_or_else(|| "useTarget call has no closing parenthesis".to_string())?;
                    let (nested_calls, _) =
                        scan_use_targets(source, Span::new(open as u32 + 1, close as u32))?;
                    if !nested_calls.is_empty() {
                        return Err("nested useTarget calls are not supported".to_string());
                    }
                    let arg = &source[open + 1..close];
                    let statement = is_statement_call(source, start, close + 1);
                    let branches = parse_use_target_branches(arg, statement)?;
                    let id = next_id.to_string();
                    *next_id += 1;
                    let mut block = Map::new();
                    let mut settings = Map::new();
                    settings.insert("requiresDefault".to_string(), Value::Bool(!statement));
                    block.insert("settings".to_string(), Value::Object(settings));
                    for (key, code) in branches {
                        let mut entry = Map::new();
                        entry.insert("code".to_string(), Value::String(code));
                        block.insert(key, Value::Object(entry));
                    }
                    blocks.insert(id.clone(), Value::Object(block));
                    calls.push(UseTargetCall {
                        start: start as u32,
                        end: (close + 1) as u32,
                        id,
                    });
                    i = close + 1;
                    continue;
                }
            }
            continue;
        }
        i += 1;
    }
    Ok(())
}

struct Ctx<'s> {
    source: &'s str,
    file: &'s str,
    state: HashMap<String, String>,
    setters: HashMap<String, String>,
    state_json: BTreeMap<String, StateProperty>,
    default_props: Map<String, Value>,
    imports: Vec<Value>,
    context_get: BTreeMap<String, Value>,
    context_set: BTreeMap<String, Value>,
    meta: Map<String, Value>,
    refs: Map<String, Value>,
    style: Option<String>,
    compat: bool,
    use_target_calls: Vec<UseTargetCall>,
    target_blocks: BTreeMap<String, Value>,
}

fn module_export_name(name: &ModuleExportName) -> String {
    match name {
        ModuleExportName::IdentifierName(id) => id.name.to_string(),
        ModuleExportName::IdentifierReference(id) => id.name.to_string(),
        ModuleExportName::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
    }
}

fn collect_imports(program: &Program) -> Vec<Value> {
    let mut out = Vec::new();
    for stmt in &program.body {
        match stmt {
            Statement::ImportDeclaration(decl) => {
                let path = decl.source.value.as_str().unwrap_or("").to_string();
                if matches!(path.as_str(), "@builder.io/mitosis" | "@builder.io/components") {
                    continue;
                }
                let side_effect = decl.specifiers.is_none();
                let mut map = Map::new();
                if let Some(specifiers) = &decl.specifiers {
                    for spec in specifiers {
                        match spec {
                            ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                map.insert(
                                    s.local.name.to_string(),
                                    Value::String(module_export_name(&s.imported)),
                                );
                            }
                            ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                                map.insert(
                                    s.local.name.to_string(),
                                    Value::String("default".to_string()),
                                );
                            }
                            ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                                map.insert(
                                    s.local.name.to_string(),
                                    Value::String("*".to_string()),
                                );
                            }
                        }
                    }
                }
                if map.is_empty() && !side_effect {
                    continue;
                }
                let mut obj = Map::new();
                obj.insert("imports".to_string(), Value::Object(map));
                obj.insert("path".to_string(), Value::String(path));
                obj.insert("importKind".to_string(), Value::String("value".to_string()));
                if side_effect {
                    obj.insert("kind".to_string(), Value::String("sideEffect".to_string()));
                }
                out.push(Value::Object(obj));
            }
            Statement::ExportFromDeclaration(decl) => {
                let path = decl.source.value.as_str().unwrap_or("").to_string();
                if matches!(path.as_str(), "@builder.io/mitosis" | "@builder.io/components") {
                    continue;
                }
                let mut reexports = Vec::new();
                for spec in &decl.specifiers {
                    let mut entry = Map::new();
                    entry.insert(
                        "local".to_string(),
                        Value::String(module_export_name(&spec.local)),
                    );
                    entry.insert(
                        "exported".to_string(),
                        Value::String(module_export_name(&spec.exported)),
                    );
                    reexports.push(Value::Object(entry));
                }
                let mut obj = Map::new();
                obj.insert("imports".to_string(), Value::Object(Map::new()));
                obj.insert("path".to_string(), Value::String(path));
                obj.insert("importKind".to_string(), Value::String("value".to_string()));
                obj.insert("kind".to_string(), Value::String("export".to_string()));
                obj.insert("reexports".to_string(), Value::Array(reexports));
                out.push(Value::Object(obj));
            }
            Statement::ExportAllDeclaration(decl) => {
                let path = decl.source.value.as_str().unwrap_or("").to_string();
                if matches!(path.as_str(), "@builder.io/mitosis" | "@builder.io/components") {
                    continue;
                }
                let mut obj = Map::new();
                obj.insert("imports".to_string(), Value::Object(Map::new()));
                obj.insert("path".to_string(), Value::String(path));
                obj.insert("importKind".to_string(), Value::String("value".to_string()));
                obj.insert("kind".to_string(), Value::String("exportAll".to_string()));
                if let Some(exported) = &decl.exported {
                    obj.insert(
                        "exported".to_string(),
                        Value::String(module_export_name(exported)),
                    );
                }
                out.push(Value::Object(obj));
            }
            _ => {}
        }
    }
    out
}

impl<'s> Ctx<'s> {
    fn fail(&self, field: impl AsRef<str>, reason: impl AsRef<str>) -> String {
        build_error(self.file, field.as_ref(), reason.as_ref())
    }

    fn src(&self, span: Span) -> Result<&'s str, String> {
        self.source
            .get(span.start as usize..span.end as usize)
            .ok_or_else(|| self.fail("span", "source span lies outside the input"))
    }

    fn magic_for_span(&self, span: Span) -> Option<String> {
        self.use_target_calls
            .iter()
            .find(|call| call.start == span.start && call.end == span.end)
            .map(|call| format!("\"USE_TARGET_BLOCK_{}\"", call.id))
    }

    fn rewrite_use_targets(&self, text: &str, base: usize) -> String {
        let mut matches: Vec<&UseTargetCall> = self
            .use_target_calls
            .iter()
            .filter(|call| {
                let start = call.start as usize;
                let end = call.end as usize;
                start >= base && end <= base + text.len()
            })
            .collect();
        if matches.is_empty() {
            return text.to_string();
        }
        matches.sort_by_key(|call| std::cmp::Reverse(call.start));
        let mut result = text.to_string();
        for call in matches {
            let start = call.start as usize - base;
            let end = call.end as usize - base;
            if result.is_char_boundary(start) && result.is_char_boundary(end) {
                result.replace_range(
                    start..end,
                    &format!("\"USE_TARGET_BLOCK_{}\"", call.id),
                );
            }
        }
        result
    }

    fn code_from_span(&self, span: Span) -> Result<String, String> {
        let raw = self.src(span)?;
        Ok(self.rewrite_use_targets(raw, span.start as usize))
    }

    fn trace_ref(&self, name: &str) -> Value {
        for import in &self.imports {
            if let Some(map) = import.get("imports").and_then(Value::as_object)
                && let Some(imported) = map.get(name).and_then(Value::as_str)
            {
                let path = import.get("path").and_then(Value::as_str).unwrap_or("");
                return Value::String(format!("{path}:{imported}"));
            }
        }
        Value::Null
    }

    fn collect_metadata(&mut self, stmt: &Statement) -> Result<(), String> {
        let Statement::ExpressionStatement(expr_stmt) = stmt else {
            return Ok(());
        };
        let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
            return Ok(());
        };
        let Expression::Identifier(callee) = &call.callee else {
            return Ok(());
        };
        if callee.name.as_str() != "useMetadata" {
            return Ok(());
        }
        let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Err(self.fail(
                "meta",
                "useMetadata without object argument is not supported",
            ));
        };
        let Expression::ObjectExpression(obj) = unwrap_paren(arg) else {
            return Err(self.fail(
                "meta",
                "useMetadata without object argument is not supported",
            ));
        };
        let value = self.metadata_object_value(obj)?;
        let Value::Object(source) = value else {
            return Ok(());
        };
        if !matches!(self.meta.get("useMetadata"), Some(Value::Object(_))) {
            self.meta
                .insert("useMetadata".to_string(), Value::Object(Map::new()));
        }
        if let Some(Value::Object(target)) = self.meta.get_mut("useMetadata") {
            for (key, value) in source {
                target.insert(key, value);
            }
        }
        Ok(())
    }

    fn metadata_object_value(&self, obj: &ObjectExpression) -> Result<Value, String> {
        let mut value = Map::new();
        for prop in &obj.properties {
            match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    if p.method || p.kind != PropertyKind::Init {
                        return Err(self.fail(
                            "meta",
                            "methods or accessors in useMetadata object are not supported",
                        ));
                    }
                    let key = match &p.key {
                        PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                        PropertyKey::StringLiteral(s) => {
                            s.value.as_str().unwrap_or("").to_string()
                        }
                        PropertyKey::NumericLiteral(_) => self.print_property_key(&p.key)?,
                        _ => {
                            return Err(self.fail(
                                "meta",
                                "non-representable key in useMetadata object",
                            ));
                        }
                    };
                    value.insert(key, self.metadata_value(&p.value)?);
                }
                ObjectPropertyKind::SpreadProperty(_) => {
                    return Err(self.fail(
                        "meta",
                        "spread properties in useMetadata object are not supported",
                    ));
                }
            }
        }
        Ok(Value::Object(value))
    }

    fn metadata_value(&self, expr: &Expression) -> Result<Value, String> {
        match unwrap_paren(expr) {
            Expression::StringLiteral(s) => {
                Ok(Value::String(s.value.as_str().unwrap_or("").to_string()))
            }
            Expression::NumericLiteral(n) => num_to_value(n.value)
                .ok_or_else(|| self.fail("meta", "non-finite number in useMetadata value")),
            Expression::BooleanLiteral(b) => Ok(Value::Bool(b.value)),
            Expression::NullLiteral(_) => Ok(Value::Null),
            Expression::UnaryExpression(u)
                if u.operator == UnaryOperator::UnaryNegation
                    && let Expression::NumericLiteral(n) = unwrap_paren(&u.argument) =>
            {
                num_to_value(-n.value)
                    .ok_or_else(|| self.fail("meta", "non-finite number in useMetadata value"))
            }
            Expression::ArrayExpression(arr) => {
                let mut values = Vec::new();
                for element in &arr.elements {
                    let Some(expr) = element.as_expression() else {
                        values.push(Value::Null);
                        continue;
                    };
                    values.push(self.metadata_value(expr)?);
                }
                Ok(Value::Array(values))
            }
            Expression::ObjectExpression(obj) => self.metadata_object_value(obj),
            _ => Err(self.fail(
                "meta",
                "non-representable value in useMetadata object",
            )),
        }
    }

    fn collect_context(&mut self, stmt: &Statement) -> Result<(), String> {
        if let Statement::ExpressionStatement(expr) = stmt {
            if let Expression::CallExpression(call) = unwrap_paren(&expr.expression)
                && let Expression::Identifier(callee) = &call.callee
                && callee.name == "setContext"
            {
                self.collect_set_context(call)?;
            }
            return Ok(());
        }
        let Statement::VariableDeclaration(decl) = stmt else {
            return Ok(());
        };
        for d in &decl.declarations {
            let Some(init) = &d.init else { continue };
            let Expression::CallExpression(call) = unwrap_paren(init) else {
                continue;
            };
            let callee_name = match &call.callee {
                Expression::Identifier(id) => id.name.as_str(),
                _ => continue,
            };
            if callee_name != "useContext" {
                continue;
            }
            let BindingPattern::BindingIdentifier(var_id) = &d.id else {
                continue;
            };
            let var_name = var_id.name.to_string();
            let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
                continue;
            };
            let (ctx_name, path) = match unwrap_paren(arg) {
                Expression::Identifier(id) => {
                    let name = id.name.to_string();
                    let path = self.trace_ref(&name);
                    (name, path)
                }
                other => (
                    self.print_expr(other)?,
                    Value::String(String::new()),
                ),
            };
            let mut entry = Map::new();
            entry.insert("name".to_string(), Value::String(ctx_name));
            entry.insert("path".to_string(), path);
            self.context_get.insert(var_name, Value::Object(entry));
        }
        Ok(())
    }

    fn collect_set_context(&mut self, call: &CallExpression) -> Result<(), String> {
        let Some(key_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Ok(());
        };
        let Some(value_arg) = call.arguments.get(1).and_then(|a| a.as_expression()) else {
            return Ok(());
        };
        match unwrap_paren(key_arg) {
            Expression::Identifier(id) => {
                let key_name = id.name.to_string();
                let key_path = self.trace_ref(&key_name);
                let key = match key_path {
                    Value::String(s) => s,
                    _ => String::new(),
                };
                let value = match unwrap_paren(value_arg) {
                    Expression::ObjectExpression(obj) => self.context_object_value(obj)?,
                    other => {
                        let mut map = Map::new();
                        map.insert("ref".to_string(), Value::String(self.print_expr(other)?));
                        Value::Object(map)
                    }
                };
                let mut entry = Map::new();
                entry.insert("name".to_string(), Value::String(key_name));
                entry.insert("value".to_string(), value);
                self.context_set.insert(key, Value::Object(entry));
            }
            Expression::StringLiteral(s) => {
                let key = s.value.as_str().unwrap_or("").to_string();
                let mut entry = Map::new();
                entry.insert("name".to_string(), Value::String(format!("\"{key}\"")));
                entry.insert(
                    "ref".to_string(),
                    Value::String(self.print_expr(unwrap_paren(value_arg))?),
                );
                self.context_set.insert(key, Value::Object(entry));
            }
            _ => {}
        }
        Ok(())
    }

    fn context_object_value(&self, obj: &ObjectExpression) -> Result<Value, String> {
        let mut value = Map::new();
        for prop in &obj.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                continue;
            };
            let prop_name = match &p.key {
                PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
                _ => continue,
            };
            let mut entry = Map::new();
            entry.insert("code".to_string(), Value::String(self.print_expr(&p.value)?));
            entry.insert("type".to_string(), Value::String("property".to_string()));
            entry.insert(
                "propertyType".to_string(),
                Value::String("normal".to_string()),
            );
            value.insert(prop_name, Value::Object(entry));
        }
        Ok(Value::Object(value))
    }

    fn collect_default_props(&mut self, stmt: &Statement) -> Result<(), String> {
        let Statement::ExpressionStatement(expr_stmt) = stmt else {
            return Ok(());
        };
        let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
            return Ok(());
        };
        let Expression::Identifier(callee) = &call.callee else {
            return Ok(());
        };
        if callee.name.as_str() != "useDefaultProps" {
            return Ok(());
        }
        let Some(Expression::ObjectExpression(obj)) = call
            .arguments
            .first()
            .and_then(|a| a.as_expression())
            .map(unwrap_paren)
        else {
            return Err(self.fail(
                "defaultProps",
                "useDefaultProps without object argument is not supported",
            ));
        };
        for prop in &obj.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                return Err(self.fail(
                    "defaultProps",
                    "non-representable property in useDefaultProps object",
                ));
            };
            let key = self.print_property_key(&p.key)?;
            let code = self.print_expr(&p.value)?;
            let value = StateProperty {
                code,
                property_type: "normal".to_string(),
                r#type: "property".to_string(),
                extra: Map::new(),
            };
            let field = format!("defaultProps.{key}");
            let v = serde_json::to_value(value)
                .map_err(|e| self.fail(&field, format!("not serializable: {e}")))?;
            self.default_props.insert(key, v);
        }
        Ok(())
    }

    fn collect_style(&mut self, stmt: &Statement) -> Result<(), String> {
        let Statement::ExpressionStatement(expr_stmt) = stmt else {
            return Ok(());
        };
        let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
            return Ok(());
        };
        let Expression::Identifier(callee) = &call.callee else {
            return Ok(());
        };
        if callee.name.as_str() != "useStyle" {
            return Ok(());
        }
        let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Err(self.fail("style", "useStyle without CSS argument is not supported"));
        };
        let css = match unwrap_paren(arg) {
            Expression::StringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
            Expression::TemplateLiteral(t) => {
                if !t.expressions.is_empty() {
                    return Err(self.fail(
                        "style",
                        "useStyle template literal with interpolations is not supported",
                    ));
                }
                let raw = self.src(t.span)?;
                raw.strip_prefix('`')
                    .and_then(|inner| inner.strip_suffix('`'))
                    .unwrap_or(raw)
                    .to_string()
            }
            _ => {
                return Err(self.fail(
                    "style",
                    "useStyle argument must be a string literal or template literal",
                ));
            }
        };
        match &mut self.style {
            Some(existing) => {
                existing.push('\n');
                existing.push_str(&css);
            }
            None => self.style = Some(css),
        }
        Ok(())
    }

    fn collect_state(&mut self, stmt: &Statement) -> Result<(), String> {
        let Statement::VariableDeclaration(decl) = stmt else {
            return Ok(());
        };
        for d in &decl.declarations {
            let Some(init) = &d.init else { continue };
            let Expression::CallExpression(call) = unwrap_paren(init) else {
                continue;
            };
            let callee_name = match &call.callee {
                Expression::Identifier(id) => id.name.as_str(),
                _ => continue,
            };

            if callee_name == "useState" {
                match &d.id {
                    BindingPattern::ArrayPattern(pattern) => {
                        let Some(first) = pattern.elements.first() else {
                            return Err(self.fail(
                                "state",
                                "useState destructuring without state variable is not supported",
                            ));
                        };
                        let Some(BindingPattern::BindingIdentifier(state_id)) =
                            binding_pattern_of_element(first)
                        else {
                            return Err(self.fail(
                                "state",
                                "non-representable useState destructuring target is not supported",
                            ));
                        };
                        let state_name = state_id.name.to_string();
                        let field = format!("state.{state_name}");
                        if let Some(second) = pattern.elements.get(1)
                            && let Some(BindingPattern::BindingIdentifier(set_id)) =
                                binding_pattern_of_element(second)
                        {
                            self.setters
                                .insert(set_id.name.to_string(), state_name.clone());
                        }
                        let init_expr = call
                            .arguments
                            .first()
                            .and_then(|a| a.as_expression())
                            .ok_or_else(|| {
                                self.fail(&field, "useState without initial value is not supported")
                            })?;
                        let code = self.print_expr(init_expr)?;
                        self.state.insert(state_name.clone(), code.clone());
                        self.state_json.insert(
                            state_name,
                            StateProperty {
                                code,
                                property_type: "normal".to_string(),
                                r#type: "property".to_string(),
                                extra: Map::new(),
                            },
                        );
                    }
                    BindingPattern::BindingIdentifier(_) => {
                        let init_expr = call
                            .arguments
                            .first()
                            .and_then(|a| a.as_expression())
                            .ok_or_else(|| {
                                self.fail("state", "useState without initial value is not supported")
                            })?;
                        let Expression::ObjectExpression(obj) = unwrap_paren(init_expr) else {
                            return Err(self.fail(
                                "state",
                                "useState with object binding expects an object argument",
                            ));
                        };
                        self.collect_object_state(obj, "useState")?;
                    }
                    _ => {
                        return Err(self.fail(
                            "state",
                            "non-representable useState binding pattern is not supported",
                        ));
                    }
                }
            } else if callee_name == "useStore" {
                let Some(Expression::ObjectExpression(obj)) = call
                    .arguments
                    .first()
                    .and_then(|a| a.as_expression())
                    .map(unwrap_paren)
                else {
                    return Err(self.fail(
                        "state",
                        "useStore without object argument is not supported",
                    ));
                };
                self.collect_object_state(obj, "useStore")?;
            } else if callee_name == "useRef" {
                let BindingPattern::BindingIdentifier(var_id) = &d.id else {
                    return Err(self.fail(
                        "refs",
                        "non-representable useRef binding pattern is not supported",
                    ));
                };
                let ref_name = var_id.name.to_string();
                let argument = match call.arguments.first().and_then(|a| a.as_expression()) {
                    Some(expr) => self.print_expr(expr)?,
                    None => "null".to_string(),
                };
                let mut entry = Map::new();
                entry.insert("argument".to_string(), Value::String(argument));
                if let Some(type_args) = &call.type_arguments
                    && let Some(first) = type_args.params.first()
                {
                    let type_parameter = self.src(first.span())?.trim().to_string();
                    if !type_parameter.is_empty() {
                        entry.insert(
                            "typeParameter".to_string(),
                            Value::String(type_parameter),
                        );
                    }
                }
                self.refs.insert(ref_name, Value::Object(entry));
            } else if callee_name == "useTarget"
                && let BindingPattern::BindingIdentifier(var_id) = &d.id
            {
                let var_name = var_id.name.to_string();
                let code = self.print_expr(init)?;
                self.state.insert(var_name.clone(), code.clone());
                self.state_json.insert(
                    var_name,
                    StateProperty {
                        code,
                        property_type: "normal".to_string(),
                        r#type: "property".to_string(),
                        extra: Map::new(),
                    },
                );
            }
        }
        Ok(())
    }

    fn collect_object_state(
        &mut self,
        obj: &ObjectExpression,
        hook: &str,
    ) -> Result<(), String> {
        for prop in &obj.properties {
            match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    // oxc 0.158 has no ObjectPropertyKind::MethodProperty: methods, getters and
                    // setters are ObjectProperty with `method` / `kind` set.
                    if p.method || p.kind != PropertyKind::Init {
                        let key = self.print_property_key(&p.key)?;
                        if p.kind == PropertyKind::Init
                            && let Expression::FunctionExpression(f) = &p.value
                            && f.generator
                        {
                            return Err(self.fail(
                                format!("state.{key}"),
                                format!("generator methods in {hook} object are not supported"),
                            ));
                        }
                        let raw = self.code_from_span(p.span)?;
                        let code = raw.trim().replace("this.", "state.");
                        self.state.insert(key.clone(), code.clone());
                        let r#type = match p.kind {
                            PropertyKind::Get => "getter",
                            PropertyKind::Set => "setter",
                            _ => "method",
                        };
                        self.state_json.insert(
                            key,
                            StateProperty {
                                code,
                                property_type: r#type.to_string(),
                                r#type: r#type.to_string(),
                                extra: Map::new(),
                            },
                        );
                        continue;
                    }
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) {
                        let key = self.print_property_key(&p.key)?;
                        return Err(self.fail(
                            format!("state.{key}"),
                            format!("private keys in {hook} object are not supported"),
                        ));
                    }
                    let key = self.print_property_key(&p.key)?;
                    let code = self.print_expr(&p.value)?;
                    self.state.insert(key.clone(), code.clone());
                    self.state_json.insert(
                        key,
                        StateProperty {
                            code,
                            property_type: "normal".to_string(),
                            r#type: "property".to_string(),
                            extra: Map::new(),
                        },
                    );
                }
                ObjectPropertyKind::SpreadProperty(_) => {
                    return Err(self.fail(
                        "state",
                        format!("spread properties in {hook} object are not supported"),
                    ));
                }
            }
        }
        Ok(())
    }

    fn collect_hooks(&self, statements: &[Statement]) -> Result<Hooks, String> {
        let mut hooks = Hooks {
            on_event: Vec::new(),
            on_mount: Vec::new(),
            on_update: Vec::new(),
            on_un_mount: None,
            extra: Map::new(),
        };
        for stmt in statements {
            let Statement::ExpressionStatement(expr_stmt) = stmt else {
                continue;
            };
            let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
                continue;
            };
            let Expression::Identifier(callee) = &call.callee else {
                continue;
            };
            let callee = callee.name.as_str();
            if callee != "onInit"
                && callee != "onMount"
                && callee != "onUpdate"
                && callee != "onUnMount"
            {
                continue;
            }
            let Some(callback) = call.arguments.first().and_then(|a| a.as_expression()) else {
                return Err(self.fail(
                    format!("hooks.{callee}"),
                    "hook without callback function is not supported",
                ));
            };
            let code = self.hook_callback_code(callback)?;
            match callee {
                "onInit" | "onMount" => {
                    let mut on_ssr = false;
                    if let Some(arg) = call.arguments.get(1).and_then(|a| a.as_expression())
                        && let Expression::ObjectExpression(obj) = unwrap_paren(arg)
                    {
                        for prop in &obj.properties {
                            if let ObjectPropertyKind::ObjectProperty(p) = prop
                                && let PropertyKey::StaticIdentifier(key) = &p.key
                                && key.name == "onSSR"
                                && let Expression::BooleanLiteral(b) = unwrap_paren(&p.value)
                            {
                                on_ssr = b.value;
                            }
                        }
                    }
                    hooks.on_mount.push(serde_json::json!({
                        "code": code,
                        "onSSR": on_ssr
                    }));
                }
                "onUpdate" => {
                    let mut deps_array = Vec::new();
                    let mut has_deps_array = false;
                    if let Some(arg) = call.arguments.get(1).and_then(|a| a.as_expression())
                        && let Expression::ArrayExpression(arr) = unwrap_paren(arg)
                    {
                        has_deps_array = true;
                        for el in &arr.elements {
                            if let Some(e) = el.as_expression() {
                                deps_array.push(Value::String(self.print_expr(e)?));
                            }
                        }
                    }
                    if has_deps_array {
                        let deps_joined = deps_array
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ");
                        hooks.on_update.push(serde_json::json!({
                            "code": code,
                            "deps": format!("[{deps_joined}]"),
                            "depsArray": deps_array
                        }));
                    } else {
                        // No dependency array: run on every update. The absence of
                        // `deps`/`depsArray` distinguishes it from an explicit `[]`.
                        hooks.on_update.push(serde_json::json!({ "code": code }));
                    }
                }
                "onUnMount" => {
                    hooks.on_un_mount = Some(serde_json::json!({ "code": code }));
                }
                _ => {}
            }
        }
        Ok(hooks)
    }

    fn hook_callback_code(&self, callback: &Expression) -> Result<String, String> {
        match unwrap_paren(callback) {
            Expression::ArrowFunctionExpression(arrow) => {
                if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                    self.print_hook_statements(&body.statements)
                } else if let Some(expr) = arrow.body.as_expression() {
                    self.print_expr(expr)
                } else {
                    Err(self.fail("hooks", "hook callback without body is not supported"))
                }
            }
            Expression::FunctionExpression(f) => {
                let body = f.body.as_ref().ok_or_else(|| {
                    self.fail(
                        "hooks",
                        "hook callback without body is not supported",
                    )
                })?;
                self.print_hook_statements(&body.statements)
            }
            _ => Err(self.fail(
                "hooks",
                "hook callback is not a function and is not supported",
            )),
        }
    }

    fn print_hook_statements(&self, statements: &[Statement]) -> Result<String, String> {
        let mut lines = Vec::new();
        for stmt in statements {
            if let Some(line) = self.hook_statement(stmt)? {
                lines.push(line);
            }
        }
        let joined = lines.join("\n");
        // Optional: a single trailing semicolon may be omitted.
        Ok(joined
            .strip_suffix(';')
            .map(str::to_string)
            .unwrap_or(joined))
    }

    fn hook_statement(&self, stmt: &Statement) -> Result<Option<String>, String> {
        match stmt {
            Statement::ExpressionStatement(expr) => Ok(Some(format!(
                "{};",
                self.print_expr(&expr.expression)?
            ))),
            Statement::IfStatement(if_stmt) => {
                if if_stmt.alternate.is_some() {
                    return Err(self.fail(
                        "hooks",
                        "else branch in hook is not supported",
                    ));
                }
                let test = self.print_expr(&if_stmt.test)?;
                let block = match &if_stmt.consequent {
                    Statement::BlockStatement(block) => {
                        let mut lines = Vec::new();
                        for stmt in &block.body {
                            if let Some(line) = self.hook_statement(stmt)? {
                                lines.push(
                                    line.lines()
                                        .map(|l| format!("  {l}"))
                                        .collect::<Vec<_>>()
                                        .join("\n"),
                                );
                            }
                        }
                        format!("{{\n{}\n}}", lines.join("\n"))
                    }
                    other => self.hook_statement(other)?.ok_or_else(|| {
                        self.fail(
                            "hooks",
                            "non-representable statement in hook if branch",
                        )
                    })?,
                };
                Ok(Some(format!("if ({test}) {block}")))
            }
            Statement::EmptyStatement(_) => Ok(None),
            _ => Err(self.fail("hooks", "non-representable statement in hook")),
        }
    }

    fn collect_jsx_expression(
        &self,
        expr: &Expression,
        out: &mut Vec<Node>,
    ) -> Result<(), String> {
        match unwrap_paren(expr) {
            Expression::JSXElement(el) => {
                out.push(self.build_element(el)?);
            }
            Expression::JSXFragment(frag) => {
                for child in &frag.children {
                    self.push_jsx_child(child, out)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn build_element(&self, el: &JSXElement) -> Result<Node, String> {
        let tag = jsx_name(&el.opening_element.name);
        let mut properties = Map::new();
        let mut bindings = BTreeMap::new();
        let mut meta = Meta::default();
        let mut scope = Scope::default();
        // `class` and `className` are one attribute in the IR, so they are collected
        // here in source order and joined instead of letting the later one win.
        let mut class_parts: Vec<ClassPart<'_>> = Vec::new();

        for attr in &el.opening_element.attributes {
            let JSXAttributeItem::Attribute(attr) = attr else {
                return Err(self.fail(
                    "attribute",
                    "spread attributes in JSX are not supported",
                ));
            };
            let raw_name = jsx_attr_name(&attr.name);
            if tag == "Show" && raw_name == "else" {
                if let Some(value) = &attr.value {
                    self.collect_show_else_attr(value, &mut meta)?;
                }
                continue;
            }
            if tag == "For" && raw_name == "key" {
                if self.compat {
                    continue;
                }
                let binding = match &attr.value {
                    Some(JSXAttributeValue::ExpressionContainer(container)) => {
                        let Some(expr) = container.expression.as_expression() else {
                            continue;
                        };
                        let expr = unwrap_paren(expr);
                        if is_function_expr(expr) {
                            self.function_binding(expr, "attr.key")?
                        } else {
                            let code = self.print_expr(expr)?;
                            self.expression_binding(code)
                        }
                    }
                    Some(JSXAttributeValue::StringLiteral(s)) => {
                        let value = s.value.as_str().ok_or_else(|| {
                            self.fail(
                                "attr.key",
                                "string attribute does not contain a valid string",
                            )
                        })?;
                        self.expression_binding(Value::String(value.to_string()).to_string())
                    }
                    _ => continue,
                };
                bindings.insert("key".to_string(), binding);
                continue;
            }
            let name = if raw_name == "className" {
                "class".to_string()
            } else {
                raw_name
            };

            if name == "class" {
                class_parts.push(self.class_part(attr.value.as_ref())?);
                self.merge_class_attribute(&mut properties, &mut bindings, &class_parts)?;
                continue;
            }

            match &attr.value {
                None => {
                    properties.insert(name, Value::Bool(true));
                }
                Some(JSXAttributeValue::StringLiteral(s)) => {
                    let value = s.value.as_str().ok_or_else(|| {
                        self.fail(
                            format!("attr.{name}"),
                            "string attribute does not contain a valid string",
                        )
                    })?;
                    properties.insert(name, Value::String(value.to_string()));
                }
                Some(JSXAttributeValue::ExpressionContainer(container)) => {
                    let Some(expr) = container.expression.as_expression() else {
                        continue;
                    };
                    let expr = unwrap_paren(expr);
                    if is_function_expr(expr) {
                        let field = format!("attr.{name}");
                        let binding = self.function_binding(expr, &field)?;
                        bindings.insert(name, binding);
                    } else {
                        let code = self.print_expr(expr)?;
                        bindings.insert(name, self.expression_binding(code));
                    }
                }
                Some(JSXAttributeValue::Element(inner)) => {
                    out_binding_placeholder(&mut bindings, name, inner);
                }
                Some(JSXAttributeValue::Fragment(_)) => {
                    return Err(self.fail(
                        format!("attr.{name}"),
                        "fragment as JSX attribute value is not supported",
                    ));
                }
            }
        }

        let mut children = Vec::new();
        if tag == "For" {
            self.build_for_children(el, &mut children, &mut scope)?;
        } else {
            for child in &el.children {
                self.push_jsx_child(child, &mut children)?;
            }
        }

        Ok(Node {
            r#type: "@builder.io/mitosis/node".to_string(),
            name: tag,
            properties,
            bindings,
            children,
            meta,
            scope,
            extra: Map::new(),
        })
    }

    /// Reads one `class` / `className` attribute into the ordered class list.
    /// `className` was already normalised to `class`, so both names share it.
    fn class_part<'a>(
        &self,
        value: Option<&'a JSXAttributeValue<'a>>,
    ) -> Result<ClassPart<'a>, String> {
        match value {
            None => Ok(ClassPart::Bare),
            Some(JSXAttributeValue::StringLiteral(s)) => {
                let value = s.value.as_str().ok_or_else(|| {
                    self.fail("attr.class", "string attribute does not contain a valid string")
                })?;
                Ok(ClassPart::Static(value.to_string()))
            }
            Some(JSXAttributeValue::ExpressionContainer(container)) => {
                let Some(expr) = container.expression.as_expression() else {
                    return Ok(ClassPart::Skip);
                };
                let expr = unwrap_paren(expr);
                if is_function_expr(expr) {
                    let binding = self.function_binding(expr, "attr.class")?;
                    return Ok(ClassPart::Function(binding));
                }
                Ok(ClassPart::Dynamic(self.print_expr(expr)?))
            }
            Some(JSXAttributeValue::Element(inner)) => Ok(ClassPart::Placeholder(inner)),
            Some(JSXAttributeValue::Fragment(_)) => Err(self.fail(
                "attr.class",
                "fragment as JSX attribute value is not supported",
            )),
        }
    }

    /// Writes the class list back into the node. One attribute keeps exactly the
    /// shape it had before merging; several are joined in source order, so a
    /// static `class` and a computed `className` both survive.
    fn merge_class_attribute<'a>(
        &self,
        properties: &mut Map<String, Value>,
        bindings: &mut BTreeMap<String, Binding>,
        parts: &[ClassPart<'a>],
    ) -> Result<(), String> {
        if let [part] = parts {
            // The single-attribute shape is unchanged; `class` is inserted where the
            // attribute stands, which keeps the property order of existing outputs.
            properties.remove("class");
            bindings.remove("class");
            match part {
                ClassPart::Static(text) => {
                    properties.insert("class".to_string(), Value::String(text.clone()));
                }
                ClassPart::Dynamic(code) => {
                    bindings.insert("class".to_string(), self.expression_binding(code.clone()));
                }
                ClassPart::Function(binding) => {
                    bindings.insert("class".to_string(), binding.clone());
                }
                ClassPart::Bare => {
                    properties.insert("class".to_string(), Value::Bool(true));
                }
                ClassPart::Placeholder(inner) => {
                    out_binding_placeholder(bindings, "class".to_string(), inner);
                }
                ClassPart::Skip => {}
            }
            return Ok(());
        }
        match self.merged_class_value(parts)? {
            Some(MergedClassValue::Property(value)) => {
                bindings.remove("class");
                properties.insert("class".to_string(), value);
            }
            Some(MergedClassValue::Binding(binding)) => {
                properties.remove("class");
                bindings.insert("class".to_string(), binding);
            }
            None => {
                properties.remove("class");
                bindings.remove("class");
            }
        }
        Ok(())
    }

    fn merged_class_value<'a>(
        &self,
        parts: &[ClassPart<'a>],
    ) -> Result<Option<MergedClassValue>, String> {
        if parts
            .iter()
            .any(|part| matches!(part, ClassPart::Function(_)))
        {
            return Err(self.fail(
                "attr.class",
                "class and className cannot be merged when one of them is a function",
            ));
        }
        let mut merged: Vec<MergedClassPart> = Vec::new();
        let mut bare = false;
        for part in parts {
            match part {
                ClassPart::Static(text) => {
                    if text.is_empty() {
                        continue;
                    }
                    if let Some(MergedClassPart::Static(previous)) = merged.last_mut() {
                        *previous = join_class_text(previous, text);
                    } else {
                        merged.push(MergedClassPart::Static(text.clone()));
                    }
                }
                ClassPart::Dynamic(code) => merged.push(MergedClassPart::Dynamic(code.clone())),
                ClassPart::Bare => bare = true,
                ClassPart::Placeholder(_) | ClassPart::Skip | ClassPart::Function(_) => {}
            }
        }
        if merged.is_empty() {
            return Ok(bare.then(|| MergedClassValue::Property(Value::Bool(true))));
        }
        if merged
            .iter()
            .all(|part| matches!(part, MergedClassPart::Static(_)))
        {
            let mut text = String::new();
            for part in &merged {
                if let MergedClassPart::Static(value) = part {
                    text = if text.is_empty() {
                        value.clone()
                    } else {
                        join_class_text(&text, value)
                    };
                }
            }
            return Ok(Some(MergedClassValue::Property(Value::String(text))));
        }
        Ok(Some(MergedClassValue::Binding(
            self.expression_binding(merged_class_code(&merged)),
        )))
    }

    fn collect_show_else_attr(
        &self,
        value: &JSXAttributeValue,
        meta: &mut Meta,
    ) -> Result<(), String> {
        match value {
            JSXAttributeValue::ExpressionContainer(container) => {
                let Some(expr) = container.expression.as_expression() else {
                    return Ok(());
                };
                let mut alt = Vec::new();
                self.push_branch_node(unwrap_paren(expr), &mut alt)?;
                self.set_else_meta(alt, meta)?;
            }
            JSXAttributeValue::Element(el) => {
                let node = self.build_element(el)?;
                self.set_else_meta(vec![node], meta)?;
            }
            JSXAttributeValue::Fragment(_) => {
                return Err(self.fail(
                    "attr.else",
                    "fragment as JSX attribute value is not supported",
                ));
            }
            JSXAttributeValue::StringLiteral(s) => {
                let value = s.value.as_str().ok_or_else(|| {
                    self.fail(
                        "attr.else",
                        "string attribute does not contain a valid string",
                    )
                })?;
                self.set_else_meta(vec![text_property_node(value)], meta)?;
            }
        }
        Ok(())
    }

    fn set_else_meta(&self, alt: Vec<Node>, meta: &mut Meta) -> Result<(), String> {
        if alt.len() == 1 {
            let v = serde_json::to_value(&alt[0])
                .map_err(|e| self.fail("Show", format!("else branch not serializable: {e}")))?;
            meta.extra.insert("else".to_string(), v);
        } else if !alt.is_empty() {
            let v = serde_json::to_value(&alt)
                .map_err(|e| self.fail("Show", format!("else branch not serializable: {e}")))?;
            meta.extra.insert("else".to_string(), v);
        }
        Ok(())
    }

    fn build_for_children(
        &self,
        el: &JSXElement,
        children: &mut Vec<Node>,
        scope: &mut Scope,
    ) -> Result<(), String> {
        let mut had_arrow = false;
        for child in &el.children {
            let JSXChild::ExpressionContainer(container) = child else {
                continue;
            };
            let Some(expr) = container.expression.as_expression() else {
                continue;
            };
            let Expression::ArrowFunctionExpression(arrow) = unwrap_paren(expr) else {
                continue;
            };
            had_arrow = true;
            let names: Vec<String> = arrow
                .params
                .items
                .iter()
                .filter_map(|param| binding_name(&param.pattern))
                .collect();
            if let Some(name) = names.first() {
                scope.for_name = Some(name.clone());
            }
            if let Some(name) = names.get(1) {
                scope.index_name = Some(name.clone());
            }
            if let Some(name) = names.get(2) {
                scope.collection_name = Some(name.clone());
            }
            if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                for stmt in &body.statements {
                    if let Statement::ReturnStatement(ret) = stmt
                        && let Some(arg) = &ret.argument
                    {
                        self.collect_jsx_expression(arg, children)?;
                    }
                }
            } else if let Some(body_expr) = arrow.body.as_expression() {
                self.collect_jsx_expression(body_expr, children)?;
            }
        }
        if !had_arrow {
            for child in &el.children {
                self.push_jsx_child(child, children)?;
            }
        }
        Ok(())
    }

    fn push_jsx_child(&self, child: &JSXChild, out: &mut Vec<Node>) -> Result<(), String> {
        match child {
            JSXChild::Text(text) => {
                let value = text.value.as_str();
                if !value.trim().is_empty() {
                    out.push(text_property_node(value));
                }
            }
            JSXChild::Element(el) => {
                out.push(self.build_element(el)?);
            }
            JSXChild::Fragment(frag) => {
                for c in &frag.children {
                    self.push_jsx_child(c, out)?;
                }
            }
            JSXChild::ExpressionContainer(container) => {
                let Some(expr) = container.expression.as_expression() else {
                    return Ok(());
                };
                match unwrap_paren(expr) {
                    Expression::JSXElement(el) => out.push(self.build_element(el)?),
                    Expression::JSXFragment(frag) => {
                        for c in &frag.children {
                            self.push_jsx_child(c, out)?;
                        }
                    }
                    Expression::ConditionalExpression(cond) => {
                        out.push(self.build_conditional_show(cond)?);
                    }
                    other => {
                        let code = self.print_expr(other)?;
                        out.push(text_binding_node(code));
                    }
                }
            }
            JSXChild::Spread(_) => {
                return Err(self.fail(
                    "children",
                    "spread child in JSX is not supported",
                ));
            }
        }
        Ok(())
    }

    fn build_conditional_show(&self, cond: &ConditionalExpression) -> Result<Node, String> {
        let mut bindings = BTreeMap::new();
        let test = self.print_expr(&cond.test)?;
        bindings.insert("when".to_string(), self.expression_binding(test));
        let mut children = Vec::new();
        self.push_branch_node(&cond.consequent, &mut children)?;
        let mut meta = Meta::default();
        if !matches!(unwrap_paren(&cond.alternate), Expression::NullLiteral(_)) {
            let mut alt = Vec::new();
            self.push_branch_node(&cond.alternate, &mut alt)?;
            self.set_else_meta(alt, &mut meta)?;
        }
        Ok(Node {
            r#type: "@builder.io/mitosis/node".to_string(),
            name: "Show".to_string(),
            properties: Map::new(),
            bindings,
            children,
            meta,
            scope: Scope::default(),
            extra: Map::new(),
        })
    }

    fn push_branch_node(&self, expr: &Expression, out: &mut Vec<Node>) -> Result<(), String> {
        match unwrap_paren(expr) {
            Expression::StringLiteral(s) => {
                let value = s.value.as_str().ok_or_else(|| {
                    self.fail(
                        "Show",
                        "string literal in Show branch does not contain a valid string",
                    )
                })?;
                out.push(text_property_node(value));
            }
            Expression::NumericLiteral(n) => {
                out.push(text_property_node(self.src(n.span)?));
            }
            Expression::BooleanLiteral(b) => {
                out.push(text_property_node(self.src(b.span)?));
            }
            Expression::JSXElement(el) => {
                out.push(self.build_element(el)?);
            }
            Expression::JSXFragment(frag) => {
                for child in &frag.children {
                    self.push_jsx_child(child, out)?;
                }
            }
            Expression::NullLiteral(_) => {}
            other => {
                let code = self.print_expr(other)?;
                out.push(text_binding_node(code));
            }
        }
        Ok(())
    }

    fn expression_binding(&self, code: String) -> Binding {
        Binding {
            binding_type: "expression".to_string(),
            code,
            r#type: "single".to_string(),
            arguments: None,
            extra: Map::new(),
        }
    }

    fn function_binding(&self, expr: &Expression, field: &str) -> Result<Binding, String> {
        let (args, code) = match expr {
            Expression::ArrowFunctionExpression(arrow) => {
                let args: Vec<String> = arrow
                    .params
                    .items
                    .iter()
                    .filter_map(|p| binding_name(&p.pattern))
                    .collect();
                let code = if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                    self.print_statements(&body.statements)?
                } else if let Some(body_expr) = arrow.body.as_expression() {
                    self.print_expr(body_expr)?
                } else {
                    return Err(self.fail(field, "arrow function without body is not supported"));
                };
                (args, code)
            }
            Expression::FunctionExpression(f) => {
                let args: Vec<String> = f
                    .params
                    .items
                    .iter()
                    .filter_map(|p| binding_name(&p.pattern))
                    .collect();
                let body = f.body.as_ref().ok_or_else(|| {
                    self.fail(field, "FunctionExpression without body is not supported")
                })?;
                let code = self.print_statements(&body.statements)?;
                (args, code)
            }
            _ => (Vec::new(), self.print_expr(expr)?),
        };

        Ok(Binding {
            binding_type: "function".to_string(),
            code,
            r#type: "single".to_string(),
            arguments: if args.is_empty() { None } else { Some(args) },
            extra: Map::new(),
        })
    }

    fn print_statements(&self, statements: &[Statement]) -> Result<String, String> {
        let mut parts = Vec::new();
        for stmt in statements {
            match stmt {
                Statement::ReturnStatement(ret) => {
                    if let Some(e) = &ret.argument {
                        parts.push(self.print_expr(e)?);
                    }
                }
                Statement::ExpressionStatement(expr) => {
                    parts.push(self.print_expr(&expr.expression)?);
                }
                Statement::EmptyStatement(_) => {}
                _ => {
                    return Err(self.fail(
                        "binding",
                        "non-representable statement in function body",
                    ));
                }
            }
        }
        Ok(parts.join("\n"))
    }

    fn print_expr(&self, expr: &Expression) -> Result<String, String> {
        if let Some(member) = expr.as_member_expression() {
            return match member {
                MemberExpression::ComputedMemberExpression(m) => {
                    let object = self.print_expr(&m.object)?;
                    let property = self.print_expr(&m.expression)?;
                    Ok(format!("{object}[{property}]"))
                }
                MemberExpression::StaticMemberExpression(m) => {
                    let sep = if m.optional { "?." } else { "." };
                    let object = self.print_expr(&m.object)?;
                    Ok(format!("{object}{sep}{}", m.property.name))
                }
                MemberExpression::PrivateFieldExpression(m) => {
                    let object = self.print_expr(&m.object)?;
                    Ok(format!("{object}.#{}", m.field.name))
                }
            };
        }
        match expr {
            Expression::BooleanLiteral(b) => Ok(self.src(b.span)?.to_string()),
            Expression::NullLiteral(n) => {
                let raw = self.src(n.span)?;
                if raw.is_empty() {
                    Ok("null".to_string())
                } else {
                    Ok(raw.to_string())
                }
            }
            Expression::NumericLiteral(n) => {
                let raw = self.src(n.span)?;
                if raw.is_empty() {
                    Ok(n.value.to_string())
                } else {
                    Ok(raw.to_string())
                }
            }
            Expression::BigIntLiteral(b) => Ok(self.src(b.span)?.to_string()),
            Expression::StringLiteral(s) => Ok(self.src(s.span)?.to_string()),
            Expression::RegExpLiteral(r) => Ok(self.src(r.span)?.to_string()),
            Expression::TemplateLiteral(t) => {
                let raw = self.code_from_span(t.span)?;
                Ok(self.transform_fallback(&raw))
            }
            Expression::Identifier(id) => Ok(self.identifier_code(id.name.as_str())),
            Expression::CallExpression(call) => {
                if let Some(magic) = self.magic_for_span(call.span) {
                    return Ok(magic);
                }
                if let Expression::Identifier(callee) = &call.callee
                    && let Some(target) = self.setters.get(callee.name.as_str())
                {
                    let field = format!("state.{target}");
                    let rhs_expr = call
                        .arguments
                        .first()
                        .and_then(|a| a.as_expression())
                        .ok_or_else(|| {
                            self.fail(
                                &field,
                                "setter call without argument is not supported",
                            )
                        })?;
                    let rhs = self.print_expr(rhs_expr)?;
                    return Ok(format!("state.{target} = {rhs}"));
                }
                let callee = self.print_expr(&call.callee)?;
                let mut args = Vec::new();
                for arg in &call.arguments {
                    args.push(self.print_argument(arg)?);
                }
                Ok(format!("{callee}({})", args.join(", ")))
            }
            Expression::BinaryExpression(b) => {
                let left = self.print_expr(&b.left)?;
                let op = self.op_between(b.left.span(), b.right.span())?;
                let right = self.print_expr(&b.right)?;
                Ok(format!("{left} {op} {right}"))
            }
            Expression::LogicalExpression(l) => {
                let left = self.print_expr(&l.left)?;
                let op = self.op_between(l.left.span(), l.right.span())?;
                let right = self.print_expr(&l.right)?;
                Ok(format!("{left} {op} {right}"))
            }
            Expression::UnaryExpression(u) => {
                let raw = self.src(u.span)?;
                let cutoff = u.argument.span().start.saturating_sub(u.span.start) as usize;
                let op_raw = raw
                    .get(..cutoff)
                    .ok_or_else(|| self.fail("operator", "unary operator not readable"))?
                    .trim();
                let arg = self.print_expr(&u.argument)?;
                if op_raw.chars().last().is_some_and(|c| c.is_ascii_alphabetic()) {
                    Ok(format!("{op_raw} {arg}"))
                } else {
                    Ok(format!("{op_raw}{arg}"))
                }
            }
            Expression::UpdateExpression(u) => {
                let arg = match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        self.identifier_code(id.name.as_str())
                    }
                    _ => {
                        let raw = self.code_from_span(u.span)?;
                        self.transform_fallback(&raw)
                    }
                };
                let op = match u.operator {
                    UpdateOperator::Increment => "++",
                    UpdateOperator::Decrement => "--",
                };
                if u.prefix {
                    Ok(format!("{op}{arg}"))
                } else {
                    Ok(format!("{arg}{op}"))
                }
            }
            Expression::AssignmentExpression(a) => {
                let rhs = self.print_expr(&a.right)?;
                let raw = self.code_from_span(a.span)?;
                // The operator is read from the source, but not cut at the first '=':
                // `state.count += 1` contains two characters before the '='.
                // Previously this produced `state.count + = 1` — invalid JavaScript.
                if let Some(pos) = raw.find('=') {
                    let two = if pos >= 2 { &raw[pos - 2..pos] } else { "" };
                    let one = if pos >= 1 { &raw[pos - 1..pos] } else { "" };
                    let (op, cut) = if two == "<<" || two == ">>" {
                        (format!("{two}="), pos - 2)
                    } else if "+-*/%&|^".contains(one) {
                        (format!("{one}="), pos - 1)
                    } else {
                        ("=".to_string(), pos)
                    };
                    let left = self.transform_fallback(raw[..cut].trim());
                    Ok(format!("{left} {op} {rhs}"))
                } else {
                    Ok(self.transform_fallback(&raw))
                }
            }
            Expression::ObjectExpression(obj) => self.print_object(obj),
            Expression::ArrayExpression(arr) => {
                let mut parts = Vec::new();
                for element in &arr.elements {
                    if let Some(e) = element.as_expression() {
                        parts.push(self.print_expr(e)?);
                    }
                }
                Ok(format!("[{}]", parts.join(", ")))
            }
            Expression::ParenthesizedExpression(p) => {
                let inner = self.print_expr(&p.expression)?;
                Ok(format!("({inner})"))
            }
            Expression::ConditionalExpression(c) => {
                let test = self.print_expr(&c.test)?;
                let consequent = self.print_expr(&c.consequent)?;
                let alternate = self.print_expr(&c.alternate)?;
                Ok(format!("{test} ? {consequent} : {alternate}"))
            }
            Expression::SequenceExpression(s) => {
                let mut parts = Vec::new();
                for e in &s.expressions {
                    parts.push(self.print_expr(e)?);
                }
                Ok(parts.join(", "))
            }
            Expression::TSAsExpression(t) => self.print_expr(&t.expression),
            Expression::TSSatisfiesExpression(t) => self.print_expr(&t.expression),
            Expression::TSNonNullExpression(t) => {
                let inner = self.print_expr(&t.expression)?;
                Ok(format!("{inner}!"))
            }
            Expression::TSInstantiationExpression(t) => self.print_expr(&t.expression),
            Expression::ArrowFunctionExpression(a) => {
                let raw = self.code_from_span(a.span)?;
                Ok(self.transform_fallback(&raw))
            }
            Expression::FunctionExpression(f) => {
                let raw = self.code_from_span(f.span)?;
                Ok(self.transform_fallback(&raw))
            }
            Expression::JSXElement(el) => {
                let raw = self.code_from_span(el.span)?;
                Ok(self.transform_fallback(&raw))
            }
            Expression::JSXFragment(f) => {
                let raw = self.code_from_span(f.span)?;
                Ok(self.transform_fallback(&raw))
            }
            _ => {
                let raw = self.code_from_span(expr.span())?;
                Ok(self.transform_fallback(&raw))
            }
        }
    }

    fn print_argument(&self, arg: &Argument) -> Result<String, String> {
        match arg {
            Argument::SpreadElement(s) => {
                let inner = self.print_expr(&s.argument)?;
                Ok(format!("...{inner}"))
            }
            _ => {
                let expr = arg.as_expression().ok_or_else(|| {
                    self.fail("argument", "non-representable argument is not supported")
                })?;
                self.print_expr(expr)
            }
        }
    }

    fn print_object(&self, obj: &ObjectExpression) -> Result<String, String> {
        if obj.properties.is_empty() {
            return Ok("{}".to_string());
        }
        let mut out = String::from("{\n");
        let len = obj.properties.len();
        for (i, prop) in obj.properties.iter().enumerate() {
            match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    // Methods, getters and setters arrive as ObjectProperty in oxc 0.158.
                    if p.method || p.kind != PropertyKind::Init {
                        return Err(self.fail(
                            "object",
                            "methods in object expression are not supported",
                        ));
                    }
                    out.push_str("  ");
                    out.push_str(&self.print_property_key(&p.key)?);
                    out.push_str(": ");
                    out.push_str(&self.print_expr(&p.value)?);
                }
                ObjectPropertyKind::SpreadProperty(s) => {
                    out.push_str("  ...");
                    out.push_str(&self.print_expr(&s.argument)?);
                }
            }
            if i + 1 < len {
                out.push(',');
            }
            out.push('\n');
        }
        out.push('}');
        Ok(out)
    }

    fn print_property_key(&self, key: &PropertyKey) -> Result<String, String> {
        match key {
            PropertyKey::StaticIdentifier(id) => Ok(id.name.to_string()),
            PropertyKey::StringLiteral(s) => Ok(self.src(s.span)?.to_string()),
            PropertyKey::NumericLiteral(n) => Ok(self.src(n.span)?.to_string()),
            PropertyKey::BigIntLiteral(b) => Ok(self.src(b.span)?.to_string()),
            PropertyKey::PrivateIdentifier(id) => Ok(format!("#{}", id.name)),
            other => {
                if let Some(expr) = other.as_expression() {
                    let inner = self.print_expr(expr)?;
                    Ok(format!("[{inner}]"))
                } else {
                    Err(self.fail(
                        "key",
                        "non-representable property key is not supported",
                    ))
                }
            }
        }
    }

    fn identifier_code(&self, name: &str) -> String {
        if self.state.contains_key(name) {
            format!("state.{name}")
        } else {
            name.to_string()
        }
    }

    fn op_between(&self, left: Span, right: Span) -> Result<String, String> {
        let start = left.end as usize;
        let end = right.start as usize;
        self.source
            .get(start..end)
            .map(|raw| raw.trim().to_string())
            .ok_or_else(|| {
                self.fail(
                    "operator",
                    "operator between expressions lies outside the input",
                )
            })
    }

    fn transform_fallback(&self, text: &str) -> String {
        if self.state.is_empty() {
            return text.to_string();
        }
        let bytes = text.as_bytes();
        let mut out = String::with_capacity(text.len());
        let mut i = 0;
        let mut prev_non_ws = '\0';
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_ascii_alphabetic() || c == '_' || c == '$' {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                let ident = &text[start..i];
                if prev_non_ws != '.' && self.state.contains_key(ident) {
                    out.push_str("state.");
                }
                out.push_str(ident);
                // Optional: `ident` is guaranteed non-empty here (at least
                // one identifier character was read); the fallback is only
                // an unreachable placeholder.
                prev_non_ws = ident.chars().last().unwrap_or('\0');
            } else {
                let Some(ch) = text[i..].chars().next() else {
                    break;
                };
                out.push(ch);
                if !ch.is_whitespace() {
                    prev_non_ws = ch;
                }
                i += ch.len_utf8();
            }
        }
        out
    }
}

fn num_to_value(value: f64) -> Option<Value> {
    if value.fract() == 0.0 && value >= i64::MIN as f64 && value <= i64::MAX as f64 {
        return Some(Value::Number(serde_json::Number::from(value as i64)));
    }
    serde_json::Number::from_f64(value).map(Value::Number)
}

/// One `class` / `className` attribute while an element's attributes are read,
/// in source order.
enum ClassPart<'a> {
    Static(String),
    Dynamic(String),
    Function(Binding),
    Bare,
    Placeholder(&'a JSXElement<'a>),
    Skip,
}

/// The resolved class attribute: a static property value, or a merged binding.
enum MergedClassValue {
    Property(Value),
    Binding(Binding),
}

/// A class fragment after adjacent static values were joined.
enum MergedClassPart {
    Static(String),
    Dynamic(String),
}

/// Joins two static class values, adding a space only when the boundary does
/// not already carry whitespace.
fn join_class_text(left: &str, right: &str) -> String {
    if left.is_empty() {
        return right.to_string();
    }
    if right.is_empty() {
        return left.to_string();
    }
    let boundary_space = left.chars().last().is_some_and(char::is_whitespace)
        || right.chars().next().is_some_and(char::is_whitespace);
    if boundary_space {
        format!("{left}{right}")
    } else {
        format!("{left} {right}")
    }
}

fn class_string_literal(text: &str) -> String {
    Value::String(text.to_string()).to_string()
}

/// Builds the expression for a merged class attribute: static parts become
/// string literals, dynamic parts are guarded so `null`/`undefined` add no class
/// token, and every join keeps a single space.
fn merged_class_code(parts: &[MergedClassPart]) -> String {
    let mut pieces: Vec<String> = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        match part {
            MergedClassPart::Static(text) => {
                let mut literal = String::new();
                if index > 0 && !text.starts_with(char::is_whitespace) {
                    literal.push(' ');
                }
                literal.push_str(text);
                if index + 1 < parts.len() && !text.ends_with(char::is_whitespace) {
                    literal.push(' ');
                }
                pieces.push(class_string_literal(&literal));
            }
            MergedClassPart::Dynamic(code) => {
                if index > 0 && matches!(&parts[index - 1], MergedClassPart::Dynamic(_)) {
                    pieces.push(class_string_literal(" "));
                }
                pieces.push(format!("(({code}) ?? \"\")"));
            }
        }
    }
    pieces.join(" + ")
}

fn out_binding_placeholder(bindings: &mut BTreeMap<String, Binding>, name: String, _inner: &JSXElement) {
    bindings.insert(
        name,
        Binding {
            binding_type: "expression".to_string(),
            code: String::new(),
            r#type: "single".to_string(),
            arguments: None,
            extra: Map::new(),
        },
    );
}

fn text_property_node(text: &str) -> Node {
    let mut properties = Map::new();
    properties.insert("_text".to_string(), Value::String(text.to_string()));
    Node {
        r#type: "@builder.io/mitosis/node".to_string(),
        name: "div".to_string(),
        properties,
        bindings: BTreeMap::new(),
        children: Vec::new(),
        meta: Meta::default(),
        scope: Scope::default(),
        extra: Map::new(),
    }
}

fn text_binding_node(code: String) -> Node {
    let mut bindings = BTreeMap::new();
    bindings.insert(
        "_text".to_string(),
        Binding {
            binding_type: "expression".to_string(),
            code,
            r#type: "single".to_string(),
            arguments: None,
            extra: Map::new(),
        },
    );
    Node {
        r#type: "@builder.io/mitosis/node".to_string(),
        name: "div".to_string(),
        properties: Map::new(),
        bindings,
        children: Vec::new(),
        meta: Meta::default(),
        scope: Scope::default(),
        extra: Map::new(),
    }
}

fn unwrap_paren<'a>(mut expr: &'a Expression<'a>) -> &'a Expression<'a> {
    while let Expression::ParenthesizedExpression(p) = expr {
        expr = &p.expression;
    }
    expr
}

fn is_function_expr(expr: &Expression) -> bool {
    matches!(
        unwrap_paren(expr),
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
    )
}

// oxc 0.158 models ArrayPattern::elements as Option<BindingPattern>, 0.164 introduced a
// separate ArrayPatternElement enum; identity is the correct mapping here.
fn binding_pattern_of_element<'a>(
    el: &'a Option<BindingPattern<'a>>,
) -> Option<&'a BindingPattern<'a>> {
    el.as_ref()
}

fn binding_name(pattern: &BindingPattern) -> Option<String> {
    match pattern {
        BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
        _ => None,
    }
}

fn jsx_name(name: &JSXElementName) -> String {
    match name {
        JSXElementName::Identifier(id) => id.name.to_string(),
        JSXElementName::IdentifierReference(id) => id.name.to_string(),
        JSXElementName::NamespacedName(n) => format!("{}:{}", n.namespace, n.name),
        JSXElementName::MemberExpression(m) => format!("{}.{}", m.object, m.property),
        JSXElementName::ThisExpression(_) => "this".to_string(),
    }
}

fn jsx_attr_name(name: &JSXAttributeName) -> String {
    match name {
        JSXAttributeName::Identifier(id) => id.name.to_string(),
        JSXAttributeName::NamespacedName(n) => format!("{}:{}", n.namespace, n.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_init_is_collected_like_on_mount() {
        let ir = build(
            r#"import { onInit } from '@builder.io/mitosis';
export default function Demo(props) {
  onInit(() => { console.log('init'); });
  return <div>{props.title}</div>;
}"#,
        )
        .expect("valid component");
        let hooks = &ir["hooks"];
        assert_eq!(hooks["onMount"][0]["code"], "console.log('init')");
        assert_eq!(hooks["onMount"][0]["onSSR"], false);
    }

    #[test]
    fn use_metadata_populates_meta() {
        let ir = build(
            r#"import { onMount, useMetadata } from '@builder.io/mitosis';
useMetadata({
  qwik: { component: { isRoot: true } },
  tagName: 'x-meta-card',
  rsc: { componentType: 'server' },
  tags: ['a', 1, true, null],
});
export default function MetaCard(props) {
  useMetadata({ variant: 'compact' });
  onMount(() => { console.log('mounted'); });
  return <div>{props.title}</div>;
}"#,
        )
        .expect("valid component");
        let meta = &ir["meta"]["useMetadata"];
        assert_eq!(meta["qwik"]["component"]["isRoot"], true);
        assert_eq!(meta["tagName"], "x-meta-card");
        assert_eq!(meta["rsc"]["componentType"], "server");
        assert_eq!(meta["variant"], "compact");
        assert_eq!(
            meta["tags"],
            serde_json::json!(["a", 1, true, null])
        );
    }

    #[test]
    fn use_style_body_and_module_scope_populate_style() {
        let ir = build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function StyledDemo() {
  useStyle(`button { color: red; }`);
  return <button type="button">Button</button>;
}"#,
        )
        .expect("valid component");
        assert_eq!(ir["style"], "button { color: red; }");

        let module_ir = build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function StyledOutside() {
  return <button type="button">Button</button>;
}
useStyle('button { color: blue; }');"#,
        )
        .expect("valid component");
        assert_eq!(module_ir["style"], "button { color: blue; }");
    }

    #[test]
    fn use_style_multiple_calls_are_concatenated_in_order() {
        let ir = build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function StyledCombined() {
  useStyle(`h1 { color: red; }`);
  useStyle(`button { color: green; }`);
  return <button type="button">Button</button>;
}
useStyle('body { margin: 0; }');"#,
        )
        .expect("valid component");
        assert_eq!(
            ir["style"],
            "body { margin: 0; }\nh1 { color: red; }\nbutton { color: green; }"
        );

        let body_only = build(
            r#"import { useStyle } from '@builder.io/mitosis';
export default function StyledTwoBody() {
  useStyle('p { color: red; }');
  useStyle('span { color: blue; }');
  return <p>Text</p>;
}"#,
        )
        .expect("valid component");
        assert_eq!(
            body_only["style"],
            "p { color: red; }\nspan { color: blue; }"
        );
    }

    #[test]
    fn default_props_body_only() {
        let ir = build(
            r#"import { useDefaultProps } from '@builder.io/mitosis';
export default function Defaults(props) {
  useDefaultProps({ title: 'Hello', count: 3 });
  return <div>{props.title}</div>;
}"#,
        )
        .expect("valid component");
        let defaults = &ir["defaultProps"];
        assert_eq!(defaults["title"]["code"], "'Hello'");
        assert_eq!(defaults["title"]["type"], "property");
        assert_eq!(defaults["title"]["propertyType"], "normal");
        assert_eq!(defaults["count"]["code"], "3");
    }

    #[test]
    fn default_props_toplevel_only() {
        let ir = build(
            r#"import { useDefaultProps } from '@builder.io/mitosis';
useDefaultProps({ title: 'Hello', count: 3 });
export default function Defaults(props) {
  return <div>{props.title}</div>;
}"#,
        )
        .expect("valid component");
        let defaults = &ir["defaultProps"];
        assert_eq!(defaults["title"]["code"], "'Hello'");
        assert_eq!(defaults["count"]["code"], "3");
        let imports = ir["imports"].as_array().expect("imports array");
        assert!(imports.is_empty(), "mitosis import must be dropped: {imports:?}");
    }

    #[test]
    fn default_props_toplevel_and_body_merge_with_body_winning() {
        let ir = build(
            r#"import { useDefaultProps } from '@builder.io/mitosis';
useDefaultProps({ title: 'Module', count: 3, shared: 'module' });
export default function Defaults(props) {
  useDefaultProps({ count: 5, shared: 'body', active: true });
  return <div>{props.title}</div>;
}"#,
        )
        .expect("valid component");
        let defaults = &ir["defaultProps"];
        assert_eq!(defaults["title"]["code"], "'Module'");
        assert_eq!(defaults["count"]["code"], "5");
        assert_eq!(defaults["shared"]["code"], "'body'");
        assert_eq!(defaults["active"]["code"], "true");
    }

    #[test]
    fn show_else_attribute_populates_meta_else() {
        let ir = build(
            r#"import { Show } from '@builder.io/mitosis';
export default function ShowElse(props) {
  return <Show when={props.ok} else={<span>No</span>}><div>Yes</div></Show>;
}"#,
        )
        .expect("valid component");
        let show = &ir["children"][0];
        assert_eq!(show["name"], "Show");
        assert!(show["bindings"].get("else").is_none());
        assert_eq!(show["meta"]["else"]["name"], "span");
        assert_eq!(show["meta"]["else"]["children"][0]["properties"]["_text"], "No");
    }

    #[test]
    fn for_key_is_parsed_into_for_binding() {
        let ir = build(
            r#"import { For } from '@builder.io/mitosis';
export default function KeyedList(props) {
  return (
    <ul>
      <For each={props.items} key={(item) => item.id}>
        {(item) => <li>{item.name}</li>}
      </For>
    </ul>
  );
}"#,
        )
        .expect("valid component");
        let for_node = &ir["children"][0]["children"][0];
        assert_eq!(for_node["name"], "For");
        assert_eq!(for_node["bindings"]["key"]["code"], "item.id");
        assert_eq!(for_node["bindings"]["key"]["bindingType"], "function");
        assert_eq!(
            for_node["bindings"]["key"]["arguments"],
            serde_json::json!(["item"])
        );
    }

    #[test]
    fn use_ref_is_collected_into_refs() {
        let ir = build(
            r#"import { useRef } from '@builder.io/mitosis';
export default function RefInput() {
  const inputRef = useRef<HTMLInputElement>(null);
  return <input ref={inputRef} />;
}"#,
        )
        .expect("valid component");
        assert_eq!(ir["refs"]["inputRef"]["argument"], "null");
        assert_eq!(ir["refs"]["inputRef"]["typeParameter"], "HTMLInputElement");
        assert!(ir.get("forwardRef").is_none());
        assert_eq!(ir["children"][0]["bindings"]["ref"]["code"], "inputRef");
    }

    #[test]
    fn forward_ref_wrapper_is_parsed() {
        let ir = build(
            r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef(function ForwardInput(props, ref) {
  return <input ref={ref} />;
});"#,
        )
        .expect("valid component");
        assert_eq!(ir["name"], "ForwardInput");
        assert_eq!(ir["forwardRef"], true);
        assert_eq!(ir["children"][0]["bindings"]["ref"]["code"], "ref");
        assert!(ir["refs"].as_object().unwrap().is_empty());
    }

    #[test]
    fn forward_ref_const_arrow_is_parsed() {
        let ir = build(
            r#"import { forwardRef } from '@builder.io/mitosis';
const ForwardBox = forwardRef((props, ref) => <div ref={ref}>{props.children}</div>);
export default ForwardBox;"#,
        )
        .expect("valid component");
        assert_eq!(ir["name"], "ForwardBox");
        assert_eq!(ir["forwardRef"], true);
    }

    #[test]
    fn forward_ref_export_const_is_parsed() {
        let ir = build(
            r#"import { forwardRef } from '@builder.io/mitosis';
export const ForwardBox = forwardRef(function (props, ref) {
  return <div ref={ref}>{props.children}</div>;
});"#,
        )
        .expect("valid component");
        assert_eq!(ir["name"], "ForwardBox");
        assert_eq!(ir["forwardRef"], true);
    }

    #[test]
    fn forward_ref_anonymous_gets_stable_name() {
        let ir = build(
            r#"import { forwardRef } from '@builder.io/mitosis';
export default forwardRef((props, ref) => <input ref={ref} value={props.value} />);"#,
        )
        .expect("valid component");
        assert_eq!(ir["name"], "ForwardedComponent");
        assert_eq!(ir["forwardRef"], true);
    }

    #[test]
    fn nested_use_target_call_is_rejected_clearly() {
        let err = build(
            r#"import { useTarget } from '@builder.io/mitosis';
export default function NestedTarget() {
  const label = useTarget({
    react: useTarget({ react: 'inner', default: 'inner default' }),
    default: 'outer',
  });
  return <div>{label}</div>;
}"#,
        )
        .expect_err("nested useTarget must be rejected");
        assert!(err.contains("nested useTarget calls are not supported"), "{err}");
    }

    #[test]
    fn nested_use_target_inside_template_literal_is_rejected_clearly() {
        let err = build(
            r#"import { useStore, useTarget } from '@builder.io/mitosis';
export default function NestedTemplateTarget() {
  const state = useStore({
    get label() {
      const value = useTarget({
        react: `${useTarget({ react: 'inner', default: 'inner default' })}`,
        default: 'outer',
      });
      return value;
    },
  });
  return <div>{state.label}</div>;
}"#,
        )
        .expect_err("nested useTarget in template interpolation must be rejected");
        assert!(err.contains("nested useTarget calls are not supported"), "{err}");
    }

    #[test]
    fn standalone_top_level_use_target_statement_is_rejected() {
        let err = build(
            r#"import { useTarget } from '@builder.io/mitosis';
export default function StandaloneTarget() {
  useTarget({
    react: () => { console.log('react'); },
    default: () => { console.log('default'); },
  });
  return <div>ok</div>;
}"#,
        )
        .expect_err("standalone top-level useTarget must be rejected");
        assert!(err.contains("standalone top-level useTarget"), "{err}");
    }

    #[test]
    fn for_key_is_dropped_in_compat_mode() {
        let ir = build_compat(
            r#"import { For } from '@builder.io/mitosis';
export default function KeyedList(props) {
  return (
    <ul>
      <For each={props.items} key={(item) => item.id}>
        {(item) => <li>{item.name}</li>}
      </For>
    </ul>
  );
}"#,
        )
        .expect("valid component");
        let for_node = &ir["children"][0]["children"][0];
        assert_eq!(for_node["name"], "For");
        assert!(for_node["bindings"].get("key").is_none());
        assert!(for_node["properties"].get("key").is_none());
    }

    #[test]
    fn context_reactive_option_is_rejected_consistently() {
        let err = build_with_file(
            r#"import { createContext } from '@builder.io/mitosis';
export default createContext({ foo: 'bar' }, { reactive: true });"#,
            "src/theme.context.lite.ts",
        )
        .expect_err("reactive context must be rejected");
        assert!(err.contains("src/theme.context.lite.ts"), "{err}");
        assert!(err.contains("reactive: true"), "{err}");
        assert!(err.contains("not supported"), "{err}");
    }

    #[test]
    fn context_reactive_false_is_accepted_without_reactive_type() {
        let ir = build(
            r#"import { createContext } from '@builder.io/mitosis';
export default createContext({ foo: 'bar' }, { reactive: false });"#,
        )
        .expect("non-reactive context is valid");
        assert_eq!(ir["@type"], "@builder.io/mitosis/context");
        assert!(ir.get("type").is_none(), "{ir}");
    }

    #[test]
    fn context_top_level_declarations_are_rejected_clearly() {
        let err = build_with_file(
            r#"import { createContext } from '@builder.io/mitosis';
const shared = 'bar';
export default createContext({ foo: shared });"#,
            "src/theme.context.lite.ts",
        )
        .expect_err("top-level declaration must be rejected");
        assert!(err.contains("top-level declarations"), "{err}");
        assert!(err.contains("createContext module"), "{err}");
    }

    #[test]
    fn context_foreign_imports_are_rejected_clearly() {
        let err = build_with_file(
            r#"import { createContext } from '@builder.io/mitosis';
import { shared } from './shared';
export default createContext({ foo: shared });"#,
            "src/theme.context.lite.ts",
        )
        .expect_err("foreign import must be rejected");
        assert!(err.contains("top-level imports"), "{err}");
        assert!(err.contains("./shared"), "{err}");
    }

    #[test]
    fn context_computed_keys_are_rejected_clearly() {
        let err = build_with_file(
            r#"import { createContext } from '@builder.io/mitosis';
export default createContext({ ['fo' + 'o']: 'bar' });"#,
            "src/theme.context.lite.ts",
        )
        .expect_err("computed key must be rejected");
        assert!(err.contains("computed keys"), "{err}");
    }

    const CLASS_AND_CLASSNAME: &str =
        include_str!("../../../../testdata/challenges/class-and-classname.lite.tsx");

    fn class_fixture_nodes(component: &Value) -> Vec<Value> {
        component["children"][0]["children"]
            .as_array()
            .expect("fixture root has children")
            .clone()
    }

    #[test]
    fn class_and_class_name_values_join_in_source_order() {
        let component = build(CLASS_AND_CLASSNAME).expect("valid class fixture");
        let nodes = class_fixture_nodes(&component);

        assert_eq!(nodes[0]["properties"]["class"], "static-a static-b");
        assert!(nodes[0]["bindings"].get("class").is_none());

        assert!(nodes[1]["properties"].get("class").is_none());
        assert_eq!(
            nodes[1]["bindings"]["class"]["code"],
            "\"card \" + ((state.active ? 'card--active' : '') ?? \"\")"
        );

        assert!(nodes[2]["properties"].get("class").is_none());
        assert_eq!(
            nodes[2]["bindings"]["class"]["code"],
            "((state.active ? 'card--active' : '') ?? \"\") + \" card\""
        );

        assert_eq!(
            nodes[3]["bindings"]["class"]["code"],
            "((props.extraClass) ?? \"\") + \" \" + ((state.active ? 'card--active' : '') ?? \"\")"
        );
    }

    #[test]
    fn single_class_attribute_keeps_its_previous_shape() {
        let ir = build(
            r#"export default function Single(props) {
  return <div><div class="only" /><div className="named" /><div class={props.one} /><div class /></div>;
}"#,
        )
        .expect("valid component");
        let nodes = &ir["children"][0]["children"];
        assert_eq!(nodes[0]["properties"]["class"], "only");
        assert_eq!(nodes[1]["properties"]["class"], "named");
        assert_eq!(nodes[2]["bindings"]["class"]["code"], "props.one");
        assert_eq!(nodes[2]["bindings"]["class"]["bindingType"], "expression");
        assert_eq!(nodes[3]["properties"]["class"], true);
    }

    #[test]
    fn class_property_keeps_its_slot_among_other_attributes() {
        // serde_json keeps insertion order here, so a deferred class write would
        // reorder existing outputs.
        let ir = build(
            r#"export default function Order(props) {
  return <div class="a" id="panel" className="b" title="t" />;
}"#,
        )
        .expect("valid component");
        let node = &ir["children"][0];
        assert_eq!(node["properties"]["class"], "a b");
        let keys: Vec<&str> = node["properties"]
            .as_object()
            .expect("properties object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["class", "id", "title"]);
    }

    #[test]
    fn class_and_class_name_keep_existing_boundary_whitespace() {
        let ir = build(
            r#"export default function Spacing(props) {
  return <div class="a " className=" b" />;
}"#,
        )
        .expect("valid component");
        assert_eq!(ir["children"][0]["properties"]["class"], "a  b");
    }

    #[test]
    fn class_and_class_name_function_values_cannot_be_merged() {
        let err = build(
            r#"export default function Fn(props) {
  return <div class="card" className={() => props.size} />;
}"#,
        )
        .expect_err("function class values cannot be merged");
        assert!(err.contains("cannot be merged"), "{err}");
    }

    #[test]
    fn merged_class_binding_coexists_with_a_css_prop() {
        // The CSS targets merge their generated class into `bindings.class` after
        // the builder, so a merged class value must live in the bindings there.
        let component = build(
            r#"import { useState } from '@builder.io/mitosis';
export default function CssClass(props) {
  const [on, setOn] = useState(false);
  return <div class="card" className={props.extra} css={{ color: 'red' }}>x</div>;
}"#,
        )
        .expect("valid component");
        let node = &component["children"][0];
        assert!(node["properties"].get("class").is_none());
        assert_eq!(
            node["bindings"]["class"]["code"],
            "\"card \" + ((props.extra) ?? \"\")"
        );
        assert!(node["bindings"].get("css").is_some());
    }

    #[test]
    fn on_update_keeps_absent_and_empty_deps_distinct() {
        let ir = build(include_str!(
            "../../../../testdata/challenges/hook-onupdate-all.lite.tsx"
        ))
        .expect("onUpdate fixture is valid");
        let hooks = ir["hooks"]["onUpdate"]
            .as_array()
            .expect("onUpdate hooks array");
        assert_eq!(hooks.len(), 3, "{:?}", ir["hooks"]);
        assert!(hooks[0].get("deps").is_none(), "{:?}", hooks[0]);
        assert!(hooks[0].get("depsArray").is_none(), "{:?}", hooks[0]);
        assert_eq!(hooks[1]["deps"], "[]", "{:?}", hooks[1]);
        assert_eq!(hooks[1]["depsArray"], serde_json::json!([]));
        assert!(
            hooks[2]["depsArray"]
                .as_array()
                .is_some_and(|a| !a.is_empty()),
            "{:?}",
            hooks[2]
        );
    }
}
