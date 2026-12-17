//! Bateria do editor parado.
//!
//! O egui pede "redesenhe daqui a X ms" para o cursor piscar, para a dica aparecer e para painel que
//! se atualiza sozinho (IA, Gerar app). O bevy_egui 0.43 trata qualquer pedido desses como redesenho
//! imediato (`has_requested_repaint` fica verdadeiro ate o proximo quadro), o quadro novo pede de
//! novo e o editor parado nunca dorme. Aqui o pedido com espera vira um despertador: o redesenho
//! imediato do bevy_egui e descartado e uma thread acorda o editor na hora pedida.
use bevy::{ecs::message::Messages, prelude::*, window::RequestRedraw, winit::{EventLoopProxyWrapper, WinitUserEvent}};
use bevy_egui::{EguiFullOutput, EguiPostUpdateSet, egui};
use std::{sync::mpsc, time::{Duration, Instant}};

/// O que o quadro atual pediu: a menor espera do egui e se outra parte ja pediu redesenho.
#[derive(Resource, Default)]
struct Pedido { espera: Option<Duration>, outro: bool }

#[derive(Resource)]
struct Despertador(mpsc::Sender<Instant>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Pedido>()
        .add_systems(Startup, iniciar)
        .add_systems(PostUpdate, ler.after(EguiPostUpdateSet::EndPass).before(EguiPostUpdateSet::ProcessOutput))
        .add_systems(PostUpdate, segurar.in_set(EguiPostUpdateSet::PostProcessOutput));
}

fn iniciar(mut cmd: Commands, proxy: Option<Res<EventLoopProxyWrapper>>) {
    let Some(proxy) = proxy else { return };
    let proxy = (**proxy).clone();
    let (tx, rx) = mpsc::channel::<Instant>();
    std::thread::Builder::new().name("forja-despertador".into()).spawn(move || {
        let mut hora: Option<Instant> = None;
        loop {
            let novo = match hora {
                Some(h) => match rx.recv_timeout(h.saturating_duration_since(Instant::now())) {
                    Ok(n) => Some(n),
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        hora = None;
                        if proxy.send_event(WinitUserEvent::WakeUp).is_err() { return; }
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                },
                None => match rx.recv() { Ok(n) => Some(n), Err(_) => return },
            };
            hora = mais_cedo(hora, novo);
        }
    }).ok();
    cmd.insert_resource(Despertador(tx));
}

fn mais_cedo(a: Option<Instant>, b: Option<Instant>) -> Option<Instant> {
    match (a, b) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
}

/// Antes do bevy_egui processar a saida: guarda a menor espera pedida e se alguem ja pediu redesenho.
fn ler(out: Query<&EguiFullOutput>, msgs: Res<Messages<RequestRedraw>>, mut p: ResMut<Pedido>) {
    p.outro = msgs.iter_current_update_messages().len() > 0;
    p.espera = out.iter().filter_map(|o| o.0.as_ref()).filter_map(|o| o.viewport_output.get(&egui::ViewportId::ROOT)).map(|v| v.repaint_delay).min();
}

/// Depois: se o egui so pediu com espera, troca o redesenho imediato pelo despertador.
fn segurar(p: Res<Pedido>, mut msgs: ResMut<Messages<RequestRedraw>>, alarme: Option<Res<Despertador>>) {
    let Some(espera) = adiar(p.espera, p.outro) else { return };
    let Some(alarme) = alarme else { return };
    msgs.clear();
    let _ = alarme.0.send(Instant::now() + espera);
}

/// Espera a respeitar, ou `None` quando o redesenho deve ser ja (ou nao foi pedido).
fn adiar(espera: Option<Duration>, outro: bool) -> Option<Duration> {
    let e = espera?;
    (!outro && !e.is_zero() && e != Duration::MAX).then_some(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_adia_pedido_com_espera_e_sem_outro_pedido() {
        let ms = Duration::from_millis;
        assert_eq!(adiar(Some(ms(500)), false), Some(ms(500)), "painel que se atualiza vira despertador");
        assert_eq!(adiar(Some(Duration::ZERO), false), None, "animacao continua redesenhando ja");
        assert_eq!(adiar(Some(Duration::MAX), false), None, "nada pedido, nada a fazer");
        assert_eq!(adiar(Some(ms(500)), true), None, "outra parte pediu: redesenha ja");
        assert_eq!(adiar(None, false), None);
    }

    #[test]
    fn despertador_fica_com_a_hora_mais_cedo() {
        let t = Instant::now();
        let d = Duration::from_millis(100);
        assert_eq!(mais_cedo(Some(t + d), Some(t)), Some(t));
        assert_eq!(mais_cedo(None, Some(t)), Some(t));
        assert_eq!(mais_cedo(Some(t), None), Some(t));
    }

    /// O comportamento que motivou o arquivo: no egui, um pedido com espera continua valendo depois
    /// do quadro, e e isso que o bevy_egui le para pedir redesenho imediato.
    #[test]
    fn egui_guarda_o_pedido_com_espera_ate_o_proximo_quadro() {
        let ctx = egui::Context::default();
        // Os dois primeiros quadros sempre pedem outro; o caso que importa e o editor ja parado.
        for _ in 0..2 { ctx.run_ui(Default::default(), |_| {}).textures_delta.clear(); }
        let mut out = ctx.run_ui(Default::default(), |ui| ui.ctx().request_repaint_after(Duration::from_millis(500)));
        out.textures_delta.clear();
        assert!(ctx.has_requested_repaint());
        let e = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert_eq!(adiar(Some(e), false), Some(e));
        assert!(e > Duration::ZERO && e <= Duration::from_millis(500));
    }
}
