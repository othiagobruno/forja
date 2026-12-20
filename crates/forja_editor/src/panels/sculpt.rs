//! Modeling in the Scene tab, with an object whose model was made from text selected (`models/x.sculta` beside the
//! `models/x.glb`; format in `forja_import::sculpt`).
//!
//! Panel "Modelagem":
//! - the mouse tools: pull a face (P), border inside a face (I) and round its edges or only one of them (B);
//! - the measures of the text as sliders.
//!
//! The text is the only source. While the person drags, only the `.glb` changes (`Ed::show_sculpt`), so the scene and the
//! running game follow the mouse; letting go writes the text, in one undo step. Esc gives up the drag. A text that does
//! not build never reaches the disk: the last good shape stays and the panel says why.
//!
//! LEVE: nothing runs without such a model selected. The same text is never built twice in a row, and the mouse only looks
//! for a face with a tool on.
use crate::{doc::*, ds::{controls::{Slider, num}, fonts, icons, texts::{escultura as tx, preencher}, tokens::{color as tk, radius, space, text as tt}, widgets::{Button, Segmented, Size, Variant, icon_button, kbd}}};
use bevy::{math::{Affine3A, Vec3}, prelude::Ray3d};
use bevy_egui::egui::{self, Align, Align2, FontId, Layout, Pos2, Rect, Stroke, vec2};
use egui_phosphor::regular as ph;
use forja_import::sculpt::{self, Built, Face, Pull};
use std::{sync::Arc, time::{Duration, Instant, SystemTime}};

/// What the left button does on the model. Off: it turns the view, as always.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool { #[default] Off, Pull, Inset, Bevel }
const TOOLS: [Tool; 3] = [Tool::Pull, Tool::Inset, Tool::Bevel];

/// The model being edited and what the person is trying on it (`Ed::sculpt`).
#[derive(Default)]
pub struct Sculpt {
    pub tool: Tool,
    /// Panel folded to its title: for the whole session, not for one model
    folded: bool,
    model: Option<Model>,
    draft: Option<Draft>,
    /// Face under the mouse, and the ray that found it (in the space of the model)
    hover: Option<Face>,
    aim: Option<(Vec3, Vec3)>,
    /// The mouse is over a copy made with inst(): nothing to pull, and the panel says why
    copy: bool,
    drag: Option<Drag>,
    /// Why the last change was refused
    error: Option<String>,
    /// Last text built and its model
    last: Option<(String, Arc<Built>)>,
}
/// The text on disk and what it builds.
struct Model { path: String, stamp: SystemTime, text: String, built: Result<Arc<Built>, String> }
/// A change that is on the screen and not in the text yet: what was asked, and the last text that did build.
struct Draft { asked: String, good: String, shown: bool, at: Instant, took: Duration }
struct Drag { face: Face, start: Pos2, how: How, by: f64 }
/// How the mouse becomes meters of the model.
#[derive(Clone, Copy)]
enum How {
    /// Along the direction of the face: a line in the world, meters of the world in 1 of the model, and where it began
    Along { from: Vec3, dir: Vec3, scale: f32, start: f32 },
    /// Up and to the right make it larger (a face that looks straight at the camera has no line to follow)
    Screen { per_point: f32 },
}

impl Sculpt {
    /// The model of a text. The same text as the last time comes ready.
    pub fn build(&mut self, text: &str) -> Result<Arc<Built>, String> {
        if let Some((t, b)) = &self.last && t == text { return Ok(b.clone()); }
        let b = Arc::new(sculpt::build(text)?);
        self.last = Some((text.into(), b.clone()));
        Ok(b)
    }
    /// The left button belongs to the model now: the view does not turn.
    pub fn holding(&self) -> bool { self.drag.is_some() || (self.tool != Tool::Off && self.hover.is_some()) }
    /// The face in the mouse: the one being dragged or, without a drag, the one under it.
    pub fn face(&self) -> Option<&Face> { self.drag.as_ref().map(|d| &d.face).or(self.hover.as_ref()) }
    /// W, E or R: the tool of the scene comes back.
    pub fn off(&mut self) { (self.tool, self.hover, self.copy) = (Tool::Off, None, false); }
    fn forget(&mut self) { *self = Sculpt { folded: self.folded, ..Default::default() }; }
}

/// Text of the selected object's model. None when the model came from another program.
fn source(ed: &Ed) -> Option<(String, SystemTime)> {
    if ed.born().is_some() { return None; }
    let src = sculpt::source_path(&ed.object()?.components.model.as_ref()?.path)?;
    let stamp = ed.doc.as_ref()?.stamp(&src)?;
    Some((src, stamp))
}

/// Follows the selection and the disk. False when there is nothing to model.
pub fn refresh(ed: &mut Ed) -> bool {
    let now = source(ed);
    let same = match (&now, &ed.sculpt.model) { (Some((p, _)), Some(m)) => *p == m.path, _ => false };
    if !same && ed.sculpt.model.is_some() { flush(ed); ed.sculpt.forget(); }
    let Some((path, stamp)) = now else { return false };
    if ed.sculpt.model.as_ref().is_some_and(|m| m.stamp == stamp) { return true; }
    let Some(text) = ed.doc.as_ref().and_then(|d| std::fs::read_to_string(d.root.join(&path)).ok()) else { return false };
    // The text changed under a drag (AI, another editor): the new text wins.
    if ed.sculpt.model.as_ref().is_some_and(|m| m.text != text) { (ed.sculpt.draft, ed.sculpt.drag, ed.sculpt.error) = (None, None, None); }
    let built = ed.sculpt.build(&text);
    ed.sculpt.hover = None;
    ed.sculpt.model = Some(Model { path, stamp, text, built });
    true
}

/// Asks for a text to be shown.
fn ask(ed: &mut Ed, text: String) {
    let Some(m) = &ed.sculpt.model else { return };
    let d = ed.sculpt.draft.get_or_insert_with(|| Draft { asked: m.text.clone(), good: m.text.clone(), shown: true, at: Instant::now(), took: Duration::ZERO });
    d.at = Instant::now();
    if d.asked != text { (d.asked, d.shown) = (text, false); }
}
/// Builds what was asked. A heavy model does not hold the mouse: the next one waits as long as the last one took.
fn show(ed: &mut Ed, now: bool) {
    let (Some(m), Some(d)) = (&ed.sculpt.model, &mut ed.sculpt.draft) else { return };
    if d.shown || (!now && d.took > Duration::from_millis(16) && d.at.elapsed() < d.took) { return; }
    d.shown = true;
    let (path, text) = (m.path.clone(), d.asked.clone());
    let t = Instant::now();
    let r = ed.show_sculpt(&path, &text);
    let Some(d) = &mut ed.sculpt.draft else { return };
    (d.took, d.at) = (t.elapsed(), Instant::now());
    match r { Ok(()) => { d.good = text; ed.sculpt.error = None; } Err(e) => ed.sculpt.error = Some(e) }
}
/// The person let go: what is on the screen goes to the text, in one undo step.
pub fn flush(ed: &mut Ed) {
    ed.sculpt.drag = None;
    show(ed, true);
    let Some(d) = ed.sculpt.draft.take() else { return };
    ed.sculpt.hover = None;
    let Some(m) = &mut ed.sculpt.model else { return };
    if d.good == m.text { return; }
    // refresh() sees a text it already knows: why the last try was refused stays on the panel.
    let now = std::mem::replace(&mut m.text, d.good.clone());
    let e = Edit { path: m.path.clone(), text: d.good, now };
    ed.edit_files(vec![e], |_| {});
}
/// Esc: the model goes back to the text.
fn give_up(ed: &mut Ed) {
    // The face stays chosen until the button goes up, so the rest of the drag does not turn the view.
    (ed.sculpt.drag, ed.sculpt.error) = (None, None);
    if ed.sculpt.draft.take().is_none() { return; }
    let Some(m) = &ed.sculpt.model else { return };
    let (path, text) = (m.path.clone(), m.text.clone());
    if let Err(e) = ed.show_sculpt(&path, &text) { ed.sculpt.error = Some(e); }
}

/// Where the mouse ray passes closest to the line, in meters of the world from `o`.
fn along(ray: Ray3d, o: Vec3, dir: Vec3) -> f32 {
    let (d, w) = (*ray.direction, o - ray.origin);
    let b = dir.dot(d);
    (b * d.dot(w) - dir.dot(w)) / (1.0 - b * b)
}
/// Meters of the world in one point of the screen, at the distance of `at`.
fn per_point(ray_at: &impl Fn(Pos2) -> Option<Ray3d>, m: Pos2, at: Vec3) -> f32 {
    let (Some(a), Some(b)) = (ray_at(m), ray_at(m + vec2(0.0, 10.0))) else { return 0.01 };
    let far = (at - a.origin).length();
    ((a.origin + *a.direction * far) - (b.origin + *b.direction * far)).length() / 10.0
}
fn v3(v: [f32; 3]) -> Vec3 { Vec3::from(v) }

/// Draws the face under the mouse and treats the mouse and the keys. Returns whether the mouse is on the model: the
/// click does not choose another object.
#[allow(clippy::too_many_arguments)] // same shape as the tile brush: painter, input, state and projection
pub fn scene(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, to_world: Affine3A, show_at: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>) -> bool {
    // Playing, the keys belong to the game.
    if ed.mode == Mode::Edit && !ui.ctx().egui_wants_keyboard_input() {
        use egui::{Key, Modifiers as M};
        let (tool, esc) = ui.ctx().input_mut(|i| {
            let tool = [(Key::P, Tool::Pull), (Key::I, Tool::Inset), (Key::B, Tool::Bevel)].into_iter().find(|(k, _)| i.consume_key(M::NONE, *k)).map(|x| x.1);
            (tool, i.consume_key(M::NONE, Key::Escape))
        });
        if let Some(t) = tool && ed.sculpt.drag.is_none() { (ed.sculpt.tool, ed.sculpt.hover) = (t, None); }
        if esc { if ed.sculpt.drag.is_some() { give_up(ed); } else { ed.sculpt.off(); } }
    }
    let tool = ed.sculpt.tool;
    if tool == Tool::Off { return false; }
    let inv = to_world.inverse();
    let (down, shift, alt) = ui.input(|i| (i.pointer.primary_down(), i.modifiers.shift, i.modifiers.alt));

    // The face under the mouse. With the button down it stays: the drag starts a few points after the click.
    if !down && ed.sculpt.drag.is_none() {
        let at = mouse.filter(|_| r.hovered());
        let aim = at.and_then(ray_at).map(|ray| (inv.transform_point3(ray.origin), inv.transform_vector3(*ray.direction)));
        // Mouse, view and model stopped: it is still the same face.
        if aim != ed.sculpt.aim || ed.sculpt.hover.is_none() {
            let built = ed.sculpt.model.as_ref().and_then(|m| m.built.as_ref().ok()).cloned();
            let mut face = aim.zip(built.as_ref()).and_then(|((o, d), b)| b.pick(o.into(), d.into()));
            if tool == Tool::Bevel && let (Some(f), Some(b), Some(m)) = (&mut face, &built, at) {
                let on = |v: [f32; 3]| show_at(to_world.transform_point3(v3(v)));
                // Close to an edge: only that one. In the middle of the face: all of them.
                f.edge = b.edge(f).filter(|e| {
                    let far = e.lines.iter().filter_map(|[a, b]| Some(super::viewport::seg_dist(m, on(*a)?, on(*b)?))).fold(f32::MAX, f32::min);
                    far < 14.0 && on(f.center).is_none_or(|c| far < c.distance(m) * 0.5)
                });
            }
            ed.sculpt.copy = face.is_none() && aim.zip(built.as_ref()).is_some_and(|((o, d), b)| b.on_copy(o.into(), d.into()));
            (ed.sculpt.hover, ed.sculpt.aim) = (face, aim);
        }
    }
    if ed.sculpt.drag.is_none() && !alt && r.drag_started_by(egui::PointerButton::Primary) && let Some(face) = ed.sculpt.hover.clone()
        && let Some(start) = ui.input(|i| i.pointer.press_origin()) && let Some(ray) = ray_at(start) {
        let from = to_world.transform_point3(v3(face.center));
        let line = to_world.transform_vector3(v3(face.normal));
        let (scale, dir) = (line.length().max(1e-6), line.normalize_or_zero());
        let how = if tool == Tool::Pull && dir.dot(*ray.direction).abs() < 0.97 {
            How::Along { from, dir, scale, start: along(ray, from, dir) }
        } else {
            How::Screen { per_point: per_point(ray_at, start, from) / if tool == Tool::Pull { scale } else { to_world.matrix3.determinant().abs().cbrt().max(1e-6) } }
        };
        ed.sculpt.error = None;
        ed.sculpt.drag = Some(Drag { face, start, how, by: 0.0 });
    }

    // Dragging: whole centimeters, or millimeters on a small model; Shift makes the step 10 times larger.
    if let Some(d) = &mut ed.sculpt.drag && let Some(m) = &ed.sculpt.model && let Some(at) = ui.input(|i| i.pointer.interact_pos()) {
        let v = match d.how {
            How::Along { from, dir, scale, start } => ray_at(at).map_or(f32::NAN, |ray| (along(ray, from, dir) - start) / scale),
            How::Screen { per_point } => ((at.x - d.start.x) - (at.y - d.start.y)) * per_point,
        } as f64;
        let large = m.built.iter().flat_map(|b| &b.parts).flat_map(|p| p.size).fold(0.0, f32::max);
        let step = if large < 0.5 { 0.001 } else { 0.01 } * if shift { 10.0 } else { 1.0 };
        let v = (v / step).round() * step;
        let v = if tool == Tool::Pull { v } else { v.max(0.0) };
        if v.is_finite() && v != d.by {
            d.by = v;
            let what = match tool { Tool::Inset => Pull::Inset(v), Tool::Bevel => Pull::Bevel(v), _ => Pull::Extrude(v) };
            match sculpt::pull(&m.text, &d.face, what) { Ok(t) => ask(ed, t), Err(e) => ed.sculpt.error = Some(e) }
        }
    }
    if ed.sculpt.drag.is_some() {
        show(ed, false);
        if ed.sculpt.draft.as_ref().is_some_and(|d| !d.shown) { ui.ctx().request_repaint(); }
        if !down { flush(ed); }
    }

    // The face (or the edge) that will change: border in the accent color, and the line it follows when pulled.
    let s = &ed.sculpt;
    let Some(face) = s.face() else { return false };
    let by = s.drag.as_ref().map_or(0.0, |d| d.by);
    let lift = if tool == Tool::Pull { v3(face.normal) * by as f32 } else { Vec3::ZERO };
    let on = |v: [f32; 3]| show_at(to_world.transform_point3(v3(v) + lift));
    let ring = |l: &Vec<[f32; 3]>| l.iter().map(|v| on(*v)).collect::<Option<Vec<Pos2>>>();
    let color = if s.error.is_some() { tk::DANGER } else if s.drag.is_some() { tk::WARNING } else { tk::ACCENT };
    if let Some(e) = &face.edge {
        for [a, b] in &e.lines { if let (Some(a), Some(b)) = (on(*a), on(*b)) { p.line_segment([a, b], Stroke::new(4.0, color)); } }
    } else {
        for l in face.polygons.iter().filter_map(ring) { if convex(&l) { p.add(egui::Shape::convex_polygon(l, color.gamma_multiply(0.18), Stroke::NONE)); } }
        for l in face.borders.iter().filter_map(ring) { p.add(egui::Shape::closed_line(l, Stroke::new(2.0, color))); }
    }
    if face.edge.is_none() && let Some(c) = on(face.center) {
        if tool == Tool::Pull {
            // About 40 points long on the screen, whatever the distance.
            let w = to_world.transform_point3(v3(face.center) + lift);
            let line = to_world.transform_vector3(v3(face.normal)).normalize_or_zero();
            if let Some(q) = show_at(w + line * per_point(ray_at, c, w) * 40.0) { p.line_segment([c, q], Stroke::new(2.8, color)); p.circle_filled(q, 6.0, color); }
        }
        p.circle_filled(c, 3.0, color);
    }
    if s.drag.is_some() && let Some(m) = mouse {
        let t = preencher(if tool == Tool::Pull { tx::QUANTO_PUXA } else if tool == Tool::Inset { tx::QUANTO_BORDA } else { tx::QUANTO_ARREDONDA }, &[("n", &num(by, if by.abs() < 0.1 { 3 } else { 2 }))]);
        let g = p.layout_no_wrap(t, FontId::monospace(tt::CAPTION), tk::TEXT_PRIMARY);
        let chip = Rect::from_min_size(m + vec2(space::S16, space::S16), g.size() + vec2(space::S8 * 2.0, space::S4 * 2.0));
        p.rect_filled(chip, radius::SM, tk::BG_ELEVATED.gamma_multiply(0.95));
        p.galley(chip.min + vec2(space::S8, space::S4), g, tk::TEXT_PRIMARY);
    }
    if r.hovered() { ui.ctx().set_cursor_icon(if s.drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab }); }
    true
}

/// Every corner turns to the same side: egui only fills this kind of polygon well.
fn convex(l: &[Pos2]) -> bool {
    let turn = |i: usize| { let (a, b, c) = (l[i], l[(i + 1) % l.len()], l[(i + 2) % l.len()]); (b - a).x * (c - b).y - (b - a).y * (c - b).x };
    l.len() >= 3 && ((0..l.len()).all(|i| turn(i) >= -0.5) || (0..l.len()).all(|i| turn(i) <= 0.5))
}

/// Decimals that show every value of the slider.
fn decimals(p: &sculpt::Param) -> usize {
    let of = |v: f64| (0..4).find(|d| { let k = v * 10f64.powi(*d); (k - k.round()).abs() < 1e-6 }).unwrap_or(4) as usize;
    let wanted = match p.step { Some(s) => of(s).max(of(p.min)), None if p.max - p.min < 0.5 => 3, None => 2 };
    wanted.max(of(p.value))
}

const WIDTH: f32 = 264.0;
const PAD: f32 = 12.0;

/// Panel "Modelagem", held by its top right corner at `at`; `max_height` is the room to the bottom of the scene.
pub fn panel(ctx: &egui::Context, ed: &mut Ed, at: Pos2, max_height: f32) {
    let Some(m) = &ed.sculpt.model else { return };
    let path = m.path.clone();
    let broken = m.built.as_ref().err().cloned();
    let (parts, triangles) = m.built.as_ref().map_or((0, 0), |b| b.weight());
    let text = ed.sculpt.draft.as_ref().map_or(&m.text, |d| &d.asked).clone();
    let dragging = ed.sculpt.drag.is_some();
    let (mut tool, mut folded, mut open, mut asked) = (ed.sculpt.tool, ed.sculpt.folded, false, None);
    let on = tool != Tool::Off;
    egui::Area::new(egui::Id::new("escultura-painel")).pivot(Align2::RIGHT_TOP).fixed_pos(at).show(ctx, |ui| {
        egui::Frame::new().fill(tk::BG_ELEVATED).stroke(Stroke::new(1.0, if on { tk::ACCENT } else { tk::BORDER_DEFAULT })).corner_radius(radius::MD)
            .shadow(ui.visuals().popup_shadow).inner_margin(PAD).show(ui, |ui| {
            ui.set_width(WIDTH - 2.0 * PAD);
            ui.horizontal(|ui| {
                ui.label(icons::icon(ph::CUBE).size(14.0).color(tk::ICON));
                ui.label(egui::RichText::new(tx::TITULO.get()).font(fonts::semibold(tt::SMALL)).color(tk::TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(icon_button(if folded { ph::CARET_LEFT } else { icons::CARET_DOWN }, tx::RECOLHER.get()).variant(Variant::Ghost)).clicked() { folded = !folded; }
                    if on { kbd(ui, "Esc"); }
                });
            });
            if folded { return; }
            ui.add_space(space::S8);
            ui.horizontal(|ui| {
                let opts = [(ph::ARROW_LINE_UP, tx::PUXAR.get(), "P"), (ph::SELECTION_INVERSE, tx::BORDA.get(), "I"), (ph::CIRCLE_HALF, tx::ARREDONDAR.get(), "B")];
                let mut i = TOOLS.iter().position(|t| *t == tool).unwrap_or(usize::MAX);
                let was = i;
                // A second click on the same tool turns it off.
                if ui.add(Segmented::new(&mut i, &opts).compact()).clicked() { tool = if i == was { Tool::Off } else { TOOLS.get(i).copied().unwrap_or_default() }; }
            });
            ui.add_space(space::S4);
            let hint = match tool { Tool::Off => tx::DICA, _ if ed.sculpt.copy => tx::DICA_COPIA, Tool::Pull => tx::DICA_PUXAR, Tool::Inset => tx::DICA_BORDA, Tool::Bevel => tx::DICA_ARREDONDAR };
            ui.add(egui::Label::new(egui::RichText::new(hint.get()).size(tt::SMALL).color(tk::TEXT_MUTED)).wrap());
            if let Some(e) = ed.sculpt.error.as_ref().or(broken.as_ref()) {
                ui.add_space(space::S8);
                ui.add(egui::Label::new(egui::RichText::new(preencher(tx::ERRO, &[("erro", &crate::engine::cli(e))])).size(tt::SMALL).color(tk::DANGER)).wrap());
            }
            ui.add_space(space::S8);
            let all = sculpt::params(&text);
            if all.is_empty() { ui.add(egui::Label::new(egui::RichText::new(tx::SEM_MEDIDAS.get()).size(tt::SMALL).color(tk::TEXT_SECONDARY)).wrap()); }
            egui::ScrollArea::vertical().max_height((max_height - 190.0).max(80.0)).auto_shrink([false, true]).show(ui, |ui| {
                for p in &all {
                    ui.label(egui::RichText::new(if p.label.is_empty() { &p.name } else { &p.label }).size(tt::SMALL).color(tk::TEXT_SECONDARY)).on_hover_text(&p.name);
                    let mut v = p.value;
                    let mut s = Slider::new(&mut v, p.min.min(p.value)..=p.max.max(p.value)).decimals(decimals(p));
                    if let Some(x) = p.step { s = s.step(x); }
                    // With a face in the mouse the sliders wait.
                    if ui.push_id(&p.name, |ui| ui.add_enabled_ui(!dragging, |ui| ui.horizontal(|ui| s.show(ui)).inner).inner).inner.changed() && v != p.value { asked = Some((p.name.clone(), v)); }
                }
            });
            ui.add_space(space::S8);
            ui.horizontal(|ui| {
                if ui.add(Button::new(tx::ABRIR_TEXTO.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { open = true; }
                if parts > 0 { ui.label(egui::RichText::new(preencher(if parts == 1 { tx::PESO_UM } else { tx::PESO_VARIOS }, &[("p", &parts), ("t", &triangles)])).size(tt::CAPTION).color(tk::TEXT_MUTED)); }
            });
        });
    });
    ed.sculpt.folded = folded;
    if tool != ed.sculpt.tool { if dragging { give_up(ed); } ed.sculpt.off(); ed.sculpt.tool = tool; }
    if let Some((name, v)) = asked { match sculpt::set_param(&text, &name, v) { Ok(t) => ask(ed, t), Err(e) => ed.sculpt.error = Some(e) } }
    // A slider: shown while it moves, saved when the person lets go (or stops typing).
    if !dragging && let Some(d) = &ed.sculpt.draft {
        let quiet = d.at.elapsed() > Duration::from_millis(350) && !ctx.input(|i| i.pointer.primary_down());
        if quiet { flush(ed); } else { show(ed, false); ctx.request_repaint_after(Duration::from_millis(60)); }
    }
    if open { flush(ed); super::code::open_code(ed, &path); }
}

/// Puts a new model in the project, ready to be shaped: a box with its measures. Returns the path of its `.glb`.
pub fn create(root: &std::path::Path, base: &str) -> Result<String, String> {
    let free = (1..).map(|n| if n == 1 { base.to_string() } else { format!("{base}_{n}") })
        .find(|n| !root.join(format!("models/{n}.{}", sculpt::EXT)).exists() && !root.join(format!("models/{n}.glb")).exists()).unwrap_or_else(|| base.into());
    let src = format!("models/{free}.{}", sculpt::EXT);
    let (glb, _) = sculpt::write_glb(root, &src, &sculpt::build(sculpt::STARTER)?)?;
    forja_core::ops::write(&root.join(&src), sculpt::STARTER)?;
    Ok(glb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Dir3;
    use bevy_egui::egui::{Event, Key, PointerButton, RawInput, Sense, pos2};

    const TEXT: &str = "width = 2  # @param 1..4 step 0.5 Width\nbody = box(width, 1, 1, z0=0)\n";

    /// Project with one object whose model was made from text.
    fn project(name: &str, text: &str) -> Ed {
        let root = std::env::temp_dir().join(format!("forja-sculpt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        forja_core::ops::create_project(&root, "Doc", "com.teste.doc").unwrap();
        std::fs::create_dir_all(root.join("models")).unwrap();
        std::fs::write(root.join("models/stand.sculta"), text).unwrap();
        sculpt::write_glb(&root, "models/stand.sculta", &sculpt::build(text).unwrap()).unwrap();
        let mut s = forja_core::ops::load_scene(&root, "main").unwrap();
        forja_core::ops::upsert(&mut s, &[serde_json::json!({"id": "stand", "components": {"model": {"path": "models/stand.glb"}}})]).unwrap();
        forja_core::ops::save_scene(&root, "main", &s).unwrap();
        Ed { doc: Some(Doc::open(&root, None).unwrap()), selected: Some("stand".into()), ..Default::default() }
    }
    fn root(ed: &Ed) -> std::path::PathBuf { ed.doc.as_ref().unwrap().root.clone() }
    fn text(ed: &Ed) -> String { std::fs::read_to_string(root(ed).join("models/stand.sculta")).unwrap() }
    fn glb(ed: &Ed) -> Vec<u8> { std::fs::read(root(ed).join("models/stand.glb")).unwrap() }
    fn size(text: &str) -> [f32; 3] { sculpt::build(text).unwrap().parts[0].size.map(|v| (v * 100.0).round() / 100.0) }

    /// Seen from the front: 1 m = 100 points, the origin at (300, 300).
    fn show(v: Vec3) -> Option<Pos2> { Some(pos2(300.0 + v.x * 100.0, 300.0 - v.y * 100.0)) }
    fn ray(m: Pos2) -> Option<Ray3d> { Some(Ray3d::new(Vec3::new((m.x - 300.0) / 100.0, (300.0 - m.y) / 100.0, 50.0), Dir3::NEG_Z)) }
    /// Seen from above and the front, at 45 degrees: the top and the front face are both in sight.
    fn tilted(m: Pos2) -> Option<Ray3d> {
        let (d, up) = (Vec3::new(0.0, -1.0, -1.0).normalize(), Vec3::new(0.0, 1.0, -1.0).normalize());
        Some(Ray3d::new(Vec3::X * ((m.x - 300.0) / 100.0) + up * ((300.0 - m.y) / 100.0) - d * 50.0, Dir3::new(d).unwrap()))
    }
    fn tilted_show(v: Vec3) -> Option<Pos2> { Some(pos2(300.0 + v.x * 100.0, 300.0 - v.dot(Vec3::new(0.0, 1.0, -1.0).normalize()) * 100.0)) }

    /// One frame with these events. Returns whether the mouse is on the model.
    fn frame(ctx: &egui::Context, ed: &mut Ed, ev: Vec<Event>, tilt: bool) -> bool {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 600.0))), events: ev, ..Default::default() };
        let mut hot = false;
        ctx.run_ui(input, |ui| {
            let r = ui.allocate_rect(ui.max_rect(), Sense::click_and_drag());
            let mouse = ui.input(|i| i.pointer.interact_pos());
            if !refresh(ed) { return; }
            let p = ui.painter().clone();
            hot = if tilt { scene(&p, ui, &r, ed, Affine3A::IDENTITY, &tilted_show, &tilted, mouse) } else { scene(&p, ui, &r, ed, Affine3A::IDENTITY, &show, &ray, mouse) };
        }).textures_delta.clear();
        hot
    }
    fn go(p: Pos2) -> Event { Event::PointerMoved(p) }
    fn press(p: Pos2, down: bool) -> Event { Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: down, modifiers: Default::default() } }
    fn key(k: Key) -> Event { Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() } }

    #[test]
    fn mouse_pulls_the_top_in_one_undo_step() {
        let mut ed = project("pull", TEXT);
        let ctx = egui::Context::default();
        let (steps, before) = (ed.steps(), glb(&ed));
        let top = pos2(300.0, 300.0 - 100.0 / 2f32.sqrt());
        assert!(!frame(&ctx, &mut ed, vec![go(top)], true), "with no tool the mouse turns the view");
        frame(&ctx, &mut ed, vec![key(Key::P)], true);
        assert!(frame(&ctx, &mut ed, vec![go(top)], true) && ed.sculpt.holding());
        assert_eq!(ed.sculpt.hover.as_ref().unwrap().normal, [0.0, 1.0, 0.0]);
        // 0.5 m up is 35 points on this view. The model follows before the person lets go, and the text waits.
        frame(&ctx, &mut ed, vec![press(top, true)], true);
        frame(&ctx, &mut ed, vec![go(top - vec2(0.0, 20.0))], true);
        let up = top - vec2(0.0, 50.0 / 2f32.sqrt());
        frame(&ctx, &mut ed, vec![go(up)], true);
        assert_ne!(glb(&ed), before);
        assert_eq!((text(&ed).as_str(), ed.steps()), (TEXT, steps));
        frame(&ctx, &mut ed, vec![press(up, false)], true);
        assert_eq!(size(&text(&ed)), [2.0, 1.5, 1.0], "{}", text(&ed));
        assert_eq!(ed.steps(), steps + 1, "one drag, one step");
        // Undo gives back the text and the model.
        ed.step(true);
        assert_eq!((text(&ed).as_str(), glb(&ed)), (TEXT, before));
        ed.step(false);
        assert_eq!(size(&text(&ed)), [2.0, 1.5, 1.0]);
        let _ = std::fs::remove_dir_all(root(&ed));
    }

    /// A face that looks straight at the camera has no line to follow: up on the screen is out.
    #[test]
    fn mouse_pulls_a_face_seen_straight_and_esc_gives_up() {
        let mut ed = project("straight", TEXT);
        let ctx = egui::Context::default();
        let (steps, before) = (ed.steps(), glb(&ed));
        let at = pos2(300.0, 250.0);
        for ev in [vec![key(Key::P)], vec![go(at)], vec![press(at, true)], vec![go(at - vec2(0.0, 20.0))], vec![go(at - vec2(0.0, 50.0))]] { frame(&ctx, &mut ed, ev, false); }
        assert_ne!(glb(&ed), before);
        frame(&ctx, &mut ed, vec![key(Key::Escape)], false);
        assert_eq!((text(&ed).as_str(), glb(&ed), ed.steps()), (TEXT, before, steps), "Esc leaves everything as it was");
        frame(&ctx, &mut ed, vec![press(at, false)], false);
        assert_eq!((text(&ed).as_str(), ed.steps()), (TEXT, steps));
        for ev in [vec![go(at)], vec![press(at, true)], vec![go(at - vec2(0.0, 20.0))], vec![go(at - vec2(0.0, 50.0))], vec![press(at - vec2(0.0, 50.0), false)]] { frame(&ctx, &mut ed, ev, false); }
        assert_eq!(size(&text(&ed)), [2.0, 1.0, 1.5], "{}", text(&ed));
        // The second Esc turns the tool off.
        frame(&ctx, &mut ed, vec![key(Key::Escape)], false);
        assert_eq!(ed.sculpt.tool, Tool::Off);
        let _ = std::fs::remove_dir_all(root(&ed));
    }

    #[test]
    fn border_and_round_edges_with_the_mouse() {
        for k in [Key::I, Key::B] {
            let mut ed = project(&format!("edges{k:?}"), TEXT);
            let ctx = egui::Context::default();
            let at = pos2(300.0, 250.0);
            for ev in [vec![key(k)], vec![go(at)], vec![press(at, true)], vec![go(at + vec2(8.0, 0.0))], vec![go(at + vec2(10.0, 0.0))], vec![press(at + vec2(10.0, 0.0), false)]] { frame(&ctx, &mut ed, ev, false); }
            assert!(ed.sculpt.error.is_none(), "{:?}", ed.sculpt.error);
            let t = text(&ed);
            assert!(t.lines().count() == 3 && sculpt::build(&t).unwrap().parts[0].triangles > 12, "{t}");
            let _ = std::fs::remove_dir_all(root(&ed));
        }
    }

    /// Close to an edge the tool takes only that edge; in the middle of the face, all of them.
    #[test]
    fn one_edge_with_the_mouse() {
        let mut ed = project("one_edge", TEXT);
        let ctx = egui::Context::default();
        // The edge between the top and the front, seen from above and the front, and 5 points further into the top.
        let at = tilted_show(Vec3::new(0.0, 1.0, 0.5)).unwrap() - vec2(0.0, 5.0);
        for ev in [vec![go(at)], vec![key(Key::P)], vec![go(at)]] { frame(&ctx, &mut ed, ev, true); }
        assert!(ed.sculpt.face().is_some_and(|f| f.edge.is_none()), "only the round tool looks for edges");
        for ev in [vec![key(Key::B)], vec![go(at)]] { frame(&ctx, &mut ed, ev, true); }
        assert_eq!(ed.sculpt.face().unwrap().edge.as_ref().map(|e| e.selector.as_str()), Some("between:top,front"));
        for ev in [vec![press(at, true)], vec![go(at + vec2(8.0, 0.0))], vec![go(at + vec2(10.0, 0.0))], vec![press(at + vec2(10.0, 0.0), false)]] { frame(&ctx, &mut ed, ev, true); }
        assert_eq!(text(&ed), format!("{TEXT}body = body | bevel(\"between:top,front\", 0.1, segs=2)\n"));
        let middle = pos2(300.0, 300.0 - 100.0 / 2f32.sqrt());
        for _ in 0..2 { frame(&ctx, &mut ed, vec![go(middle)], true); }
        assert!(ed.sculpt.face().is_some_and(|f| f.normal[1] > 0.999 && f.edge.is_none()), "{:?}", ed.sculpt.face());
        let _ = std::fs::remove_dir_all(root(&ed));
    }

    /// A piece made with inst() has no shape of its own: nothing to pull, and the panel says where to change it.
    #[test]
    fn a_copy_only_explains_itself() {
        let mut ed = project("copy", "_post = box(0.2, 0.2, 1, z0=0)\nbase = box(1, 0.2, 0.2, z0=0)\nposts = inst(_post, at=[(-1, 0, 0), (1, 0, 0)])\n");
        let ctx = egui::Context::default();
        let (steps, before) = (ed.steps(), text(&ed));
        // 1 m to the right of the middle and half a meter up: the second post.
        let at = pos2(401.0, 250.0);
        for ev in [vec![key(Key::P)], vec![go(at)], vec![press(at, true)], vec![go(at - vec2(0.0, 20.0))], vec![go(at - vec2(0.0, 40.0))], vec![press(at - vec2(0.0, 40.0), false)], vec![go(at)]] { frame(&ctx, &mut ed, ev, false); }
        assert!(ed.sculpt.copy && ed.sculpt.face().is_none(), "{:?}", ed.sculpt.face());
        assert_eq!((text(&ed), ed.steps()), (before, steps));
        // The piece that has a name of its own still answers to the mouse.
        for _ in 0..2 { frame(&ctx, &mut ed, vec![go(pos2(301.0, 290.0))], false); }
        assert!(!ed.sculpt.copy && ed.sculpt.face().is_some_and(|f| f.part == "base"), "{:?}", ed.sculpt.face());
        let _ = std::fs::remove_dir_all(root(&ed));
    }

    #[test]
    fn a_slider_changes_the_text_when_the_person_lets_go() {
        let mut ed = project("slider", TEXT);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let run = |ed: &mut Ed, ev: Vec<Event>| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 600.0))), events: ev, ..Default::default() };
            ctx.run_ui(input, |ui| { assert!(refresh(ed)); panel(ui.ctx(), ed, pos2(588.0, 12.0), 560.0); }).textures_delta.clear();
        };
        for _ in 0..3 { run(&mut ed, vec![]); }
        let area = ctx.memory(|m| m.area_rect(egui::Id::new("escultura-painel"))).expect("panel on the screen");
        // The slider is somewhere below the tools: press on the left end of the bar, line by line, until it moves.
        let (steps, before) = (ed.steps(), glb(&ed));
        let x = area.left() + PAD + 24.0;
        let y = (area.top() as i32 + 70..area.bottom() as i32).step_by(4).find(|y| {
            let p = pos2(x, *y as f32);
            run(&mut ed, vec![go(p)]);
            run(&mut ed, vec![press(p, true)]);
            run(&mut ed, vec![go(p - vec2(16.0, 0.0))]);
            if ed.sculpt.draft.is_some() { return true; }
            run(&mut ed, vec![press(p - vec2(16.0, 0.0), false)]);
            false
        }).expect("a slider in the panel") as f32;
        // Pressed: the model is already at 1 m and the text still says 2.
        assert_ne!(glb(&ed), before);
        assert_eq!((text(&ed).as_str(), ed.steps()), (TEXT, steps));
        run(&mut ed, vec![press(pos2(x - 16.0, y), false)]);
        let t = Instant::now();
        while ed.sculpt.draft.is_some() && t.elapsed() < Duration::from_secs(5) { std::thread::sleep(Duration::from_millis(20)); run(&mut ed, vec![]); }
        assert_eq!((text(&ed), ed.steps()), (TEXT.replace("width = 2", "width = 1"), steps + 1));
        let _ = std::fs::remove_dir_all(root(&ed));
    }

    /// The AI writes the text in another program: the model is built again here.
    #[test]
    fn a_text_changed_outside_builds_again() {
        let mut ed = project("outside", TEXT);
        assert!(refresh(&mut ed));
        ed.poll();
        let before = glb(&ed);
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(root(&ed).join("models/stand.sculta"), TEXT.replace("width = 2", "width = 3")).unwrap();
        let t = Instant::now();
        while glb(&ed) == before && t.elapsed() < Duration::from_secs(5) { std::thread::sleep(Duration::from_millis(20)); ed.poll(); }
        assert_ne!(glb(&ed), before);
        assert!(refresh(&mut ed) && ed.sculpt.model.as_ref().unwrap().text.contains("width = 3"));
        // The AI tool writes the text and the model: the Console speaks only of the text.
        std::thread::sleep(Duration::from_millis(20));
        ed.log.clear();
        let wider = TEXT.replace("width = 2", "width = 4");
        sculpt::write_glb(&root(&ed), "models/stand.sculta", &sculpt::build(&wider).unwrap()).unwrap();
        std::fs::write(root(&ed).join("models/stand.sculta"), &wider).unwrap();
        let t = Instant::now();
        while !ed.log.iter().any(|(_, m)| m.contains("stand.sculta")) && t.elapsed() < Duration::from_secs(5) { std::thread::sleep(Duration::from_millis(20)); ed.poll(); }
        let said: Vec<&String> = ed.log.iter().map(|x| &x.1).collect();
        assert!(said.iter().any(|m| m.contains("stand.sculta")) && !said.iter().any(|m| m.contains("stand.glb")), "{said:?}");
        // A text with an error keeps the last model and says what happened.
        let good = glb(&ed);
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(root(&ed).join("models/stand.sculta"), "body = box(1,").unwrap();
        let t = Instant::now();
        while !ed.log.iter().any(|(l, m)| *l == Level::Error && m.contains("stand.sculta")) && t.elapsed() < Duration::from_secs(5) { std::thread::sleep(Duration::from_millis(20)); ed.poll(); }
        assert!(ed.log.iter().any(|(l, m)| *l == Level::Error && m.contains("stand.sculta")), "{:?}", ed.log.len());
        assert_eq!(glb(&ed), good);
        let r = root(&ed);
        ed.doc = None;
        let _ = std::fs::remove_dir_all(r);
    }

    #[test]
    fn a_new_model_gets_a_free_name_and_other_models_have_no_panel() {
        let mut ed = project("new", TEXT);
        let r = root(&ed);
        assert_eq!(create(&r, "stand").unwrap(), "models/stand_2.glb");
        assert!(r.join("models/stand_2.sculta").is_file());
        std::fs::remove_file(r.join("models/stand.sculta")).unwrap();
        ed.doc = Some(Doc::open(&r, None).unwrap());
        assert!(!refresh(&mut ed), "without the text it is a model like any other");
        let _ = std::fs::remove_dir_all(r);
    }
}
