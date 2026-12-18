//! Assa a luz de uma cena pela linha de comando (peca 30), sem janela: `forja_assar <pasta do projeto> <cena>`.
//! Mostra o andamento e grava luz/<cena>/. O editor usa a mesma funcao (forja_runtime::bake::headless).
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (Some(root), Some(scene)) = (a.get(1), a.get(2)) else { eprintln!("uso: forja_assar <pasta do projeto> <cena>"); std::process::exit(2) };
    let root = std::fs::canonicalize(root).unwrap_or_else(|e| { eprintln!("{root}: {e}"); std::process::exit(2) });
    let (cancel, progress) = (AtomicBool::new(false), AtomicU64::new(0));
    let r = std::thread::scope(|s| {
        let job = s.spawn(|| forja_runtime::bake::headless(&root, scene, &cancel, &progress));
        while !job.is_finished() { std::thread::sleep(std::time::Duration::from_millis(500)); eprint!("\rassando {:>3}%", progress.load(Ordering::Relaxed) / 10); }
        job.join().unwrap()
    });
    eprintln!();
    match r {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => { eprintln!("{e}"); std::process::exit(1) }
    }
}
