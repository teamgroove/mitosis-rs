//! Project build: multiple components, multiple targets, one call.
//!
//! The layout is measured against the original:
//!   <dest>/<target>/<relative-source-path-with-target-extension>
//! e.g. `dist/react/src/nested/gamma.jsx` for `src/nested/gamma.lite.tsx`.
//!
//! Known limitation: the original also transpiles non-Mitosis JS/TS files
//! with esbuild. We have no JS bundler and skip such files; they are listed
//! as a warning at the end.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

impl OneOrMany {
    fn into_vec(self) -> Vec<String> {
        match self {
            OneOrMany::One(value) => vec![value],
            OneOrMany::Many(values) => values,
        }
    }
}

fn default_files() -> OneOrMany {
    // Beide Endungen, die das Original als Komponente kennt (siehe
    // `is_component_path`); der `glob`-Crate kennt keine `{a,b}`-Muster.
    OneOrMany::Many(vec!["**/*.lite.tsx".to_string(), "**/*.lite.jsx".to_string()])
}

fn default_dest() -> String {
    "dist".to_string()
}

#[derive(Debug, Deserialize)]
struct Config {
    #[serde(default = "default_files")]
    files: OneOrMany,
    #[serde(default)]
    targets: Vec<String>,
    #[serde(default = "default_dest", alias = "outDir", alias = "out_dir")]
    dest: String,
    #[serde(default)]
    exclude: Option<OneOrMany>,
    #[serde(default)]
    options: Option<Value>,
    /// Write a `<name>.d.ts` prop-type sidecar next to every component a target emits
    /// that supports one (react, solid, vue, svelte, angular). A per-target
    /// `options.<target>.types` request works too and is exact: asking a target that
    /// cannot emit one is an error.
    #[serde(default)]
    types: bool,
}

struct BuildArgs {
    config: Option<String>,
    out_dir: Option<String>,
    targets: Option<Vec<String>>,
    exclude_targets: Vec<String>,
    dry_run: bool,
    help: bool,
}

fn build_usage() -> &'static str {
    "mitosis-rs-build — project build for Mitosis components\n\
     \n\
     Usage:\n\
     \x20 mitosis-rs-build [OPTIONS]\n\
     \n\
     \n\
     Unofficial fork and port of Mitosis (BuilderIO/mitosis) — https://github.com/BuilderIO/mitosis\n\
     \n\
     Options:\n\
     \x20 -c, --config <file>     config file (default: mitosis.config.json)\n\
     \x20     --out-dir <dir>       output directory (overrides dest)\n\
     \x20     --targets <a,b>       targets (overrides targets)\n\
     \x20     --exclude-targets <a,b>  exclude targets\n\
     \x20     --dry-run             only print what would be written\n\
     \x20 -h, --help              show help\n"
}

fn parse_build_args(args: &[String]) -> Result<BuildArgs, String> {
    let mut parsed = BuildArgs {
        config: None,
        out_dir: None,
        targets: None,
        exclude_targets: Vec::new(),
        dry_run: false,
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => parsed.help = true,
            "--dry-run" => parsed.dry_run = true,
            "-c" | "--config" => {
                i += 1;
                match args.get(i) {
                    Some(value) if !value.is_empty() => parsed.config = Some(value.clone()),
                    _ => return Err(format!("missing value for {arg}")),
                }
            }
            "--out-dir" => {
                i += 1;
                match args.get(i) {
                    Some(value) if !value.is_empty() => parsed.out_dir = Some(value.clone()),
                    _ => return Err("missing value for --out-dir".to_string()),
                }
            }
            "--targets" => {
                i += 1;
                match args.get(i) {
                    Some(value) if !value.is_empty() => {
                        parsed.targets = Some(split_list(value));
                    }
                    _ => return Err("missing value for --targets".to_string()),
                }
            }
            "--exclude-targets" => {
                i += 1;
                match args.get(i) {
                    Some(value) if !value.is_empty() => {
                        parsed.exclude_targets = split_list(value);
                    }
                    _ => return Err("missing value for --exclude-targets".to_string()),
                }
            }
            value if value.starts_with("--config=") => {
                let value = &value["--config=".len()..];
                if value.is_empty() {
                    return Err("missing value for --config".to_string());
                }
                parsed.config = Some(value.to_string());
            }
            value if value.starts_with("--out-dir=") => {
                let value = &value["--out-dir=".len()..];
                if value.is_empty() {
                    return Err("missing value for --out-dir".to_string());
                }
                parsed.out_dir = Some(value.to_string());
            }
            value if value.starts_with("--targets=") => {
                let value = &value["--targets=".len()..];
                if value.is_empty() {
                    return Err("missing value for --targets".to_string());
                }
                parsed.targets = Some(split_list(value));
            }
            value if value.starts_with("--exclude-targets=") => {
                let value = &value["--exclude-targets=".len()..];
                if value.is_empty() {
                    return Err("missing value for --exclude-targets".to_string());
                }
                parsed.exclude_targets = split_list(value);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => return Err(format!("unexpected argument: {value}")),
        }
        i += 1;
    }

    Ok(parsed)
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn is_js_config(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("js" | "ts" | "mjs" | "cjs")
    )
}

fn resolve_config(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(raw) = explicit {
        let path = PathBuf::from(raw);
        if is_js_config(&path) {
            let json_name = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(|stem| format!("{stem}.json"))
                .unwrap_or_else(|| "mitosis.config.json".to_string());
            return Err(format!(
                "{} is a JavaScript configuration; mitosis-rs does not execute JavaScript. Please create the JSON variant {} with the same fields (files, targets, dest).",
                path.display(),
                json_name
            ));
        }
        if !path.is_file() {
            return Err(format!(
                "config file not found: {}",
                path.display()
            ));
        }
        return Ok(path);
    }

    let cwd = std::env::current_dir().map_err(|e| format!("cannot determine cwd: {e}"))?;
    let json = cwd.join("mitosis.config.json");
    if json.is_file() {
        return Ok(json);
    }
    for ext in ["js", "ts", "mjs", "cjs"] {
        let candidate = cwd.join(format!("mitosis.config.{ext}"));
        if candidate.is_file() {
            return Err(format!(
                "mitosis.config.{ext} found, but mitosis-rs cannot execute JavaScript configurations. Please create the JSON variant mitosis.config.json with the same fields (files, targets, dest)."
            ));
        }
    }
    Err(
        "no configuration found: mitosis.config.json is missing (or pass --config <file>)"
            .to_string(),
    )
}

fn normalize_targets(raw: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for target in raw {
        let target = target.trim().to_string();
        if target.is_empty() {
            continue;
        }
        if seen.insert(target.clone()) {
            out.push(target);
        }
    }
    out
}

fn target_is_typescript(options: &Option<Value>, target: &str) -> bool {
    options
        .as_ref()
        .and_then(|options| options.get(target))
        .and_then(|target_options| target_options.get("typescript"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Whether the config explicitly asks this target for a `.d.ts` sidecar.
fn target_wants_types(options: &Option<Value>, target: &str) -> bool {
    options
        .as_ref()
        .and_then(|options| options.get(target))
        .and_then(|target_options| target_options.get("types"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn is_non_component_js_ts(rel: &str) -> bool {
    rel.ends_with(".js")
        || rel.ends_with(".ts")
        || rel.ends_with(".jsx")
        || rel.ends_with(".tsx")
        || rel.ends_with(".mjs")
        || rel.ends_with(".cjs")
}

fn normalize_pattern(pattern: &str) -> String {
    pattern
        .replace('\\', "/")
        .trim_start_matches("./")
        .to_string()
}

fn glob_match(pattern: &str, path: &str) -> bool {
    let normalized = normalize_pattern(pattern);
    let pattern_segments: Vec<&str> = normalized
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect();
    let path_segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect();
    match_segments(&pattern_segments, &path_segments)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    if pattern.is_empty() {
        return path.is_empty();
    }
    if pattern[0] == "**" {
        if match_segments(&pattern[1..], path) {
            return true;
        }
        return !path.is_empty() && match_segments(pattern, &path[1..]);
    }
    if path.is_empty() {
        return false;
    }
    segment_match(pattern[0], path[0]) && match_segments(&pattern[1..], &path[1..])
}

fn segment_match(pattern: &str, text: &str) -> bool {
    let pattern_chars: Vec<char> = pattern.chars().collect();
    let text_chars: Vec<char> = text.chars().collect();
    segment_match_chars(&pattern_chars, &text_chars)
}

fn segment_match_chars(pattern: &[char], text: &[char]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        '*' => {
            segment_match_chars(&pattern[1..], text)
                || (!text.is_empty() && segment_match_chars(pattern, &text[1..]))
        }
        '?' => !text.is_empty() && segment_match_chars(&pattern[1..], &text[1..]),
        c => !text.is_empty() && text[0] == c && segment_match_chars(&pattern[1..], &text[1..]),
    }
}

fn matches_any(path: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| glob_match(pattern, path))
}

/// Extensions treated as imported stylesheets. The emitted module keeps the
/// import specifier, so the file has to exist in the output tree; package and
/// absolute specifiers are the consumer bundler's business and are never
/// returned by `source_relative_imports` anyway.
const STYLESHEET_EXTENSIONS: &[&str] = &["css", "scss", "sass", "less", "styl", "stylus"];

/// Drops a bundler query or fragment (`./q.css?inline`, `./q.css#x`). Only the
/// part before it names a file on disk; the emitted module keeps the full
/// specifier, which is why copying resolves against this prefix.
fn strip_specifier_query(spec: &str) -> &str {
    spec.split(['?', '#']).next().unwrap_or(spec)
}

fn is_stylesheet_import(spec: &str) -> bool {
    Path::new(strip_specifier_query(spec))
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            STYLESHEET_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// Resolves a relative import specifier against the importing file's directory.
///
/// Returns `None` when the specifier climbs above the project root; such an
/// import cannot be copied from inside the project.
fn resolve_relative_import_path(importer: &str, spec: &str) -> Option<String> {
    let mut parts: Vec<&str> = importer.split('/').collect();
    parts.pop(); // importer file name
    for segment in spec.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

/// Registers queried stylesheet imports (`./q.css?inline`, `./q.css#x`) under
/// the verbatim specifier path the dependency graph looks for.
///
/// `dependency_order` resolves relative specifiers as written, so such an
/// import would abort as a missing import although the file behind it exists.
/// Adding the verbatim path to the known file set makes resolution succeed; it
/// is never a selected source, so no dependency edge is created. Only imports
/// whose query/fragment-free path exists are registered — a genuinely missing
/// stylesheet still fails, and non-stylesheet imports are untouched.
fn register_queried_stylesheet_paths(
    sources: &[(String, String)],
    all_files: &mut HashSet<String>,
    root: &Path,
) {
    for (rel, source) in sources {
        for spec in mitosis_rs_core::project::source_relative_imports(source, rel) {
            let stripped = strip_specifier_query(&spec);
            if stripped == spec || !is_stylesheet_import(&spec) {
                continue;
            }
            let Some(stripped_rel) = resolve_relative_import_path(rel, stripped) else {
                continue;
            };
            if !root.join(&stripped_rel).is_file() {
                continue;
            }
            all_files.insert(format!("{stripped_rel}{}", &spec[stripped.len()..]));
        }
    }
}

/// Copies imported stylesheets into every target's output tree, once per
/// output path.
struct StylesheetCopies<'a> {
    root: &'a Path,
    out_root: &'a Path,
    /// `<target>/<output path>` keys already handled in this build.
    copied: HashSet<String>,
    dry_run: bool,
}

impl StylesheetCopies<'_> {
    /// Copies a relative stylesheet import, preserving the relative path the
    /// unchanged emitted import specifier points to.
    ///
    /// Queries and fragments (`./q.css?inline`) are stripped for the file lookup
    /// only: the emitted specifier keeps them, the copy lands at the path the
    /// bundler reads.
    ///
    /// Deduplication is per `<target>/<output path>`, so two importers importing
    /// the same stylesheet share one copy per output tree — including the same
    /// file reached through different specifiers (`./styles/base.css` vs
    /// `../styles/base.css`, or `./q.css` vs `./q.css?inline`).
    fn copy_for_component(
        &mut self,
        rel: &str,
        source: &str,
        targets: &[String],
        failures: &mut Vec<String>,
    ) {
        for spec in mitosis_rs_core::project::source_relative_imports(source, rel) {
            if !is_stylesheet_import(&spec) {
                continue;
            }
            let spec_path = strip_specifier_query(&spec);
            let Some(output_rel) = resolve_relative_import_path(rel, spec_path) else {
                failures.push(format!(
                    "{rel}: stylesheet import {spec} points outside the project root"
                ));
                continue;
            };
            let source_path = self.root.join(&output_rel);
            if !source_path.is_file() {
                failures.push(format!(
                    "{rel}: imported stylesheet {spec} not found ({})",
                    source_path.display()
                ));
                continue;
            }
            for target in targets {
                if !self.copied.insert(format!("{target}/{output_rel}")) {
                    continue;
                }
                let output_path = self.out_root.join(target).join(&output_rel);
                if self.dry_run {
                    println!("{}", output_path.display());
                    continue;
                }
                if let Some(parent) = output_path.parent()
                    && let Err(e) = fs::create_dir_all(parent)
                {
                    failures.push(format!(
                        "{}: cannot create directory: {e}",
                        output_path.display()
                    ));
                    continue;
                }
                if let Err(e) = fs::copy(&source_path, &output_path) {
                    failures.push(format!(
                        "{}: cannot copy stylesheet {spec}: {e}",
                        output_path.display()
                    ));
                }
            }
        }
    }
}

fn walk_files(
    dir: &Path,
    root: &Path,
    out_root: &Path,
    files: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if name_str.starts_with('.')
                || name_str == "node_modules"
                || name_str == "target"
                || path == out_root
            {
                continue;
            }
            walk_files(&path, root, out_root, files);
        } else if path.is_file()
            && !name_str.starts_with('.')
            && let Ok(rel) = path.strip_prefix(root)
        {
            files.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn execute(args: BuildArgs) -> Result<bool, String> {
    let config_path = resolve_config(args.config.as_deref())?;
    let config_text = fs::read_to_string(&config_path)
        .map_err(|e| format!("cannot read {}: {e}", config_path.display()))?;
    let config: Config = serde_json::from_str(&config_text)
        .map_err(|e| format!("{} is not valid JSON: {e}", config_path.display()))?;

    let patterns: Vec<String> = {
        let patterns = config.files.into_vec();
        if patterns.is_empty() {
            vec![
                "**/*.lite.tsx".to_string(),
                "**/*.lite.jsx".to_string(),
            ]
        } else {
            patterns
        }
    };
    let excludes = config
        .exclude
        .map(OneOrMany::into_vec)
        .unwrap_or_default();

    let mut targets = normalize_targets(match args.targets {
        Some(targets) => targets,
        None => config.targets,
    });
    if !args.exclude_targets.is_empty() {
        let excluded: HashSet<String> = args.exclude_targets.into_iter().collect();
        targets.retain(|target| !excluded.contains(target));
    }
    if targets.is_empty() {
        return Err("no targets configured (targets missing or empty)".to_string());
    }
    for target in &targets {
        // Angular is a first-class target for type emission (and components are
        // emitted as TypeScript classes); the legacy project target list predates it.
        if target != "angular" {
            mitosis_rs_core::project::validate_target(target)?;
        }
    }

    // Project root is the config file's directory, not the working directory:
    // `mitosis-rs-build --config path/to/config.json` must find the same files
    // and resolve `dest` relative to it — regardless of the invocation's cwd.
    let root = config_path
        .parent()
        .map(Path::to_path_buf)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let root = fs::canonicalize(&root).unwrap_or(root);
    let cwd = std::env::current_dir().map_err(|e| format!("cannot determine cwd: {e}"))?;
    let out_root = if let Some(out_dir) = args.out_dir {
        if out_dir.trim().is_empty() {
            return Err("output directory is empty".to_string());
        }
        let path = PathBuf::from(out_dir);
        if path.is_absolute() { path } else { cwd.join(path) }
    } else {
        if config.dest.trim().is_empty() {
            return Err("output directory is empty".to_string());
        }
        let path = PathBuf::from(&config.dest);
        if path.is_absolute() { path } else { root.join(path) }
    };

    let mut all_files = Vec::new();
    walk_files(&root, &root, &out_root, &mut all_files);
    let mut all_file_set: HashSet<String> = all_files.iter().cloned().collect();

    let mut components = Vec::new();
    let mut skipped_non_component = Vec::new();
    for rel in &all_files {
        if !matches_any(rel, &patterns) || matches_any(rel, &excludes) {
            continue;
        }
        if mitosis_rs_core::project::is_component_path(rel) {
            components.push(rel.clone());
        } else if is_non_component_js_ts(rel) {
            skipped_non_component.push(rel.clone());
        }
    }
    components.sort();
    components.dedup();
    // A glob that matches nothing is an error, not a success. Otherwise a call
    // from the wrong directory looks like a green build.
    if components.is_empty() {
        return Err(format!(
            "no components found: patterns {:?} match no files under {}",
            patterns,
            root.display()
        ));
    }
    skipped_non_component.sort();
    skipped_non_component.dedup();

    let component_set: HashSet<String> = components.iter().cloned().collect();
    let mut selected: Vec<String> = components
        .iter()
        .chain(skipped_non_component.iter())
        .cloned()
        .collect();
    selected.sort();
    selected.dedup();

    let mut sources = Vec::with_capacity(selected.len());
    for rel in &selected {
        let source_path = root.join(rel);
        let source = fs::read_to_string(&source_path)
            .map_err(|e| format!("{rel}: cannot read: {e}"))?;
        sources.push((rel.clone(), source));
    }
    // Query/fragment stylesheet imports are resolved for existence, not for the
    // graph: register the existing file under the verbatim specifier so
    // `dependency_order` does not report it as missing.
    register_queried_stylesheet_paths(&sources, &mut all_file_set, &root);
    let order =
        mitosis_rs_core::project::dependency_order(&sources, &all_file_set, &selected)?;
    let mut failures = Vec::new();
    let mut stylesheets = StylesheetCopies {
        root: &root,
        out_root: &out_root,
        copied: HashSet::new(),
        dry_run: args.dry_run,
    };
    for rel in &order {
        let source = sources
            .iter()
            .find(|(path, _)| path == rel)
            .map(|(_, source)| source.as_str())
            .ok_or_else(|| format!("{rel}: source missing"))?;
        if component_set.contains(rel) {
            let component = match mitosis_rs_core::build(source) {
                Ok(component) => component,
                Err(e) => {
                    failures.push(format!("{rel}: {e}"));
                    continue;
                }
            };

            for target in &targets {
                let typescript = target_is_typescript(&config.options, target);
                // Global `types: true` and an exact `options.<target>.types` mean the
                // same thing. A target that cannot emit a sidecar is reported for both,
                // never silently skipped.
                let wants_sidecar = config.types || target_wants_types(&config.options, target);
                if wants_sidecar && !mitosis_rs_core::codegen::supports_type_sidecar(target) {
                    failures.push(format!(
                        "{rel} ({target}): prop-type sidecars are not implemented for this target (supported: react, solid, vue, svelte, angular)"
                    ));
                    continue;
                }
                // A `.tsx` component shadows the `.d.ts` next to it, so when the output
                // is TypeScript the component must carry the props declaration itself.
                // Vue/Svelte/Angular carry their prop types inline whenever types are asked.
                let inline_types = wants_sidecar
                    && (typescript || mitosis_rs_core::codegen::types_inline_in_target(target));
                let options = mitosis_rs_core::codegen::Options::MODERN.with_types(inline_types);
                let code = match mitosis_rs_core::codegen::generate(target, &component, rel, options)
                {
                    Ok(code) => code,
                    Err(e) => {
                        failures.push(format!("{rel} ({target}): {e}"));
                        continue;
                    }
                };
                let mut output_rel =
                    mitosis_rs_core::project::replace_component_extension(rel, target, typescript);
                if target == "angular"
                    && let Some(stem) = output_rel.strip_suffix(".js")
                {
                    output_rel = format!("{stem}.ts");
                }
                let output_path = out_root.join(target).join(&output_rel);
                // Byte-equal to `mitosis-rs -t <target> <file>`: the CLI appends
                // exactly one newline when writing to stdout.
                // Byte-equal to the single invocation in the respective mode:
                // cleaned up = exactly one trailing newline, compatible = the original's extra one.
                let content = if std::env::var_os("MITOSIS_COMPAT").is_some() {
                    format!("{code}\n")
                } else {
                    format!("{}\n", code.trim_end_matches('\n'))
                };

                if args.dry_run {
                    println!("{}", output_path.display());
                    if wants_sidecar {
                        let sidecar = out_root
                            .join(target)
                            .join(mitosis_rs_core::codegen::type_sidecar_path(&output_rel));
                        println!("{}", sidecar.display());
                    }
                    continue;
                }
                if let Some(parent) = output_path.parent()
                    && let Err(e) = fs::create_dir_all(parent)
                {
                    failures.push(format!(
                        "{}: cannot create directory: {e}",
                        output_path.display()
                    ));
                    continue;
                }
                if let Err(e) = fs::write(&output_path, content) {
                    failures.push(format!("{}: {e}", output_path.display()));
                }

                // The prop-type sidecar is a separate artifact: it never changes the
                // emitted component, so compatibility output stays untouched.
                if wants_sidecar && mitosis_rs_core::codegen::supports_type_sidecar(target) {
                    match mitosis_rs_core::codegen::generate_types(target, &component, rel) {
                        Ok(declaration) => {
                            let sidecar = out_root
                                .join(target)
                                .join(mitosis_rs_core::codegen::type_sidecar_path(&output_rel));
                            if let Some(parent) = sidecar.parent()
                                && let Err(e) = fs::create_dir_all(parent)
                            {
                                failures.push(format!(
                                    "{}: cannot create directory: {e}",
                                    sidecar.display()
                                ));
                                continue;
                            }
                            if let Err(e) = fs::write(&sidecar, declaration) {
                                failures.push(format!("{}: {e}", sidecar.display()));
                            }
                        }
                        Err(e) => failures.push(format!("{rel} ({target}): {e}")),
                    }
                }
            }

            // The emitted module keeps `import "./card.css"`; the file must be
            // there next to it, once per target tree.
            stylesheets.copy_for_component(rel, source, &targets, &mut failures);
        } else {
            // Non-Mitosis JS/TS: through the same oxc chain as the parser (transpile.rs),
            // one file per target — like the original, which hands them to esbuild.
            for target in &targets {
                let code = match crate::transpile::transpile(source, rel, target) {
                    Ok(code) => code,
                    Err(e) => {
                        let hint = if mitosis_rs_core::project::is_near_miss_component(rel) {
                            " — not a Mitosis component (expected .lite.tsx or .lite.jsx); \
                             it was treated as a plain JS/TS file and its JSX does not parse"
                        } else {
                            ""
                        };
                        failures.push(format!("{rel} ({target}): {e}{hint}"));
                        continue;
                    }
                };
                let output_path = out_root.join(target).join(to_js_extension(rel));
                if args.dry_run {
                    println!("{}", output_path.display());
                    continue;
                }
                if let Some(parent) = output_path.parent()
                    && let Err(e) = fs::create_dir_all(parent)
                {
                    failures.push(format!(
                        "{}: cannot create directory: {e}",
                        output_path.display()
                    ));
                    continue;
                }
                if let Err(e) = fs::write(&output_path, code) {
                    failures.push(format!("{}: {e}", output_path.display()));
                }
            }

            // The transpiled module keeps its relative stylesheet imports; copy
            // them next to the emitted file, sharing component copies.
            stylesheets.copy_for_component(rel, source, &targets, &mut failures);
        }
    }

    if !failures.is_empty() {
        eprintln!(
            "Build failed: {} file(s) not translated:",
            failures.len()
        );
        for failure in &failures {
            eprintln!("  {failure}");
        }
        return Ok(false);
    }

    Ok(true)
}

/// `.ts`/`.tsx`/`.jsx` become `.js`; the extension determines the output file.
fn to_js_extension(rel: &str) -> String {
    let path = Path::new(rel);
    match path.extension().and_then(|e| e.to_str()) {
        Some("ts" | "tsx" | "jsx" | "js") => path.with_extension("js").to_string_lossy().into_owned(),
        _ => rel.to_string(),
    }
}

pub fn run(args: &[String]) -> i32 {
    let parsed = match parse_build_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    if parsed.help {
        print!("{}", build_usage());
        return 0;
    }
    match execute(parsed) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(message) => {
            eprintln!("{message}");
            1
        }
    }
}
