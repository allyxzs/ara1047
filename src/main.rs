use std::process::ExitCode;

use ara1047::core::{parse_filter, result_json, Filter};
use ara1047::grafico::grafico_svg;
use ara1047::web::serve;
use ara1047::VERSION;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        match args.get(i + 1).map(|s| s.as_str()) {
            Some("en" | "pt" | "es") => {
                args.drain(i..=i + 1);
            }
            _ => {
                eprintln!("invalid --lang, use en|pt|es");
                return ExitCode::from(2);
            }
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "--version" | "version" => println!("ara1047 {}", VERSION),
        "demo" => println!("{}", result_json(&Filter::default())),
        "map" | "mapear" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1047 map <file.json>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(path).map_err(|e| e.to_string())
                .and_then(|text| parse_filter(&text))
            {
                Ok(f) => println!("{}", result_json(&f)),
                Err(e) => {
                    eprintln!("error: {}", e);
                    return ExitCode::FAILURE;
                }
            }
        }
        "grafico" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Err(e) = std::fs::write(path, grafico_svg()) {
                eprintln!("error: {}", e);
                return ExitCode::FAILURE;
            }
            println!("wrote {}", path);
        }
        "serve" => {
            if let Err(e) = serve() {
                eprintln!("error: {}", e);
                return ExitCode::FAILURE;
            }
        }
        "help" => println!("Usage: ara1047 [--lang en|pt|es] <demo|map <file.json>|grafico [path]|serve|--version>"),
        _ => {
            println!("Usage: ara1047 [--lang en|pt|es] <demo|map <file.json>|grafico [path]|serve|--version>");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
