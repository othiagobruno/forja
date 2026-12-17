//! cargo run -p forja_import --example importar -- [--in-place] [--scale K] saida.glb arquivo.fbx [animacoes.fbx...]
fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let in_place = a.iter().any(|x| x == "--in-place");
    a.retain(|x| x != "--in-place");
    let scale = a.iter().position(|x| x == "--scale").map(|i| { let v = a[i + 1].parse().unwrap(); a.drain(i..i + 2); v });
    let out = std::path::PathBuf::from(a.remove(0));
    let files: Vec<std::path::PathBuf> = a.iter().map(Into::into).collect();
    let opt = forja_import::Options { merge_animations: files.len() > 1, in_place, scale, ..Default::default() };
    match forja_import::to_glb_with(&files, &out, &opt, &|k, s| eprintln!("{:>3.0}% {s}", k * 100.0)) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => { eprintln!("erro: {e}"); std::process::exit(1) }
    }
}
