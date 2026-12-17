//! Previa dos efeitos na aba Cena sem apertar Jogar (botao cena.previa). Comeca desligada (LEVE):
//! ligada, as particulas simulam com o editor parado (forja_runtime::particles::Preview); desligada,
//! nada anima e nada pede quadro.
use crate::doc::{Ed, Mode, Tab};
use bevy::prelude::*;
use forja_runtime::particles::{Emitter, Preview};

pub fn plugin(app: &mut App) { app.add_systems(Update, sync); }

/// Poe ou tira `Preview` dos emissores conforme o botao, e conta se algum esta simulando.
fn sync(ed: Option<ResMut<Ed>>, q: Query<(Entity, Has<Preview>), With<Emitter>>, mut cmd: Commands) {
    let Some(mut ed) = ed else { return };
    let want = ed.preview && ed.mode == Mode::Edit && ed.tab == Tab::Scene;
    let mut any = false;
    for (e, has) in &q {
        if want && !has { cmd.entity(e).insert(Preview); }
        if !want && has { cmd.entity(e).remove::<Preview>(); }
        any |= want;
    }
    if ed.previewing != any { ed.previewing = any; }
}
