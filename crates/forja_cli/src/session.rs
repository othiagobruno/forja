//! Jogar aos poucos pelo MCP: a IA comeca uma partida, avanca alguns quadros com toques, botoes e
//! joysticks, ve a tela (foto e `inspect`) e decide o proximo passo. O jogo e deterministico (mesma
//! semente e mesmas entradas dao o mesmo resultado), entao cada passo refaz a partida do comeco ate o
//! ponto novo. Nada fica rodando entre um passo e outro: parado, nao gasta CPU nem memoria.
use crate::api::{self, Res};
use forja_core::{CameraShot, Closeup, InputEvent, LiveEdit, RunPlan, Video};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::Mutex};

/// Partidas abertas ao mesmo tempo, no maximo.
const MAX_SESSIONS: usize = 4;
/// Quadros de uma partida, no maximo (10 minutos de jogo).
const MAX_FRAMES: u32 = 36_000;

struct Session { root: PathBuf, plan: RunPlan, look: Value }
static SESSIONS: Mutex<BTreeMap<String, Session>> = Mutex::new(BTreeMap::new());
fn sessions() -> std::sync::MutexGuard<'static, BTreeMap<String, Session>> { SESSIONS.lock().unwrap_or_else(|e| e.into_inner()) }

/// Um passo: o que a IA pede entre uma olhada e outra.
#[derive(Default)]
pub struct Step {
    /// Quadros a avancar (60 = 1 segundo)
    pub frames: u32,
    /// Entradas com `frame` contado a partir de agora (1 = proximo quadro)
    pub inputs: Vec<Value>,
    /// Toca no centro deste objeto ou elemento de interface, pelo que a ultima olhada mostrou
    pub tap: Option<String>,
    /// Mudancas na cena com `frame` contado a partir de agora
    pub edits: Vec<Value>,
    /// Expressoes conferidas no fim do passo
    pub expect: Vec<String>,
    /// ids para foto de perto no fim do passo
    pub closeups: Vec<String>,
    /// Planos de camera com `at` em segundos contados a partir de agora (0 = ja)
    pub shots: Vec<Value>,
}

/// Comeca uma partida no quadro 1 e devolve a primeira olhada.
pub fn start(root: &Path, scene: Option<String>, seed: Option<u64>, screen: Option<[u32; 2]>, language: Option<String>) -> Res {
    let mut s = sessions();
    if s.len() >= MAX_SESSIONS { return Err(format!("there are already {MAX_SESSIONS} sessions open; close one with play_stop ({})", s.keys().cloned().collect::<Vec<_>>().join(", "))); }
    let id = (1..).map(|n| format!("session{n}")).find(|k| !s.contains_key(k)).unwrap();
    let base = RunPlan::default();
    let plan = RunPlan { scene, seed: seed.unwrap_or(base.seed), screen: screen.unwrap_or(base.screen), language, frames: 0, ..base };
    s.insert(id.clone(), Session { root: root.to_path_buf(), plan, look: Value::Null });
    drop(s);
    let r = step(&id, Step { frames: 1, ..Default::default() });
    if r.is_err() { sessions().remove(&id); }
    r
}

/// Soma `now` ao campo `frame` de uma entrada ou mudanca.
fn shift(mut v: Value, now: u32, what: &str) -> Result<Value, String> {
    let f = v.get("frame").and_then(Value::as_u64).unwrap_or(1).max(1);
    v.as_object_mut().ok_or_else(|| format!("{what}: each item must be an object"))?.insert("frame".into(), json!(now as u64 + f));
    Ok(v)
}

/// Centro (0 a 1) do que tem este id na ultima olhada: interface primeiro, depois objetos.
fn center_of(look: &Value, id: &str) -> Option<[f64; 2]> {
    ["ui", "objects"].iter().flat_map(|k| look[*k].as_array().into_iter().flatten()).find(|o| o["id"] == id)
        .and_then(|o| Some([o["center"][0].as_f64()?, o["center"][1].as_f64()?]))
}

/// Avanca a partida e devolve a olhada no ultimo quadro.
pub fn step(id: &str, st: Step) -> Res {
    let (root, mut plan, look) = {
        let s = sessions();
        let x = s.get(id).ok_or_else(|| format!("session '{id}' does not exist; start one with play_start"))?;
        (x.root.clone(), x.plan.clone(), x.look.clone())
    };
    let now = plan.frames;
    let frames = st.frames.clamp(1, 3600);
    let end = now + frames;
    if end > MAX_FRAMES { return Err(format!("the session would go past {MAX_FRAMES} frames; start another one with play_start")); }
    for v in st.inputs { plan.inputs.push(serde_json::from_value::<InputEvent>(shift(v, now, "inputs")?).map_err(|e| format!("inputs: {e}"))?); }
    if let Some(t) = &st.tap {
        let [x, y] = center_of(&look, t).ok_or_else(|| format!("'{t}' was not on screen in the last look; see ui and objects"))?;
        if frames < 8 { return Err("tap needs frames >= 8 (the touch lasts 6 frames)".into()); }
        plan.inputs.push(InputEvent::Touch { frame: now + 1, x: x as f32, y: y as f32, frames: 6, to: None });
    }
    for v in st.edits { plan.edits.push(serde_json::from_value::<LiveEdit>(shift(v, now, "edits")?).map_err(|e| format!("edits: {e}"))?); }
    for mut v in st.shots {
        let at = v.get("at").and_then(Value::as_f64).unwrap_or(0.0).max(0.0) + now as f64 / 60.0;
        v.as_object_mut().ok_or("shots: each shot must be an object")?.insert("at".into(), json!(at));
        plan.shots.push(serde_json::from_value::<CameraShot>(v).map_err(|e| format!("shots: {e}"))?);
    }
    let mut run = plan.clone();
    run.frames = end;
    run.inspect = vec![end];
    run.screenshots = vec![end];
    run.expect = st.expect;
    run.closeups = st.closeups.into_iter().map(|i| Closeup { frame: end, id: i }).collect();
    let rep = api::run(&root, run)?;
    if rep["stage"] == "validate" { return Ok(rep); }
    let got = rep["frames"].as_u64().unwrap_or(0) as u32;
    let l = rep["inspect"].get(0).cloned().unwrap_or(Value::Null);
    plan.frames = got.max(now);
    if let Some(x) = sessions().get_mut(id) { x.plan = plan; x.look = l.clone(); }
    let tail = |k: &str, n: usize| rep[k].as_array().map(|a| json!(a[a.len().saturating_sub(n)..])).unwrap_or(json!([]));
    let mut out = json!({"session": id, "frame": got, "seconds": (got as f64 / 60.0 * 100.0).round() / 100.0, "screen": l,
        "vars": rep["vars"], "errors": rep["errors"], "logs": tail("logs", 20), "sounds": tail("sounds", 10),
        "screenshots": rep["screenshots"], "closeups": rep["closeups"]});
    if !rep["expect"].as_array().is_none_or(Vec::is_empty) { out["expect"] = rep["expect"].clone(); }
    if got < end { out["stopped"] = json!(format!("the game stopped at frame {got} of {end}; see errors")); }
    Ok(out)
}

/// Fecha a partida e devolve o roteiro inteiro: serve de `run` para repetir ou de teste. Com `video`,
/// joga a partida inteira de novo filmando a tela (o mesmo roteiro da o mesmo jogo).
pub fn stop(id: &str, video: Option<Video>) -> Res {
    let s = sessions().remove(id).ok_or_else(|| format!("session '{id}' does not exist"))?;
    let mut out = json!({"closed": id, "frames": s.plan.frames, "plan": s.plan});
    if let Some(v) = video && s.plan.frames > 0 {
        let rep = api::run(&s.root, RunPlan { video: Some(v), ..s.plan.clone() })?;
        out["video"] = rep["video"].clone();
        if !rep["errors"].as_array().is_none_or(Vec::is_empty) { out["errors"] = rep["errors"].clone(); }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::ops;

    #[test]
    fn shift_counts_from_now() {
        assert_eq!(shift(json!({"do": "button", "action": "pular", "frame": 3}), 100, "x").unwrap()["frame"], 103);
        assert_eq!(shift(json!({"do": "button", "action": "pular"}), 100, "x").unwrap()["frame"], 101, "sem frame = proximo quadro");
        assert!(shift(json!(3), 1, "inputs").is_err());
        let look = json!({"ui": [{"id": "pular", "center": [0.5, 0.9]}], "objects": [{"id": "cubo", "center": [0.4, 0.5]}]});
        assert_eq!(center_of(&look, "pular"), Some([0.5, 0.9]));
        assert_eq!(center_of(&look, "cubo"), Some([0.4, 0.5]));
        assert_eq!(center_of(&look, "nada"), None);
    }

    #[test]
    fn video_format_and_seconds_fit_the_plan() {
        let mut p = RunPlan { frames: 60, video: Some(Video { seconds: Some(20.0), format: Some(forja_core::VideoFormat::Vertical), ..Default::default() }), ..Default::default() };
        Video::fit(&mut p);
        assert_eq!((p.screen, p.frames, p.video.as_ref().unwrap().to), ([1080, 1920], 1200, Some(1200)));
        assert_eq!(p.video.as_ref().unwrap().frames(p.frames).count(), 600, "20 s a 30 quadros por segundo");
        let mut p = RunPlan { frames: 2000, video: Some(Video { from: 61, seconds: Some(5.0), fps: 60, ..Default::default() }), ..Default::default() };
        Video::fit(&mut p);
        assert_eq!((p.frames, p.video.as_ref().unwrap().frames(p.frames).count()), (2000, 300));
    }

    #[test]
    fn unknown_session_and_limits() {
        assert!(step("nao_existe", Step::default()).unwrap_err().contains("play_start"));
        assert!(stop("nao_existe", None).is_err());
        let root = std::env::temp_dir().join(format!("forja-sessao-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "T", "com.t.t").unwrap();
        // Sem rodar o jogo: so a conta de quadros.
        sessions().insert("teste_limite".into(), Session { root: root.clone(), plan: RunPlan { frames: MAX_FRAMES - 10, ..Default::default() }, look: Value::Null });
        assert!(step("teste_limite", Step { frames: 60, ..Default::default() }).unwrap_err().contains("would go past"));
        assert_eq!(stop("teste_limite", None).unwrap()["frames"], MAX_FRAMES - 10);
        let _ = std::fs::remove_dir_all(&root);
    }
}
