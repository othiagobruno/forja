//! Uso interno da CLI: `forja_player <projeto>` abre a janela; com `--plan arquivo --out pasta`, executa sem janela.
//! Sem projeto, abre o jogo que vai junto (app do Mac, pasta do Windows ou do Linux: forja_cli/src/desktop.rs).
// Windows: o jogo exportado abre so a janela, sem o terminal preto atras.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
/// Web: o navegador nao passa argumentos nem tem pasta de saida; abre o jogo que veio com a pagina.
#[cfg(target_arch = "wasm32")]
fn main() { forja_player::app(None).run(); }

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    forja_runtime::thrift::lean();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let project = args.first().filter(|a| !a.starts_with('-')).cloned();
    if let (Some(p), Some(plan), Some(out)) = (&project, opt("--plan"), opt("--out")) {
        let plan = std::fs::read_to_string(&plan).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()));
        let plan = plan.unwrap_or_else(|e| { eprintln!("invalid plan: {e}"); std::process::exit(2) });
        std::process::exit(if forja_runtime::auto::run(p.as_ref(), plan, out.as_ref()) { 0 } else { 1 });
    }
    forja_player::app(project).run();
}
