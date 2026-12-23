//! JS/TS transpile in Rust — the seam for the project build.
//!
//! Mitosis' `build` hands all non-Mitosis files to esbuild. In a wasm target
//! that is impossible (no Linux ELF executable, no subprocess across the
//! language boundary). The replacement is the same oxc chain the parser uses:
//!
//!   parse -> semantic (scoping) -> transform -> codegen
//!
//! The step through `oxc_semantic` is mandatory: `Transformer::build_with_scoping`
//! requires a `Scoping`, and only the `SemanticBuilder` provides it.
//!
//! The original further shapes the result through Babel/esbuild: two-space
//! indentation, `n =>` instead of `(n) =>`, multiline object literals, and no
//! trailing semicolon/newline. The measured formatting rules are applied by the
//! post-processing below on the oxc output. In standard mode the
//! export declarations (`export const …`) remain; only in compatibility mode
//! (`MITOSIS_COMPAT`) are they regrouped into an export list at the end of the file,
//! as with Babel.
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions, IndentChar};
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{TransformOptions, Transformer};

/// Translates a single non-Mitosis file to JavaScript.
///
/// `path` determines the language (`.ts`, `.tsx`, `.js`, `.jsx`).
/// `target` remains unused for now — the build sets the import extensions.
pub fn transpile(source: &str, path: &str, _target: &str) -> Result<String, String> {
    let source_type =
        SourceType::from_path(path).map_err(|e| format!("{path}: unknown file extension ({e})"))?;

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if parsed.diagnostics.has_errors() {
        return Err(format!(
            "{path}: syntax error ({} messages)",
            parsed.diagnostics.len()
        ));
    }
    let mut program = parsed.program;

    // The transformer needs scoping; without this step it does not compile.
    let semantic = SemanticBuilder::new()
        .with_excess_capacity(2.0)
        .with_enum_eval(true)
        .build(&program);
    let scoping = semantic.semantic.into_scoping();

    let options = TransformOptions {
        cwd: Path::new(path)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        // Das Original transpiliert mit `esbuild.transform(..., { target: 'es6' })`, also
        // wird auf ES6 heruntergebrochen. oxc bringt dieselben Transforms mit, sie muessen
        // nur eingeschaltet werden — `TargetOptions::default()` laesst alles stehen.
        // Bewusst nicht aktiviert: async_to_generator (es2017) und class_properties, weil
        // die Ausgabe dafuer weiter unten von Hand an esbuild angeglichen wird.
        env: oxc_transformer::EnvOptions {
            // ES2015 ist das Ziel — Arrow-Funktionen bleiben also stehen (kein es2015-Schalter).
            es2016: oxc_transformer::ES2016Options {
                exponentiation_operator: true,
            },
            es2018: oxc_transformer::ES2018Options {
                object_rest_spread: Some(Default::default()),
                ..Default::default()
            },
            es2019: oxc_transformer::ES2019Options {
                optional_catch_binding: true,
            },
            es2020: oxc_transformer::ES2020Options {
                nullish_coalescing_operator: true,
                optional_chaining: true,
                ..Default::default()
            },
            es2021: oxc_transformer::ES2021Options {
                logical_assignment_operators: true,
            },
            es2022: oxc_transformer::ES2022Options {
                class_static_block: true,
                // `class_properties` bleibt aus: oxc zieht dafuer Helfer aus
                // `@oxc-project/runtime` in die Ausgabe (Imports in generierten Code),
                // esbuild inlined seine Helfer stattdessen. Private Felder (`#x`) bleiben
                // deshalb vorerst stehen — offener Punkt, siehe docs/BUILD.md.
                ..Default::default()
            },
            ..Default::default()
        },
        ..TransformOptions::default()
    };

    let transformed = Transformer::new(&allocator, Path::new(path), &options)
        .build_with_scoping(scoping, &mut program);
    if transformed.diagnostics.has_errors() {
        return Err(format!(
            "{path}: transform error ({} messages)",
            transformed.diagnostics.len()
        ));
    }

    let codegen_options = CodegenOptions {
        indent_char: IndentChar::Space,
        indent_width: 2,
        ..CodegenOptions::default()
    };
    let code = Codegen::new().with_options(codegen_options).build(&program).code;
    Ok(format_like_original(
        &code,
        std::env::var_os("MITOSIS_COMPAT").is_some(),
    ))
}

fn format_like_original(code: &str, compat: bool) -> String {
    let (source, exports) = if compat {
        let (without_exports, exports) = regroup_exports(code);
        (without_exports, exports)
    } else {
        (code.to_string(), Vec::new())
    };
    let lowered = lower_classes(&source);
    let lowered = lower_async_functions(&lowered);
    let formatted = expand_object_literals(&lowered);
    let formatted = strip_arrow_single_param_parens(&formatted);
    let mut result = append_exports(&formatted, exports);
    result = result.trim_end_matches(['\n', '\r']).to_string();
    if result.ends_with(';') {
        result.pop();
    }
    result
}

const ASYNC_HELPER: &str = "var __async = (__this, __arguments, generator) => {\n  \
return new Promise((resolve, reject) => {\n    \
var fulfilled = value => {\n      \
try {\n        \
step(generator.next(value));\n      \
} catch (e) {\n        \
reject(e);\n      \
}\n    \
};\n    \
var rejected = value => {\n      \
try {\n        \
step(generator.throw(value));\n      \
} catch (e) {\n        \
reject(e);\n      \
}\n    \
};\n    \
var step = x => x.done ? resolve(x.value) : Promise.resolve(x.value).then(fulfilled, rejected);\n    \
step((generator = generator.apply(__this, __arguments)).next());\n  \
});\n\
};";

// ---------------------------------------------------------------------------
// Export regrouping (like esbuild: declarations without `export`, list at the end)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExportSpec {
    local: String,
    exported: String,
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$'
}

fn is_ident_continue(byte: u8) -> bool {
    is_ident_start(byte) || byte.is_ascii_digit()
}

fn is_identifier(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty()
        && is_ident_start(bytes[0])
        && bytes[1..].iter().all(|&b| is_ident_continue(b))
}

fn regroup_exports(code: &str) -> (String, Vec<ExportSpec>) {
    let source_lines: Vec<&str> = code.split('\n').collect();
    let mut lines: Vec<String> = Vec::new();
    let mut exports: Vec<ExportSpec> = Vec::new();
    let mut line_index = 0usize;

    while line_index < source_lines.len() {
        let line = source_lines[line_index];
        let Some(rest) = line.strip_prefix("export ") else {
            lines.push(line.to_string());
            line_index += 1;
            continue;
        };

        if let Some(decl) = rest.strip_prefix("default ") {
            if decl.starts_with("function ")
                || decl.starts_with("async function ")
                || decl.starts_with("class ")
            {
                if let Some(name) = declaration_name(decl) {
                    exports.push(ExportSpec {
                        local: name,
                        exported: "default".to_string(),
                    });
                }
                lines.push(decl.to_string());
            } else {
                let expression = decl.trim_end().trim_end_matches(';').trim_end();
                lines.push(format!("var stdin_default = {expression};"));
                exports.push(ExportSpec {
                    local: "stdin_default".to_string(),
                    exported: "default".to_string(),
                });
            }
            line_index += 1;
            continue;
        }

        if decl_starts_with_declaration(rest) {
            let names = declared_names(rest);
            for name in names {
                exports.push(ExportSpec {
                    local: name.clone(),
                    exported: name,
                });
            }
            lines.push(rest.to_string());
            line_index += 1;
            continue;
        }

        if rest.starts_with('{') {
            let mut combined = rest.to_string();
            while !combined.contains('}') && line_index + 1 < source_lines.len() {
                line_index += 1;
                combined.push('\n');
                combined.push_str(source_lines[line_index]);
            }
            if let Some(close) = combined.find('}') {
                let after = combined[close + 1..].trim();
                if after.starts_with("from ") {
                    lines.push(line.to_string());
                    line_index += 1;
                    continue;
                }
                let inside = &combined[1..close];
                for spec in inside.split(',') {
                    let spec = spec.trim();
                    if spec.is_empty() {
                        continue;
                    }
                    let (local, exported) = match spec.split_once(" as ") {
                        Some((local, exported)) => (local.trim(), exported.trim()),
                        None => (spec, spec),
                    };
                    exports.push(ExportSpec {
                        local: local.to_string(),
                        exported: exported.to_string(),
                    });
                }
            } else {
                lines.push(line.to_string());
            }
            line_index += 1;
            continue;
        }

        // `export * from ...` and anything unexpected remains unchanged.
        lines.push(line.to_string());
        line_index += 1;
    }

    exports.sort_by(|a, b| {
        a.local
            .cmp(&b.local)
            .then_with(|| a.exported.cmp(&b.exported))
    });
    exports.dedup();

    (lines.join("\n"), exports)
}

fn decl_starts_with_declaration(rest: &str) -> bool {
    rest.starts_with("const ")
        || rest.starts_with("let ")
        || rest.starts_with("var ")
        || rest.starts_with("function ")
        || rest.starts_with("async function ")
        || rest.starts_with("class ")
}

fn declaration_name(decl: &str) -> Option<String> {
    let after = if let Some(rest) = decl.strip_prefix("async function ") {
        rest
    } else if let Some(rest) = decl.strip_prefix("function ") {
        rest
    } else {
        decl.strip_prefix("class ")?
    };
    let name: String = after.chars().take_while(|c| is_ident_continue(*c as u8)).collect();
    is_identifier(&name).then_some(name)
}

fn declared_names(rest: &str) -> Vec<String> {
    let after = if let Some(after) = rest.strip_prefix("const ") {
        after
    } else if let Some(after) = rest.strip_prefix("let ") {
        after
    } else if let Some(after) = rest.strip_prefix("var ") {
        after
    } else if let Some(after) = rest.strip_prefix("async function ") {
        after
    } else if let Some(after) = rest.strip_prefix("function ") {
        after
    } else if let Some(after) = rest.strip_prefix("class ") {
        after
    } else {
        return Vec::new();
    };

    if rest.starts_with("function ")
        || rest.starts_with("async function ")
        || rest.starts_with("class ")
    {
        let name: String = after
            .chars()
            .take_while(|c| is_ident_continue(*c as u8))
            .collect();
        return is_identifier(&name).then_some(name).into_iter().collect();
    }

    // Variable declaration: names before `=` at top level, separated by commas.
    let bytes = after.as_bytes();
    let mut names = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let start = pos;
        let mut depth = 0i32;
        while pos < bytes.len() {
            let b = bytes[pos];
            match b {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'=' | b';' if depth == 0 => break,
                b',' if depth == 0 => break,
                _ => {}
            }
            pos += 1;
        }
        let candidate = after[start..pos].trim();
        if is_identifier(candidate) {
            names.push(candidate.to_string());
        }
        if pos >= bytes.len() || bytes[pos] == b';' {
            break;
        }
        if bytes[pos] == b'=' {
            // Skip initializer up to the next comma at the top level.
            depth = 0;
            pos += 1;
            while pos < bytes.len() {
                let b = bytes[pos];
                match b {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth -= 1,
                    b',' | b';' if depth == 0 => break,
                    _ => {}
                }
                pos += 1;
            }
        }
        if pos < bytes.len() && bytes[pos] == b',' {
            pos += 1;
            continue;
        }
        if pos >= bytes.len() || bytes[pos] == b';' {
            break;
        }
    }
    names
}

fn append_exports(code: &str, exports: Vec<ExportSpec>) -> String {
    if exports.is_empty() {
        return code.to_string();
    }
    let list: Vec<String> = exports
        .into_iter()
        .map(|spec| {
            if spec.local == spec.exported {
                spec.local
            } else {
                format!("{} as {}", spec.local, spec.exported)
            }
        })
        .collect();
    let base = code.trim_end_matches('\n');
    if base.is_empty() {
        format!("export {{ {} }}", list.join(", "))
    } else {
        format!("{base}\nexport {{ {} }}", list.join(", "))
    }
}

// ---------------------------------------------------------------------------
// Kleine JS-Scanner-Helfer
// ---------------------------------------------------------------------------

/// If a string/template/comment starts at `index`, return the index
/// directly after it.
fn skip_literal_or_comment(code: &str, index: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let len = bytes.len();
    match *bytes.get(index)? {
        b'"' | b'\'' => {
            let quote = bytes[index];
            let mut i = index + 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == quote {
                    return Some(i + 1);
                } else {
                    i += 1;
                }
            }
            Some(len)
        }
        b'`' => {
            let mut i = index + 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == b'`' {
                    return Some(i + 1);
                } else {
                    i += 1;
                }
            }
            Some(len)
        }
        b'/' if bytes.get(index + 1) == Some(&b'/') => {
            let mut i = index + 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            Some(i)
        }
        b'/' if bytes.get(index + 1) == Some(&b'*') => {
            let mut i = index + 2;
            while i + 1 < len {
                if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    return Some(i + 2);
                }
                i += 1;
            }
            Some(len)
        }
        _ => None,
    }
}

fn next_char_len(code: &str, index: usize) -> usize {
    code[index..].chars().next().map_or(1, char::len_utf8)
}

fn boundary_before(bytes: &[u8], index: usize) -> bool {
    index == 0 || !is_ident_continue(bytes[index - 1])
}

fn boundary_after(bytes: &[u8], index: usize) -> bool {
    index >= bytes.len() || !is_ident_continue(bytes[index])
}

fn leading_spaces(code: &str, index: usize) -> usize {
    let start = code[..index].rfind('\n').map_or(0, |pos| pos + 1);
    code[start..index].bytes().take_while(|&b| b == b' ').count()
}

fn find_matching_delim(code: &str, open: usize, open_byte: u8, close_byte: u8) -> Option<usize> {
    let bytes = code.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(code, i) {
            i = next;
            continue;
        }
        if bytes[i] == open_byte {
            depth += 1;
        } else if bytes[i] == close_byte {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += next_char_len(code, i);
    }
    None
}

fn replace_await_with_yield(code: &str) -> String {
    let mut out = String::new();
    let bytes = code.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(code, i) {
            out.push_str(&code[i..next]);
            i = next;
            continue;
        }
        if code[i..].starts_with("await")
            && boundary_before(bytes, i)
            && boundary_after(bytes, i + 5)
        {
            out.push_str("yield");
            i += 5;
            continue;
        }
        let ch_len = next_char_len(code, i);
        out.push_str(&code[i..i + ch_len]);
        i += ch_len;
    }
    out
}

// ---------------------------------------------------------------------------
// async/await -> esbuilds `__async`-Helfer (target es6)
// ---------------------------------------------------------------------------

fn lower_async_functions(code: &str) -> String {
    let bytes = code.as_bytes();
    let mut out = String::new();
    let mut last = 0usize;
    let mut i = 0usize;
    let mut changed = false;

    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(code, i) {
            i = next;
            continue;
        }
        if code[i..].starts_with("async")
            && boundary_before(bytes, i)
            && boundary_after(bytes, i + 5)
        {
            let mut j = i + 5;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if code[j..].starts_with("function") && boundary_after(bytes, j + 8) {
                let mut open_paren = j + 8;
                while open_paren < bytes.len() && bytes[open_paren] != b'(' {
                    open_paren += 1;
                }
                if open_paren < bytes.len()
                    && let Some(close_paren) =
                        find_matching_delim(code, open_paren, b'(', b')')
                {
                    let mut open_brace = close_paren + 1;
                    while open_brace < bytes.len() && bytes[open_brace].is_ascii_whitespace() {
                        open_brace += 1;
                    }
                    if open_brace < bytes.len()
                        && bytes[open_brace] == b'{'
                        && let Some(close_brace) =
                            find_matching_delim(code, open_brace, b'{', b'}')
                    {
                        let indent = " ".repeat(leading_spaces(code, i));
                        let head = code[j..open_brace].trim_end();
                        let inner = &code[open_brace + 1..close_brace];
                        let inner = inner.strip_prefix('\n').unwrap_or(inner);
                        let inner = inner.trim_end_matches(['\n', ' ', '\t']);
                        let inner = replace_await_with_yield(inner);
                        let mut body = String::new();
                        for (line_index, line) in inner.split('\n').enumerate() {
                            if line_index > 0 {
                                body.push('\n');
                            }
                            if !line.is_empty() {
                                body.push_str("  ");
                                body.push_str(line);
                            }
                        }

                        let replacement = if body.is_empty() {
                            format!(
                                "{head} {{\n{indent}  return __async(this, null, function* () {{\n{indent}  }});\n{indent}}}"
                            )
                        } else {
                            format!(
                                "{head} {{\n{indent}  return __async(this, null, function* () {{\n{body}\n{indent}  }});\n{indent}}}"
                            )
                        };
                        out.push_str(&code[last..i]);
                        out.push_str(&replacement);
                        last = close_brace + 1;
                        i = close_brace + 1;
                        changed = true;
                        continue;
                    }
                }
            }
        }
        i += next_char_len(code, i);
    }

    if !changed {
        return code.to_string();
    }
    out.push_str(&code[last..]);
    format!("{ASYNC_HELPER}\n{out}")
}

// ---------------------------------------------------------------------------
// Class fields (esbuild target es6: instance fields into the constructor)
// ---------------------------------------------------------------------------

fn count_braces(line: &str) -> i32 {
    let bytes = line.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(line, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += next_char_len(line, i);
    }
    depth
}

fn class_name_from_line(line: &str) -> Option<String> {
    let rest = line.strip_prefix("export ").unwrap_or(line);
    let rest = rest.strip_prefix("default ").unwrap_or(rest);
    let rest = rest.strip_prefix("class ")?;
    let name: String = rest.chars().take_while(|c| is_ident_continue(*c as u8)).collect();
    is_identifier(&name).then_some(name)
}

fn parse_class_field_line(line: &str) -> Option<(bool, String, String)> {
    let rest = line.strip_prefix("  ")?;
    if rest.starts_with(' ') || rest.starts_with('\t') {
        return None;
    }
    let (is_static, rest) = match rest.strip_prefix("static ") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let rest = rest.strip_suffix(';')?;
    let (name, init) = match rest.split_once('=') {
        Some((name, init)) => (name.trim(), init.trim()),
        None => (rest.trim(), "void 0"),
    };
    if !is_identifier(name) {
        return None;
    }
    Some((is_static, name.to_string(), init.to_string()))
}

fn lower_classes(code: &str) -> String {
    let lines: Vec<String> = code.split('\n').map(String::from).collect();
    let mut output: Vec<String> = Vec::new();
    let mut index = 0usize;

    while index < lines.len() {
        let line = &lines[index];
        let class_name = if line.contains("class ") && line.contains('{') {
            class_name_from_line(line)
        } else {
            None
        };
        let Some(class_name) = class_name else {
            output.push(line.clone());
            index += 1;
            continue;
        };

        let mut depth = 0i32;
        let mut end = None;
        for (j, current) in lines.iter().enumerate().skip(index) {
            depth += count_braces(current);
            if j > index && depth == 0 {
                end = Some(j);
                break;
            }
        }
        let Some(end) = end else {
            output.push(line.clone());
            index += 1;
            continue;
        };

        let mut new_body: Vec<String> = Vec::new();
        let mut instance_inits: Vec<String> = Vec::new();
        let mut static_inits: Vec<String> = Vec::new();
        let mut member_depth = 0i32;

        for body_line in &lines[index + 1..end] {
            if member_depth == 0
                && let Some((is_static, name, init)) = parse_class_field_line(body_line)
            {
                if is_static {
                    static_inits.push(format!("{class_name}.{name} = {init};"));
                } else {
                    instance_inits.push(format!("this.{name} = {init};"));
                }
                continue;
            }
            member_depth += count_braces(body_line);
            new_body.push(body_line.clone());
        }

        if !instance_inits.is_empty() {
            let mut constructor_index = None;
            let mut depth = 0i32;
            for (bi, body_line) in new_body.iter().enumerate() {
                if depth == 0
                    && body_line.trim_start().starts_with("constructor(")
                    && body_line.trim_end().ends_with('{')
                {
                    constructor_index = Some(bi);
                    break;
                }
                depth += count_braces(body_line);
            }
            if let Some(ci) = constructor_index {
                let inserts: Vec<String> = instance_inits
                    .iter()
                    .map(|assignment| format!("    {assignment}"))
                    .collect();
                new_body.splice(ci + 1..ci + 1, inserts);
            } else {
                let mut constructor = vec!["  constructor() {".to_string()];
                for assignment in &instance_inits {
                    constructor.push(format!("    {assignment}"));
                }
                constructor.push("  }".to_string());
                new_body.splice(0..0, constructor);
            }
        }

        output.push(lines[index].clone());
        output.extend(new_body);
        output.push(lines[end].clone());
        for assignment in static_inits {
            output.push(assignment);
        }
        index = end + 1;
    }

    output.join("\n")
}

// ---------------------------------------------------------------------------
// Babel-Objektliterale: mehrzeilig, zwei Leerzeichen pro Ebene
// ---------------------------------------------------------------------------

fn looks_like_object_literal(code: &str, brace_index: usize) -> bool {
    let bytes = code.as_bytes();
    let mut k = brace_index;
    while k > 0 && bytes[k - 1].is_ascii_whitespace() {
        k -= 1;
    }
    if k == 0 {
        return false;
    }
    let prev = bytes[k - 1];
    if matches!(prev, b'=' | b'(' | b'[' | b',' | b':' | b'?') {
        return true;
    }
    if is_ident_continue(prev) {
        let end = k;
        while k > 0 && is_ident_continue(bytes[k - 1]) {
            k -= 1;
        }
        return matches!(
            &code[k..end],
            "return" | "yield" | "await" | "typeof" | "void" | "delete" | "in" | "of" | "instanceof"
        );
    }
    false
}

fn split_top_level_commas(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut paren = 0i32;
    let mut bracket = 0i32;
    let mut brace = 0i32;
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(text, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' => paren += 1,
            b')' => paren -= 1,
            b'[' => bracket += 1,
            b']' => bracket -= 1,
            b'{' => brace += 1,
            b'}' => brace -= 1,
            b',' if paren == 0 && bracket == 0 && brace == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += next_char_len(text, i);
    }
    parts.push(&text[start..]);
    parts
}

struct LineState {
    at_line_start: bool,
    indent: usize,
}

impl LineState {
    fn push_str(&mut self, out: &mut String, text: &str) {
        for ch in text.chars() {
            out.push(ch);
            if ch == '\n' {
                self.at_line_start = true;
                self.indent = 0;
            } else if self.at_line_start {
                if ch == ' ' {
                    self.indent += 1;
                } else {
                    self.at_line_start = false;
                }
            }
        }
    }
}

fn expand_object_literals(code: &str) -> String {
    let mut out = String::new();
    let mut state = LineState {
        at_line_start: true,
        indent: 0,
    };
    expand_object_literals_into(code, &mut out, &mut state);
    out
}

fn expand_object_literals_with_indent(code: &str, fallback_indent: usize) -> String {
    let mut out = String::new();
    let mut state = LineState {
        at_line_start: true,
        indent: fallback_indent,
    };
    expand_object_literals_into(code, &mut out, &mut state);
    out
}

fn expand_object_literals_into(code: &str, out: &mut String, state: &mut LineState) {
    let bytes = code.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(code, i) {
            state.push_str(out, &code[i..next]);
            i = next;
            continue;
        }
        if bytes[i] == b'{'
            && looks_like_object_literal(code, i)
            && let Some(close) = find_matching_delim(code, i, b'{', b'}')
        {
            let inner = &code[i + 1..close];
            if inner.trim().is_empty() {
                state.push_str(out, &code[i..close + 1]);
                i = close + 1;
                continue;
            }
            let base = state.indent;
            let prop_indent = base + 2;
            let parts = split_top_level_commas(inner);
            let mut items: Vec<String> = Vec::new();
            for part in parts {
                let trimmed = part.trim();
                if trimmed.is_empty() {
                    continue;
                }
                items.push(expand_object_literals_with_indent(trimmed, prop_indent));
            }
            let formatted = if items.is_empty() {
                "{}".to_string()
            } else {
                let mut text = String::from("{\n");
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        text.push_str(",\n");
                    }
                    text.push_str(&" ".repeat(prop_indent));
                    text.push_str(item);
                }
                text.push('\n');
                text.push_str(&" ".repeat(base));
                text.push('}');
                text
            };
            state.push_str(out, &formatted);
            i = close + 1;
            continue;
        }
        let ch_len = next_char_len(code, i);
        state.push_str(out, &code[i..i + ch_len]);
        i += ch_len;
    }
}

// ---------------------------------------------------------------------------
// Babel: single arrow parameter without parentheses
// ---------------------------------------------------------------------------

fn strip_arrow_single_param_parens(code: &str) -> String {
    let bytes = code.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(next) = skip_literal_or_comment(code, i) {
            out.push_str(&code[i..next]);
            i = next;
            continue;
        }
        if bytes[i] == b'(' && i + 1 < bytes.len() && is_ident_start(bytes[i + 1]) {
            let start = i + 1;
            let mut j = start + 1;
            while j < bytes.len() && is_ident_continue(bytes[j]) {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b')' {
                let mut k = j + 1;
                while k < bytes.len() && matches!(bytes[k], b' ' | b'\t') {
                    k += 1;
                }
                if code[k..].starts_with("=>") {
                    out.push_str(&code[start..j]);
                    out.push_str(&code[j + 1..k]);
                    out.push_str("=>");
                    i = k + 2;
                    continue;
                }
            }
        }
        let ch_len = next_char_len(code, i);
        out.push_str(&code[i..i + ch_len]);
        i += ch_len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::transpile;

    /// Standard mode: `export const` remains, only types and formatting are
    /// adjusted; no trailing newline.
    #[test]
    fn transpiles_typescript_in_modern_mode() {
        let source = "export const double = (n: number): number => n * 2;\n\
                      export function greet(name: string) { return `hi ${name}`; }\n";
        let expected = "export const double = n => n * 2;\n\
                        export function greet(name) {\n  return `hi ${name}`;\n}";
        let got = transpile(source, "helper.ts", "react").expect("transpile");
        assert_eq!(got, expected, "\n--- expected ---\n{expected}\n--- got ---\n{got}");
    }
}
