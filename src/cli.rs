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
use std::io::Read;

fn read_source(path: &Option<String>) -> (String, String) {
    match path {
        Some(p) => (
            std::fs::read_to_string(p).unwrap_or_else(|e| {
                eprintln!("kann {p} nicht lesen: {e}");
                std::process::exit(1);
            }),
            p.clone(),
        ),
        None => {
            let mut buf = String::new();
            std::io::stdin().read_to_string(&mut buf).expect("stdin");
            (buf, "component.lite.tsx".to_string())
        }
    }
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut emit_ir = false;
    let mut target: Option<String> = None;
    let mut path: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        match a.as_str() {
            "--emit-ir" => emit_ir = true,
            "-t" | "--to" => {
                i += 1;
                target = args.get(i).cloned();
            }
            "-" => {}
            s if s.starts_with("--to=") => target = Some(s[5..].to_string()),
            s if s.starts_with('-') => {
                eprintln!("unbekannte Option: {s}");
                std::process::exit(2);
            }
            s => path = Some(s.to_string()),
        }
        i += 1;
    }

    let (source, name) = read_source(&path);

    if emit_ir {
        match crate::builder::build(&source) {
            Ok(component) => {
                println!("{}", serde_json::to_string_pretty(&component).unwrap());
            }
            Err(e) => {
                eprintln!("builder: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    match target {
        Some(t) => {
            let component = match crate::builder::build(&source) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("builder: {e}");
                    std::process::exit(1);
                }
            };
            match crate::codegen::generate(&t, &component, &name) {
                Ok(code) => print!("{code}"),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        None => print!("{}", crate::parse::outline(&source, &name)),
    }
}
