//! Compara as fotos do selftest (antes/depois) e escreve um relatorio com as diferencas marcadas.
//!
//!   cargo run -p forja_editor --example compare_photos -- <pasta-base> <pasta-nova> [saida] [--variam 02-ia,03-jogando,16-ia]
//!
//! - Um pixel conta como diferente quando algum canal muda mais de 2 (tolera arredondamento).
//! - Uma foto "mudou" quando mais de 0,1% dos pixels mudam, ou quando o tamanho muda.
//! - Fotos que variam por natureza (jogo andando, horario) so sao avisadas, nao reprovam.
//! - Na saida (padrao `<pasta-nova>/comparacao`): `diff-<nome>.png` com as mudancas em magenta sobre
//!   a foto nova apagada, e `RELATORIO.md`. Codigo de saida 1 se alguma foto mudou ou sumiu.
use image::{Rgba, RgbaImage};
use std::path::{Path, PathBuf};

const CANAL: u8 = 2;
const LIMITE: f64 = 0.001;

fn pngs(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".png").map(String::from)).filter(|n| !n.starts_with("diff-")).collect();
    v.sort();
    v
}

/// Fracao de pixels diferentes e a imagem com as diferencas marcadas.
fn compara(a: &RgbaImage, b: &RgbaImage) -> (f64, RgbaImage) {
    let mut out = RgbaImage::new(b.width(), b.height());
    let mut n = 0u64;
    for (x, y, pb) in b.enumerate_pixels() {
        let pa = a.get_pixel(x, y);
        let diff = pa.0.iter().zip(pb.0).any(|(p, q)| p.abs_diff(q) > CANAL);
        if diff { n += 1; out.put_pixel(x, y, Rgba([255, 0, 255, 255])); } else {
            let g = |c: u8| (c as u16 * 35 / 100) as u8;
            out.put_pixel(x, y, Rgba([g(pb[0]), g(pb[1]), g(pb[2]), 255]));
        }
    }
    (n as f64 / (b.width() as f64 * b.height() as f64), out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = args.iter().position(|a| a == "--variam");
    let variam: Vec<String> = flag.and_then(|i| args.get(i + 1)).map(|s| s.split(',').map(|x| x.trim().to_string()).collect()).unwrap_or_else(|| vec!["02-ia".into(), "03-jogando".into(), "16-ia".into()]);
    let pos: Vec<&String> = args.iter().enumerate().filter(|(i, _)| flag.is_none_or(|f| *i != f && *i != f + 1)).map(|(_, a)| a).collect();
    let (Some(base), Some(nova)) = (pos.first(), pos.get(1)) else {
        eprintln!("uso: compare_photos <pasta-base> <pasta-nova> [saida] [--variam a,b]");
        std::process::exit(2);
    };
    let (base, nova) = (PathBuf::from(base), PathBuf::from(nova));
    let saida = pos.get(2).map(PathBuf::from).unwrap_or_else(|| nova.join("comparacao"));
    std::fs::create_dir_all(&saida).expect("nao deu para criar a pasta de saida");

    let (a, b) = (pngs(&base), pngs(&nova));
    let mut nomes: Vec<String> = a.iter().chain(&b).cloned().collect();
    nomes.sort();
    nomes.dedup();
    let mut linhas = vec![];
    let mut ruins = 0;
    for n in &nomes {
        let varia = variam.contains(n);
        let (estado, detalhe) = match (a.contains(n), b.contains(n)) {
            (true, false) => ("sumiu", String::new()),
            (false, true) => ("nova", String::new()),
            _ => {
                let ia = image::open(base.join(format!("{n}.png"))).expect("foto base ilegivel").to_rgba8();
                let ib = image::open(nova.join(format!("{n}.png"))).expect("foto nova ilegivel").to_rgba8();
                if ia.dimensions() != ib.dimensions() {
                    ("mudou", format!("tamanho {}x{} -> {}x{}", ia.width(), ia.height(), ib.width(), ib.height()))
                } else {
                    let (f, img) = compara(&ia, &ib);
                    if f > 0.0 { img.save(saida.join(format!("diff-{n}.png"))).expect("nao deu para gravar o diff"); }
                    (if f > LIMITE { "mudou" } else { "igual" }, format!("{:.3}% dos pixels", f * 100.0))
                }
            }
        };
        let conta = matches!(estado, "mudou" | "sumiu") && !varia;
        if conta { ruins += 1; }
        let marca = if conta { "**reprova**" } else if varia && estado != "igual" { "varia (so aviso)" } else { "" };
        linhas.push(format!("| {n} | {estado} | {detalhe} | {marca} |"));
        println!("{n:24} {estado:6} {detalhe} {marca}");
    }
    let rel = format!("# Comparacao de fotos do selftest\n\n- Base: `{}`\n- Nova: `{}`\n- Pixel diferente: algum canal muda mais de {CANAL}. Foto muda: mais de {:.1}% dos pixels.\n- Variam por natureza: {}\n\n| foto | estado | diferenca | |\n|---|---|---|---|\n{}\n\n{}\n",
        base.display(), nova.display(), LIMITE * 100.0, variam.join(", "), linhas.join("\n"),
        if ruins == 0 { "Resultado: **sem mudanca inesperada**.".to_string() } else { format!("Resultado: **{ruins} foto(s) mudaram ou sumiram**. Veja os `diff-*.png` (magenta = mudou).") });
    std::fs::write(saida.join("RELATORIO.md"), rel).expect("nao deu para gravar o relatorio");
    println!("relatorio: {}", saida.join("RELATORIO.md").display());
    std::process::exit(if ruins == 0 { 0 } else { 1 });
}
