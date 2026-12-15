
//! ARA 576 — Rádio & TV (grade de programação local).
use std::process::ExitCode;

use ara576::exemplo::rodar_demo;
use ara576::grafico::grafico_svg;
use ara576::json::analisar_json;
use ara576::nucleo::{analisar, formatar, programas_de_json};
use ara576::web::servir;

const USO: &str = "ARA 576 — Rádio & TV (local e privado)
Uso:
  ara576 demo                          demonstração determinística offline
  ara576 analisar arquivo.json         grade/conflitos/audiência (exemplo/grade.json)
  ara576 grafico [arquivo.svg]         gráfico SVG (stdout se omitido)
  ara576 serve                         grade web em http://127.0.0.1:5760
  ara576 --version | --help";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "demo" => {
            println!("{}", rodar_demo());
            ExitCode::SUCCESS
        }
        "analisar" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("Erro: informe o arquivo JSON");
                return ExitCode::from(2);
            };
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|texto| analisar_json(&texto))
                .and_then(|v| programas_de_json(&v))
                .and_then(|(emissora, programas)| analisar(&emissora, programas));
            match resultado {
                Ok(r) => {
                    println!("{}", formatar(&r));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(caminho) => match std::fs::write(caminho, svg) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("Erro: {e}");
                        ExitCode::FAILURE
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        "serve" => match servir() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Erro: {e}");
                ExitCode::FAILURE
            }
        },
        "--version" | "-v" => {
            println!("ara576 {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "" | "--help" | "-h" => {
            println!("{USO}");
            ExitCode::SUCCESS
        }
        _ => {
            println!("{USO}");
            ExitCode::from(2)
        }
    }
}
