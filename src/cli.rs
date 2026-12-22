//! CLI: Argumente, stdin, Dateien. Gehört Lane D.
//!
//! Die Naht zu den anderen Modulen ist bewusst klein:
//!   crate::builder::build(&source) -> Result<serde_json::Value, String>
//!   crate::codegen::generate(target, &component, path) -> Result<String, String>
//!
//! Aufrufe:
//!   mitosis-rs <datei>                 Debug-Outline (M0)
//!   cat x.lite.tsx | mitosis-rs        dito, aus stdin
//!   mitosis-rs --emit-ir <datei>       Mitosis-IR als JSON
//!   mitosis-rs -t react <datei>        Zielcode nach stdout
//!   mitosis-rs -t react --out-dir out a.lite.tsx b.lite.tsx
use std::io::Read;
use std::path::{Path, PathBuf};

const TARGETS: &[&str] = &["react", "svelte", "vue", "html", "solid"];

fn target_extension(target: &str) -> &'static str {
    match target {
        "react" => ".jsx",
        "svelte" => ".svelte",
        "vue" => ".vue",
        "html" => ".html",
        "solid" => ".jsx",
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
        "mitosis-rs — Mitosis-Komponenten nach Zielsprachen übersetzen\n\
         \n\
         Usage:\n\
         \x20 mitosis-rs [OPTIONS] [FILE...]\n\
         \n\
         Options:\n\
         \x20 -t, --to <target>    Zielsprache: {}\n\
         \x20     --to=<target>    dito\n\
         \x20     --emit-ir        Mitosis-IR als JSON ausgeben\n\
         \x20     --out-dir <dir>  Ausgabedatei pro Eingabe in <dir> schreiben\n\
         \x20     --list           Unterstützte Ziele auflisten\n\
         \x20     --version        Version anzeigen\n\
         \x20 -h, --help           Hilfe anzeigen\n\
         \n\
         Ohne Datei oder mit '-' wird von stdin gelesen.\n\
         Ohne -t und ohne --emit-ir wird die Debug-Outline ausgegeben.\n",
        TARGETS.join(", ")
    )
}

struct Options {
    emit_ir: bool,
    target: Option<String>,
    out_dir: Option<PathBuf>,
    inputs: Vec<String>,
    list: bool,
    help: bool,
    version: bool,
}

fn usage_error(msg: &str) -> ! {
    eprintln!("{msg}");
    // Das Original benutzt für Aufruffehler ebenfalls 1, nicht die bei CLI-Tools übliche 2.
    // Ein byte-genauer Ersatz muss auch die Fehlerfälle gleich beantworten.
    std::process::exit(1);
}

fn parse_args(args: &[String]) -> Options {
    let mut opts = Options {
        emit_ir: false,
        target: None,
        out_dir: None,
        inputs: Vec::new(),
        list: false,
        help: false,
        version: false,
    };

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
            "--" => positional_only = true,
            "-h" | "--help" => opts.help = true,
            "--version" | "-V" => opts.version = true,
            "--list" => opts.list = true,
            "--emit-ir" => opts.emit_ir = true,
            "-t" | "--to" => {
                i += 1;
                match args.get(i) {
                    Some(t) if !t.is_empty() => opts.target = Some(t.clone()),
                    _ => usage_error(&format!("fehlendes Ziel für {a}")),
                }
            }
            "--out-dir" => {
                i += 1;
                match args.get(i) {
                    Some(d) if !d.is_empty() => opts.out_dir = Some(PathBuf::from(d)),
                    _ => usage_error("fehlender Wert für --out-dir"),
                }
            }
            "-" => opts.inputs.push("-".to_string()),
            s if s.starts_with("--to=") => {
                let value = &s[5..];
                if value.is_empty() {
                    usage_error("fehlendes Ziel für --to");
                }
                opts.target = Some(value.to_string());
            }
            s if s.starts_with("-t=") => {
                let value = &s[3..];
                if value.is_empty() {
                    usage_error("fehlendes Ziel für -t");
                }
                opts.target = Some(value.to_string());
            }
            s if s.starts_with("--out-dir=") => {
                let value = &s[10..];
                if value.is_empty() {
                    usage_error("fehlender Wert für --out-dir");
                }
                opts.out_dir = Some(PathBuf::from(value));
            }
            s if s.starts_with('-') => {
                usage_error(&format!("unbekannte Option: {s}"));
            }
            s => opts.inputs.push(s.to_string()),
        }
        i += 1;
    }

    if let Some(t) = &opts.target
        && !TARGETS.contains(&t.as_str())
    {
        usage_error(&format!(
            "unbekanntes Ziel: {t} (bekannt: {})",
            TARGETS.join(", ")
        ));
    }

    opts
}

struct Source {
    text: String,
    name: String,
}

fn load_sources(inputs: &[String]) -> Vec<Source> {
    if inputs.is_empty() {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .unwrap_or_else(|e| {
                eprintln!("kann stdin nicht lesen: {e}");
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
                        eprintln!("kann stdin nicht lesen: {e}");
                        std::process::exit(1);
                    });
                stdin_cache = Some(buf);
            }
            sources.push(Source {
                text: stdin_cache.clone().unwrap_or_default(),
                name: "component.lite.tsx".to_string(),
            });
        } else {
            let text = std::fs::read_to_string(input).unwrap_or_else(|e| {
                eprintln!("kann {input} nicht lesen: {e}");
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
        return;
    }
    if opts.list {
        for target in TARGETS {
            println!("{target}");
        }
        return;
    }

    let sources = load_sources(&opts.inputs);

    if opts.emit_ir {
        for source in &sources {
            match crate::builder::build(&source.text) {
                Ok(component) => {
                    let rendered = match serde_json::to_string_pretty(&component) {
                        Ok(text) => text,
                        Err(e) => {
                            eprintln!("IR nicht serialisierbar: {e}");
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

    match opts.target {
        Some(t) => {
            if let Some(out_dir) = &opts.out_dir {
                std::fs::create_dir_all(out_dir).unwrap_or_else(|e| {
                    eprintln!("kann {} nicht anlegen: {e}", out_dir.display());
                    std::process::exit(1);
                });
                for source in &sources {
                    let component = match crate::builder::build(&source.text) {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("builder: {e}");
                            std::process::exit(1);
                        }
                    };
                    let code = match crate::codegen::generate(&t, &component, &source.name) {
                        Ok(code) => code,
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    };
                    let out_path = out_dir.join(format!(
                        "{}{}",
                        output_stem(&source.name),
                        target_extension(&t)
                    ));
                    std::fs::write(&out_path, code).unwrap_or_else(|e| {
                        eprintln!("kann {} nicht schreiben: {e}", out_path.display());
                        std::process::exit(1);
                    });
                }
            } else {
                for source in &sources {
                    let component = match crate::builder::build(&source.text) {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("builder: {e}");
                            std::process::exit(1);
                        }
                    };
                    match crate::codegen::generate(&t, &component, &source.name) {
                        // Die Original-CLI hängt beim Schreiben nach stdout immer genau ein Newline
                        // an (ihr `print`), zusätzlich zum Newline des Generators. Ein byte-genauer
                        // Ersatz muss das nachbilden — sonst weicht jeder einzelne Vergleich ab
                        // (gemessen: 74 von 75 Gate-Fällen scheiterten an genau einem Byte).
                        Ok(code) => println!("{code}"),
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
                print!("{}", crate::parse::outline(&source.text, &source.name));
            }
        }
    }
}
