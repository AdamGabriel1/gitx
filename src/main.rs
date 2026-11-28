use std::env;
use std::process::ExitCode;

const AJUDA: &str = "uso: gitx <comando>

  status           branch e contagem de alterações
  log [n]          últimos n commits (padrão 10)
  branches         lista branches com data do último commit
  sync             fetch + pull somente fast-forward";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let resultado = match args.first().map(String::as_str) {
        Some("status") | None => gitx::mostrar_status(),
        Some("log") => {
            let n = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            gitx::mostrar_log(n)
        }
        Some("branches") => gitx::mostrar_branches(),
        Some("sync") => gitx::sincronizar(),
        Some("-h") | Some("--help") => {
            println!("{AJUDA}");
            return ExitCode::SUCCESS;
        }
        Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    };
    match resultado {
        Ok(texto) => {
            println!("{texto}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("gitx: {e}");
            ExitCode::FAILURE
        }
    }
}
