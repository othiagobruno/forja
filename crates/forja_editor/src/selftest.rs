//! Roteiro de teste do proprio app, com fotos da janela: FORJA_EDITOR_TEST=pasta.
use crate::{app::cli, doc::*, panels::hierarchy::{delete, duplicate, family}};
use bevy::prelude::*;
use forja_core::ops;
use std::path::PathBuf;

pub fn selftest(mut cmd: Commands, mut n: Local<u32>, time: Res<Time<Real>>, mut ed: ResMut<Ed>, mut exit: MessageWriter<AppExit>, mut inp: MessageWriter<bevy::input::touch::TouchInput>) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let dir = PathBuf::from(std::env::var_os("FORJA_EDITOR_TEST").unwrap());
    let t = time.elapsed_secs();
    let mut shot = |n: &str| { cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join(n))); };
    let steps = [3.0, 4.0, 4.5, 5.5, 6.0, 6.8, 7.6, 8.4, 9.4, 11.4, 12.5, 14.0, 15.0];
    if *n as usize >= steps.len() || t < steps[*n as usize] { return; }
    let root = ed.doc.as_ref().unwrap().root.clone();
    let x = |e: &Ed| e.object().map(|o| o.position[0]);
    let on_disk = || ops::load_scene(&root, "main").unwrap();
    match *n {
        0 => { ed.selected = Some("player".into()); ed.tab = Tab::Scene; }
        1 => shot("1-cena.png"),
        2 => ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "player").unwrap().position[0] = 3.0),
        3 => { assert_eq!(on_disk().objects.iter().find(|o| o.id == "player").unwrap().position[0], 3.0, "a edicao nao foi gravada"); ed.step(true); assert_eq!(x(&ed), Some(0.0), "desfazer falhou"); ed.step(false); assert_eq!(x(&ed), Some(3.0), "refazer falhou"); ed.step(true); }
        4 => { duplicate(&mut ed); let f = family(&ed, "player_2"); assert_eq!(f.len(), 4, "filhos nao foram copiados: {f:?}"); delete(&mut ed); assert!(!on_disk().objects.iter().any(|o| o.id.ends_with("_2_2") || o.id == "player_2")); }
        5 => { let o = std::process::Command::new(cli()).arg("-p").arg(&root).args(["edit", r##"{"scene":"main","upsert":[{"id":"torre","position":[3,1.5,2],"components":{"mesh":{"shape":"cylinder","size":[1.5,3,1.5],"color":"#8a6cff"},"collider":{}}}]}"##]).output().unwrap(); assert!(o.status.success()); }
        6 => { assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "torre"), "a mudanca da IA nao chegou"); shot("2-ia.png"); }
        7 => { println!("LOG {:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>()); ed.step(true); assert!(!on_disk().objects.iter().any(|o| o.id == "torre"), "desfazer a IA falhou"); ed.acts.push(Act::Play); }
        8 => { inp.write(bevy::input::touch::TouchInput { phase: bevy::input::touch::TouchPhase::Started, position: Vec2::new(87.0, 700.0), window: Entity::PLACEHOLDER, force: None, id: 9 }); }
        9 => shot("3-jogando.png"),
        10 => ed.acts.push(Act::Stop),
        11 => { assert!(ed.mode == Mode::Edit && !ed.log.iter().any(|l| l.0 == Level::Error), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>()); ed.tab = Tab::Scene; ed.show_ai = true; ed.selected = None; shot("4-fim.png"); }
        _ => { println!("TESTE OK"); exit.write(AppExit::Success); }
    }
    *n += 1;
}
