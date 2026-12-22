//! Parser-Seite: oxc → AST, plus die Debug-Outline aus M0.
//!
//! Diese Datei ist fertig und gehört keiner Lane mehr. Wer den AST für den
//! IR-Builder braucht, parst in `builder` selbst (oxc ist billig) — so bleibt
//! die Allocator-Lebensdauer lokal und es gibt keine geteilte Datei.
use std::io::Read;

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// Debug-Ausgabe: der JSX-Baum als Outline. Beweist Parser und Walk.
pub fn outline(source: &str, name: &str) -> String {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(name).unwrap_or_default();
    let ret = Parser::new(&allocator, source, source_type).parse();

    let mut out = Outline::default();
    for stmt in &ret.program.body {
        walk_statement(stmt, 0, &mut out);
    }

    let mut text = format!("// {} — {} JSX-Knoten\n", name, out.elements.len());
    for line in &out.elements {
        text.push_str(line);
        text.push('\n');
    }
    text
}

#[derive(Default)]
struct Outline {
    elements: Vec<String>,
}

fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}

fn walk_statement(stmt: &Statement, depth: usize, out: &mut Outline) {
    match stmt {
        Statement::ExpressionStatement(s) => walk_expression(&s.expression, depth, out),
        Statement::ReturnStatement(s) => {
            if let Some(arg) = &s.argument {
                walk_expression(arg, depth, out);
            }
        }
        Statement::VariableDeclaration(d) => {
            for decl in &d.declarations {
                if let Some(init) = &decl.init {
                    walk_expression(init, depth, out);
                }
            }
        }
        Statement::ExportDefaultDeclaration(d) => {
            if let ExportDefaultDeclarationKind::FunctionDeclaration(f) = &d.declaration {
                walk_function(f, depth, out);
            }
        }
        Statement::FunctionDeclaration(f) => walk_function(f, depth, out),
        _ => {}
    }
}

fn walk_function(f: &Function, depth: usize, out: &mut Outline) {
    if let Some(body) = &f.body {
        for stmt in &body.statements {
            walk_statement(stmt, depth, out);
        }
    }
}

fn walk_arrow(a: &ArrowFunctionExpression, depth: usize, out: &mut Outline) {
    if let ArrowFunctionBody::FunctionBody(body) = &a.body {
        for stmt in &body.statements {
            walk_statement(stmt, depth, out);
        }
    } else if let Some(expr) = a.body.as_expression() {
        walk_expression(expr, depth, out);
    }
}

fn walk_expression(expr: &Expression, depth: usize, out: &mut Outline) {
    match expr {
        Expression::JSXElement(el) => walk_jsx_element(el, depth, out),
        Expression::JSXFragment(frag) => {
            out.elements.push(format!("{}<>", indent(depth)));
            for child in &frag.children {
                walk_jsx_child(child, depth + 1, out);
            }
        }
        Expression::ParenthesizedExpression(p) => walk_expression(&p.expression, depth, out),
        Expression::ArrowFunctionExpression(a) => walk_arrow(a, depth, out),
        Expression::CallExpression(c) => {
            walk_expression(&c.callee, depth, out);
            for arg in &c.arguments {
                if let Argument::ArrowFunctionExpression(a) = arg {
                    walk_arrow(a, depth, out);
                }
            }
        }
        Expression::ConditionalExpression(c) => {
            walk_expression(&c.consequent, depth, out);
            walk_expression(&c.alternate, depth, out);
        }
        _ => {}
    }
}

fn walk_jsx_element(el: &JSXElement, depth: usize, out: &mut Outline) {
    let tag = jsx_name(&el.opening_element.name);
    let mut attrs = Vec::new();
    for attr in &el.opening_element.attributes {
        match attr {
            JSXAttributeItem::Attribute(a) => attrs.push(jsx_attr_name(&a.name)),
            JSXAttributeItem::SpreadAttribute(_) => attrs.push("{...}".to_string()),
        }
    }
    let attr_txt = if attrs.is_empty() {
        String::new()
    } else {
        format!(" [{}]", attrs.join(", "))
    };
    out.elements.push(format!("{}<{}{}>", indent(depth), tag, attr_txt));

    for child in &el.children {
        walk_jsx_child(child, depth + 1, out);
    }
}

fn walk_jsx_child(child: &JSXChild, depth: usize, out: &mut Outline) {
    match child {
        JSXChild::Element(el) => walk_jsx_element(el, depth, out),
        JSXChild::Fragment(frag) => {
            out.elements.push(format!("{}<>", indent(depth)));
            for c in &frag.children {
                walk_jsx_child(c, depth + 1, out);
            }
        }
        JSXChild::ExpressionContainer(container) => {
            if let Some(expr) = container.expression.as_expression() {
                walk_expression(expr, depth, out);
            }
        }
        _ => {}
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

/// Liest stdin komplett — Hilfsfunktion für Aufrufer, die sie brauchen.
pub fn read_stdin() -> String {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf).expect("stdin");
    buf
}
