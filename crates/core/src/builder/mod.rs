//! AST → Mitosis-IR. Gehört Lane E.
//!
//! Naht: `build(&source) -> Result<serde_json::Value, String>`
//! Der Rückgabewert entspricht strukturell dem, was Mitosis' parseJsx liefert
//! (siehe testdata/golden/*.ir.json).
use std::collections::{BTreeMap, HashMap};

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use serde_json::{Map, Value};

use crate::ir::{Binding, Component, Context, Hooks, Meta, Node, Scope, StateProperty};

pub fn build(source: &str) -> Result<Value, String> {
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, SourceType::tsx()).parse();
    if let Some(err) = ret.diagnostics.first() {
        return Err(format!("parse error: {err}"));
    }

    let program = &ret.program;
    let function = find_component_function(program)?;
    let name = function
        .id
        .as_ref()
        .map(|id| id.name.to_string())
        .unwrap_or_else(|| "Component".to_string());

    let body = function
        .body
        .as_ref()
        .ok_or_else(|| "Komponente ohne Body".to_string())?;

    let mut ctx = Ctx {
        source,
        state: HashMap::new(),
        setters: HashMap::new(),
        state_json: BTreeMap::new(),
        default_props: Map::new(),
    };

    for stmt in &body.statements {
        ctx.collect_state(stmt);
        ctx.collect_default_props(stmt);
    }
    let hooks = ctx.collect_hooks(&body.statements);

    let mut children = Vec::new();
    let mut found_return = false;
    for stmt in &body.statements {
        if let Statement::ReturnStatement(ret) = stmt
            && let Some(arg) = &ret.argument
        {
            ctx.collect_jsx_expression(arg, &mut children)?;
            found_return = true;
        }
    }
    if !found_return {
        return Err("Komponente ohne return-JSX".to_string());
    }

    let component = Component {
        r#type: "@builder.io/mitosis/component".to_string(),
        name,
        imports: Vec::new(),
        exports: Map::new(),
        meta: Meta::default(),
        refs: Map::new(),
        state: ctx.state_json,
        context: Context {
            get: BTreeMap::new(),
            set: BTreeMap::new(),
            extra: Map::new(),
        },
        hooks,
        inputs: Vec::new(),
        children,
        sub_components: Vec::new(),
        style: None,
        default_props: if ctx.default_props.is_empty() {
            None
        } else {
            Some(Value::Object(ctx.default_props))
        },
        types: None,
        extra: Map::new(),
    };

    serde_json::to_value(&component).map_err(|e| format!("IR nicht serialisierbar: {e}"))
}

fn find_component_function<'a>(program: &'a Program<'a>) -> Result<&'a Function<'a>, String> {
    for stmt in &program.body {
        if let Statement::ExportDefaultDeclaration(decl) = stmt
            && let ExportDefaultDeclarationKind::FunctionDeclaration(f) = &decl.declaration
        {
            return Ok(f);
        }
    }
    for stmt in &program.body {
        if let Statement::FunctionDeclaration(f) = stmt {
            return Ok(f);
        }
    }
    Err("keine Komponentenfunktion gefunden".to_string())
}

struct Ctx<'s> {
    source: &'s str,
    state: HashMap<String, String>,
    setters: HashMap<String, String>,
    state_json: BTreeMap<String, StateProperty>,
    default_props: Map<String, Value>,
}

impl<'s> Ctx<'s> {
    fn src(&self, span: Span) -> &'s str {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or("")
    }

    fn collect_default_props(&mut self, stmt: &Statement) {
        let Statement::ExpressionStatement(expr_stmt) = stmt else {
            return;
        };
        let Expression::CallExpression(call) = unwrap_paren(&expr_stmt.expression) else {
            return;
        };
        let Expression::Identifier(callee) = &call.callee else {
            return;
        };
        if callee.name.as_str() != "useDefaultProps" {
            return;
        }
        let Some(Expression::ObjectExpression(obj)) = call
            .arguments
            .first()
            .and_then(|a| a.as_expression())
            .map(unwrap_paren)
        else {
            return;
        };
        for prop in &obj.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                continue;
            };
            let key = self.print_property_key(&p.key);
            let code = self.print_expr(&p.value);
            let value = StateProperty {
                code,
                property_type: "normal".to_string(),
                r#type: "property".to_string(),
                extra: Map::new(),
            };
            if let Ok(v) = serde_json::to_value(value) {
                self.default_props.insert(key, v);
            }
        }
    }

    fn collect_state(&mut self, stmt: &Statement) {
        let Statement::VariableDeclaration(decl) = stmt else {
            return;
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
                let BindingPattern::ArrayPattern(pattern) = &d.id else {
                    continue;
                };
                let Some(first) = pattern.elements.first() else {
                    continue;
                };
                let Some(BindingPattern::BindingIdentifier(state_id)) =
                    binding_pattern_of_element(first)
                else {
                    continue;
                };
                let state_name = state_id.name.to_string();
                if let Some(second) = pattern.elements.get(1)
                    && let Some(BindingPattern::BindingIdentifier(set_id)) =
                        binding_pattern_of_element(second)
                {
                    self.setters
                        .insert(set_id.name.to_string(), state_name.clone());
                }
                let code = call
                    .arguments
                    .first()
                    .and_then(|a| a.as_expression())
                    .map(|e| self.print_expr(e))
                    .unwrap_or_else(|| "undefined".to_string());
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
            } else if callee_name == "useStore"
                && let Some(Expression::ObjectExpression(obj)) = call
                    .arguments
                    .first()
                    .and_then(|a| a.as_expression())
                    .map(unwrap_paren)
            {
                for prop in &obj.properties {
                    match prop {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            let key = self.print_property_key(&p.key);
                            let code = self.print_expr(&p.value);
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
                        ObjectPropertyKind::MethodProperty(m) => {
                            let key = self.print_property_key(&m.key);
                            let raw = self.src(m.span).trim().to_string();
                            let code = raw.replace("this.", "state.");
                            self.state.insert(key.clone(), code.clone());
                            let r#type = match m.kind {
                                ObjectMethodKind::Get => "getter",
                                ObjectMethodKind::Set => "setter",
                                ObjectMethodKind::Method => "method",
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
                        }
                        ObjectPropertyKind::SpreadProperty(_) => {}
                    }
                }
            }
        }
    }

    fn collect_hooks(&self, statements: &[Statement]) -> Hooks {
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
            if callee != "onMount" && callee != "onUpdate" && callee != "onUnMount" {
                continue;
            }
            let Some(callback) = call.arguments.first().and_then(|a| a.as_expression()) else {
                continue;
            };
            let code = self.hook_callback_code(callback);
            match callee {
                "onMount" => {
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
                    if let Some(arg) = call.arguments.get(1).and_then(|a| a.as_expression())
                        && let Expression::ArrayExpression(arr) = unwrap_paren(arg)
                    {
                        for el in &arr.elements {
                            if let Some(e) = el.as_expression() {
                                deps_array.push(Value::String(self.print_expr(e)));
                            }
                        }
                    }
                    if !deps_array.is_empty() {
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
                    }
                }
                "onUnMount" => {
                    hooks.on_un_mount = Some(serde_json::json!({ "code": code }));
                }
                _ => {}
            }
        }
        hooks
    }

    fn hook_callback_code(&self, callback: &Expression) -> String {
        let body = match unwrap_paren(callback) {
            Expression::ArrowFunctionExpression(arrow) => {
                if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                    Some(&body.statements[..])
                } else if let Some(expr) = arrow.body.as_expression() {
                    return self.print_expr(expr);
                } else {
                    None
                }
            }
            Expression::FunctionExpression(f) => {
                f.body.as_ref().map(|b| &b.statements[..])
            }
            _ => None,
        };
        match body {
            Some(statements) => self.print_hook_statements(statements),
            None => String::new(),
        }
    }

    fn print_hook_statements(&self, statements: &[Statement]) -> String {
        let mut lines = Vec::new();
        for stmt in statements {
            if let Some(line) = self.hook_statement(stmt) {
                lines.push(line);
            }
        }
        let joined = lines.join("\n");
        joined
            .strip_suffix(';')
            .map(str::to_string)
            .unwrap_or(joined)
    }

    fn hook_statement(&self, stmt: &Statement) -> Option<String> {
        match stmt {
            Statement::ExpressionStatement(expr) => {
                Some(format!("{};", self.print_expr(&expr.expression)))
            }
            Statement::IfStatement(if_stmt) => {
                let test = self.print_expr(&if_stmt.test);
                let block = match &if_stmt.consequent {
                    Statement::BlockStatement(block) => {
                        let inner = block
                            .body
                            .iter()
                            .filter_map(|s| self.hook_statement(s))
                            .map(|line| {
                                line.lines()
                                    .map(|l| format!("  {l}"))
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        format!("{{\n{inner}\n}}")
                    }
                    other => self
                        .hook_statement(other)
                        .unwrap_or_else(|| "{}".to_string()),
                };
                Some(format!("if ({test}) {block}"))
            }
            _ => None,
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
        let mut scope = Scope::default();

        for attr in &el.opening_element.attributes {
            let JSXAttributeItem::Attribute(attr) = attr else {
                continue;
            };
            let raw_name = jsx_attr_name(&attr.name);
            // Mitosis' For-Key wird im IR nicht als Binding abgelegt.
            if tag == "For" && raw_name == "key" {
                continue;
            }
            let name = if raw_name == "className" {
                "class".to_string()
            } else {
                raw_name
            };

            match &attr.value {
                None => {
                    properties.insert(name, Value::Bool(true));
                }
                Some(JSXAttributeValue::StringLiteral(s)) => {
                    properties.insert(
                        name,
                        Value::String(s.value.as_str().unwrap_or("").to_string()),
                    );
                }
                Some(JSXAttributeValue::ExpressionContainer(container)) => {
                    let Some(expr) = container.expression.as_expression() else {
                        continue;
                    };
                    let expr = unwrap_paren(expr);
                    if is_function_expr(expr) {
                        bindings.insert(name, self.function_binding(expr)?);
                    } else {
                        bindings.insert(name, self.expression_binding(self.print_expr(expr)));
                    }
                }
                Some(JSXAttributeValue::Element(inner)) => {
                    out_binding_placeholder(&mut bindings, name, inner);
                }
                Some(JSXAttributeValue::Fragment(_)) => {}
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
            meta: Meta::default(),
            scope,
            extra: Map::new(),
        })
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
                        out.push(self.build_conditional_show(cond));
                    }
                    other => {
                        out.push(text_binding_node(self.print_expr(other)));
                    }
                }
            }
            JSXChild::Spread(_) => {}
        }
        Ok(())
    }

    fn build_conditional_show(&self, cond: &ConditionalExpression) -> Node {
        let mut bindings = BTreeMap::new();
        bindings.insert(
            "when".to_string(),
            self.expression_binding(self.print_expr(&cond.test)),
        );
        let mut children = Vec::new();
        self.push_branch_node(&cond.consequent, &mut children);
        let mut meta = Meta::default();
        if !matches!(unwrap_paren(&cond.alternate), Expression::NullLiteral(_)) {
            let mut alt = Vec::new();
            self.push_branch_node(&cond.alternate, &mut alt);
            if alt.len() == 1
                && let Ok(v) = serde_json::to_value(&alt[0])
            {
                meta.extra.insert("else".to_string(), v);
            } else if !alt.is_empty()
                && let Ok(v) = serde_json::to_value(&alt)
            {
                meta.extra.insert("else".to_string(), v);
            }
        }
        Node {
            r#type: "@builder.io/mitosis/node".to_string(),
            name: "Show".to_string(),
            properties: Map::new(),
            bindings,
            children,
            meta,
            scope: Scope::default(),
            extra: Map::new(),
        }
    }

    fn push_branch_node(&self, expr: &Expression, out: &mut Vec<Node>) {
        match unwrap_paren(expr) {
            Expression::StringLiteral(s) => {
                let value = s.value.as_str().unwrap_or("").to_string();
                out.push(text_property_node(&value));
            }
            Expression::NumericLiteral(n) => {
                out.push(text_property_node(self.src(n.span)));
            }
            Expression::BooleanLiteral(b) => {
                out.push(text_property_node(self.src(b.span)));
            }
            Expression::JSXElement(el) => {
                if let Ok(node) = self.build_element(el) {
                    out.push(node);
                }
            }
            Expression::JSXFragment(frag) => {
                for child in &frag.children {
                    let _ = self.push_jsx_child(child, out);
                }
            }
            Expression::NullLiteral(_) => {}
            other => {
                out.push(text_binding_node(self.print_expr(other)));
            }
        }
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

    fn function_binding(&self, expr: &Expression) -> Result<Binding, String> {
        let (args, code) = match expr {
            Expression::ArrowFunctionExpression(arrow) => {
                let args: Vec<String> = arrow
                    .params
                    .items
                    .iter()
                    .filter_map(|p| binding_name(&p.pattern))
                    .collect();
                let code = if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                    self.print_statements(&body.statements)
                } else if let Some(body_expr) = arrow.body.as_expression() {
                    self.print_expr(body_expr)
                } else {
                    String::new()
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
                let code = f
                    .body
                    .as_ref()
                    .map(|b| self.print_statements(&b.statements))
                    .unwrap_or_default();
                (args, code)
            }
            _ => (Vec::new(), self.print_expr(expr)),
        };

        Ok(Binding {
            binding_type: "function".to_string(),
            code,
            r#type: "single".to_string(),
            arguments: if args.is_empty() { None } else { Some(args) },
            extra: Map::new(),
        })
    }

    fn print_statements(&self, statements: &[Statement]) -> String {
        statements
            .iter()
            .filter_map(|stmt| match stmt {
                Statement::ReturnStatement(ret) => {
                    ret.argument.as_ref().map(|e| self.print_expr(e))
                }
                Statement::ExpressionStatement(expr) => Some(self.print_expr(&expr.expression)),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn print_expr(&self, expr: &Expression) -> String {
        if let Some(member) = expr.as_member_expression() {
            return match member {
                MemberExpression::ComputedMemberExpression(m) => {
                    format!(
                        "{}[{}]",
                        self.print_expr(&m.object),
                        self.print_expr(&m.expression)
                    )
                }
                MemberExpression::StaticMemberExpression(m) => {
                    let sep = if m.optional { "?." } else { "." };
                    format!(
                        "{}{}{}",
                        self.print_expr(&m.object),
                        sep,
                        m.property.name
                    )
                }
                MemberExpression::PrivateFieldExpression(m) => {
                    format!("{}.#{}", self.print_expr(&m.object), m.field.name)
                }
            };
        }
        match expr {
            Expression::BooleanLiteral(b) => self.src(b.span).to_string(),
            Expression::NullLiteral(n) => {
                let raw = self.src(n.span);
                if raw.is_empty() {
                    "null".to_string()
                } else {
                    raw.to_string()
                }
            }
            Expression::NumericLiteral(n) => {
                let raw = self.src(n.span);
                if raw.is_empty() {
                    n.value.to_string()
                } else {
                    raw.to_string()
                }
            }
            Expression::BigIntLiteral(b) => self.src(b.span).to_string(),
            Expression::StringLiteral(s) => self.src(s.span).to_string(),
            Expression::RegExpLiteral(r) => self.src(r.span).to_string(),
            Expression::TemplateLiteral(t) => self.transform_fallback(self.src(t.span)),
            Expression::Identifier(id) => self.identifier_code(id.name.as_str()),
            Expression::CallExpression(call) => {
                if let Expression::Identifier(callee) = &call.callee
                    && let Some(target) = self.setters.get(callee.name.as_str())
                {
                    let rhs = call
                        .arguments
                        .first()
                        .and_then(|a| a.as_expression())
                        .map(|e| self.print_expr(e))
                        .unwrap_or_default();
                    return format!("state.{target} = {rhs}");
                }
                let callee = self.print_expr(&call.callee);
                let args: Vec<String> = call
                    .arguments
                    .iter()
                    .map(|a| self.print_argument(a))
                    .collect();
                format!("{callee}({})", args.join(", "))
            }
            Expression::BinaryExpression(b) => {
                let op = self.op_between(b.left.span(), b.right.span());
                format!(
                    "{} {} {}",
                    self.print_expr(&b.left),
                    op,
                    self.print_expr(&b.right)
                )
            }
            Expression::LogicalExpression(l) => {
                let op = self.op_between(l.left.span(), l.right.span());
                format!(
                    "{} {} {}",
                    self.print_expr(&l.left),
                    op,
                    self.print_expr(&l.right)
                )
            }
            Expression::UnaryExpression(u) => {
                let raw = self.src(u.span);
                let op_raw = raw
                    .get(..u.argument.span().start.saturating_sub(u.span.start) as usize)
                    .unwrap_or("")
                    .trim();
                let arg = self.print_expr(&u.argument);
                if op_raw.chars().last().is_some_and(|c| c.is_ascii_alphabetic()) {
                    format!("{op_raw} {arg}")
                } else {
                    format!("{op_raw}{arg}")
                }
            }
            Expression::UpdateExpression(u) => {
                let arg = match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        self.identifier_code(id.name.as_str())
                    }
                    _ => self.transform_fallback(self.src(u.span)),
                };
                let op = match u.operator {
                    UpdateOperator::Increment => "++",
                    UpdateOperator::Decrement => "--",
                };
                if u.prefix {
                    format!("{op}{arg}")
                } else {
                    format!("{arg}{op}")
                }
            }
            Expression::AssignmentExpression(a) => {
                let rhs = self.print_expr(&a.right);
                let raw = self.src(a.span);
                if let Some(pos) = raw.find('=') {
                    let left_raw = raw[..pos].trim();
                    let left = self.transform_fallback(left_raw);
                    format!("{} = {}", left, rhs)
                } else {
                    self.transform_fallback(raw)
                }
            }
            Expression::ObjectExpression(obj) => self.print_object(obj),
            Expression::ArrayExpression(arr) => {
                let parts: Vec<String> = arr
                    .elements
                    .iter()
                    .filter_map(|e| e.as_expression().map(|x| self.print_expr(x)))
                    .collect();
                format!("[{}]", parts.join(", "))
            }
            Expression::ParenthesizedExpression(p) => {
                format!("({})", self.print_expr(&p.expression))
            }
            Expression::ConditionalExpression(c) => format!(
                "{} ? {} : {}",
                self.print_expr(&c.test),
                self.print_expr(&c.consequent),
                self.print_expr(&c.alternate)
            ),
            Expression::SequenceExpression(s) => s
                .expressions
                .iter()
                .map(|e| self.print_expr(e))
                .collect::<Vec<_>>()
                .join(", "),
            Expression::TSAsExpression(t) => self.print_expr(&t.expression),
            Expression::TSSatisfiesExpression(t) => self.print_expr(&t.expression),
            Expression::TSNonNullExpression(t) => {
                format!("{}!", self.print_expr(&t.expression))
            }
            Expression::TSInstantiationExpression(t) => self.print_expr(&t.expression),
            Expression::ArrowFunctionExpression(a) => self.transform_fallback(self.src(a.span)),
            Expression::FunctionExpression(f) => self.transform_fallback(self.src(f.span)),
            Expression::JSXElement(el) => self.transform_fallback(self.src(el.span)),
            Expression::JSXFragment(f) => self.transform_fallback(self.src(f.span)),
            _ => self.transform_fallback(self.src(expr.span())),
        }
    }

    fn print_argument(&self, arg: &Argument) -> String {
        match arg {
            Argument::SpreadElement(s) => format!("...{}", self.print_expr(&s.argument)),
            _ => arg
                .as_expression()
                .map(|e| self.print_expr(e))
                .unwrap_or_default(),
        }
    }

    fn print_object(&self, obj: &ObjectExpression) -> String {
        if obj.properties.is_empty() {
            return "{}".to_string();
        }
        let mut out = String::from("{\n");
        let len = obj.properties.len();
        for (i, prop) in obj.properties.iter().enumerate() {
            match prop {
                ObjectPropertyKind::ObjectProperty(p) => {
                    out.push_str("  ");
                    out.push_str(&self.print_property_key(&p.key));
                    out.push_str(": ");
                    out.push_str(&self.print_expr(&p.value));
                }
                ObjectPropertyKind::SpreadProperty(s) => {
                    out.push_str("  ...");
                    out.push_str(&self.print_expr(&s.argument));
                }
                ObjectPropertyKind::MethodProperty(m) => {
                    out.push_str("  ");
                    out.push_str(&self.print_property_key(&m.key));
                    out.push_str("() {}");
                }
            }
            if i + 1 < len {
                out.push(',');
            }
            out.push('\n');
        }
        out.push('}');
        out
    }

    fn print_property_key(&self, key: &PropertyKey) -> String {
        match key {
            PropertyKey::StaticIdentifier(id) => id.name.to_string(),
            PropertyKey::StaticStringLiteral(s) => self.src(s.span).to_string(),
            PropertyKey::StaticNumericLiteral(n) => self.src(n.span).to_string(),
            PropertyKey::StaticBigIntLiteral(b) => self.src(b.span).to_string(),
            PropertyKey::PrivateIdentifier(id) => format!("#{}", id.name),
            other => {
                if let Some(expr) = other.as_expression() {
                    format!("[{}]", self.print_expr(expr))
                } else {
                    String::new()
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

    fn op_between(&self, left: Span, right: Span) -> String {
        let start = left.end as usize;
        let end = right.start as usize;
        self.source
            .get(start..end)
            .unwrap_or("")
            .trim()
            .to_string()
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

fn binding_pattern_of_element<'a>(
    el: &'a ArrayPatternElement<'a>,
) -> Option<&'a BindingPattern<'a>> {
    el.as_binding_pattern()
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
