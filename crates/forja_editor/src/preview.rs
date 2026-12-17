//! Previa dos efeitos na aba Cena sem apertar Jogar (botao cena.previa). Comeca desligada (LEVE):
//! ligada, as particulas simulam com o editor parado (forja_runtime::particles::Preview) e a camera da
//! cena ganha o visual da camera do jogo (cor, brilho, vinheta, nevoa); desligada, nada anima, nada
//! pede quadro e a camera do editor fica neutra.
use crate::doc::{Ed, Mode, Tab};
use bevy::prelude::*;
use forja_runtime::particles::{Emitter, Preview};
use forja_core::{SceneSettings, Visual};

pub fn plugin(app: &mut App) { app.add_systems(Update, (sync, look)); }

/// Poe ou tira `Preview` dos emissores conforme o botao, e conta se algum esta simulando.
/// Emissor: entidade, se ja tem Preview e o objeto da cena dono dele.
type Emitters<'w, 's> = Query<'w, 's, (Entity, Has<Preview>, Option<&'static forja_runtime::Obj>), With<Emitter>>;

fn sync(ed: Option<ResMut<Ed>>, q: Emitters, mut cmd: Commands) {
    let Some(mut ed) = ed else { return };
    let here = ed.mode == Mode::Edit && ed.tab == Tab::Scene;
    let mut any = false;
    for (e, has, obj) in &q {
        // Todos com o botao Previa; so o selecionado com a chave do inspetor.
        let want = here && (ed.preview || (ed.preview_one && obj.is_some_and(|o| ed.selected.as_deref() == Some(o.def.id.as_str()))));
        if want && !has { cmd.entity(e).insert(Preview); }
        if !want && has { cmd.entity(e).remove::<Preview>(); }
        any |= want;
    }
    if ed.previewing != any { ed.previewing = any; }
}

/// Visual da camera do jogo na camera da aba Cena, so com a previa ligada. Monta uma vez quando muda
/// (forja_runtime::visual::camera nao roda por quadro).
fn look(world: &mut World, mut last: Local<Option<(Option<Visual>, SceneSettings)>>) {
    let Some(ed) = world.get_resource::<Ed>() else { return };
    let Some(d) = ed.doc.as_ref() else { return };
    let on = ed.preview && ed.mode == Mode::Edit && ed.tab == Tab::Scene;
    let want = on.then(|| d.scene.objects.iter().find(|o| o.components.camera.is_some() && o.components.visual.is_some()).and_then(|o| o.components.visual.clone())).flatten();
    let now = (want, d.scene.settings.clone());
    if last.as_ref() == Some(&now) { return; }
    let Some(e) = world.query_filtered::<Entity, With<crate::panels::viewport::EditorCam>>().iter(world).next() else { return };
    forja_runtime::visual::camera(world, e, now.0.as_ref(), &now.1);
    *last = Some(now);
}
