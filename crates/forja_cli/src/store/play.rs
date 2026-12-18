//! Google Play (S2): API Android Publisher v3, por edits. O edit e o rascunho da Play:
//! - `plan` abre um, le a ficha, as faixas, os AABs e as imagens, compara com o projeto e descarta o edit (nada muda
//!   na loja);
//! - `push` abre outro, confere que cada acao aprovada ainda e a mesma (senao recusa com `store_changed`), faz so as
//!   aprovadas, valida e envia (commit). Se um passo falha, o edit e descartado e a loja fica como estava.
//!
//! O endereco da API vem do Vault (FORJA_PLAY_API; servidor falso nos testes). Nenhum segredo aparece no resultado.
use super::{cred::{self, Vault}, http};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, time::Duration};

/// O que o projeto quer na Play. Vem da pasta store/ do projeto (forja_core::store, do Caio) e do AAB gerado.
#[derive(Debug, Clone, Default)]
pub struct Want {
    pub package: String,
    /// Por idioma da loja (pt-BR, en-US...): titulo, descricao curta e completa. None = nao mexe.
    pub listings: BTreeMap<String, Texts>,
    pub release: Option<Release>,
    pub images: Vec<Images>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Texts { pub title: Option<String>, pub short: Option<String>, pub full: Option<String> }
#[derive(Debug, Clone)]
pub struct Release {
    /// AAB para enviar (None = so mexe na faixa com um AAB que ja esta na Play)
    pub aab: Option<PathBuf>,
    /// versionCode do AAB (o mesmo do forja.json: 1.2.3 vira 1002003)
    pub version_code: u64,
    /// internal, closed, open ou production
    pub track: String,
    /// Parte das pessoas que recebe (0 a 1). 1 = todos.
    pub rollout: f64,
    /// Novidades por idioma
    pub notes: BTreeMap<String, String>,
    /// Sem AAB e sem essa versao na Play: pula a faixa em vez de parar o plano (ferramenta `store`, que planeja a
    /// ficha mesmo sem build)
    pub optional: bool,
}
#[derive(Debug, Clone)]
pub struct Images { pub lang: String, pub kind: Kind, pub files: Vec<PathBuf> }
/// Imagens da ficha da Play. Os tipos vem das capturas do store/ (S5, Caio), ligadas na proxima parte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Kind { Icon, FeatureGraphic, Phone, Tablet7, Tablet10 }
impl Kind {
    pub fn api(self) -> &'static str {
        match self { Kind::Icon => "icon", Kind::FeatureGraphic => "featureGraphic", Kind::Phone => "phoneScreenshots", Kind::Tablet7 => "sevenInchScreenshots", Kind::Tablet10 => "tenInchScreenshots" }
    }
    fn says(self) -> &'static str {
        match self { Kind::Icon => "icon", Kind::FeatureGraphic => "feature graphic", Kind::Phone => "phone screenshots", Kind::Tablet7 => "7-inch tablet screenshots", Kind::Tablet10 => "10-inch tablet screenshots" }
    }
}

/// So o build e a faixa, a partir do forja.json e do AAB de `forja build android_release`. A ficha e as capturas
/// entram quando a pasta store/ do projeto existir (S5).
pub fn want_from_project(root: &Path, track: &str, rollout: f64) -> Result<Want, String> {
    let p = forja_core::ops::load_project(root)?;
    let code = forja_core::project::version_code(&p.version).ok_or_else(|| format!("invalid version '{}' in forja.json", p.version))?;
    let aab = root.join(".forja/android/app/build/outputs/bundle/release/app-release.aab");
    Ok(Want { package: p.bundle_id, release: Some(Release { aab: aab.is_file().then_some(aab), version_code: code as u64, track: track.into(), rollout, notes: Default::default(), optional: false }), ..Default::default() })
}

/// Faixa da Play pelo nome que a pessoa usa.
fn track_api(t: &str) -> Result<&'static str, String> {
    match t { "internal" => Ok("internal"), "closed" | "alpha" => Ok("alpha"), "open" | "beta" => Ok("beta"), "production" => Ok("production"),
        _ => Err(format!("unknown track '{t}': use internal, closed, open or production")) }
}

fn simple(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) }

/// Um edit aberto na Play.
struct Edit { base: String, token: String, pkg: String, id: String }
impl Edit {
    fn open(v: &Vault, credential: &str, pkg: &str) -> Result<Edit, String> {
        if !simple(pkg) { return Err(format!("invalid package name '{pkg}'")); }
        let token = cred::google_token(v, credential)?;
        let base = v.play_api.trim_end_matches('/').to_string();
        let url = format!("{base}/androidpublisher/v3/applications/{pkg}/edits");
        let r = answer(http::read(http::agent().post(&url).header("authorization", format!("Bearer {token}")).header("content-type", "application/json").send("{}")), pkg, "open an edit")?;
        let id = r["id"].as_str().ok_or("Google Play did not return an edit id")?.to_string();
        Ok(Edit { base, token, pkg: pkg.into(), id })
    }
    fn url(&self, rest: &str) -> String { format!("{}/androidpublisher/v3/applications/{}/edits/{}{rest}", self.base, self.pkg, self.id) }
    fn auth(&self) -> String { format!("Bearer {}", self.token) }
    fn get(&self, rest: &str, what: &str) -> Result<Value, String> { answer(http::read(http::agent().get(self.url(rest)).header("authorization", self.auth()).call()), &self.pkg, what) }
    fn put(&self, rest: &str, body: &Value, what: &str) -> Result<Value, String> {
        answer(http::read(http::agent().put(self.url(rest)).header("authorization", self.auth()).header("content-type", "application/json").send(body.to_string().as_str())), &self.pkg, what)
    }
    fn post(&self, rest: &str, what: &str) -> Result<Value, String> {
        answer(http::read(http::agent().post(self.url(rest)).header("authorization", self.auth()).header("content-type", "application/json").send("")), &self.pkg, what)
    }
    fn delete(&self, rest: &str, what: &str) -> Result<Value, String> { answer(http::read(http::agent().delete(self.url(rest)).header("authorization", self.auth()).call()), &self.pkg, what) }
    /// Envio do arquivo inteiro (uploadType=media), lido do disco aos poucos, com ate 30 minutos.
    fn upload(&self, rest: &str, file: &Path, mime: &str, what: &str) -> Result<Value, String> {
        let url = format!("{}/upload/androidpublisher/v3/applications/{}/edits/{}{rest}?uploadType=media", self.base, self.pkg, self.id);
        let f = fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let r = http::agent().post(&url).config().timeout_global(Some(Duration::from_secs(1800))).build()
            .header("authorization", self.auth()).header("content-type", mime).header("content-length", len.to_string()).send(f);
        answer(http::read(r), &self.pkg, what)
    }
    /// Descarta o rascunho: nada do que foi feito nele chega a loja.
    fn discard(&self) { let _ = http::agent().delete(self.url("")).header("authorization", self.auth()).call(); }
}

/// Resposta da Play em frase simples. 404 no app = app nao criado ou sem acesso.
fn answer(r: Result<(u16, Value), String>, pkg: &str, what: &str) -> Result<Value, String> {
    let (status, v) = r?;
    if (200..300).contains(&status) { return Ok(v); }
    let msg = v["error"]["message"].as_str().unwrap_or("no reason given");
    Err(match status {
        401 => format!("could not {what}: Google refused the access token (401). Run forja store check"),
        403 => format!("could not {what}: the service account has no permission for {pkg} (403). Give it access in Play Console > Users and permissions"),
        404 => format!("could not {what}: {pkg} was not found in Google Play (404). Create the app in Play Console first, and check that the service account was invited to it"),
        _ => format!("could not {what}: Google Play answered {status}: {msg}"),
    })
}

pub(crate) fn sha256(file: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut c = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        c.update(&buf[..n]);
    }
    Ok(c.finish().as_ref().iter().map(|b| format!("{b:02x}")).collect())
}
fn file_info(p: &Path) -> Result<Value, String> {
    Ok(json!({"path": p, "bytes": fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?.len(), "sha256": sha256(p)?}))
}

/// O que a Play tem agora (so o que o projeto pede).
#[derive(Default)]
struct Now { listings: BTreeMap<String, Value>, bundles: Vec<(u64, String)>, track: Option<Value>, images: BTreeMap<String, Vec<String>> }

fn read_now(e: &Edit, w: &Want) -> Result<Now, String> {
    let mut n = Now::default();
    if !w.listings.is_empty() {
        for l in e.get("/listings", "read the store listing")?["listings"].as_array().into_iter().flatten() {
            if let Some(lang) = l["language"].as_str() { n.listings.insert(lang.into(), l.clone()); }
        }
    }
    if let Some(r) = &w.release {
        for b in e.get("/bundles", "read the uploaded app bundles")?["bundles"].as_array().into_iter().flatten() {
            n.bundles.push((b["versionCode"].as_u64().unwrap_or(0), b["sha256"].as_str().unwrap_or("").to_string()));
        }
        n.track = Some(e.get(&format!("/tracks/{}", track_api(&r.track)?), "read the release track").unwrap_or(json!({"releases": []})));
    }
    for i in &w.images {
        if !simple(&i.lang) { return Err(format!("invalid language '{}'", i.lang)); }
        let v = e.get(&format!("/listings/{}/{}", i.lang, i.kind.api()), "read the store images")?;
        n.images.insert(format!("{}:{}", i.lang, i.kind.api()), v["images"].as_array().into_iter().flatten().map(|x| x["sha256"].as_str().unwrap_or("").to_string()).collect());
    }
    Ok(n)
}

/// Uma acao do plano. `id` e estavel: o push so faz as aprovadas que continuam iguais.
fn action(id: String, area: &str, public: bool, summary: String, before: Value, after: Value) -> Value {
    json!({"id": id, "store": "google", "area": area, "public": public, "reaches_store": true, "summary": summary, "before": before, "after": after})
}

fn diff(w: &Want, n: &Now) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    if let Some(r) = &w.release {
        let api_track = track_api(&r.track)?;
        if let Some(aab) = &r.aab {
            let info = file_info(aab)?;
            let sha = info["sha256"].as_str().unwrap_or("").to_string();
            if !n.bundles.iter().any(|(_, s)| *s == sha) {
                if n.bundles.iter().any(|(vc, _)| *vc == r.version_code) {
                    return Err(format!("version code {} is already on Google Play with a different AAB. Raise the version in forja.json and build again", r.version_code));
                }
                out.push(action("build:upload_aab".into(), "build", false,
                    format!("Upload the app bundle {} ({:.1} MB), version code {}", aab.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), info["bytes"].as_f64().unwrap_or(0.0) / 1048576.0, r.version_code),
                    Value::Null, info));
            }
        } else if !n.bundles.iter().any(|(vc, _)| *vc == r.version_code) {
            if r.optional { return diff(&Want { release: None, ..w.clone() }, n); }
            return Err(format!("version code {} is not on Google Play yet: build the AAB (forja build android_release) and plan again", r.version_code));
        }
        let rollout = r.rollout.clamp(0.0, 1.0);
        if rollout <= 0.0 { return Err("rollout must be more than 0".into()); }
        let notes: Vec<Value> = r.notes.iter().map(|(l, t)| json!({"language": l, "text": t})).collect();
        let mut rel = json!({"versionCodes": [r.version_code.to_string()], "status": if rollout < 1.0 { "inProgress" } else { "completed" }, "releaseNotes": notes});
        if rollout < 1.0 { rel["userFraction"] = json!(rollout); }
        let before = n.track.as_ref().map(|t| t["releases"].clone()).unwrap_or(json!([]));
        let same = before.as_array().is_some_and(|a| a.len() == 1 && a[0]["versionCodes"] == rel["versionCodes"] && a[0]["status"] == rel["status"]
            && a[0]["userFraction"].as_f64() == rel["userFraction"].as_f64() && a[0]["releaseNotes"].as_array().map(Vec::len).unwrap_or(0) == notes.len()
            && notes.iter().all(|x| a[0]["releaseNotes"].as_array().is_some_and(|b| b.contains(x))));
        if !same {
            let public = matches!(api_track, "production" | "beta");
            let pct = if rollout < 1.0 { format!(" to {:.0}% of people", rollout * 100.0) } else { String::new() };
            out.push(action(format!("release:{}", r.track), "release", public,
                format!("Release version code {} on the {} track{pct}, with notes in {}", r.version_code, r.track, if notes.is_empty() { "no language".into() } else { r.notes.keys().cloned().collect::<Vec<_>>().join(", ") }),
                before, json!([rel])));
        }
    }
    for (lang, t) in &w.listings {
        if !simple(lang) { return Err(format!("invalid language '{lang}'")); }
        let cur = n.listings.get(lang);
        for (field, api, want) in [("title", "title", &t.title), ("short", "shortDescription", &t.short), ("full", "fullDescription", &t.full)] {
            let Some(want) = want else { continue };
            let have = cur.and_then(|c| c[api].as_str()).unwrap_or("");
            if have != want {
                let says = match field { "title" => "title", "short" => "short description", _ => "full description" };
                out.push(action(format!("texts:{lang}:{field}"), "texts", true, format!("Change the {says} in {lang}"), json!(have), json!(want)));
            }
        }
    }
    for i in &w.images {
        let key = format!("{}:{}", i.lang, i.kind.api());
        let have = n.images.get(&key).cloned().unwrap_or_default();
        let files: Vec<Value> = i.files.iter().map(|f| file_info(f)).collect::<Result<_, _>>()?;
        let want: Vec<String> = files.iter().map(|f| f["sha256"].as_str().unwrap_or("").to_string()).collect();
        if have != want {
            out.push(action(format!("screenshots:{key}"), "screenshots", true,
                format!("Replace the {} in {} ({} on the store, {} in the project)", i.kind.says(), i.lang, have.len(), want.len()),
                json!({"count": have.len(), "sha256": have}), json!({"files": files})));
        }
    }
    Ok(out)
}

/// Diferenca exata entre o projeto e a Play, sem mudar nada (o edit aberto e descartado).
pub fn plan(v: &Vault, credential: &str, w: &Want) -> Result<Value, String> {
    let e = Edit::open(v, credential, &w.package)?;
    let r = read_now(&e, w).and_then(|n| diff(w, &n));
    e.discard();
    let actions = r?;
    Ok(json!({"ok": true, "store": "google", "package": w.package, "actions": actions,
        "next": if actions.is_empty() { "Google Play already matches the project." } else { "Nothing was sent. Ask the person to approve each action, then push only the approved ids." }}))
}

/// Faz so as acoes aprovadas, num edit so, e envia. Recusa (store_changed) se alguma aprovada nao bate mais com a loja.
pub fn push(v: &Vault, credential: &str, w: &Want, approved: &[String]) -> Result<Value, String> {
    if approved.is_empty() { return Ok(json!({"ok": true, "store": "google", "results": [], "next": "Nothing approved, nothing sent."})); }
    let e = Edit::open(v, credential, &w.package)?;
    let actions = match read_now(&e, w).and_then(|n| diff(w, &n)) { Ok(a) => a, Err(err) => { e.discard(); return Err(err); } };
    let by_id: BTreeMap<String, &Value> = actions.iter().map(|a| (a["id"].as_str().unwrap_or("").to_string(), a)).collect();
    let stale: Vec<&String> = approved.iter().filter(|id| !by_id.contains_key(id.as_str())).collect();
    if !stale.is_empty() {
        e.discard();
        return Ok(json!({"ok": false, "store": "google", "code": "store_changed", "stale": stale,
            "error": "Google Play changed after the plan (or the action was already done). Nothing was sent.", "fix": "Run plan again and ask for approval again."}));
    }
    let mut results = Vec::new();
    let run = |id: &str, a: &Value| -> Result<(), String> {
        let p = |k: &str| a["after"][k].as_str().map(PathBuf::from).unwrap_or_default();
        if id == "build:upload_aab" {
            e.upload("/bundles", &p("path"), "application/octet-stream", "upload the app bundle")?;
        } else if let Some(t) = id.strip_prefix("release:") {
            let api_track = track_api(t)?;
            e.put(&format!("/tracks/{api_track}"), &json!({"track": api_track, "releases": a["after"]}), "update the release track")?;
        } else if let Some(rest) = id.strip_prefix("screenshots:") {
            let (lang, kind) = rest.split_once(':').ok_or("bad action id")?;
            e.delete(&format!("/listings/{lang}/{kind}"), "remove the old images")?;
            for f in a["after"]["files"].as_array().into_iter().flatten() {
                e.upload(&format!("/listings/{lang}/{kind}"), Path::new(f["path"].as_str().unwrap_or("")), "image/png", "upload an image")?;
            }
        }
        Ok(())
    };
    // Ordem: o AAB antes da faixa; os textos de cada idioma vao juntos num PUT so (o resto da ficha fica como esta).
    let order = |id: &str| if id.starts_with("build:") { 0 } else if id.starts_with("release:") { 1 } else if id.starts_with("texts:") { 2 } else { 3 };
    let mut todo: Vec<&String> = approved.iter().collect();
    todo.sort_by_key(|id| order(id));
    let mut texts: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    let mut failed: Option<String> = None;
    for id in todo {
        if failed.is_some() { results.push(json!({"id": id, "ok": false, "error": "not sent: an earlier step failed, so nothing was saved"})); continue; }
        if let Some(rest) = id.strip_prefix("texts:") { texts.entry(rest.split(':').next().unwrap_or("").to_string()).or_default().push(id); continue; }
        match run(id, by_id[id.as_str()]) { Ok(()) => results.push(json!({"id": id, "ok": true})), Err(err) => { results.push(json!({"id": id, "ok": false, "error": err})); failed = Some(id.clone()); } }
    }
    for (lang, ids) in texts {
        if failed.is_some() { for id in ids { results.push(json!({"id": id, "ok": false, "error": "not sent: an earlier step failed, so nothing was saved"})); } continue; }
        let cur = e.get(&format!("/listings/{lang}"), "read the store listing").unwrap_or(json!({}));
        let mut body = json!({"language": lang, "title": cur["title"], "shortDescription": cur["shortDescription"], "fullDescription": cur["fullDescription"]});
        for id in &ids {
            let api = match id.rsplit(':').next() { Some("title") => "title", Some("short") => "shortDescription", _ => "fullDescription" };
            body[api] = by_id[id.as_str()]["after"].clone();
        }
        match e.put(&format!("/listings/{lang}"), &body, "update the store listing") {
            Ok(_) => results.extend(ids.iter().map(|id| json!({"id": id, "ok": true}))),
            Err(err) => { results.extend(ids.iter().map(|id| json!({"id": id, "ok": false, "error": err}))); failed = Some(lang); }
        }
    }
    if failed.is_none() && let Err(err) = e.post(":validate", "validate the changes").and_then(|_| e.post(":commit", "send the changes")) {
        results.iter_mut().for_each(|r| { r["ok"] = json!(false); r["error"] = json!(format!("not sent: {err}")); });
        failed = Some(err);
    }
    if failed.is_some() { e.discard(); }
    let ok = failed.is_none();
    Ok(json!({"ok": ok, "store": "google", "results": results,
        "next": if ok { "Sent to Google Play. Review can take from minutes to days; the Play Console shows the status." } else { "Nothing was saved on Google Play. Fix the error and run plan again." }}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{cred::tests::vault, fake};
    use std::sync::{Arc, Mutex};

    /// Play falsa com edits: o que o edit muda so vale depois do commit; delete descarta.
    #[derive(Default, Clone)]
    struct Play { listings: BTreeMap<String, Value>, bundles: Vec<(u64, String)>, tracks: BTreeMap<String, Value>, images: BTreeMap<String, Vec<String>> }
    fn fake_play(live: Arc<Mutex<Play>>, log: Arc<Mutex<Vec<String>>>) -> String {
        let edits: Arc<Mutex<BTreeMap<String, Play>>> = Default::default();
        fake::serve(move |r| {
            log.lock().unwrap().push(format!("{} {}", r.method, r.path.split('?').next().unwrap_or("")));
            if r.path == "/token" { return (200, r#"{"access_token":"tok","expires_in":3600}"#.into()); }
            if r.bearer() != Some("tok") { return (401, r#"{"error":{"message":"no"}}"#.into()); }
            let path = r.path.split('?').next().unwrap_or("").replace("/upload/androidpublisher/v3/applications/", "/androidpublisher/v3/applications/");
            let rest = path.strip_prefix("/androidpublisher/v3/applications/com.test.game/edits").unwrap_or("!");
            if rest == "!" { return (404, r#"{"error":{"message":"app not found"}}"#.into()); }
            let mut ed = edits.lock().unwrap();
            if rest.is_empty() && r.method == "POST" { let id = format!("e{}", ed.len() + 1); ed.insert(id.clone(), live.lock().unwrap().clone()); return (200, json!({"id": id}).to_string()); }
            let (id, sub) = rest.trim_start_matches('/').split_once(['/', ':']).map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((rest.trim_start_matches('/').to_string(), String::new()));
            if sub.is_empty() && r.method == "DELETE" { ed.remove(&id); return (204, String::new()); }
            let Some(p) = ed.get_mut(&id) else { return (404, r#"{"error":{"message":"edit gone"}}"#.into()) };
            let parts: Vec<&str> = sub.split('/').collect();
            match (r.method.as_str(), parts.as_slice()) {
                ("POST", ["validate"]) => (200, "{}".into()),
                ("POST", ["commit"]) => { *live.lock().unwrap() = p.clone(); ed.remove(&id); (200, json!({"id": id}).to_string()) }
                ("GET", ["listings"]) => (200, json!({"listings": p.listings.values().collect::<Vec<_>>()}).to_string()),
                ("GET", ["listings", l]) => (200, p.listings.get(*l).cloned().unwrap_or(json!({})).to_string()),
                ("PUT", ["listings", l]) => { p.listings.insert(l.to_string(), r.json()); (200, r.json().to_string()) }
                ("GET", ["listings", l, k]) => (200, json!({"images": p.images.get(&format!("{l}:{k}")).cloned().unwrap_or_default().iter().map(|s| json!({"sha256": s})).collect::<Vec<_>>()}).to_string()),
                ("DELETE", ["listings", l, k]) => { p.images.remove(&format!("{l}:{k}")); (200, "{}".into()) }
                ("POST", ["listings", l, k]) => {
                    let s: String = ring::digest::digest(&ring::digest::SHA256, &r.body).as_ref().iter().map(|b| format!("{b:02x}")).collect();
                    p.images.entry(format!("{l}:{k}")).or_default().push(s.clone()); (200, json!({"image": {"sha256": s}}).to_string())
                }
                ("GET", ["bundles"]) => (200, json!({"bundles": p.bundles.iter().map(|(v, s)| json!({"versionCode": v, "sha256": s})).collect::<Vec<_>>()}).to_string()),
                ("POST", ["bundles"]) => {
                    let s: String = ring::digest::digest(&ring::digest::SHA256, &r.body).as_ref().iter().map(|b| format!("{b:02x}")).collect();
                    let vc = 1002003; p.bundles.push((vc, s.clone())); (200, json!({"versionCode": vc, "sha256": s}).to_string())
                }
                ("GET", ["tracks", t]) => (200, p.tracks.get(*t).cloned().unwrap_or(json!({"track": t, "releases": []})).to_string()),
                ("PUT", ["tracks", t]) => { p.tracks.insert(t.to_string(), r.json()); (200, r.json().to_string()) }
                _ => (400, json!({"error": {"message": format!("fake: {} {sub}", r.method)}}).to_string()),
            }
        })
    }

    /// Credencial, loja ao vivo, registro dos pedidos e pasta de arquivos do teste.
    type Setup = (Vault, Arc<Mutex<Play>>, Arc<Mutex<Vec<String>>>, PathBuf);
    fn setup(tag: &str) -> Option<Setup> {
        let live: Arc<Mutex<Play>> = Default::default();
        let log: Arc<Mutex<Vec<String>>> = Default::default();
        let api = fake_play(live.clone(), log.clone());
        let v = vault(tag, &api);
        let k = std::env::temp_dir().join(format!("forja-play-{tag}-{}.pem", std::process::id()));
        let ok = std::process::Command::new("openssl").args(["genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:2048", "-out"]).arg(&k).output().is_ok_and(|o| o.status.success());
        if !ok { eprintln!("sem openssl: Play nao conferida"); return None; }
        let f = v.dir.with_extension("json");
        fs::write(&f, json!({"type": "service_account", "client_email": "bot@p.iam.gserviceaccount.com", "private_key": fs::read_to_string(&k).unwrap(), "token_uri": format!("{api}/token")}).to_string()).unwrap();
        let _ = fs::remove_file(&k);
        assert_eq!(cred::login_google(&v, "play", &f).unwrap()["ok"], true);
        let _ = fs::remove_file(&f);
        let d = v.dir.with_extension("files");
        fs::create_dir_all(&d).unwrap();
        Some((v, live, log, d))
    }

    /// Plano sem mudar nada; push so do aprovado, num commit; plano de novo so com o que falta; nada sem aprovacao.
    #[test]
    fn plan_then_push_only_what_was_approved() {
        let Some((v, live, log, d)) = setup("push") else { return };
        let aab = d.join("app-release.aab");
        fs::write(&aab, vec![7u8; 5000]).unwrap();
        let shot = d.join("01.png");
        fs::write(&shot, b"png-1").unwrap();
        let w = Want {
            package: "com.test.game".into(),
            listings: [("pt-BR".to_string(), Texts { title: Some("Meu Jogo".into()), short: Some("Corra!".into()), full: None })].into(),
            release: Some(Release { aab: Some(aab.clone()), version_code: 1002003, track: "internal".into(), rollout: 1.0, notes: [("pt-BR".to_string(), "Primeira versao".to_string())].into(), optional: false }),
            images: vec![Images { lang: "pt-BR".into(), kind: Kind::Phone, files: vec![shot.clone()] }],
        };
        let p = plan(&v, "play", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["build:upload_aab", "release:internal", "texts:pt-BR:title", "texts:pt-BR:short", "screenshots:pt-BR:phoneScreenshots"]);
        assert!(p["actions"].as_array().unwrap().iter().all(|a| a["store"] == "google" && a["summary"].as_str().is_some_and(|s| !s.is_empty())));
        assert!(live.lock().unwrap().bundles.is_empty(), "plan nao muda a loja");
        assert!(log.lock().unwrap().iter().any(|l| l.starts_with("DELETE") && l.ends_with("/edits/e1")), "o edit do plan foi descartado");
        // Nada aprovado: nada enviado.
        assert_eq!(push(&v, "play", &w, &[]).unwrap()["results"], json!([]));
        // Aprova so o AAB, a faixa e o titulo.
        let ok: Vec<String> = ["build:upload_aab", "release:internal", "texts:pt-BR:title"].map(String::from).to_vec();
        let r = push(&v, "play", &w, &ok).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(r["results"].as_array().unwrap().len(), 3);
        let l = live.lock().unwrap().clone();
        assert_eq!(l.bundles.len(), 1);
        assert_eq!(l.tracks["internal"]["releases"][0]["versionCodes"], json!(["1002003"]));
        assert_eq!(l.listings["pt-BR"]["title"], "Meu Jogo");
        assert!(l.listings["pt-BR"]["shortDescription"].is_null(), "a descricao curta nao foi aprovada");
        assert!(l.images.is_empty());
        let p = plan(&v, "play", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["texts:pt-BR:short", "screenshots:pt-BR:phoneScreenshots"]);
        // Aprovacao velha (ja feita): recusa sem mandar nada.
        let r = push(&v, "play", &w, &["build:upload_aab".to_string()]).unwrap();
        assert_eq!(r["code"], "store_changed");
        // As capturas: some a antiga, entra a nova.
        let r = push(&v, "play", &w, &["screenshots:pt-BR:phoneScreenshots".to_string()]).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(live.lock().unwrap().images["pt-BR:phoneScreenshots"].len(), 1);
        let all = format!("{p}{r}");
        assert!(!all.contains("PRIVATE KEY") && !all.contains("tok\""), "segredo no resultado: {all}");
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }

    /// App que a conta nao ve: a frase diz o que fazer; versao repetida com outro AAB: recusa antes de enviar.
    #[test]
    fn missing_app_and_repeated_version_code() {
        let Some((v, live, _, d)) = setup("errors") else { return };
        let e = plan(&v, "play", &Want { package: "com.other.game".into(), ..Default::default() }).unwrap_err();
        assert!(e.contains("Create the app in Play Console first"), "{e}");
        live.lock().unwrap().bundles.push((1002003, "outro".into()));
        let aab = d.join("a.aab");
        fs::write(&aab, b"novo").unwrap();
        let w = Want { package: "com.test.game".into(), release: Some(Release { aab: Some(aab), version_code: 1002003, track: "production".into(), rollout: 0.1, notes: Default::default(), optional: false }), ..Default::default() };
        assert!(plan(&v, "play", &w).unwrap_err().contains("Raise the version"));
        let w2 = Want { release: Some(Release { aab: None, track: "beta2".into(), ..w.release.clone().unwrap() }), ..w };
        assert!(plan(&v, "play", &w2).unwrap_err().contains("unknown track"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }
}
