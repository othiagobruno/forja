//! Area central: cena com camera livre e alcas, ou o jogo rodando dentro de uma tela de celular.
use crate::{doc::*, ds::{icons, texts, tokens::{color as tk, radius, size, space, text as tt}, widgets::{Button, Segmented, Variant, icon_button}}};
use bevy::{camera::{ImageRenderTarget, RenderTarget, primitives::Aabb}, ui::{ComputedNode, UiGlobalTransform}, core_pipeline::tonemapping::Tonemapping, input::touch::{TouchInput, TouchPhase}, mesh::skinning::SkinnedMesh, prelude::*, render::render_resource::TextureFormat};
use bevy_egui::{EguiTextureHandle, EguiUserTextures, egui::{self, Align2, Color32, FontId, Pos2, Sense, Stroke, StrokeKind}};
use forja_core::{GameObject, LightKind, Orientation};
use forja_runtime::{Index, Obj, OffscreenTarget, Screen};

pub const DEVICES: [(&str, f32, f32); 4] = [("iPhone", 393.0, 852.0), ("iPhone Pro Max", 440.0, 956.0), ("Android", 412.0, 915.0), ("iPad", 820.0, 1180.0)];

#[derive(Component)]
pub struct EditorCam;
#[derive(Resource)]
pub struct View { pub yaw: f32, pub pitch: f32, pub dist: f32, pub target: Vec3, tex: Option<egui::TextureId>, size: UVec2, drag: Option<Drag>, aim: Option<Aim>, rail: Option<RailPick>, pub ways: bool, touching: bool, fps: f32, stats: bool }
impl Default for View { fn default() -> Self { Self { yaw: 0.6, pitch: 0.55, dist: 22.0, target: Vec3::ZERO, tex: None, size: UVec2::ZERO, drag: None, aim: None, rail: None, ways: false, touching: false, fps: 0.0, stats: true } } }
/// `aim`: ponto para onde o sol mira; mover o sol mantem esse ponto e muda de onde vem a luz.
struct Drag { axis: usize, id: String, from: Transform, parent: GlobalTransform, t0: f32, world: Vec3, aim: Option<Vec3> }
/// Arrastando o alvo do sol: objeto, altura do plano em que o alvo anda e o alvo agora.
struct Aim { id: String, y: f32, at: Vec3 }
/// Arrastando um ponto do trilho de camera: objeto, numero do ponto e onde ele esta no mundo.
struct RailPick { id: String, idx: usize, at: Vec3 }

/// Camera da aba Cena. Sem MSAA: as 4 amostras por pixel custavam ~33 MB de memoria de video com o
/// editor parado (frente LEVE); o FXAA suaviza as bordas sem textura extra.
pub fn spawn_camera(mut cmd: Commands, q: Option<Res<forja_runtime::visual::QualityLevel>>) {
    let mut c = cmd.spawn((EditorCam, Camera3d::default(), Msaa::Off, bevy::anti_alias::fxaa::Fxaa::default(), Camera { is_active: false, ..default() }, Tonemapping::KhronosPbrNeutral, Projection::Perspective(PerspectiveProjection { fov: 50f32.to_radians(), ..default() })));
    // Profundidade para a previa das particulas macias, so com a qualidade alta pedida (FORJA_QUALITY=high).
    if q.is_some_and(|q| q.0 == forja_core::Quality::High) { c.insert(bevy::core_pipeline::prepass::DepthPrepass); }
}

/// Place and size of a mesh, and whether bones move it.
type Piece = (&'static GlobalTransform, &'static Aabb, Has<SkinnedMesh>);
/// Corner `i` (0 to 7) of a box from -1 to 1.
fn corner(i: usize) -> Vec3 { Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 }) }
/// Middle and half of the size of a 3D model, in the space of its object `e`: every mesh that the file brought. An object of
/// the scene under this one has a box of its own. None while the model loads, and for a character: the bones move the skin,
/// and the box of the file does not know where.
fn model_box(e: Entity, g: &GlobalTransform, object: impl Fn(Entity) -> bool, kids: &Query<&Children>, pieces: &Query<Piece, With<Mesh3d>>) -> Option<(Vec3, Vec3)> {
    let back = g.affine().inverse();
    let (mut lo, mut hi, mut todo) = (Vec3::MAX, Vec3::MIN, vec![e]);
    while let Some(x) = todo.pop() {
        if x != e && object(x) { continue; }
        if let Ok(c) = kids.get(x) { todo.extend(c.iter()); }
        let Ok((at, a, skin)) = pieces.get(x) else { continue };
        if skin { return None; }
        let m = back * at.affine();
        for i in 0..8 { let p = m.transform_point3(Vec3::from(a.center) + Vec3::from(a.half_extents) * corner(i)); (lo, hi) = (lo.min(p), hi.max(p)); }
    }
    (lo.x <= hi.x).then(|| ((lo + hi) / 2.0, (hi - lo) / 2.0))
}

/// Estado do motor que a area central le e altera.
#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)] // consultas do Bevy
pub struct Stage<'w, 's> {
    pub view: ResMut<'w, View>,
    images: ResMut<'w, Assets<Image>>,
    textures: ResMut<'w, EguiUserTextures>,
    target: Option<ResMut<'w, OffscreenTarget>>,
    screen: ResMut<'w, Screen>,
    index: Res<'w, Index>,
    cams: Query<'w, 's, (Entity, &'static mut Camera, &'static mut RenderTarget, &'static GlobalTransform, Has<EditorCam>), Or<(With<EditorCam>, With<Obj>)>>,
    things: Query<'w, 's, (&'static Obj, &'static GlobalTransform, Option<&'static Aabb>)>,
    moves: Query<'w, 's, &'static mut Transform, (With<Obj>, Without<EditorCam>)>,
    eye: Single<'w, 's, &'static mut Transform, With<EditorCam>>,
    parents: Query<'w, 's, &'static ChildOf>,
    /// What the file of a 3D model put in the scene, for the box of the selected object
    kids: Query<'w, 's, &'static Children>,
    pieces: Query<'w, 's, Piece, With<Mesh3d>>,
    rays: MeshRayCast<'w, 's>,
    touch: MessageWriter<'w, TouchInput>,
    gizmos: Gizmos<'w, 's>,
    clock: Res<'w, Time<Real>>,
    sky: Res<'w, ClearColor>,
    ways: ResMut<'w, forja_runtime::nav::ShowArea>,
    /// Nos de tela de cada objeto e as caixas que o motor calculou (montar a tela arrastando)
    ui_nodes: Query<'w, 's, (&'static forja_runtime::OwnedBy, &'static ComputedNode, &'static UiGlobalTransform, Option<&'static InheritedVisibility>, Option<&'static Children>)>,
    nodes: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
    /// Cena aberta: o tamanho das regioes (peca 20) para desenhar a grade delas
    current: Res<'w, forja_runtime::Current>,
    /// Cena grande no editor: o ponto que a camera olha e o objeto escolhido dizem que regioes ficam carregadas
    region_eye: ResMut<'w, forja_runtime::region::Eye>,
    region_wanted: ResMut<'w, forja_runtime::region::Wanted>,
    /// Jogando: qual camera virtual esta no comando (camera_info().live)
    scripts: Option<Res<'w, forja_runtime::script::Scripts>>,
}

impl Stage<'_, '_> {
    /// Deixa a imagem do tamanho exato em que ela aparece, para ficar nitida.
    fn fit(&mut self, logical: egui::Vec2, scale: f32) -> egui::TextureId {
        let px = UVec2::new((logical.x * scale).round().max(8.0) as u32, (logical.y * scale).round().max(8.0) as u32);
        // So quando muda: Screen mudada refaz o estilo e o layout de todas as telas do jogo (8 ms por quadro numa cena grande).
        let size = Vec2::new(logical.x, logical.y);
        if self.screen.0 != size { self.screen.0 = size; }
        if self.view.size != px || self.view.tex.is_none() {
            let img = self.images.add(Image::new_target_texture(px.x, px.y, TextureFormat::Rgba8UnormSrgb, None));
            let tex = self.textures.add_image(EguiTextureHandle::Strong(img.clone()));
            if let Some(t) = &mut self.target {
                self.textures.remove_image(t.image.id());
                t.image = img;
            }
            self.view.tex = Some(tex);
            self.view.size = px;
        }
        if let Some(t) = &mut self.target {
            if t.scale != scale { t.scale = scale; }
            for (_, _, mut r, ..) in &mut self.cams {
                let same = matches!(&*r, RenderTarget::Image(i) if i.handle == t.image && i.scale_factor == scale);
                if !same { *r = RenderTarget::Image(ImageRenderTarget { handle: t.image.clone(), scale_factor: scale }); }
            }
        }
        self.view.tex.unwrap()
    }
    fn activate(&mut self, editor: bool) {
        for (_, mut c, _, _, e) in &mut self.cams { let want = e == editor; if c.is_active != want { c.is_active = want; } }
    }
}

pub fn game(ui: &mut egui::Ui, ed: &mut Ed, st: &mut Stage) {
    let area = ui.available_rect_before_wrap();
    ui.painter().rect_filled(area, 0, tk::BG_APP);
    let (_, mut w, mut h) = DEVICES[ed.device];
    if ed.landscape { (w, h) = (h, w); }
    let bezel = 12.0;
    let k = ((area.width() - 48.0) / w).min((area.height() - 48.0) / h).max(0.1);
    let rect = egui::Rect::from_center_size(area.center(), egui::vec2(w * k, h * k));
    st.ways.on = false;
    st.activate(false);
    let tex = st.fit(egui::vec2(w, h), k * ui.ctx().pixels_per_point());
    let p = ui.painter();
    // Moldura do aparelho: borda fina, verde so enquanto o jogo roda.
    p.rect_filled(rect.expand(bezel), DEVICE_RADIUS + bezel as u8, tk::BG_SIDEBAR);
    p.rect_stroke(rect.expand(bezel), DEVICE_RADIUS + bezel as u8, Stroke::new(1.0, if ed.mode == Mode::Play { tk::SUCCESS } else { tk::BORDER_SUBTLE }), StrokeKind::Outside);
    egui::Image::new((tex, rect.size())).corner_radius(DEVICE_RADIUS).paint_at(ui, rect);
    if ed.mode == Mode::Play { stats(ui, area, st); }
    let r = ui.allocate_rect(rect, Sense::click_and_drag());
    if ed.mode != Mode::Play || ed.montar {
        // Montar tela ligado com o dedo no jogo: o jogo ve o dedo sair, nao fica preso.
        if st.view.touching { st.touch.write(TouchInput { phase: TouchPhase::Ended, position: Vec2::ZERO, window: Entity::PLACEHOLDER, force: None, id: 1 }); }
        st.view.touching = false;
        let t0 = std::time::Instant::now();
        // Parado, em pausa ou com Montar tela: os itens de tela se escolhem, arrastam e mudam de tamanho aqui.
        let tela = super::screens::Tela { min: rect.min, k, size: [w, h], aparelho: DEVICES[ed.device].0 };
        let (itens, motor) = screen_items(ed, st, &tela);
        let motor: Vec<(String, egui::Rect)> = motor.into_iter().map(|(id, r)| (id, tela.rect(r))).collect();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("montar-tela-motor"), motor));
        // "Jogar aqui" so na tela vazia: em cima dos itens ele atrapalharia escolher.
        if ed.mode == Mode::Edit && itens.is_empty() {
            let t = egui::Rect::from_center_size(rect.center(), egui::vec2(160.0, 40.0));
            if ui.put(t, Button::new(texts::jogo::JOGAR_AQUI.get()).icon(icons::PLAY).variant(Variant::Primary)).clicked() { ed.acts.push(Act::Play); }
        }
        let sel = ed.selected.clone();
        for m in super::screens::montar(ui, &r, &tela, &itens, sel.as_deref()) {
            match m {
                super::screens::Mudanca::Escolher(s) => ed.selected = s,
                super::screens::Mudanca::Mexer(id, ps) => ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { super::screens::aplicar(o, &ps); }),
                super::screens::Mudanca::Soltou => ed.commit(true),
            }
        }
        if super::screens::arrastando(ui.ctx()) { ed.hold(); }
        // Custo do montar neste quadro (autoteste e bench), em microssegundos.
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("montar-tela-us"), t0.elapsed().as_secs_f32() * 1e6));
        return;
    }
    // O mouse vira um dedo. O jogo recebe o mesmo evento que receberia no celular.
    let (down, pos) = ui.input(|i| (i.pointer.primary_down(), i.pointer.interact_pos()));
    let Some(pos) = pos else { return };
    let at = Vec2::new((pos.x - rect.left()) / k, (pos.y - rect.top()) / k);
    let phase = if down && !st.view.touching && r.contains_pointer() { TouchPhase::Started } else if down && st.view.touching { TouchPhase::Moved } else if st.view.touching { TouchPhase::Ended } else { return };
    st.view.touching = phase != TouchPhase::Ended;
    st.touch.write(TouchInput { phase, position: at, window: Entity::PLACEHOLDER, force: None, id: 1 });
}

/// Itens de tela dos objetos da cena que o motor esta mostrando, na ordem da cena (o ultimo fica por cima), e a
/// caixa que o motor desenhou para cada um (pixels do aparelho; o autoteste confere com a conta do editor).
/// O texto nao tem tamanho na cena: a caixa dele vem das letras que o motor desenhou (filhos do no dele).
type Items = Vec<(String, Vec<super::screens::Peca>)>;
fn screen_items(ed: &Ed, st: &Stage, tela: &super::screens::Tela) -> (Items, Vec<(String, [f32; 4])>) {
    let Some(d) = &ed.doc else { return Default::default() };
    let caixa = |n: &ComputedNode, t: &UiGlobalTransform| { let (c, s) = (t.to_scale_angle_translation().2 * n.inverse_scale_factor, n.size * n.inverse_scale_factor); [c.x - s.x / 2.0, c.y - s.y / 2.0, s.x, s.y] };
    let junta = |a: Option<[f32; 4]>, b: [f32; 4]| Some(match a { None => b, Some(a) => { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y] } });
    // id -> (caixa das letras, caixa do motor)
    type Caixas = (Option<[f32; 4]>, Option<[f32; 4]>);
    let mut vivos: std::collections::HashMap<&str, Caixas> = Default::default();
    for (own, n, t, vis, ch) in &st.ui_nodes {
        if vis.is_some_and(|v| !v.get()) || n.size.x <= 0.0 { continue; }
        let Ok((o, ..)) = st.things.get(own.0) else { continue };
        let Some(def) = d.scene.objects.iter().find(|x| x.id == o.def.id) else { continue };
        let v = vivos.entry(def.id.as_str()).or_default();
        if def.components.text.is_some() {
            for c in ch.into_iter().flatten() { if let Ok((n, t)) = st.nodes.get(*c) && n.size.x > 0.0 { v.0 = junta(v.0, caixa(n, t)); } }
        } else { v.1 = junta(v.1, caixa(n, t)); }
    }
    let pai = |id: &str| d.scene.objects.iter().find(|x| x.id == id).cloned();
    let itens = d.scene.objects.iter().filter_map(|o| { let t = vivos.get(o.id.as_str())?.0; let ps = super::screens::pecas(o, tela, &pai, t); (!ps.is_empty()).then(|| (o.id.clone(), ps)) }).collect();
    (itens, vivos.into_iter().filter_map(|(id, v)| Some((id.to_string(), v.1.or(v.0)?))).collect())
}

/// Canto da tela do aparelho, como num celular de verdade (nao e um raio de interface).
const DEVICE_RADIUS: u8 = 24;

/// FPS e objetos no canto da aba Jogo, fora da tela do aparelho. Clicar alterna entre curto e completo.
fn stats(ui: &mut egui::Ui, area: egui::Rect, st: &mut Stage) {
    let dt = st.clock.delta_secs();
    if dt > 0.0 { st.view.fps = if st.view.fps == 0.0 { 1.0 / dt } else { st.view.fps * 0.9 + 0.1 / dt }; }
    let fps = st.view.fps.round();
    let t = if st.view.stats { format!("{fps} fps · {:.1} ms · {} objetos", 1000.0 / st.view.fps.max(1.0), st.things.iter().count()) } else { format!("{fps} fps") };
    let r = pill(ui.painter(), area.left_top() + egui::vec2(space::S12, space::S12), Align2::LEFT_TOP, &t, &mut vec![]);
    if ui.interact(r, ui.id().with("fps"), Sense::click()).on_hover_text(texts::jogo::MOSTRAR_FPS).clicked() { st.view.stats = !st.view.stats; }
}

/// Ferramentas Mover, Girar e Escala flutuando no canto superior esquerdo da cena.
fn tools(ui: &mut egui::Ui, rect: egui::Rect, ed: &mut Ed) {
    const ALL: [Tool; 3] = [Tool::Move, Tool::Rotate, Tool::Scale];
    let opts = [(icons::MOVE, texts::cena::FERRAMENTA_MOVER.get(), "W"), (icons::ROTATE, texts::cena::FERRAMENTA_GIRAR.get(), "E"), (icons::SCALE, texts::cena::FERRAMENTA_ESCALA.get(), "R")];
    let mut i = ALL.iter().position(|t| *t == ed.tool).unwrap_or(0);
    egui::Area::new(ui.id().with("ferramentas")).fixed_pos(rect.left_top() + egui::vec2(space::S12, space::S12)).show(ui.ctx(), |ui| {
        ui.horizontal(|ui| {
            // Choosing one here, like W, E and R, puts the brush and the modeling tools away.
            if ui.add(Segmented::new(&mut i, &opts)).clicked() { super::brush::desligar(ui.ctx()); ed.sculpt.off(); }
            ed.tool = ALL[i];
            // Previa dos efeitos: so aparece quando a cena tem algum (particulas ou visual da camera).
            let any = ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.components.particles.is_some() || o.components.visual.is_some()));
            if any {
                let b = icon_button(egui_phosphor::regular::SPARKLE, texts::cena::PREVIA.get()).variant(if ed.preview { Variant::Primary } else { Variant::Secondary });
                if ui.add(b).on_hover_text(texts::cena::PREVIA_DICA).clicked() { ed.preview = !ed.preview; }
            }
        });
    });
}

/// Botao que mostra onde os agentes conseguem andar. So aparece quando a cena tem algum.
fn ways(ui: &mut egui::Ui, rect: egui::Rect, ed: &Ed, st: &mut Stage) {
    let any = ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.components.nav_agent.is_some()));
    let at = rect.left_top() + egui::vec2(space::S12, space::S12 + if ed.mode == Mode::Edit { size::CONTROL_MD + space::S12 } else { 0.0 });
    if any {
        egui::Area::new(ui.id().with("caminhos")).fixed_pos(at).show(ui.ctx(), |ui| {
            let b = icon_button(egui_phosphor::regular::PATH, texts::cena::VER_CAMINHOS.get()).variant(if st.view.ways { Variant::Primary } else { Variant::Secondary });
            if ui.add(b).clicked() { st.view.ways = !st.view.ways; }
        });
    }
    let on = any && st.view.ways;
    if st.ways.on != on { st.ways.on = on; ui.ctx().request_repaint(); }
    // So pede quadros enquanto calcula; pronto, a cena volta a ficar parada.
    if on && st.ways.busy {
        pill(ui.painter(), at + egui::vec2(size::CONTROL_MD + space::S12, 0.0), Align2::LEFT_TOP, texts::cena::CALCULANDO_CAMINHOS.get(), &mut vec![]);
        ui.ctx().request_repaint();
    }
}

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
const COLORS: [Color32; 3] = tk::AXIS;
const AXIS_NAMES: [&str; 3] = ["X", "Y", "Z"];
/// Limite de inclinacao da camera: perto de 90 graus, sem virar de cabeca para baixo.
const PITCH_MAX: f32 = 1.55;

pub fn scene(ui: &mut egui::Ui, ed: &mut Ed, st: &mut Stage) {
    let rect = ui.available_rect_before_wrap();
    if rect.width() < 20.0 || rect.height() < 20.0 { return; }
    st.activate(true);
    let tex = st.fit(rect.size(), ui.ctx().pixels_per_point());
    egui::Image::new((tex, rect.size())).paint_at(ui, rect);
    let r = ui.allocate_rect(rect, Sense::click_and_drag());
    let p = ui.painter().with_clip_rect(rect);

    // Camera livre.
    let (scroll, pinch, delta, alt, shift) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta(), i.pointer.delta(), i.modifiers.alt, i.modifiers.shift));
    if r.hovered() { st.view.dist = (st.view.dist * (-scroll * 0.002).exp() / pinch).clamp(0.5, 400.0); }
    let rot = cam_rot(&st.view);
    // Pincel do mapa de blocos ligado: o arrasto pinta (direito apaga); a vista anda pelo botao do meio, ⌥ e a roda.
    let brush = ed.born().is_none() && super::brush::ligado(ui.ctx(), ed.selected.as_deref()) && ed.object().is_some_and(|o| o.components.tilemap.is_some());
    let pan = r.dragged_by(egui::PointerButton::Middle) || (!brush && r.dragged_by(egui::PointerButton::Secondary)) || (alt && r.dragged());
    if pan { let s = st.view.dist * 0.0013; st.view.target += rot * Vec3::new(-delta.x * s, delta.y * s, 0.0); }
    else if r.dragged_by(egui::PointerButton::Primary) && st.view.drag.is_none() && st.view.aim.is_none() && st.view.rail.is_none() && super::paths::estado(ui.ctx()).drag.is_none() && !brush && !ed.sculpt.holding() { st.view.yaw -= delta.x * 0.006; st.view.pitch = (st.view.pitch + delta.y * 0.006).clamp(-PITCH_MAX, PITCH_MAX); }
    let rot = cam_rot(&st.view);
    **st.eye = Transform { translation: st.view.target + rot * Vec3::Z * st.view.dist, rotation: rot, scale: Vec3::ONE };
    grid(&mut st.gizmos, &st.view, st.sky.0);
    // Cena em regioes: a grade delas na cor de destaque, discreta. Cena grande carrega em volta do ponto que a camera
    // olha e da regiao do objeto escolhido.
    if st.region_eye.0 != Some(st.view.target) { st.region_eye.0 = Some(st.view.target); }
    if st.region_wanted.0 != ed.selected { st.region_wanted.0 = ed.selected.clone(); }
    if let Some(r) = st.current.scene.as_ref().and_then(|s| s.settings.regions.as_ref()).filter(|r| r.size > 0.0) {
        let n = ((st.view.dist * 4.0 / r.size).ceil() as u32).clamp(4, 40) * 2;
        // Numero par de casas em volta de um multiplo do tamanho: as linhas caem nas bordas das regioes.
        let c = Vec3::new((st.view.target.x / r.size).round() * r.size, 0.02, (st.view.target.z / r.size).round() * r.size);
        let flat = Isometry3d::new(c, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        let c = tk::ACCENT;
        st.gizmos.grid(flat, UVec2::splat(n), Vec2::splat(r.size), Color::srgba_u8(c.r(), c.g(), c.b(), 110));
    }

    // A projecao usa a posicao ja atualizada, nao a do quadro anterior.
    let Some((_, cam, ..)) = st.cams.iter().find(|c| c.4) else { return };
    let cam = cam.clone();
    let eye = GlobalTransform::from(**st.eye);
    let show = |w: Vec3| cam.world_to_viewport(&eye, w).ok().map(|v| Pos2::new(rect.left() + v.x, rect.top() + v.y));
    let ray_at = |m: Pos2| cam.viewport_to_world(&eye, Vec2::new(m.x - rect.left(), m.y - rect.top())).ok();
    let mouse = ui.input(|i| i.pointer.interact_pos()).filter(|m| rect.contains(*m));
    // Molde arrastado de Arquivos (§1.3): contorno na vista e, solto, a copia nasce no chao embaixo do mouse.
    if r.dnd_hover_payload::<super::prefab::MoldDrag>().is_some() { p.rect_stroke(rect.shrink(1.0), 0, Stroke::new(2.0, tk::ACCENT), egui::StrokeKind::Inside); }
    if egui::DragAndDrop::has_payload_of_type::<super::prefab::MoldDrag>(ui.ctx()) && let Some(m) = r.dnd_release_payload::<super::prefab::MoldDrag>() {
        let at = mouse.and_then(&ray_at).and_then(|ray| (ray.direction.y < -1e-4).then(|| ray.origin + *ray.direction * (-ray.origin.y / ray.direction.y))).unwrap_or(st.view.target);
        super::prefab::place(ed, &m.0, (at * 100.0).round().to_array().map(|v| v / 100.0), None);
    }

    // Objetos sem forma visivel ganham uma etiqueta que tambem seleciona.
    let mut chips: Vec<(String, Pos2)> = vec![];
    let mut dots = vec![];
    for (o, g, _) in &st.things {
        let c = &o.def.components;
        // The object of `scatter` is not drawn, only its copies: without the label there would be nothing to click.
        if c.scatter.is_none() && (c.mesh.is_some() || c.model.is_some() || c.sprite.is_some() || c.tilemap.is_some() || c.text.is_some() || c.button.is_some() || c.joystick.is_some() || c.bar.is_some()) { continue; }
        if let Some(q) = show(g.translation()) { dots.push((o.def.id.clone(), q, super::inspector::dot(c), is_sun(&o.def))); }
    }
    // De cima para baixo: quem esta mais abaixo desce o rotulo se encostar no de cima.
    dots.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
    let mut placed = vec![];
    for (id, q, col, sunny) in dots {
        // O sol ganha icone proprio em sun(); os outros, o ponto colorido.
        if !sunny { p.circle(q, 5.0, col, Stroke::new(1.5, Color32::BLACK)); }
        pill(&p, q + egui::vec2(space::S12, 0.0), Align2::LEFT_CENTER, &id, &mut placed);
        chips.push((id, q));
    }
    let boxed = |id: &str, col: Color32, w: f32| {
        let Some(&e) = st.index.0.get(id) else { return };
        let Ok((o, g, a)) = st.things.get(e) else { return };
        // The object of `scatter` is not drawn, and its copies cover a whole area: it keeps the common box.
        let model = || o.def.components.scatter.is_none().then(|| model_box(e, g, |x| st.things.contains(x), &st.kids, &st.pieces)).flatten();
        let (c, h) = a.map(|a| (Vec3::from(a.center), Vec3::from(a.half_extents))).or_else(model).unwrap_or((Vec3::ZERO, Vec3::splat(0.4)));
        let v: Vec<Option<Pos2>> = (0..8).map(|i| show(g.transform_point(c + h * corner(i)))).collect();
        for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] { if let (Some(a), Some(b)) = (v[a], v[b]) { p.line_segment([a, b], Stroke::new(w, col)); } }
    };
    if let Some(d) = &ed.doc { for (id, t) in &d.flash { boxed(id, tk::INFO.gamma_multiply((1.0 - t.elapsed().as_secs_f32() / 2.5).max(0.0)), 2.0); } }
    if let Some(s) = &ed.selected { boxed(s, tk::ACCENT, 1.5); }
    emitter(&p, ed, st, &show);
    let sun_hot = sun(&p, ui, &r, ed, st, &show, &ray_at, mouse);
    let rail_hot = rail(&p, ui, &r, ed, st, &show, &ray_at, mouse, shift);
    let path_hot = paths(&p, ui, &r, ed, st, &show, &ray_at, mouse, shift);
    let brush_hot = tiles(&p, ui, &r, ed, st, &show, &ray_at, mouse, rect);
    let sculpt_hot = sculpt(&p, ui, &r, ed, st, &show, &ray_at, mouse, rect);
    camera_marks(&p, ed, st, &show);
    virtual_cameras(&p, ed, st, &show);

    // Alcas do objeto selecionado.
    let sel = ed.selected.clone().and_then(|s| { let e = *st.index.0.get(&s)?; let g = *st.things.get(e).ok()?.1; Some((s, e, g)) })
        .filter(|_| ed.mode == Mode::Edit && !brush && ed.sculpt.tool == super::sculpt::Tool::Off && ed.object().is_some_and(|o| { let c = &o.components; c.text.is_none() && c.button.is_none() && c.joystick.is_none() && c.bar.is_none() }));
    let mut hot = None;
    if let Some((id, e, g)) = &sel {
        let o = g.translation();
        let len = (eye.translation() - o).length() * 0.16;
        let Some(c) = show(o) else { return };
        for i in 0..3 {
            let line: Vec<Pos2> = if ed.tool == Tool::Rotate {
                (0..=48).filter_map(|k| { let a = k as f32 / 48.0 * std::f32::consts::TAU; show(o + (AXES[(i + 1) % 3] * a.cos() + AXES[(i + 2) % 3] * a.sin()) * len) }).collect()
            } else { show(o + axis_dir(ed.tool, g, i) * len).map(|q| vec![c, q]).unwrap_or_default() };
            let near = mouse.is_some_and(|m| line.windows(2).any(|s| seg_dist(m, s[0], s[1]) < 7.0));
            let on = st.view.drag.as_ref().map(|d| d.axis == i).unwrap_or(near && hot.is_none());
            if near && hot.is_none() { hot = Some(i); }
            let s = Stroke::new(if on { 4.5 } else { 2.8 }, if on { tk::WARNING } else { COLORS[i] });
            for w in line.windows(2) { p.line_segment([w[0], w[1]], s); }
            if let (true, Some(q)) = (ed.tool != Tool::Rotate, line.last()) {
                if ed.tool == Tool::Scale { p.rect_filled(egui::Rect::from_center_size(*q, egui::vec2(11.0, 11.0)), 2, s.color); } else { p.circle_filled(*q, 6.5, s.color); }
            }
        }
        if r.drag_started_by(egui::PointerButton::Primary) && !alt && let Some(axis) = ui.input(|i| i.pointer.press_origin()).and_then(|m| hot_at(m, &show, ed.tool, g, o, len)).or(hot) && let Some(ray) = mouse.and_then(&ray_at) && let Ok(t) = st.moves.get(*e) {
            let parent = st.parents.get(*e).ok().and_then(|p| st.things.get(p.parent()).ok()).map(|x| *x.1).unwrap_or_default();
            let t0 = measure(ed.tool, ray, o, axis_dir(ed.tool, g, axis), axis);
            let aim = ed.object().filter(|o| ed.tool == Tool::Move && aims(o)).map(|o| aim_point(g, o));
            st.view.drag = Some(Drag { axis, id: id.clone(), from: *t, parent, t0, world: o, aim });
        }
        if let Some(d) = &st.view.drag && let Some(ray) = ui.input(|i| i.pointer.interact_pos()).and_then(&ray_at) && let Ok(mut t) = st.moves.get_mut(*e) {
            let dir = axis_dir(ed.tool, g, d.axis);
            let mut v = measure(ed.tool, ray, d.world, dir, d.axis) - d.t0;
            let pr = d.parent.to_scale_rotation_translation().1;
            if v.is_finite() {
                match ed.tool {
                    Tool::Move => {
                        if shift { v = (v * 2.0).round() / 2.0; }
                        t.translation = d.parent.affine().inverse().transform_point3(d.world + dir * v);
                        if let Some(w) = d.aim.and_then(|a| look(d.world + dir * v, a)) { t.rotation = (pr.inverse() * w).normalize(); }
                    }
                    Tool::Rotate => { if shift { let s = 15f32.to_radians(); v = (v / s).round() * s; } t.rotation = (pr.inverse() * Quat::from_axis_angle(AXES[d.axis], v) * pr * d.from.rotation).normalize(); }
                    Tool::Scale => { let mut s = d.from.scale; s[d.axis] = (s[d.axis] * (1.0 + v / len)).max(0.02); if shift { s = Vec3::splat(s[d.axis]); } t.scale = s; }
                }
                let (id, n) = (d.id.clone(), *t);
                let tool = ed.tool;
                let aim = d.aim;
                ed.edit_quiet(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { write_back(o, n, tool); if let Some(a) = aim { aim_at(o, n, a); } });
            }
        }
    }
    if !r.dragged() && (st.view.drag.take().is_some() | st.view.aim.take().is_some() | st.view.rail.take().is_some()) { ed.commit(true); ed.acts.push(Act::Show); }

    if r.clicked() && let Some(m) = mouse && hot.is_none() && !sun_hot && !rail_hot && !path_hot && !brush_hot && !sculpt_hot {
        let chip = chips.iter().find(|(_, q)| q.distance(m) < 11.0).map(|c| c.0.clone());
        let hit = chip.or_else(|| {
            let ray = ray_at(m)?;
            let mut e = st.rays.cast_ray(ray, &MeshRayCastSettings::default()).first()?.0;
            loop { if let Ok((o, ..)) = st.things.get(e) { return Some(o.def.id.clone()); } e = st.parents.get(e).ok()?.parent(); }
        });
        ed.selected = hit;
    }
    let f = ui.input(|i| i.key_pressed(egui::Key::F)) && !ui.ctx().egui_wants_keyboard_input();
    if (f || r.double_clicked()) && let Some((_, _, g)) = &sel { st.view.target = g.translation(); st.view.dist = st.view.dist.min(14.0); }
    orientation_gizmo(ui, rect, &mut st.view);
    pill(&p, rect.left_bottom() + egui::vec2(space::S12, -space::S12), Align2::LEFT_BOTTOM, texts::cena::DICA_NAVEGACAO.get(), &mut vec![]);
    if ed.mode == Mode::Edit { tools(ui, rect, ed); }
    ways(ui, rect, ed, st);
    look_through(ui, rect, ed, st);
}

/// Trilho de camera do objeto selecionado: o caminho suave e os pontos numerados, que se arrastam no chao
/// (com Shift, sobem e descem). Desenho parado, so com o trilho selecionado.
#[allow(clippy::too_many_arguments)] // mesmo jeito do sol: pintor, entrada, estado e projecao
fn rail(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, st: &mut Stage, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, shift: bool) -> bool {
    let Some(id) = ed.selected.clone() else { return false };
    let Some(def) = ed.object().and_then(|o| o.components.camera_rail.clone()) else { return false };
    let Some(g) = st.index.0.get(&id).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return false };
    let col = tk::INFO;
    let line: Vec<Pos2> = def.curve(16).into_iter().filter_map(|v| show(g.transform_point(Vec3::from(v)))).collect();
    if line.len() > 1 { p.add(egui::Shape::line(line, Stroke::new(2.0, col))); }
    let mut hot = false;
    for (i, v) in def.points.iter().enumerate() {
        let picked = st.view.rail.as_ref().filter(|d| d.id == id && d.idx == i).map(|d| d.at);
        let w = picked.unwrap_or_else(|| g.transform_point(Vec3::from(*v)));
        let Some(q) = show(w) else { continue };
        let near = mouse.is_some_and(|m| m.distance(q) < 9.0);
        hot |= near;
        p.circle(q, if near || picked.is_some() { 8.0 } else { 6.5 }, tk::BG_ELEVATED, Stroke::new(2.0, if picked.is_some() { tk::WARNING } else { col }));
        p.text(q, Align2::CENTER_CENTER, (i + 1).to_string(), FontId::proportional(tt::CAPTION), tk::TEXT_PRIMARY);
        if i == 0 { pill(p, q + egui::vec2(space::S12, -space::S12), Align2::LEFT_BOTTOM, texts::cena::DICA_TRILHO.get(), &mut vec![]); }
        if ed.mode == Mode::Edit && r.drag_started_by(egui::PointerButton::Primary) && ui.input(|x| x.pointer.press_origin()).is_some_and(|m| m.distance(q) < 9.0) {
            st.view.rail = Some(RailPick { id: id.clone(), idx: i, at: w });
        }
    }
    let Some(d) = st.view.rail.as_mut().filter(|d| d.id == id) else { return hot };
    if let Some(ray) = mouse.and_then(ray_at) {
        let (o, dir) = (ray.origin, *ray.direction);
        if shift {
            // Sobe e desce num plano em pe, de frente para a vista.
            let n = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
            let den = dir.dot(n);
            if den.abs() > 1e-4 { let k = (d.at - o).dot(n) / den; if k > 0.0 { d.at.y = (o + dir * k).y; } }
        } else if dir.y.abs() > 1e-4 {
            // Anda num plano deitado, na altura em que o ponto estava.
            let k = (d.at.y - o.y) / dir.y;
            if k > 0.0 { let h = o + dir * k; (d.at.x, d.at.z) = (h.x, h.z); }
        }
    }
    let local = g.affine().inverse().transform_point3(d.at).to_array().map(|v| (v * 1000.0).round() / 1000.0);
    let idx = d.idx;
    ed.edit_quiet(|s| if let Some(pt) = s.objects.iter_mut().find(|o| o.id == id).and_then(|o| o.components.camera_rail.as_mut()).and_then(|r| r.points.get_mut(idx)) { *pt = local; });
    true
}

/// Rede de caminhos do objeto selecionado (panels/paths.rs): desenha e aplica o que a pessoa fez. Arrastar
/// so muda a tela (edit_quiet) e vira um passo ao soltar; inserir e apagar sao um passo cada.
#[allow(clippy::too_many_arguments)] // mesmo jeito do trilho
fn paths(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, st: &mut Stage, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, shift: bool) -> bool {
    use super::paths::{self, Mudanca};
    // Sem rede selecionada, esquece o ponto escolhido (Delete volta a apagar o objeto).
    let Some(net) = ed.object().and_then(|o| o.components.path_graph.clone()) else { if !paths::estado(ui.ctx()).id.is_empty() { paths::soltar(ui.ctx()); } return false };
    let Some(id) = ed.selected.clone() else { return false };
    let Some(g) = st.index.0.get(&id).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return false };
    let (hot, changes) = paths::rede(p, ui, r, &id, &net, g.affine(), show, ray_at, mouse, shift, ed.mode == Mode::Edit);
    let with = |s: &mut forja_core::Scene, f: &dyn Fn(&mut forja_core::PathGraph)| if let Some(n) = s.objects.iter_mut().find(|o| o.id == id).and_then(|o| o.components.path_graph.as_mut()) { f(n); };
    for c in changes {
        match c {
            Mudanca::Mover(i, at) => ed.edit_quiet(|s| with(s, &|n| if let Some(pt) = n.points.get_mut(i) { *pt = at; })),
            Mudanca::Soltou => { ed.commit(true); ed.acts.push(Act::Show); }
            Mudanca::Inserir(k, at) => { ed.edit(|s| with(s, &|n| { paths::inserir(n, k, at); })); ed.commit(true); }
            Mudanca::Apagar(i) => { ed.edit(|s| with(s, &|n| paths::apagar(n, i))); ed.commit(true); }
        }
    }
    hot
}

/// Pincel do mapa de blocos selecionado (panels/brush.rs): painel "Blocos" abaixo da bussola dos eixos, desenho na
/// cena e o que a pessoa fez. Uma pincelada e um passo de desfazer (ao soltar); balde e "Bloqueia passagem", um
/// passo cada. Jogando, o mapa e a colisao mudam no jogo e ficam na cena ao parar. Sem o mapa selecionado nada roda.
#[allow(clippy::too_many_arguments)] // mesmo jeito do trilho
fn tiles(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, st: &Stage, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, rect: egui::Rect) -> bool {
    use super::brush::{self, Mudanca};
    let t0 = std::time::Instant::now();
    let ctx = ui.ctx();
    // Parado ou jogando (o mapa muda no jogo na hora, com a colisao); objeto criado pelo jogo nao se pinta.
    if ed.born().is_some() || !ed.object().is_some_and(|o| o.components.tilemap.is_some()) { if !brush::estado(ctx).id.is_empty() { brush::soltar(ctx); } return false; }
    let (Some(id), Some(d)) = (ed.selected.clone(), ed.doc.as_ref()) else { return false };
    let Some(g) = st.index.0.get(&id).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return false };
    let root = d.root.clone();
    let Some(m) = ed.object().and_then(|o| o.components.tilemap.as_ref()) else { return false };
    // Chip da posicao acima da dica de navegacao; painel abaixo da bussola (que vai ate ~92 pt do topo).
    let canto = rect.left_bottom() + egui::vec2(space::S12, -space::S12 - size::CONTROL_MD - space::S8);
    let (hot, mut changes) = brush::cena(p, ui, r, &root, &id, m, g.affine(), show, ray_at, mouse, canto);
    changes.extend(brush::painel(ctx, rect.right_top() + egui::vec2(-space::S12, 104.0), rect.height() - 104.0 - space::S12, &root, &id, m));
    let with = |s: &mut forja_core::Scene, f: &dyn Fn(&mut forja_core::Tilemap)| if let Some(t) = s.objects.iter_mut().find(|o| o.id == id).and_then(|o| o.components.tilemap.as_mut()) { f(t); };
    for c in changes {
        match c {
            Mudanca::Pintar(map) => ed.edit(|s| with(s, &|t| t.map = map.clone())),
            Mudanca::Soltou => ed.commit(true),
            Mudanca::Preencher(map) => { ed.edit(|s| with(s, &|t| t.map = map.clone())); ed.commit(true); }
            Mudanca::Solidos(x) => { ed.edit(|s| with(s, &|t| t.solid_tiles = Some(x.clone()))); ed.commit(true); }
        }
    }
    // Pincelada parada no meio: o passo de desfazer so fecha ao soltar.
    if brush::estado(ctx).pintando { ed.hold(); }
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("pincel-us"), t0.elapsed().as_secs_f32() * 1e6));
    hot
}

/// Object with a model made from text selected (panels/sculpt.rs): the measures panel, below the axis compass, and the
/// tools that pull, border and round its faces. Works stopped and playing. Without such a model nothing runs.
#[allow(clippy::too_many_arguments)] // mesmo jeito do trilho
fn sculpt(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, st: &Stage, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, rect: egui::Rect) -> bool {
    use super::sculpt;
    let t0 = std::time::Instant::now();
    if !sculpt::refresh(ed) { return false; }
    let Some(g) = ed.selected.as_ref().and_then(|id| st.index.0.get(id)).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return false };
    let hot = sculpt::scene(p, ui, r, ed, g.affine(), show, ray_at, mouse);
    sculpt::panel(ui.ctx(), ed, rect.right_top() + egui::vec2(-space::S12, 104.0), rect.height() - 104.0 - space::S12);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("escultura-us"), t0.elapsed().as_secs_f32() * 1e6));
    hot
}

/// Camera de cinema selecionada: caixa dos limites (min e max) e linhas ate quem ela segue e olha.
fn camera_marks(p: &egui::Painter, ed: &Ed, st: &Stage, show: &impl Fn(Vec3) -> Option<Pos2>) {
    let Some(rig) = ed.object().and_then(|o| o.components.camera_rig.as_ref()) else { return };
    let Some(g) = ed.selected.as_ref().and_then(|s| st.index.0.get(s)).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return };
    let stroke = Stroke::new(1.5, tk::INFO.gamma_multiply(0.8));
    if rig.min.is_some() || rig.max.is_some() {
        // O jogo usa cada canto sozinho: sem o outro, a caixa vai 20 m alem da camera daquele lado.
        let at = g.translation();
        let a = rig.min.map(Vec3::from).unwrap_or_else(|| at.min(rig.max.map_or(at, Vec3::from)) - Vec3::splat(20.0));
        let b = rig.max.map(Vec3::from).unwrap_or_else(|| at.max(rig.min.map_or(at, Vec3::from)) + Vec3::splat(20.0));
        let c = |i: usize| Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z });
        for (i, j) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
            if let (Some(x), Some(y)) = (show(c(i)), show(c(j))) { p.extend(egui::Shape::dashed_line(&[x, y], stroke, 6.0, 4.0)); }
        }
    }
    let Some(from) = show(g.translation()) else { return };
    for t in [&rig.follow, &rig.look_at, &rig.focus].into_iter().flatten() {
        if let Some(q) = st.index.0.get(t).and_then(|e| st.things.get(*e).ok()).and_then(|x| show(x.1.translation())) { p.extend(egui::Shape::dashed_line(&[from, q], stroke, 6.0, 4.0)); }
    }
}

/// Cameras virtuais: a moldura do que cada uma ve (a do comando, jogando, em destaque) e, na selecionada, a linha ate
/// o alvo e a caixa da zona. Desenho parado: so redesenha quando a tela ja redesenha.
fn virtual_cameras(p: &egui::Painter, ed: &Ed, st: &Stage, show: &impl Fn(Vec3) -> Option<Pos2>) {
    let mut any = st.things.iter().filter(|(o, ..)| o.def.components.virtual_camera.is_some()).peekable();
    if any.peek().is_none() { return; }
    let live = if ed.mode == Mode::Play { st.scripts.as_ref().map(|s| s.shared.lock().unwrap().cam.live.clone()).unwrap_or_default() } else { String::new() };
    let line = |a: Vec3, b: Vec3, k: Stroke| if let (Some(x), Some(y)) = (show(a), show(b)) { p.line_segment([x, y], k); };
    for (o, g, _) in any {
        let Some(v) = &o.def.components.virtual_camera else { continue };
        let on = o.def.id == live;
        let sel = ed.selected.as_deref() == Some(o.def.id.as_str());
        let k = if on { Stroke::new(2.5, tk::ACCENT) } else { Stroke::new(1.25, tk::INFO.gamma_multiply(if sel { 1.0 } else { 0.6 })) };
        // Piramide de 1,2 m na lente da camera (60 graus sem fov), tela deitada 16:9.
        let (at, rot) = (g.translation(), g.rotation());
        let h = (v.fov.unwrap_or(60.0).to_radians() / 2.0).tan() * 1.2;
        let c: Vec<Vec3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(x, y)| at + rot * Vec3::new(x * h * 16.0 / 9.0, y * h, -1.2)).collect();
        for i in 0..4 { line(at, c[i], k); line(c[i], c[(i + 1) % 4], k); }
        line(c[2] + rot * Vec3::Y * h * 0.15, c[3] + rot * Vec3::Y * h * 0.15, k);
        if !sel { continue; }
        let dash = Stroke::new(1.5, tk::INFO.gamma_multiply(0.8));
        let pos = |id: &str| st.index.0.get(id).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1);
        if let Some(t) = v.target.as_deref().and_then(pos) && let (Some(a), Some(b)) = (show(at), show(t.translation())) { p.extend(egui::Shape::dashed_line(&[a, b], dash, 6.0, 4.0)); }
        if let Some(z) = v.zone.as_deref().and_then(pos) {
            let q = |i: usize| z.transform_point(Vec3::new(if i & 1 == 0 { -0.5 } else { 0.5 }, if i & 2 == 0 { -0.5 } else { 0.5 }, if i & 4 == 0 { -0.5 } else { 0.5 }));
            for (i, j) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                if let (Some(x), Some(y)) = (show(q(i)), show(q(j))) { p.extend(egui::Shape::dashed_line(&[x, y], dash, 6.0, 4.0)); }
            }
        }
    }
}

/// Com uma camera selecionada, poe a vista da aba Cena no lugar e na direcao dela.
fn look_through(ui: &mut egui::Ui, rect: egui::Rect, ed: &Ed, st: &mut Stage) {
    if ed.mode == Mode::Play || !ed.object().is_some_and(|o| o.components.camera.is_some() || o.components.virtual_camera.is_some()) { return; }
    let Some(g) = ed.selected.as_ref().and_then(|s| st.index.0.get(s)).and_then(|e| st.things.get(*e).ok()).map(|x| *x.1) else { return };
    let at = rect.right_bottom() + egui::vec2(-space::S12, -space::S12 - size::CONTROL_MD - space::S12);
    egui::Area::new(ui.id().with("ver_pela_camera")).pivot(Align2::RIGHT_BOTTOM).fixed_pos(at).show(ui.ctx(), |ui| {
        if ui.add(icon_button(egui_phosphor::regular::VIDEO_CAMERA, texts::cena::VER_PELA_CAMERA.get()).variant(Variant::Secondary)).clicked() {
            let (yaw, pitch, _) = g.rotation().to_euler(EulerRot::YXZ);
            let d = 8.0;
            (st.view.yaw, st.view.pitch) = (yaw, (-pitch).clamp(-PITCH_MAX, PITCH_MAX));
            st.view.target = g.translation() + g.forward().as_vec3() * d;
            st.view.dist = d;
        }
    });
}
/// Onde as particulas do objeto selecionado nascem: ponto, bola (raio), cone (disco, direcao e abertura)
/// ou caixa (area). Desenho parado, so com o objeto selecionado (nada pede quadro).
fn emitter(p: &egui::Painter, ed: &Ed, st: &Stage, show: &impl Fn(Vec3) -> Option<Pos2>) {
    use forja_core::EmitShape;
    let Some(pc) = ed.object().and_then(|o| o.components.particles.as_ref()) else { return };
    let Some((_, g, _)) = ed.selected.as_ref().and_then(|s| st.index.0.get(s)).and_then(|e| st.things.get(*e).ok()) else { return };
    let (o, rot) = (g.translation(), g.rotation());
    let stroke = Stroke::new(1.5, tk::INFO);
    let line = |pts: &[Vec3]| for w in pts.windows(2) { if let (Some(a), Some(b)) = (show(w[0]), show(w[1])) { p.line_segment([a, b], stroke); } };
    let ring = |c: Vec3, u: Vec3, v: Vec3, r: f32| line(&(0..=48).map(|k| { let a = k as f32 / 48.0 * std::f32::consts::TAU; c + (u * a.cos() + v * a.sin()) * r }).collect::<Vec<_>>());
    match pc.shape {
        EmitShape::Point => { let k = 0.15; for ax in [Vec3::X, Vec3::Y, Vec3::Z] { line(&[o - rot * ax * k, o + rot * ax * k]); } }
        EmitShape::Sphere => { let r = pc.radius.max(0.01); for (u, v) in [(Vec3::X, Vec3::Y), (Vec3::X, Vec3::Z), (Vec3::Y, Vec3::Z)] { ring(o, rot * u, rot * v, r); } }
        EmitShape::Cone => {
            let dir = (rot * Vec3::from(pc.direction)).try_normalize().unwrap_or(Vec3::Y);
            let (u, v) = dir.any_orthonormal_pair();
            let r = pc.radius.max(0.01);
            ring(o, u, v, r);
            // Abertura: spread e o angulo inteiro do jato; as bordas saem do disco para fora.
            let half = (pc.spread.clamp(0.0, 360.0) * 0.5).to_radians().min(std::f32::consts::FRAC_PI_2 * 0.98);
            let len = r + 1.0;
            for side in [u, -u, v, -v] { let a = o + side * r; line(&[a, a + (dir * half.cos() + side * half.sin()) * len]); }
            line(&[o, o + dir * len]);
        }
        EmitShape::Box => {
            let h = Vec3::from(pc.area) * 0.5;
            let c = |i: usize| o + rot * (h * Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 }));
            for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] { line(&[c(a), c(b)]); }
        }
    }
}

/// Sol na cena: icone, linha ate o ponto para onde ele mira e esse ponto, que da para arrastar.
/// Devolve se o mouse esta em cima do ponto, para o clique ali nao selecionar outra coisa.
#[allow(clippy::too_many_arguments)]
fn sun(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, ed: &mut Ed, st: &mut Stage, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>) -> bool {
    let mut hot = false;
    let suns: Vec<(String, Entity, GlobalTransform, bool, Vec3)> = st.things.iter().filter(|(o, ..)| is_sun(&o.def))
        .filter_map(|(o, g, _)| Some((o.def.id.clone(), *st.index.0.get(&o.def.id)?, *g, aims(&o.def), aim_point(g, &o.def)))).collect();
    for (id, e, g, aiming, aim) in suns {
        let Some(at) = show(g.translation()) else { continue };
        let sel = ed.selected.as_deref() == Some(id.as_str());
        p.text(at, Align2::CENTER_CENTER, egui_phosphor::regular::SUN, FontId::new(20.0, crate::ds::fonts::icons_family()), tk::WARNING);
        // Com hora do dia, quem manda e a hora: sem alvo para arrastar.
        if !aiming || ed.mode != Mode::Edit { continue; }
        let dragging = st.view.aim.as_ref().is_some_and(|a| a.id == id);
        let tg = st.view.aim.as_ref().filter(|a| a.id == id).map_or(aim, |a| a.at);
        let Some(q) = show(tg) else { continue };
        let col = if sel || dragging { tk::WARNING } else { tk::WARNING.gamma_multiply(0.45) };
        p.extend(egui::Shape::dashed_line(&[at, q], Stroke::new(1.5, col), 6.0, 4.0));
        let near = mouse.is_some_and(|m| m.distance(q) < 10.0);
        hot |= near;
        p.circle(q, if near || dragging { 7.0 } else { 5.5 }, tk::BG_ELEVATED, Stroke::new(2.0, col));
        p.circle_filled(q, 2.0, col);
        if r.drag_started_by(egui::PointerButton::Primary) && ui.input(|i| i.pointer.press_origin()).is_some_and(|m| m.distance(q) < 10.0) {
            st.view.aim = Some(Aim { id: id.clone(), y: tg.y, at: tg });
            ed.selected = Some(id.clone());
        }
        let Some(a) = st.view.aim.as_mut().filter(|a| a.id == id) else { continue };
        // O alvo anda num plano deitado, na altura em que estava.
        if let Some(ray) = mouse.and_then(ray_at) && ray.direction.y.abs() > 1e-4 {
            let k = (a.y - ray.origin.y) / ray.direction.y;
            if k > 0.0 { a.at = ray.origin + *ray.direction * k; }
        }
        let pr = st.parents.get(e).ok().and_then(|p| st.things.get(p.parent()).ok()).map(|x| x.1.rotation()).unwrap_or_default();
        if let Some(w) = look(g.translation(), a.at) && let Ok(mut t) = st.moves.get_mut(e) {
            t.rotation = (pr.inverse() * w).normalize();
            let (n, at) = (*t, a.at);
            ed.edit_quiet(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { aim_at(o, n, at); });
        }
    }
    hot
}
fn is_sun(o: &GameObject) -> bool { o.components.light.as_ref().is_some_and(|l| l.kind == LightKind::Directional) }
/// Sol que segue a posicao: sem hora do dia, mover o sol muda de onde vem a luz.
fn aims(o: &GameObject) -> bool { is_sun(o) && o.components.light.as_ref().is_some_and(|l| l.time_of_day.is_none()) }
/// Para onde o sol mira: o `target` gravado ou, nas cenas antigas, onde a luz do giro encontra o chao
/// (y = 0); se nao chega nele, 10 m a frente.
fn aim_point(g: &GlobalTransform, o: &GameObject) -> Vec3 {
    if let Some(t) = o.components.light.as_ref().and_then(|l| l.target) { return Vec3::from(t); }
    let (o, f) = (g.translation(), g.forward().as_vec3());
    if f.y < -0.05 && o.y > 0.0 { o + f * (o.y / -f.y) } else { o + f * 10.0 }
}
/// Grava o alvo (desde que o sol foi arrastado, ele passa a valer) e o giro que aponta para ele, para
/// a luz do editor mudar na hora.
fn aim_at(o: &mut GameObject, t: Transform, at: Vec3) {
    write_back(o, t, Tool::Rotate);
    if let Some(l) = &mut o.components.light { l.target = Some(at.to_array().map(|v| (v * 1000.0).round() / 1000.0)); }
}
/// Giro que faz a frente (-Z, para onde a luz vai) apontar de `from` para `to`.
fn look(from: Vec3, to: Vec3) -> Option<Quat> {
    let d = (to - from).try_normalize()?;
    Some(Transform::IDENTITY.looking_to(d, if d.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y }).rotation)
}
fn cam_rot(v: &View) -> Quat { Quat::from_euler(EulerRot::YXZ, v.yaw, -v.pitch, 0.0) }

/// Grade que acompanha o ponto de foco: sempre ha chao em volta, perto ou longe.
/// Linhas finas a cada passo, mais fortes a cada 10, e os eixos X e Z nas cores do Brasa.
fn grid(g: &mut Gizmos, view: &View, sky: Color) {
    let step = if view.dist < 40.0 { 1.0 } else if view.dist < 400.0 { 10.0 } else { 100.0 };
    const N: u32 = 80;
    let major = step * 10.0;
    // Preso a multiplos da linha forte: a grade nao "nada" quando a camera anda.
    let center = Vec3::new((view.target.x / major).round() * major, 0.0, (view.target.z / major).round() * major);
    let flat = Isometry3d::new(center, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    // Linhas escuras sobre ceu claro, claras sobre ceu escuro: a grade aparece em qualquer cena.
    let (ink, minor, strong) = if is_light(sky) { (0.0, 0.10, 0.22) } else { (1.0, 0.06, 0.13) };
    g.grid(flat, UVec2::splat(N), Vec2::splat(step), Color::srgba(ink, ink, ink, minor));
    g.grid(flat, UVec2::splat(N / 10), Vec2::splat(major), Color::srgba(ink, ink, ink, strong));
    let l = step * N as f32 / 2.0;
    let axis = |i: usize| { let c = COLORS[i]; Color::srgba_u8(c.r(), c.g(), c.b(), 200) };
    g.line(Vec3::new(center.x - l, 0.0, 0.0), Vec3::new(center.x + l, 0.0, 0.0), axis(0));
    g.line(Vec3::new(0.0, 0.0, center.z - l), Vec3::new(0.0, 0.0, center.z + l), axis(2));
}

/// Eixos no canto: mostram para onde a camera olha. Clicar num eixo vira a vista daquele lado.
fn orientation_gizmo(ui: &mut egui::Ui, rect: egui::Rect, view: &mut View) {
    const R: f32 = 30.0;
    let c = rect.right_top() + egui::vec2(-(R + space::S20), R + space::S20);
    let area = egui::Rect::from_center_size(c, egui::Vec2::splat(2.0 * (R + space::S12)));
    let resp = ui.interact(area, ui.id().with("orientacao"), Sense::click());
    let p = ui.painter().with_clip_rect(rect);
    if resp.hovered() { p.circle_filled(c, R + space::S12, tk::BG_HOVER); }
    let inv = cam_rot(view).inverse();
    // (ponta na tela, profundidade, eixo, sinal); o que esta atras e desenhado primeiro.
    let mut tips: Vec<(Pos2, f32, usize, f32)> = (0..6).map(|k| {
        let (i, s) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        let v = inv * (AXES[i] * s);
        (c + egui::vec2(v.x, -v.y) * R, v.z, i, s)
    }).collect();
    tips.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mouse = resp.hover_pos();
    let mut pick = None;
    for &(q, _, i, s) in &tips {
        let hot = mouse.is_some_and(|m| m.distance(q) < 9.0);
        if hot { pick = Some((i, s)); }
        if s > 0.0 {
            p.line_segment([c, q], Stroke::new(2.0, COLORS[i]));
            p.circle_filled(q, if hot { 9.5 } else { 8.0 }, COLORS[i]);
            p.text(q, Align2::CENTER_CENTER, AXIS_NAMES[i], FontId::proportional(tt::CAPTION), tk::ON_STATE);
        } else {
            p.circle(q, if hot { 7.5 } else { 6.0 }, tk::BG_ELEVATED, Stroke::new(1.5, COLORS[i]));
        }
    }
    if resp.clicked() && let Some((i, s)) = pick { (view.yaw, view.pitch) = axis_view(i, s); }
    resp.on_hover_text("Clique num eixo para ver a cena por aquele lado");
}
/// Giro e inclinacao da camera que olha a cena a partir do lado `s` do eixo `i`.
fn axis_view(i: usize, s: f32) -> (f32, f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    match (i, s > 0.0) {
        (0, true) => (FRAC_PI_2, 0.0),
        (0, false) => (-FRAC_PI_2, 0.0),
        (1, true) => (0.0, PITCH_MAX),
        (1, false) => (0.0, -PITCH_MAX),
        (2, true) => (0.0, 0.0),
        _ => (PI, 0.0),
    }
}
/// Ceu claro pela luminancia (Rec. 709).
fn is_light(c: Color) -> bool { let c = c.to_srgba(); 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue > 0.5 }
/// Pilula de texto sobre a cena (Brasa 2.0 §2.5): legivel em qualquer fundo.
/// Desce ate nao cobrir as que ja foram desenhadas em `placed`.
fn pill(p: &egui::Painter, at: Pos2, a: Align2, t: &str, placed: &mut Vec<egui::Rect>) -> egui::Rect {
    let g = p.layout_no_wrap(t.into(), FontId::proportional(tt::CAPTION), tk::TEXT_PRIMARY);
    let pad = egui::vec2(space::S8, space::S2);
    let mut r = a.anchor_size(at, g.size()).expand2(pad);
    for _ in 0..8 {
        if !placed.iter().any(|o| o.intersects(r)) { break; }
        r = r.translate(egui::vec2(0.0, r.height() + space::S2));
    }
    placed.push(r);
    p.rect_filled(r, radius::FULL, tk::BG_ELEVATED.gamma_multiply(0.9));
    p.galley(r.min + pad, g, tk::TEXT_PRIMARY);
    r
}
fn write_back(o: &mut GameObject, t: Transform, tool: Tool) {
    let r = |v: f32| (v * 1000.0).round() / 1000.0;
    match tool {
        Tool::Move => o.position = t.translation.to_array().map(r),
        Tool::Scale => o.scale = t.scale.to_array().map(r),
        Tool::Rotate => { let (y, x, z) = t.rotation.to_euler(EulerRot::YXZ); o.rotation = [x, y, z].map(|a| (a.to_degrees() * 100.0).round() / 100.0); }
    }
}
/// Escala segue os eixos do objeto; mover e girar seguem os do mundo.
fn axis_dir(tool: Tool, g: &GlobalTransform, i: usize) -> Vec3 { if tool == Tool::Scale { g.rotation() * AXES[i] } else { AXES[i] } }
fn hot_at(m: Pos2, show: &impl Fn(Vec3) -> Option<Pos2>, tool: Tool, g: &GlobalTransform, o: Vec3, len: f32) -> Option<usize> {
    (0..3).find(|&i| {
        let pts: Vec<Pos2> = if tool == Tool::Rotate { (0..=48).filter_map(|k| { let a = k as f32 / 48.0 * std::f32::consts::TAU; show(o + (AXES[(i + 1) % 3] * a.cos() + AXES[(i + 2) % 3] * a.sin()) * len) }).collect() }
            else { [show(o), show(o + axis_dir(tool, g, i) * len)].into_iter().flatten().collect() };
        pts.windows(2).any(|s| seg_dist(m, s[0], s[1]) < 8.0)
    })
}
pub(super) fn seg_dist(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let (ab, ap) = (b - a, p - a);
    let t = (ap.dot(ab) / ab.length_sq().max(0.001)).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
}
/// Posicao do mouse ao longo do eixo, em metros; ou angulo em volta dele, em radianos.
fn measure(tool: Tool, ray: Ray3d, o: Vec3, dir: Vec3, axis: usize) -> f32 {
    let d = *ray.direction;
    if tool == Tool::Rotate {
        let n = AXES[axis];
        let k = (o - ray.origin).dot(n) / d.dot(n);
        let v = ray.origin + d * k - o;
        return v.dot(AXES[(axis + 2) % 3]).atan2(v.dot(AXES[(axis + 1) % 3]));
    }
    // Ponto do eixo mais proximo do raio do mouse.
    let w = o - ray.origin;
    let (b, e) = (dir.dot(d), d.dot(w));
    (b * e - dir.dot(w)) / (1.0 - b * b)
}
pub fn orientation(ed: &mut Ed) { if let Some(d) = &ed.doc { ed.landscape = d.project.orientation == Orientation::Landscape; } }

#[cfg(test)]
mod tests {
    use super::*;
    /// The box of the selected object covers the pieces of its model, wherever the file put them, and nothing of another object.
    #[test]
    fn the_box_of_a_model_covers_its_pieces() {
        use bevy::ecs::system::SystemState;
        let mut w = World::new();
        let mut piece = |at: [f32; 3], half: [f32; 3]| w.spawn((GlobalTransform::from_translation(at.into()), Mesh3d::default(), Aabb { center: default(), half_extents: half.into() })).id();
        let (top, leg, other) = (piece([10.0, 0.8, 0.0], [0.7, 0.1, 0.4]), piece([10.5, 0.35, 0.0], [0.05, 0.35, 0.05]), piece([13.0, 0.0, 0.0], [1.0; 3]));
        let at = GlobalTransform::from_xyz(10.0, 0.0, 0.0);
        let node = w.spawn(at).add_children(&[top, leg]).id();
        let model = w.spawn(at).add_children(&[node, other]).id();
        let mut q = SystemState::<(Query<&Children>, Query<Piece, With<Mesh3d>>)>::new(&mut w);
        let mut size = |w: &World, e: Entity| { let (kids, pieces) = q.get(w).unwrap(); model_box(e, &at, |x| x == other, &kids, &pieces) };
        let (c, h) = size(&w, model).unwrap();
        assert!(c.abs_diff_eq(Vec3::new(0.0, 0.45, 0.0), 1e-4) && h.abs_diff_eq(Vec3::new(0.7, 0.45, 0.4), 1e-4), "{c} {h}");
        let empty = w.spawn(at).id();
        assert_eq!(size(&w, empty), None, "still loading");
        w.entity_mut(leg).insert(SkinnedMesh::default());
        assert_eq!(size(&w, model), None, "a character");
    }
    /// Bug do usuario: mover o sol nao mudava a luz. Agora o sol mira o mesmo ponto de onde estiver,
    /// e o giro gravado na cena (graus) leva a luz para la.
    #[test]
    fn mover_o_sol_muda_de_onde_vem_a_luz() {
        let sun = |at: Vec3, rot: Quat| GlobalTransform::from(Transform { translation: at, rotation: rot, scale: Vec3::ONE });
        let start = sun(Vec3::new(0.0, 10.0, 10.0), Quat::from_rotation_x(-45f32.to_radians()));
        let mut o: GameObject = serde_json::from_value(serde_json::json!({"id": "sun", "components": {"light": {"kind": "directional", "intensity": 10000}}})).unwrap();
        let aim = aim_point(&start, &o);
        assert!(aim.distance(Vec3::ZERO) < 1e-3, "o sol a 45 graus mira a origem: {aim}");
        let moved = Vec3::new(56.353, 10.0, 0.0);
        let mut t = Transform::from_translation(moved);
        t.rotation = look(moved, aim).unwrap();
        aim_at(&mut o, t, aim);
        assert_eq!(o.components.light.as_ref().unwrap().target, Some([0.0; 3]), "arrastar grava o alvo");
        assert_eq!(aim_point(&sun(moved, t.rotation), &o), Vec3::ZERO, "com alvo gravado, vale o alvo");
        let back = Quat::from_euler(EulerRot::YXZ, o.rotation[1].to_radians(), o.rotation[0].to_radians(), o.rotation[2].to_radians());
        let light = back * Vec3::NEG_Z;
        assert!(light.dot((aim - moved).normalize()) > 0.9999, "a luz vai do sol para o alvo");
        assert!(light.dot(start.forward().as_vec3()) < 0.9, "a direcao da luz mudou");
        assert!(look(Vec3::new(0.0, 10.0, 0.0), Vec3::ZERO).is_some(), "sol bem em cima tambem gira");
    }
    #[test]
    fn axis_measure_follows_mouse() {
        for (x, dir, ax) in [(3.0, Vec3::X, 0), (-2.5, Vec3::X, 0)] {
            let from = Vec3::new(1.0, 5.0, 9.0);
            let ray = Ray3d::new(from, Dir3::new(Vec3::new(x, 0.0, 0.0) - from).unwrap());
            assert!((measure(Tool::Move, ray, Vec3::ZERO, dir, ax) - x).abs() < 1e-3);
        }
    }
    #[test]
    fn clicar_no_eixo_poe_a_camera_daquele_lado() {
        for (i, a) in AXES.iter().enumerate() { for s in [1.0, -1.0] {
            let (yaw, pitch) = axis_view(i, s);
            let v = View { yaw, pitch, ..default() };
            // A camera fica em alvo + rot * Z: deve apontar para o lado clicado.
            assert!((cam_rot(&v) * Vec3::Z).dot(*a * s) > 0.99, "eixo {i} lado {s}");
        } }
    }
    #[test]
    fn grade_escura_no_ceu_claro() {
        assert!(is_light(Color::srgb_u8(0x8f, 0xd0, 0xf5)), "ceu do projeto de teste");
        assert!(!is_light(Color::srgb_u8(0x0e, 0x0f, 0x11)), "fundo do editor");
    }
    #[test]
    fn rotation_measure_is_the_angle() {
        // Giro em Y: de Z para X e positivo, como Quat::from_rotation_y.
        let hit = Quat::from_rotation_y(0.7) * Vec3::Z * 2.0;
        let ray = Ray3d::new(hit + Vec3::Y * 4.0, Dir3::NEG_Y);
        assert!((measure(Tool::Rotate, ray, Vec3::ZERO, Vec3::Y, 1) - 0.7).abs() < 1e-3);
    }
}
