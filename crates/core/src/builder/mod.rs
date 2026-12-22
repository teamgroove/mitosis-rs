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

/// Dateiname, wenn der Aufrufer keinen kennt (z. B. direkte Kern-Nutzung).
const DEFAULT_FILE: &str = "<eingabe>";

pub fn build(source: &str) -> Result<Value, String> {
    build_with_file(source, DEFAULT_FILE)
}

/// Wie [`build`], nimmt aber den Dateinamen in jede Fehlermeldung auf.
pub fn build_with_file(source: &str, file: &str) -> Result<Value, String> {
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, SourceType::tsx()).parse();
    if let Some(err) = ret.diagnostics.first() {
        return Err(build_error(file, "parse", &format!("parse error: {err}")));
    }

    let program = &ret.program;
    let function = find_component_function(program).map_err(|reason| {
        build_error(file, "component", &reason)
    })?;
    let name = function
        .id
        .as_ref()
        .map(|id| id.name.to_string())
        .ok_or_else(|| {
            build_error(
                file,
                "name",
                "anonyme Komponentenfunktion wird nicht unterstützt",
            )
        })?;

    let body = function
        .body
        .as_ref()
        .ok_or_else(|| build_error(file, "body", "Komponente ohne Body"))?;

    let imports = collect_imports(program);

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
    };

    for stmt in &body.statements {
        ctx.collect_state(stmt)?;
        ctx.collect_default_props(stmt)?;
        ctx.collect_context(stmt)?;
    }
    let hooks = ctx.collect_hooks(&body.statements)?;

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
        return Err(build_error(file, "return", "Komponente ohne return-JSX"));
    }

    let component = Component {
        r#type: "@builder.io/mitosis/component".to_string(),
        name,
        imports,
        exports: Map::new(),
        meta: Meta::default(),
        refs: Map::new(),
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

fn build_error(file: &str, field: &str, reason: &str) -> String {
    format!("{file}: {field}: {reason}")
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
            .ok_or_else(|| self.fail("span", "Quelltext-Span liegt außerhalb der Eingabe"))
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
                PropertyKey::StaticStringLiteral(s) => s.value.as_str().unwrap_or("").to_string(),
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
                "useDefaultProps ohne Objekt-Argument wird nicht unterstützt",
            ));
        };
        for prop in &obj.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                return Err(self.fail(
                    "defaultProps",
                    "nicht abbildbare Eigenschaft im useDefaultProps-Objekt",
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
                .map_err(|e| self.fail(&field, format!("nicht serialisierbar: {e}")))?;
            self.default_props.insert(key, v);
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
                                "useState-Destrukturierung ohne Zustandsvariable wird nicht unterstützt",
                            ));
                        };
                        let Some(BindingPattern::BindingIdentifier(state_id)) =
                            binding_pattern_of_element(first)
                        else {
                            return Err(self.fail(
                                "state",
                                "nicht abbildbares useState-Destrukturierungsziel wird nicht unterstützt",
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
                                self.fail(&field, "useState ohne Initialwert wird nicht unterstützt")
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
                                self.fail("state", "useState ohne Initialwert wird nicht unterstützt")
                            })?;
                        let Expression::ObjectExpression(obj) = unwrap_paren(init_expr) else {
                            return Err(self.fail(
                                "state",
                                "useState mit Objekt-Bindung erwartet ein Objekt-Argument",
                            ));
                        };
                        self.collect_object_state(obj, "useState")?;
                    }
                    _ => {
                        return Err(self.fail(
                            "state",
                            "nicht abbildbares useState-Bindungsmuster wird nicht unterstützt",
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
                        "useStore ohne Objekt-Argument wird nicht unterstützt",
                    ));
                };
                self.collect_object_state(obj, "useStore")?;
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
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) {
                        let key = self.print_property_key(&p.key)?;
                        return Err(self.fail(
                            format!("state.{key}"),
                            format!("private Schlüssel im {hook}-Objekt werden nicht unterstützt"),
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
                ObjectPropertyKind::MethodProperty(m) => {
                    let key = self.print_property_key(&m.key)?;
                    if m.kind == ObjectMethodKind::Method && m.value.generator {
                        return Err(self.fail(
                            format!("state.{key}"),
                            format!(
                                "Generator-Methoden im {hook}-Objekt werden nicht unterstützt"
                            ),
                        ));
                    }
                    let raw = self.src(m.span)?.trim().to_string();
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
                ObjectPropertyKind::SpreadProperty(_) => {
                    return Err(self.fail(
                        "state",
                        format!("Spread-Eigenschaften im {hook}-Objekt werden nicht unterstützt"),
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
            if callee != "onMount" && callee != "onUpdate" && callee != "onUnMount" {
                continue;
            }
            let Some(callback) = call.arguments.first().and_then(|a| a.as_expression()) else {
                return Err(self.fail(
                    format!("hooks.{callee}"),
                    "Hook ohne Callback-Funktion wird nicht unterstützt",
                ));
            };
            let code = self.hook_callback_code(callback)?;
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
                                deps_array.push(Value::String(self.print_expr(e)?));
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
                    Err(self.fail("hooks", "Hook-Callback ohne Body wird nicht unterstützt"))
                }
            }
            Expression::FunctionExpression(f) => {
                let body = f.body.as_ref().ok_or_else(|| {
                    self.fail(
                        "hooks",
                        "Hook-Callback ohne Body wird nicht unterstützt",
                    )
                })?;
                self.print_hook_statements(&body.statements)
            }
            _ => Err(self.fail(
                "hooks",
                "Hook-Callback ist keine Funktion und wird nicht unterstützt",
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
        // Optional: ein einzelnes abschließendes Semikolon darf entfallen.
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
                        "else-Zweig im Hook wird nicht unterstützt",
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
                            "nicht abbildbare Anweisung im if-Zweig des Hooks",
                        )
                    })?,
                };
                Ok(Some(format!("if ({test}) {block}")))
            }
            Statement::EmptyStatement(_) => Ok(None),
            _ => Err(self.fail("hooks", "nicht abbildbare Anweisung im Hook")),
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
                return Err(self.fail(
                    "attribute",
                    "Spread-Attribute in JSX werden nicht unterstützt",
                ));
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
                    let value = s.value.as_str().ok_or_else(|| {
                        self.fail(
                            format!("attr.{name}"),
                            "String-Attribut enthält keine gültige Zeichenkette",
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
                        "Fragment als JSX-Attributwert wird nicht unterstützt",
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
                    "Spread-Kind in JSX wird nicht unterstützt",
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
            if alt.len() == 1 {
                let v = serde_json::to_value(&alt[0]).map_err(|e| {
                    self.fail("Show", format!("else-Zweig nicht serialisierbar: {e}"))
                })?;
                meta.extra.insert("else".to_string(), v);
            } else if !alt.is_empty() {
                let v = serde_json::to_value(&alt).map_err(|e| {
                    self.fail("Show", format!("else-Zweig nicht serialisierbar: {e}"))
                })?;
                meta.extra.insert("else".to_string(), v);
            }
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
                        "String-Literal im Show-Zweig enthält keine gültige Zeichenkette",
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
                    return Err(self.fail(field, "Arrow-Funktion ohne Body wird nicht unterstützt"));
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
                    self.fail(field, "FunctionExpression ohne Body wird nicht unterstützt")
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
                        "nicht abbildbare Anweisung im Funktionsrumpf",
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
                Ok(self.transform_fallback(self.src(t.span)?))
            }
            Expression::Identifier(id) => Ok(self.identifier_code(id.name.as_str())),
            Expression::CallExpression(call) => {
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
                                "Setter-Aufruf ohne Argument wird nicht unterstützt",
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
                    .ok_or_else(|| self.fail("operator", "Unary-Operator nicht lesbar"))?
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
                    _ => self.transform_fallback(self.src(u.span)?),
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
                let raw = self.src(a.span)?;
                // Der Operator wird aus dem Quelltext gelesen, aber nicht am ersten '='
                // abgeschnitten: `state.count += 1` enthält zwei Zeichen vor dem '='.
                // Vorher entstand daraus `state.count + = 1` — ungültiges JavaScript.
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
                    Ok(self.transform_fallback(raw))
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
                Ok(self.transform_fallback(self.src(a.span)?))
            }
            Expression::FunctionExpression(f) => {
                Ok(self.transform_fallback(self.src(f.span)?))
            }
            Expression::JSXElement(el) => Ok(self.transform_fallback(self.src(el.span)?)),
            Expression::JSXFragment(f) => Ok(self.transform_fallback(self.src(f.span)?)),
            _ => Ok(self.transform_fallback(self.src(expr.span())?)),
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
                    self.fail("argument", "nicht abbildbares Argument wird nicht unterstützt")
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
                    out.push_str("  ");
                    out.push_str(&self.print_property_key(&p.key)?);
                    out.push_str(": ");
                    out.push_str(&self.print_expr(&p.value)?);
                }
                ObjectPropertyKind::SpreadProperty(s) => {
                    out.push_str("  ...");
                    out.push_str(&self.print_expr(&s.argument)?);
                }
                ObjectPropertyKind::MethodProperty(_) => {
                    return Err(self.fail(
                        "object",
                        "Methoden im Objekt-Ausdruck werden nicht unterstützt",
                    ));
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
            PropertyKey::StaticStringLiteral(s) => Ok(self.src(s.span)?.to_string()),
            PropertyKey::StaticNumericLiteral(n) => Ok(self.src(n.span)?.to_string()),
            PropertyKey::StaticBigIntLiteral(b) => Ok(self.src(b.span)?.to_string()),
            PropertyKey::PrivateIdentifier(id) => Ok(format!("#{}", id.name)),
            other => {
                if let Some(expr) = other.as_expression() {
                    let inner = self.print_expr(expr)?;
                    Ok(format!("[{inner}]"))
                } else {
                    Err(self.fail(
                        "key",
                        "nicht abbildbarer Property-Schlüssel wird nicht unterstützt",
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
                    "Operator zwischen Ausdrücken liegt außerhalb der Eingabe",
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
                // Optional: `ident` ist hier garantiert nicht leer (mindestens
                // ein Identifier-Zeichen wurde gelesen); der Fallback ist nur
                // ein unerreichbarer Platzhalter.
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
