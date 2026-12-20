//! Luz calculada (peca 30, assador do André em forja_runtime::bake): botao "Calcular luz" nas configuracoes da cena,
//! com andamento e Cancelar. O calculo roda numa thread propria (abre a cena sem janela e usa 4 nucleos); ao terminar
//! a cena reabre e a luz aparece. Cancelar para no meio sem gravar nada.
//!
//! LEVE: so aparece quando a cena tem o que calcular (objeto `static` e luz `baked`) ou ja tem luz calculada. Parado,
//! nada roda; calculando, a interface acorda 5 vezes por segundo so para mostrar o andamento.
use crate::{doc::*, ds::{texts::{self, luz_fixa as tx, preencher}, tokens::{color as tk, space, text as tt}, widgets::{Button, Variant}}};
use bevy_egui::egui;
use forja_core::lightmap;
use forja_runtime::bake::Report;
use std::{path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering}, mpsc}};

/// Calculo em andamento.
pub struct Assando {
    pub cena: String,
    pub cancel: Arc<AtomicBool>,
    /// 0 a 1000
    pub progress: Arc<AtomicU64>,
    /// Num Mutex porque o Ed e um recurso do Bevy (precisa ser Sync).
    rx: std::sync::Mutex<mpsc::Receiver<Result<Report, String>>>,
}

/// O calculo que o botao usa. Os testes trocam por um de mentira.
pub type Assador = fn(&Path, &str, &AtomicBool, &AtomicU64) -> Result<Report, String>;

/// Comeca a calcular a luz da cena `cena` numa thread.
pub fn comecar(root: &Path, cena: &str, assador: Assador) -> Assando {
    let (tx, rx) = mpsc::channel();
    let (cancel, progress): (Arc<AtomicBool>, Arc<AtomicU64>) = Default::default();
    let (c, p, r, n) = (cancel.clone(), progress.clone(), root.to_path_buf(), cena.to_string());
    std::thread::Builder::new().name("forja-calcular-luz".into()).spawn(move || { let _ = tx.send(assador(&r, &n, &c, &p)); }).expect("thread da luz");
    Assando { cena: cena.into(), cancel, progress, rx: rx.into() }
}

/// Pasta da luz calculada da cena e quanto ela ocupa (bytes), se existe: lightmaps/<cena>/ ou, em projeto de
/// antes de 18/12/2026, luz/<cena>/ (a mesma ordem do `lightmap::find` do jogo). So confere se o arquivo existe:
/// o painel pergunta a cada quadro, e ler o mapa toda vez pesaria.
fn calculada(root: &Path, cena: &str) -> Option<(PathBuf, u64)> {
    let dir = if root.join(lightmap::map_path(cena)).is_file() { root.join(lightmap::DIR).join(cena) }
        else if root.join(lightmap::old_map_path(cena)).is_file() { root.join(lightmap::OLD_DIR).join(cena) } else { return None };
    let bytes = std::fs::read_dir(&dir).ok()?.flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum();
    Some((dir, bytes))
}
fn mb(bytes: u64) -> String { format!("{:.1}", bytes as f64 / 1_048_576.0).replace('.', ",") }

/// Confere se o calculo terminou (todo quadro do `work`, uma olhada no canal). Terminou: avisa e reabre a cena.
pub fn poll(ed: &mut Ed) {
    let Some(a) = &ed.assar else { return };
    let Ok(r) = a.rx.lock().unwrap().try_recv() else { return };
    let (cena, cancelou) = (a.cena.clone(), a.cancel.load(Ordering::Relaxed));
    ed.assar = None;
    match r {
        Ok(rep) => {
            ed.say(Level::Info, preencher(tx::PRONTA, &[("mb", &mb(rep.bytes))]));
            for (id, motivo) in &rep.skipped { ed.say(Level::Warn, format!("{id}: {motivo}")); }
            if let Some(why) = rep.no_grid { ed.say(Level::Warn, why); }
            // A luz entra ao abrir a cena de novo (o jogo le lightmaps/<cena>/map.lightmap.json sozinho).
            if ed.doc.as_ref().is_some_and(|d| d.name == cena) { ed.acts.push(Act::Scene(cena)); }
        }
        Err(_) if cancelou => {}
        Err(e) => ed.say(Level::Error, e),
    }
}

/// Parte "Luz calculada" das configuracoes da cena.
pub fn painel(ui: &mut egui::Ui, ed: &mut Ed, assador: Assador) {
    let Some(d) = &ed.doc else { return };
    let (root, cena) = (d.root.clone(), d.name.clone());
    let pronta = calculada(&root, &cena);
    if ed.assar.is_none() && pronta.is_none() && !lightmap::wanted(&d.scene) { return; }
    ui.add_space(space::S12);
    if let Some(a) = &ed.assar {
        let p = a.progress.load(Ordering::Relaxed).min(1000) as f32 / 1000.0;
        ui.label(egui::RichText::new(preencher(tx::CALCULANDO, &[("p", &((p * 100.0).round() as u32))])).size(tt::SMALL).color(tk::TEXT_SECONDARY));
        ui.add_space(space::S4);
        ui.add(egui::ProgressBar::new(p).desired_height(6.0));
        ui.add_space(space::S4);
        if ui.add(Button::new(texts::comum::CANCELAR.get())).clicked() { a.cancel.store(true, Ordering::Relaxed); }
        // So enquanto calcula: o andamento anda sem a pessoa mexer no mouse.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        return;
    }
    let ocupado = ed.mode != Mode::Edit;
    if ui.add(Button::new(tx::CALCULAR.get()).variant(Variant::Primary).enabled(!ocupado)).on_hover_text(tx::CALCULAR_DICA.get()).clicked() {
        ed.commit(true);
        ed.assar = Some(comecar(&root, &cena, assador));
    }
    if let Some((dir, bytes)) = pronta {
        ui.add_space(space::S4);
        ui.label(egui::RichText::new(preencher(tx::PRONTA, &[("mb", &mb(bytes))])).size(tt::SMALL).color(tk::TEXT_MUTED));
        if ui.add(Button::new(tx::APAGAR.get()).variant(Variant::Ghost).enabled(!ocupado)).clicked() {
            match std::fs::remove_dir_all(&dir) { Ok(()) => ed.acts.push(Act::Scene(cena)), Err(e) => ed.say(Level::Error, format!("{}: {e}", dir.display())) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Assador de mentira: anda o progresso ate o fim ou ate cancelarem; no fim grava um mapa pequeno.
    fn de_mentira(root: &Path, cena: &str, cancel: &AtomicBool, progress: &AtomicU64) -> Result<Report, String> {
        for p in (0..=1000).step_by(100) {
            if cancel.load(Ordering::Relaxed) { return Err("assado cancelado".into()); }
            progress.store(p, Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let f = root.join(lightmap::map_path(cena));
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, "{}").unwrap();
        Ok(Report { objects: 2, skipped: [("poste".to_string(), "sem segundo UV".to_string())].into(), files: vec![lightmap::map_path(cena)], bytes: 2 * 1_048_576, ..Default::default() })
    }
    fn ed_em(root: &Path) -> Ed {
        ops_projeto(root);
        Ed { doc: Some(Doc::open(root, None).unwrap()), ..Default::default() }
    }
    fn ops_projeto(root: &Path) { let _ = std::fs::remove_dir_all(root); forja_core::ops::create_project(root, "Luz", "com.teste.luz").unwrap(); }
    fn esperar(ed: &mut Ed) { for _ in 0..400 { poll(ed); if ed.assar.is_none() { return; } std::thread::sleep(std::time::Duration::from_millis(5)); } panic!("o calculo nao terminou"); }

    #[test]
    fn calcula_avisa_e_reabre_a_cena() {
        let root = std::env::temp_dir().join(format!("forja-luz-ok-{}", std::process::id()));
        let mut ed = ed_em(&root);
        let cena = ed.doc.as_ref().unwrap().name.clone();
        ed.assar = Some(comecar(&root, &cena, de_mentira));
        esperar(&mut ed);
        assert!(ed.log.iter().any(|l| l.1 == "Luz calculada: 2,0 MB"), "{}", ed.log.iter().map(|l| l.1.as_str()).collect::<Vec<_>>().join(" | "));
        assert!(ed.log.iter().any(|l| l.0 == Level::Warn && l.1.contains("poste")), "objeto pulado vai para o Console");
        assert!(ed.acts.iter().any(|a| matches!(a, Act::Scene(n) if *n == cena)), "a cena reabre com a luz");
        assert_eq!(calculada(&root, &cena).map(|x| x.1), Some(2));
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn cancelar_para_sem_gravar() {
        let root = std::env::temp_dir().join(format!("forja-luz-cancela-{}", std::process::id()));
        let mut ed = ed_em(&root);
        let cena = ed.doc.as_ref().unwrap().name.clone();
        let a = comecar(&root, &cena, de_mentira);
        a.cancel.store(true, Ordering::Relaxed);
        ed.assar = Some(a);
        esperar(&mut ed);
        assert!(calculada(&root, &cena).is_none(), "nada gravado");
        assert!(!ed.log.iter().any(|l| l.0 == Level::Error), "cancelar nao e erro: {}", ed.log.iter().map(|l| l.1.as_str()).collect::<Vec<_>>().join(" | "));
        assert!(ed.acts.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }
}

#[cfg(test)]
mod pasta_antiga {
    /// Projeto de antes de 18/12/2026: a luz calculada em luz/<cena>/ ainda aparece com o tamanho e pode ser apagada.
    #[test]
    fn luz_calculada_na_pasta_antiga_aparece() {
        let root = std::env::temp_dir().join(format!("forja-luz-antiga-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(forja_core::lightmap::OLD_DIR).join("main");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(forja_core::lightmap::OLD_MAP), serde_json::to_vec(&forja_core::lightmap::Map::default()).unwrap()).unwrap();
        let (d, bytes) = super::calculada(&root, "main").expect("acha a pasta antiga");
        assert!(d.ends_with("luz/main") && bytes > 0, "{d:?} {bytes}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
