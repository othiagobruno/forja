//! Liga a ferramenta `store` (publish.rs, Caio, S5) as lojas de verdade: a pasta store/ do projeto
//! (forja_core::store) vira o `Want` da Play (play.rs) e da App Store (apple.rs), e as acoes e os resultados voltam no
//! formato do `publish::Backend`.
use super::{apple, cred::{self, Vault}, play};
use crate::publish::{Action, Backend, Outcome, Res};
use forja_core::store::{Known, Shop, Store, Track};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn project(root: &Path) -> Result<(forja_core::Project, u32), String> {
    let p = forja_core::ops::load_project(root)?;
    let code = forja_core::project::version_code(&p.version).ok_or_else(|| format!("invalid version '{}' in forja.json", p.version))?;
    Ok((p, code))
}
fn files(root: &Path, list: &[String]) -> Vec<PathBuf> { list.iter().map(|f| root.join(f)).collect() }

/// A ficha, as imagens e a faixa da Play a partir do store/. Sem AAB, a faixa so entra se a versao ja estiver la.
pub fn play_want(root: &Path, st: &Store, build: Option<&Path>) -> Result<play::Want, String> {
    let (p, code) = project(root)?;
    let g = &st.settings.google;
    let track = match g.track { Track::Internal => "internal", Track::Closed => "closed", Track::Open => "open", Track::Production => "production" };
    let notes = st.listings.iter().filter_map(|(l, t)| t.whats_new.clone().map(|n| (l.clone(), n))).collect();
    let mut images = Vec::new();
    for lang in st.listings.keys() {
        if !g.icon.is_empty() { images.push(play::Images { lang: lang.clone(), kind: play::Kind::Icon, files: vec![root.join(&g.icon)] }); }
        for (device, kind) in [("phone", play::Kind::Phone), ("tablet_7", play::Kind::Tablet7), ("tablet_10", play::Kind::Tablet10), ("feature_graphic", play::Kind::FeatureGraphic)] {
            if let Some(s) = st.shots_for(Shop::Google, device, lang) { images.push(play::Images { lang: lang.clone(), kind, files: files(root, &s.files) }); }
        }
    }
    Ok(play::Want {
        package: p.bundle_id,
        listings: st.listings.iter().map(|(l, t)| (l.clone(), play::Texts { title: t.title.clone(), short: t.short.clone(), full: t.full.clone() })).collect(),
        release: Some(play::Release { aab: build.map(Path::to_path_buf), version_code: code as u64, track: track.into(), rollout: g.rollout as f64, notes, optional: build.is_none() }),
        images,
    })
}

/// Versao, textos, TestFlight e revisao da App Store a partir do store/. O envio para revisao sempre aparece no plano
/// (a pessoa aprova ou nao); sem build, TestFlight e revisao ficam de fora.
pub fn apple_want(root: &Path, st: &Store, build: Option<&Path>) -> Result<apple::Want, String> {
    let (p, code) = project(root)?;
    Ok(apple::Want {
        bundle_id: p.bundle_id, version: p.version, build: code.to_string(), ipa: build.map(Path::to_path_buf),
        locales: st.listings.iter().map(|(l, t)| (l.clone(), apple::Texts { name: t.title.clone(), subtitle: t.subtitle.clone(), keywords: t.keywords.clone(),
            description: t.full.clone(), promo: t.promo.clone(), whats_new: t.whats_new.clone() })).collect(),
        testflight: st.settings.apple.testflight_groups.clone(), submit: true, optional: true,
    })
}

/// Acoes (Value de play.rs/apple.rs) no formato da ferramenta.
fn actions(v: Value) -> Result<Vec<Action>, String> {
    serde_json::from_value(v["actions"].clone()).map_err(|e| format!("bad plan from the store client: {e}"))
}
/// Resultado do envio no formato da ferramenta. `store_changed` vira erro: a ferramenta pede um plano novo.
fn outcomes(v: Value) -> Result<Vec<Outcome>, String> {
    if v["code"] == "store_changed" { return Err(format!("store_changed: {}", v["error"].as_str().unwrap_or("the store changed after the plan"))); }
    serde_json::from_value(v["results"].clone()).map_err(|e| format!("bad result from the store client: {e}"))
}

/// Google Play pela conta de servico salva (S1, S2).
pub struct Play { pub vault: Vault, pub cred: String }
impl Backend for Play {
    fn status(&self, _: &Path, _: &Store) -> Res { cred::check(&self.vault, &self.cred) }
    fn known(&self) -> Result<Known, String> { Ok(Known::default()) }
    fn categories(&self) -> Result<Vec<Value>, String> { Ok(vec![]) }
    fn plan(&self, root: &Path, st: &Store, build: Option<&Path>) -> Result<Vec<Action>, String> { actions(play::plan(&self.vault, &self.cred, &play_want(root, st, build)?)?) }
    fn push(&self, root: &Path, st: &Store, build: Option<&Path>, approved: &[String]) -> Result<Vec<Outcome>, String> {
        outcomes(play::push(&self.vault, &self.cred, &play_want(root, st, build)?, approved)?)
    }
}

/// App Store: estado, plano e envio. As categorias continuam no publish.rs.
pub fn apple_status(v: &Vault, credential: &str) -> Res { cred::check(v, credential) }
pub fn apple_plan(v: &Vault, credential: &str, root: &Path, st: &Store, build: Option<&Path>) -> Result<Vec<Action>, String> {
    actions(apple::plan(v, credential, &apple_want(root, st, build)?)?)
}
pub fn apple_push(v: &Vault, credential: &str, root: &Path, st: &Store, build: Option<&Path>, approved: &[String]) -> Result<Vec<Outcome>, String> {
    outcomes(apple::push(v, credential, &apple_want(root, st, build)?, approved)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::store::{Shots, Texts};
    use serde_json::json;

    #[test]
    fn store_folder_becomes_what_each_store_wants() {
        let root = std::env::temp_dir().join(format!("forja-backend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("forja.json"), json!({"name": "Gem Run", "bundle_id": "com.test.game", "version": "1.2.3", "start_scene": "main"}).to_string()).unwrap();
        let mut st = Store::default();
        st.settings.google.track = Track::Production;
        st.settings.google.rollout = 0.2;
        st.settings.google.icon = "store/icon.png".into();
        st.settings.apple.testflight_groups = vec!["Friends".into()];
        st.listings.insert("pt-BR".into(), Texts { title: Some("Corrida".into()), short: Some("Curta".into()), full: Some("Longa".into()), keywords: Some("a,b".into()), whats_new: Some("Novo".into()), ..Default::default() });
        st.listings.insert("en-US".into(), Texts { title: Some("Run".into()), ..Default::default() });
        st.shots.push(Shots { shop: Shop::Google, device: "phone".into(), lang: "all".into(), files: vec!["store/screenshots/google/phone/all/01.png".into()] });
        let w = play_want(&root, &st, None).unwrap();
        assert_eq!(w.package, "com.test.game");
        let r = w.release.as_ref().unwrap();
        assert_eq!((r.version_code, r.track.as_str(), r.optional), (1002003, "production", true));
        assert!((r.rollout - 0.2).abs() < 1e-6);
        assert_eq!(r.notes["pt-BR"], "Novo");
        assert_eq!(w.listings["pt-BR"].short.as_deref(), Some("Curta"));
        // Icone e capturas "all" valem para cada idioma.
        assert_eq!(w.images.iter().filter(|i| i.kind == play::Kind::Phone).count(), 2);
        assert_eq!(w.images.iter().filter(|i| i.kind == play::Kind::Icon).count(), 2);
        let a = apple_want(&root, &st, Some(Path::new("/x/Game.ipa"))).unwrap();
        assert_eq!((a.version.as_str(), a.build.as_str(), a.submit, a.optional), ("1.2.3", "1002003", true, true));
        assert_eq!(a.locales["pt-BR"].description.as_deref(), Some("Longa"));
        assert_eq!(a.locales["pt-BR"].name.as_deref(), Some("Corrida"));
        assert_eq!(a.testflight, ["Friends"]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
