//! Painel da esquerda: arvore de objetos da cena, menu Adicionar e lista de scripts.
use super::{code::open_code, inspector};
use crate::{doc::*, theme::*};
use bevy::prelude::Vec3;
use bevy_egui::egui::{self, Align, Color32, Layout, RichText};
use forja_core::GameObject;
use serde_json::{Value, json};

/// Modelos prontos do menu Adicionar.
fn presets() -> Vec<(&'static str, &'static str, Value)> {
    let solid = |s: &str, c: &str| json!({"mesh": {"shape": s, "color": c}, "collider": {}, "rigidbody": {"kind": "static"}});
    vec![
        ("Caixa", "box", solid("box", "#c9ced8")), ("Esfera", "sphere", solid("sphere", "#c9ced8")), ("Cápsula", "capsule", json!({"mesh": {"shape": "capsule", "size": [0.8, 1.6, 0.8], "color": "#ff7a3d"}, "collider": {}, "rigidbody": {"kind": "dynamic", "lock_rotation": true}})),
        ("Cilindro", "cylinder", solid("cylinder", "#c9ced8")), ("Chão", "ground", json!({"mesh": {"shape": "box", "size": [10, 1, 10], "color": "#7cc96b"}, "collider": {}, "rigidbody": {"kind": "static"}})),
        ("-", "", json!({})), ("Sol", "sun", json!({"light": {"kind": "directional", "intensity": 8000, "shadows": true}})), ("Lâmpada", "lamp", json!({"light": inspector::initial("light")})), ("Câmera", "camera", json!({"camera": {}})), ("Partículas", "particles", json!({"particles": {"rate": 20}})),
        ("-", "", json!({})), ("Texto", "text", json!({"text": inspector::initial("text")})), ("Botão", "button", json!({"button": inspector::initial("button")})), ("Joystick", "joystick", json!({"joystick": inspector::initial("joystick")})), ("Barra", "bar", json!({"bar": inspector::initial("bar")})),
        ("-", "", json!({})), ("Vazio", "object", json!({})),
    ]
}
fn add(ed: &mut Ed, base: &str, comps: Value, at: Vec3) {
    let Some(d) = &ed.doc else { return };
    let id = d.free_id(base);
    let mut v = json!({"id": id, "components": comps});
    let r = |x: f32| (x * 10.0).round() / 10.0;
    if base == "sun" { v["rotation"] = json!([-50, 35, 0]); v["position"] = json!([0, 6, 0]); } else { v["position"] = json!([r(at.x), r(at.y.max(0.0)) + 0.5, r(at.z)]); }
    let o: GameObject = serde_json::from_value(v).expect("modelo pronto valido");
    ed.edit(|s| s.objects.push(o));
    ed.selected = Some(id);
}
/// O objeto e todos os que estao dentro dele, em qualquer nivel.
pub fn family(ed: &Ed, id: &str) -> Vec<String> {
    let mut v = vec![id.to_string()];
    let objs = &ed.doc.as_ref().unwrap().scene.objects;
    let mut i = 0;
    while i < v.len() { let p = v[i].clone(); v.extend(objs.iter().filter(|o| o.parent.as_ref() == Some(&p)).map(|o| o.id.clone())); i += 1; }
    v
}
pub fn delete(ed: &mut Ed) { if let Some(id) = ed.selected.take() { let f = family(ed, &id); ed.edit(|s| s.objects.retain(|o| !f.contains(&o.id))); ed.commit(true); } }
pub fn duplicate(ed: &mut Ed) {
    let Some(id) = ed.selected.clone() else { return };
    let fam = family(ed, &id);
    let mut names = std::collections::HashMap::new();
    let mut first = None;
    for f in fam {
        let d = ed.doc.as_ref().unwrap();
        let Some(mut o) = d.scene.objects.iter().find(|o| o.id == f).cloned() else { continue };
        let n = d.free_id(&format!("{}_2", o.id));
        names.insert(o.id.clone(), n.clone());
        if first.is_none() { o.position[0] += 1.0; first = Some(n.clone()); }
        o.parent = o.parent.map(|p| names.get(&p).cloned().unwrap_or(p));
        o.id = n;
        ed.edit(|s| s.objects.push(o));
    }
    ed.commit(true);
    ed.selected = first;
}

pub fn tree(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.add_space(6.0);
    let edit = ed.mode == Mode::Edit;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Objetos").strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add_enabled_ui(edit, |ui| ui.menu_button("+ Adicionar", |ui| {
            for (n, id, c) in presets() { if n == "-" { ui.separator(); } else if ui.button(n).clicked() { add(ed, id, c, Vec3::ZERO); } }
        })));
    });
    ui.add(egui::TextEdit::singleline(&mut ed.search).hint_text("Buscar").desired_width(f32::INFINITY));
    let d = ed.doc.as_ref().unwrap();
    let objs = &d.scene.objects;
    let q = ed.search.to_lowercase();
    let mut rows: Vec<(usize, usize)> = vec![];
    if q.is_empty() {
        fn walk(objs: &[GameObject], p: Option<&str>, deep: usize, out: &mut Vec<(usize, usize)>) {
            if deep > 32 { return; }
            for (i, o) in objs.iter().enumerate() { if o.parent.as_deref() == p { out.push((i, deep)); walk(objs, Some(&o.id), deep + 1, out); } }
        }
        walk(objs, None, 0, &mut rows);
    } else { rows = objs.iter().enumerate().filter(|(_, o)| o.id.to_lowercase().contains(&q)).map(|(i, _)| (i, 0)).collect(); }
    let files: Vec<String> = d.files.iter().filter(|f| f.ends_with(".rhai")).cloned().collect();
    let (mut pick_id, mut act) = (None, None);
    let h = ui.available_height();
    egui::ScrollArea::vertical().id_salt("objetos").max_height(h - 40.0 - 28.0 * files.len().min(6) as f32).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (i, deep) in rows {
            let o = &objs[i];
            let sel = ed.selected.as_ref() == Some(&o.id);
            let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 23.0), egui::Sense::click());
            let p = ui.painter_at(rect);
            let fill = if sel { ui.visuals().selection.bg_fill } else if r.hovered() { CARD } else { Color32::TRANSPARENT };
            p.rect_filled(rect, 5, fill);
            if let Some(t) = d.flash.get(&o.id) { p.rect_filled(rect, 5, BLUE.gamma_multiply(0.4 * (1.0 - t.elapsed().as_secs_f32() / 2.5).max(0.0))); }
            let x = rect.left() + 10.0 + deep as f32 * 14.0;
            p.circle_filled(egui::pos2(x, rect.center().y), 3.5, inspector::dot(&o.components));
            p.text(egui::pos2(x + 11.0, rect.center().y), egui::Align2::LEFT_CENTER, &o.id, egui::FontId::proportional(13.0), if o.active { TEXT } else { DIM });
            if !o.active { p.text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, "molde", egui::FontId::proportional(10.5), DIM); }
            if r.clicked() || r.secondary_clicked() { pick_id = Some(o.id.clone()); }
            r.context_menu(|ui| {
                if ui.add_enabled(edit, egui::Button::new("Duplicar   ⌘D")).clicked() { act = Some(0); }
                if ui.add_enabled(edit, egui::Button::new("Excluir   ⌫")).clicked() { act = Some(1); }
            });
        }
    });
    ui.separator();
    ui.label(RichText::new("Scripts").strong());
    let mut open = None;
    egui::ScrollArea::vertical().id_salt("scripts").auto_shrink([false, true]).show(ui, |ui| for f in files { if ui.add(egui::Button::new(f.trim_start_matches("scripts/")).frame(false)).clicked() { open = Some(f); } });
    if let Some(i) = pick_id { let molde = |e: &Ed| e.object().is_some_and(|o| !o.active); let was = molde(ed); ed.selected = Some(i); if was || molde(ed) { ed.acts.push(Act::Show); } }
    match act { Some(0) => duplicate(ed), Some(1) => delete(ed), _ => {} }
    if let Some(f) = open { open_code(ed, &f); }
}
