//! CLI: arguments, stdin, files. Belongs to lane D.
//!
//! The seam to the core is deliberately small:
//!   mitosis_rs_core::build(&source) -> Result<serde_json::Value, String>
//!   mitosis_rs_core::codegen::generate(target, &component, path) -> Result<String, String>
//!
//! Invocations:
//!   mitosis-rs <file>                 debug outline (M0)
//!   cat x.lite.tsx | mitosis-rs        same, from stdin
//!   mitosis-rs --emit-ir <file>       Mitosis IR as JSON
//!   mitosis-rs --from-ir <ir.json> -t react   target code from Mitosis IR
//!   mitosis-rs -t react <file>        target code to stdout
//!   mitosis-rs -t react --out-dir out a.lite.tsx b.lite.tsx
use std::io::Read;
use std::path::{Path, PathBuf};

const TARGETS: &[&str] = &["react", "svelte", "vue", "html", "solid", "angular", "qwik", "stencil", "lit", "alpine", "customElement", "liquid", "marko", "mitosis", "preact", "reactNative", "rsc", "swift", "taro", "template", "webcomponent"];

const ORIGINAL_TARGETS: &[&str] = &[
    "alpine", "angular", "customElement", "html", "liquid", "lit", "marko", "mitosis",
    "preact", "qwik", "react", "reactNative", "rsc", "solid", "stencil", "svelte",
    "swift", "taro", "template", "vue", "webcomponent",
];

fn deburr_letter(c: char) -> Option<&'static str> {
    let mapped = match c {
        '\u{00c0}' => "A",
        '\u{00c1}' => "A",
        '\u{00c2}' => "A",
        '\u{00c3}' => "A",
        '\u{00c4}' => "A",
        '\u{00c5}' => "A",
        '\u{00c6}' => "Ae",
        '\u{00c7}' => "C",
        '\u{00c8}' => "E",
        '\u{00c9}' => "E",
        '\u{00ca}' => "E",
        '\u{00cb}' => "E",
        '\u{00cc}' => "I",
        '\u{00cd}' => "I",
        '\u{00ce}' => "I",
        '\u{00cf}' => "I",
        '\u{00d0}' => "D",
        '\u{00d1}' => "N",
        '\u{00d2}' => "O",
        '\u{00d3}' => "O",
        '\u{00d4}' => "O",
        '\u{00d5}' => "O",
        '\u{00d6}' => "O",
        '\u{00d8}' => "O",
        '\u{00d9}' => "U",
        '\u{00da}' => "U",
        '\u{00db}' => "U",
        '\u{00dc}' => "U",
        '\u{00dd}' => "Y",
        '\u{00de}' => "Th",
        '\u{00df}' => "ss",
        '\u{00e0}' => "a",
        '\u{00e1}' => "a",
        '\u{00e2}' => "a",
        '\u{00e3}' => "a",
        '\u{00e4}' => "a",
        '\u{00e5}' => "a",
        '\u{00e6}' => "ae",
        '\u{00e7}' => "c",
        '\u{00e8}' => "e",
        '\u{00e9}' => "e",
        '\u{00ea}' => "e",
        '\u{00eb}' => "e",
        '\u{00ec}' => "i",
        '\u{00ed}' => "i",
        '\u{00ee}' => "i",
        '\u{00ef}' => "i",
        '\u{00f0}' => "d",
        '\u{00f1}' => "n",
        '\u{00f2}' => "o",
        '\u{00f3}' => "o",
        '\u{00f4}' => "o",
        '\u{00f5}' => "o",
        '\u{00f6}' => "o",
        '\u{00f8}' => "o",
        '\u{00f9}' => "u",
        '\u{00fa}' => "u",
        '\u{00fb}' => "u",
        '\u{00fc}' => "u",
        '\u{00fd}' => "y",
        '\u{00fe}' => "th",
        '\u{00ff}' => "y",
        '\u{0100}' => "A",
        '\u{0101}' => "a",
        '\u{0102}' => "A",
        '\u{0103}' => "a",
        '\u{0104}' => "A",
        '\u{0105}' => "a",
        '\u{0106}' => "C",
        '\u{0107}' => "c",
        '\u{0108}' => "C",
        '\u{0109}' => "c",
        '\u{010a}' => "C",
        '\u{010b}' => "c",
        '\u{010c}' => "C",
        '\u{010d}' => "c",
        '\u{010e}' => "D",
        '\u{010f}' => "d",
        '\u{0110}' => "D",
        '\u{0111}' => "d",
        '\u{0112}' => "E",
        '\u{0113}' => "e",
        '\u{0114}' => "E",
        '\u{0115}' => "e",
        '\u{0116}' => "E",
        '\u{0117}' => "e",
        '\u{0118}' => "E",
        '\u{0119}' => "e",
        '\u{011a}' => "E",
        '\u{011b}' => "e",
        '\u{011c}' => "G",
        '\u{011d}' => "g",
        '\u{011e}' => "G",
        '\u{011f}' => "g",
        '\u{0120}' => "G",
        '\u{0121}' => "g",
        '\u{0122}' => "G",
        '\u{0123}' => "g",
        '\u{0124}' => "H",
        '\u{0125}' => "h",
        '\u{0126}' => "H",
        '\u{0127}' => "h",
        '\u{0128}' => "I",
        '\u{0129}' => "i",
        '\u{012a}' => "I",
        '\u{012b}' => "i",
        '\u{012c}' => "I",
        '\u{012d}' => "i",
        '\u{012e}' => "I",
        '\u{012f}' => "i",
        '\u{0130}' => "I",
        '\u{0131}' => "i",
        '\u{0132}' => "IJ",
        '\u{0133}' => "ij",
        '\u{0134}' => "J",
        '\u{0135}' => "j",
        '\u{0136}' => "K",
        '\u{0137}' => "k",
        '\u{0138}' => "k",
        '\u{0139}' => "L",
        '\u{013a}' => "l",
        '\u{013b}' => "L",
        '\u{013c}' => "l",
        '\u{013d}' => "L",
        '\u{013e}' => "l",
        '\u{013f}' => "L",
        '\u{0140}' => "l",
        '\u{0141}' => "L",
        '\u{0142}' => "l",
        '\u{0143}' => "N",
        '\u{0144}' => "n",
        '\u{0145}' => "N",
        '\u{0146}' => "n",
        '\u{0147}' => "N",
        '\u{0148}' => "n",
        '\u{0149}' => "'n",
        '\u{014a}' => "N",
        '\u{014b}' => "n",
        '\u{014c}' => "O",
        '\u{014d}' => "o",
        '\u{014e}' => "O",
        '\u{014f}' => "o",
        '\u{0150}' => "O",
        '\u{0151}' => "o",
        '\u{0152}' => "Oe",
        '\u{0153}' => "oe",
        '\u{0154}' => "R",
        '\u{0155}' => "r",
        '\u{0156}' => "R",
        '\u{0157}' => "r",
        '\u{0158}' => "R",
        '\u{0159}' => "r",
        '\u{015a}' => "S",
        '\u{015b}' => "s",
        '\u{015c}' => "S",
        '\u{015d}' => "s",
        '\u{015e}' => "S",
        '\u{015f}' => "s",
        '\u{0160}' => "S",
        '\u{0161}' => "s",
        '\u{0162}' => "T",
        '\u{0163}' => "t",
        '\u{0164}' => "T",
        '\u{0165}' => "t",
        '\u{0166}' => "T",
        '\u{0167}' => "t",
        '\u{0168}' => "U",
        '\u{0169}' => "u",
        '\u{016a}' => "U",
        '\u{016b}' => "u",
        '\u{016c}' => "U",
        '\u{016d}' => "u",
        '\u{016e}' => "U",
        '\u{016f}' => "u",
        '\u{0170}' => "U",
        '\u{0171}' => "u",
        '\u{0172}' => "U",
        '\u{0173}' => "u",
        '\u{0174}' => "W",
        '\u{0175}' => "w",
        '\u{0176}' => "Y",
        '\u{0177}' => "y",
        '\u{0178}' => "Y",
        '\u{0179}' => "Z",
        '\u{017a}' => "z",
        '\u{017b}' => "Z",
        '\u{017c}' => "z",
        '\u{017d}' => "Z",
        '\u{017e}' => "z",
        '\u{017f}' => "s",
        _ => return None,
    };
    Some(mapped)
}

fn deburr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        if matches!(
            c,
            '\u{00C0}'..='\u{00D6}'
                | '\u{00D8}'..='\u{00F6}'
                | '\u{00F8}'..='\u{00FF}'
                | '\u{0100}'..='\u{017F}'
        ) {
            if let Some(mapped) = deburr_letter(c) {
                out.push_str(mapped);
            }
            continue;
        }
        if matches!(
            c,
            '\u{0300}'..='\u{036F}' | '\u{FE20}'..='\u{FE2F}' | '\u{20D0}'..='\u{20FF}'
        ) {
            continue;
        }
        out.push(c);
    }
    out
}

fn is_lower_char(c: char) -> bool {
    matches!(c, 'a'..='z' | '\u{00DF}'..='\u{00F6}' | '\u{00F8}'..='\u{00FF}')
}

fn is_upper_char(c: char) -> bool {
    matches!(c, 'A'..='Z' | '\u{00C0}'..='\u{00D6}' | '\u{00D8}'..='\u{00DE}')
}

fn is_digit_char(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_math_op(c: char) -> bool {
    matches!(c, '\u{00AC}' | '\u{00B1}' | '\u{00D7}' | '\u{00F7}')
}

fn is_non_char(c: char) -> bool {
    matches!(
        c,
        '\u{0000}'..='\u{002F}'
            | '\u{003A}'..='\u{0040}'
            | '\u{005B}'..='\u{0060}'
            | '\u{007B}'..='\u{00BF}'
    )
}

fn is_break_char(c: char) -> bool {
    is_math_op(c)
        || is_non_char(c)
        || matches!(c, '\u{2000}'..='\u{206F}')
        || matches!(
            c,
            ' ' | '\t'
                | '\u{000B}'
                | '\u{000C}'
                | '\u{00A0}'
                | '\u{FEFF}'
                | '\n'
                | '\r'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{1680}'
                | '\u{180E}'
                | '\u{2000}'..='\u{200A}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
        )
}

fn is_dingbat(c: char) -> bool {
    matches!(c, '\u{2700}'..='\u{27BF}')
}

fn is_astral(c: char) -> bool {
    (c as u32) > 0xFFFF
}

fn is_misc(c: char) -> bool {
    !is_astral(c)
        && !is_break_char(c)
        && !is_digit_char(c)
        && !is_dingbat(c)
        && !is_lower_char(c)
        && !is_upper_char(c)
}

fn is_misc_lower(c: char) -> bool {
    is_lower_char(c) || is_misc(c)
}

fn is_misc_upper(c: char) -> bool {
    is_upper_char(c) || is_misc(c)
}

fn match_alt1(chars: &[char], pos: usize) -> Option<usize> {
    let mut i = pos;
    if i < chars.len() && is_upper_char(chars[i]) {
        i += 1;
    }
    let start = i;
    while i < chars.len() && is_lower_char(chars[i]) {
        i += 1;
    }
    if i == start {
        return None;
    }
    if i == chars.len() || is_break_char(chars[i]) || is_upper_char(chars[i]) {
        Some(i)
    } else {
        None
    }
}

fn alt2_lookahead(chars: &[char], i: usize) -> bool {
    i == chars.len()
        || is_break_char(chars[i])
        || (is_upper_char(chars[i])
            && i + 1 < chars.len()
            && is_misc_lower(chars[i + 1]))
}

fn match_alt2(chars: &[char], pos: usize) -> Option<usize> {
    let mut i = pos;
    while i < chars.len() && is_misc_upper(chars[i]) {
        i += 1;
    }
    if i == pos {
        return None;
    }
    let mut j = i;
    while j > pos {
        if alt2_lookahead(chars, j) {
            return Some(j);
        }
        j -= 1;
    }
    None
}

fn match_alt3(chars: &[char], pos: usize) -> Option<usize> {
    let mut i = pos;
    if i < chars.len() && is_upper_char(chars[i]) {
        i += 1;
    }
    let start = i;
    while i < chars.len() && is_misc_lower(chars[i]) {
        i += 1;
    }
    if i == start { None } else { Some(i) }
}

fn match_alt4(chars: &[char], pos: usize) -> Option<usize> {
    let mut i = pos;
    while i < chars.len() && is_upper_char(chars[i]) {
        i += 1;
    }
    if i == pos { None } else { Some(i) }
}

fn is_ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn ordinal_lookahead(chars: &[char], i: usize, upper: bool) -> bool {
    if i == chars.len() || !is_ascii_word(chars[i]) {
        return true;
    }
    if upper {
        matches!(chars[i], 'a'..='z' | '_')
    } else {
        matches!(chars[i], 'A'..='Z' | '_')
    }
}

fn match_suffix(chars: &[char], start: usize, suffix: &[char]) -> Option<usize> {
    let end = start + suffix.len();
    if end <= chars.len() && chars[start..end] == *suffix {
        Some(end)
    } else {
        None
    }
}

fn match_ordinal(chars: &[char], pos: usize, upper: bool) -> Option<usize> {
    let mut d_end = pos;
    while d_end < chars.len() && is_digit_char(chars[d_end]) {
        d_end += 1;
    }
    if d_end == pos {
        return None;
    }
    let digits = d_end - pos;
    let patterns: [&str; 3] = if upper {
        ["1ST", "2ND", "3RD"]
    } else {
        ["1st", "2nd", "3rd"]
    };
    for k in (0..=digits).rev() {
        let start = pos + k;
        for pat in patterns {
            let pat_chars: Vec<char> = pat.chars().collect();
            if let Some(end) = match_suffix(chars, start, &pat_chars)
                && ordinal_lookahead(chars, end, upper)
            {
                return Some(end);
            }
        }
        if start < chars.len()
            && !matches!(chars[start], '1'..='3')
            && is_digit_char(chars[start])
            && start + 1 < chars.len()
        {
            let th: [char; 2] = if upper { ['T', 'H'] } else { ['t', 'h'] };
            if let Some(end) = match_suffix(chars, start + 1, &th)
                && ordinal_lookahead(chars, end, upper)
            {
                return Some(end);
            }
        }
    }
    None
}

fn match_emoji(chars: &[char], pos: usize) -> Option<usize> {
    let c = *chars.get(pos)?;
    let mut i = if is_dingbat(c) {
        pos + 1
    } else if is_astral(c) {
        if matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
            && pos + 1 < chars.len()
            && matches!(chars[pos + 1], '\u{1F1E6}'..='\u{1F1FF}')
        {
            pos + 2
        } else {
            pos + 1
        }
    } else {
        return None;
    };
    if i < chars.len() && matches!(chars[i], '\u{FE0E}' | '\u{FE0F}') {
        i += 1;
    }
    if i < chars.len() && is_modifier(chars[i]) {
        i += 1;
    }
    while i + 1 < chars.len() && chars[i] == '\u{200D}' {
        i += 2;
        if i < chars.len() && matches!(chars[i], '\u{FE0E}' | '\u{FE0F}') {
            i += 1;
        }
        if i < chars.len() && is_modifier(chars[i]) {
            i += 1;
        }
    }
    Some(i)
}

fn is_modifier(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{FE20}'..='\u{FE2F}' | '\u{20D0}'..='\u{20FF}')
        || matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

fn unicode_words(chars: &[char]) -> Vec<String> {
    let mut words = Vec::new();
    let mut pos = 0;
    while pos < chars.len() {
        let end = match_alt1(chars, pos)
            .or_else(|| match_alt2(chars, pos))
            .or_else(|| match_alt3(chars, pos))
            .or_else(|| match_alt4(chars, pos))
            .or_else(|| match_ordinal(chars, pos, true))
            .or_else(|| match_ordinal(chars, pos, false))
            .or_else(|| {
                let mut i = pos;
                while i < chars.len() && is_digit_char(chars[i]) {
                    i += 1;
                }
                if i == pos { None } else { Some(i) }
            })
            .or_else(|| match_emoji(chars, pos));
        if let Some(end) = end
            && end > pos
        {
            words.push(chars[pos..end].iter().collect());
            pos = end;
        } else {
            pos += 1;
        }
    }
    words
}

fn camel_case(input: &str) -> String {
    let deburred = deburr(input);
    let chars: Vec<char> = deburred
        .chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}'))
        .collect();
    let mut out = String::new();
    for (index, word) in unicode_words(&chars).into_iter().enumerate() {
        let lower = word.to_lowercase();
        if index == 0 {
            out.push_str(&lower);
        } else {
            let mut chars = lower.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}


fn target_extension(target: &str, emit_types: bool) -> &'static str {
    match target {
        "react" => ".jsx",
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
        "solid" => ".jsx",
        "angular" if emit_types => ".ts",
        _ => "",
    }
}

fn output_stem(name: &str) -> String {
    let file_name = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    for suffix in [".lite.tsx", ".lite.ts", ".tsx", ".jsx", ".ts", ".js"] {
        if let Some(stem) = file_name.strip_suffix(suffix) {
            return stem.to_string();
        }
    }
    Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name)
        .to_string()
}

fn usage() -> String {
    format!(
        "mitosis-rs — translate Mitosis components to target languages\n\
         \n\
         Unofficial fork and port of Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis\n\
         \n\
         Usage:\n\
         \x20 mitosis-rs [OPTIONS] [FILE...]\n\
         \n\
         Options:\n\
         \x20 mitosis-rs-build [OPTIONS]  project build (see docs/BUILD.md)\n\
         \n\
         Options:\n\
         \x20 -t, --to <target>    target language: {}\n\
         \x20     --to=<target>    same\n\
         \x20     --emit-ir        print Mitosis IR as JSON\n\
         \x20     --from-ir <file> read Mitosis IR JSON instead of .lite.tsx source\n\
         \x20                      ('-' reads it from stdin)\n\
         \x20     --emit-types     write a <name>.d.ts prop-type sidecar next to the output\n\
         \x20                      (requires --out-dir and one of react, solid, vue, svelte,\n\
         \x20                      angular; standard mode only)\n\
         \x20     --out-dir <dir>  write one output file per input into <dir>\n\
         \x20     --list           list supported targets\n\
         \x20     --version        show version\n\
         \x20 -h, --help           show help\n\
         \n\
         Without a file or with '-' reads from stdin.\n\
         Without -t and without --emit-ir prints the debug outline.\n",
        TARGETS.join(", ")
    )
}

use std::sync::atomic::{AtomicBool, Ordering};

/// Compatibility mode: reproduces the original CLI byte-for-byte, including
/// its quirks (extra newline, exit 1 on usage errors).
/// Without this flag the cleaned-up behavior applies.
static COMPAT: AtomicBool = AtomicBool::new(false);

fn compat_mode() -> bool {
    COMPAT.load(Ordering::Relaxed)
}

struct Options {
    emit_ir: bool,
    from_ir: Option<String>,
    emit_types: bool,
    target: Option<String>,
    out_dir: Option<PathBuf>,
    inputs: Vec<String>,
    list: bool,
    help: bool,
    version: bool,
}

fn gen_options(target: &str, emit_types: bool) -> mitosis_rs_core::codegen::Options {
    if compat_mode() {
        mitosis_rs_core::codegen::Options::COMPAT
    } else {
        mitosis_rs_core::codegen::Options::MODERN.with_types(
            emit_types && mitosis_rs_core::codegen::types_inline_in_target(target),
        )
    }
}

fn build_component(source: &str) -> Result<serde_json::Value, String> {
    if compat_mode() {
        mitosis_rs_core::build_compat(source)
    } else {
        mitosis_rs_core::build(source)
    }
}

/// Produce the IR tree for one input: either parse source text or deserialise IR.
/// Both paths feed the exact same `codegen::generate` call.
fn input_component(source: &Source, from_ir: bool) -> Result<serde_json::Value, String> {
    if from_ir {
        let component = mitosis_rs_core::from_ir(&source.text)?;
        serde_json::to_value(&component).map_err(|e| format!("invalid IR: {e}"))
    } else {
        build_component(&source.text).map_err(|e| format!("builder: {e}"))
    }
}

fn usage_error(msg: &str) -> ! {
    eprintln!("{msg}");
    // Unix convention: 2 = usage error, 1 = processing error.
    // The original uses 1 for both; compatibility mode reproduces that.
    std::process::exit(if compat_mode() { 1 } else { 2 });
}

fn parse_args(args: &[String]) -> Options {
    let mut opts = Options {
        emit_ir: false,
        from_ir: None,
        emit_types: false,
        target: None,
        out_dir: None,
        inputs: Vec::new(),
        list: false,
        help: false,
        version: false,
    };

    // Check upfront so usage_error() already responds in the right mode.
    if args.iter().any(|a| a == "--compat") {
        COMPAT.store(true, Ordering::Relaxed);
    }

    let mut i = 0;
    let mut positional_only = false;
    while i < args.len() {
        let a = args[i].as_str();
        if positional_only {
            opts.inputs.push(a.to_string());
            i += 1;
            continue;
        }
        match a {
            "--compat" => {}
            "--" => positional_only = true,
            "-h" | "--help" => opts.help = true,
            "--version" | "-V" => opts.version = true,
            "--list" => opts.list = true,
            "--emit-ir" => opts.emit_ir = true,
            "--from-ir" => {
                i += 1;
                match args.get(i) {
                    Some(value) if value.is_empty() => {
                        usage_error("missing value for --from-ir")
                    }
                    // Do not consume another option as a path; dash-prefixed file
                    // names remain expressible as `--from-ir=<file>`.
                    Some(value) if value.starts_with('-') && value != "-" => {
                        usage_error(&format!(
                            "missing value for --from-ir (got option {value}); use --from-ir=<file> for a file name starting with '-'"
                        ))
                    }
                    Some(value) => opts.from_ir = Some(value.clone()),
                    None => usage_error("missing value for --from-ir"),
                }
            }
            "--emit-types" => opts.emit_types = true,
            "-t" | "--to" => {
                i += 1;
                match args.get(i) {
                    Some(t) => opts.target = Some(t.clone()),
                    None => usage_error(&format!("missing target for {a}")),
                }
            }
            "--out-dir" => {
                i += 1;
                match args.get(i) {
                    Some(d) if !d.is_empty() => opts.out_dir = Some(PathBuf::from(d)),
                    _ => usage_error("missing value for --out-dir"),
                }
            }
            "-" => opts.inputs.push("-".to_string()),
            s if s.starts_with("--to=") => {
                opts.target = Some(s[5..].to_string());
            }
            s if s.starts_with("-t=") => {
                opts.target = Some(s[3..].to_string());
            }
            s if s.starts_with("--out-dir=") => {
                let value = &s[10..];
                if value.is_empty() {
                    usage_error("missing value for --out-dir");
                }
                opts.out_dir = Some(PathBuf::from(value));
            }
            s if s.starts_with("--from-ir=") => {
                let value = &s[10..];
                if value.is_empty() {
                    usage_error("missing value for --from-ir");
                }
                opts.from_ir = Some(value.to_string());
            }
            s if s.starts_with('-') => {
                usage_error(&format!("unknown option: {s}"));
            }
            s => opts.inputs.push(s.to_string()),
        }
        i += 1;
    }

    opts
}

struct Source {
    text: String,
    name: String,
}


fn read_source(input: &str) -> std::io::Result<String> {
    std::fs::read_to_string(input).or_else(|err| {
        // WASI preview1 has no meaningful CWD; with `--volume $PWD:/w`
        // a relative path lives under /w. Native paths are left untouched.
        let path = Path::new(input);
        if path.is_relative() {
            let mounted = Path::new("/w").join(path);
            if mounted.is_file() {
                return std::fs::read_to_string(mounted);
            }
        }
        Err(err)
    })
}

fn load_sources(inputs: &[String]) -> Vec<Source> {
    if inputs.is_empty() {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .unwrap_or_else(|e| {
                eprintln!("cannot read stdin: {e}");
                std::process::exit(1);
            });
        return vec![Source {
            text: buf,
            name: "component.lite.tsx".to_string(),
        }];
    }

    let mut stdin_cache: Option<String> = None;
    let mut sources = Vec::with_capacity(inputs.len());
    for input in inputs {
        if input == "-" {
            if stdin_cache.is_none() {
                let mut buf = String::new();
                std::io::stdin()
                    .read_to_string(&mut buf)
                    .unwrap_or_else(|e| {
                        eprintln!("cannot read stdin: {e}");
                        std::process::exit(1);
                    });
                stdin_cache = Some(buf);
            }
            sources.push(Source {
                text: stdin_cache.clone().unwrap_or_default(),
                name: "component.lite.tsx".to_string(),
            });
        } else {
            let text = read_source(input).unwrap_or_else(|e| {
                eprintln!("cannot read {input}: {e}");
                std::process::exit(1);
            });
            sources.push(Source {
                text,
                name: input.clone(),
            });
        }
    }
    sources
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = parse_args(&args);

    if opts.help {
        print!("{}", usage());
        return;
    }
    if opts.version {
        println!("mitosis-rs {}", env!("CARGO_PKG_VERSION"));
        println!("Unofficial fork and port of Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis");
        return;
    }
    if opts.list {
        for target in TARGETS {
            println!("{target}");
        }
        return;
    }

    if opts.from_ir.is_some() {
        if opts.emit_ir {
            usage_error("--emit-ir and --from-ir cannot be combined");
        }
        if !opts.inputs.is_empty() {
            usage_error("--from-ir cannot be combined with input files");
        }
    }

    if opts.emit_types {
        // Types are a separate artifact: compatibility output is byte-identical and
        // carries no types, so the flag is refused there instead of being ignored.
        if compat_mode() {
            usage_error(
                "--emit-types is not available with --compat: compatibility output is byte-identical and carries no types",
            );
        }
        if opts.out_dir.is_none() {
            usage_error("--emit-types writes sidecar files; pass --out-dir <dir>");
        }
        if opts.emit_ir {
            usage_error("--emit-types and --emit-ir cannot be combined");
        }
        match opts.target.as_deref() {
            Some(raw) => {
                let to = camel_case(raw);
                if !mitosis_rs_core::codegen::supports_type_sidecar(&to) {
                    usage_error(&format!(
                        "--emit-types is not implemented for target {raw} (supported: react, solid, vue, svelte, angular)"
                    ));
                }
            }
            None => usage_error("--emit-types requires -t <target>"),
        }
    }

    let target = opts.target.as_deref().map(|raw| {
        let to = camel_case(raw);
        if TARGETS.contains(&to.as_str()) {
            return to;
        }
        if ORIGINAL_TARGETS.contains(&to.as_str()) {
            usage_error(&format!(
                "unknown target: {raw} (known: {})",
                TARGETS.join(", ")
            ));
        }
        // Unknown target. Compatibility mode reproduces the original wording and
        // exit code (1); in standard mode it is a usage error (2).
        if compat_mode() {
            eprintln!("no matching output target for \"{to}\"");
            std::process::exit(1);
        }
        usage_error(&format!(
            "unknown target: {raw} (known: {})",
            TARGETS.join(", ")
        ));
    });

    let from_ir = opts.from_ir.is_some();
    if from_ir && target.is_none() {
        usage_error("--from-ir requires -t <target>");
    }

    let sources = match &opts.from_ir {
        Some(input) => load_sources(std::slice::from_ref(input)),
        None => load_sources(&opts.inputs),
    };

    if opts.emit_ir {
        for source in &sources {
            match build_component(&source.text) {
                Ok(mut component) => {
                    // Compatibility mode keeps the original golden shape byte-identical.
                    if !compat_mode() {
                        mitosis_rs_core::stamp_version(&mut component);
                    }
                    let rendered = match serde_json::to_string_pretty(&component) {
                        Ok(text) => text,
                        Err(e) => {
                            eprintln!("IR not serializable: {e}");
                            std::process::exit(1);
                        }
                    };
                    println!("{rendered}");
                }
                Err(e) => {
                    eprintln!("builder: {e}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }

    match target {
        Some(t) => {
            if let Some(out_dir) = &opts.out_dir {
                std::fs::create_dir_all(out_dir).unwrap_or_else(|e| {
                    eprintln!("cannot create {}: {e}", out_dir.display());
                    std::process::exit(1);
                });
                for source in &sources {
                    let component = match input_component(source, from_ir) {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    };
                    let code = match mitosis_rs_core::codegen::generate(&t, &component, &source.name, gen_options(&t, opts.emit_types)) {
                        Ok(code) => code,
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    };
                    let out_path = out_dir.join(format!(
                        "{}{}",
                        output_stem(&source.name),
                        target_extension(&t, opts.emit_types)
                    ));
                    std::fs::write(&out_path, code).unwrap_or_else(|e| {
                        eprintln!("cannot write {}: {e}", out_path.display());
                        std::process::exit(1);
                    });
                    if opts.emit_types {
                        let declaration = match mitosis_rs_core::codegen::generate_types(
                            &t,
                            &component,
                            &source.name,
                        ) {
                            Ok(declaration) => declaration,
                            Err(e) => {
                                eprintln!("{e}");
                                std::process::exit(1);
                            }
                        };
                        let type_path =
                            out_dir.join(format!("{}.d.ts", output_stem(&source.name)));
                        std::fs::write(&type_path, declaration).unwrap_or_else(|e| {
                            eprintln!("cannot write {}: {e}", type_path.display());
                            std::process::exit(1);
                        });
                    }
                }
            } else {
                for source in &sources {
                    let component = match input_component(source, from_ir) {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    };
                    match mitosis_rs_core::codegen::generate(&t, &component, &source.name, gen_options(&t, false)) {
                        // The original CLI always appends exactly one newline when writing
                        // to stdout (its `print`), in addition to the generator's newline.
                        // A byte-exact replacement must reproduce that — otherwise every single
                        // comparison differs (measured: 74 of 75 gate cases failed on exactly one byte).
                        Ok(code) if compat_mode() => {
                            // Original appends exactly one newline when writing to stdout.
                            println!("{code}")
                        }
                        Ok(code) => {
                            // Cleaned up: exactly one trailing newline, no blank line.
                            println!("{}", code.trim_end_matches('\n'))
                        }
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
        None => {
            for source in &sources {
                print!("{}", mitosis_rs_core::parse::outline(&source.text, &source.name));
            }
        }
    }
}
