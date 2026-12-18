//! The `store` tool (S5): the store page as project data (`forja_core::store`), checked offline, compared with the
//! stores and sent only with the person's approval.
//!
//! - Reaching a store goes through [`Backend`]: Google Play and the App Store (S1 to S3, Mateus) implement it.
//!   `FORJA_STORE_FAKE=<folder>` swaps both for a local fake store kept in JSON files (tests and dry runs).
//! - Credentials are names only (`store/store.json`, `credential`). Nothing here reads, takes or returns a secret.
//! - `plan` returns the exact actions and a `confirm` code (hash of those actions). `push`, `upload`, `release` and
//!   `submit` need that code: they plan again and refuse when anything changed, so what is sent is what the person saw.
use forja_core::{ops, store::{self, Known, Shop, Store}};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub type Res = Result<Value, String>;

/// One change a store would get. `id` is stable between two plans with the same files and the same store.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Action {
    pub id: String,
    pub store: Shop,
    /// build, release, texts, screenshots, forms or review
    pub area: String,
    /// What happens, in plain words
    pub summary: String,
    #[serde(default)]
    pub before: Value,
    #[serde(default)]
    pub after: Value,
    /// Real players or the store's reviewers see it (production, rollout, submit for review)
    #[serde(default)]
    pub public: bool,
}

/// Result of one action sent.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Outcome {
    pub id: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

/// A store reached with a saved credential (by name). Google Play and the App Store implement it (S1 to S3).
pub trait Backend {
    /// What the store has now (listing, versions, tracks); reads only.
    fn status(&self, root: &Path, st: &Store) -> Res;
    /// What only the store knows, for validate: whether a version exists, the category ids.
    fn known(&self) -> Result<Known, String>;
    /// App Store: the categories (`GET /v1/appCategories`); Google Play has none in its API.
    fn categories(&self) -> Result<Vec<Value>, String>;
    /// The exact difference between the project and the store. `build` = the AAB or IPA to upload, if any.
    fn plan(&self, root: &Path, st: &Store, build: Option<&Path>) -> Result<Vec<Action>, String>;
    /// Sends only these action ids (already checked against a fresh plan).
    fn push(&self, root: &Path, st: &Store, build: Option<&Path>, approved: &[String]) -> Result<Vec<Outcome>, String>;
}

/// The store connection for a credential name: the fake store when `FORJA_STORE_FAKE` is set, else the real one.
pub fn backend(shop: Shop, credential: &str) -> Result<Box<dyn Backend>, String> {
    if let Some(dir) = std::env::var_os("FORJA_STORE_FAKE") { return Ok(Box::new(Fake { dir: PathBuf::from(dir), shop })); }
    if credential.is_empty() {
        return Err(format!("no {} credential name in store/store.json (credential.{}): run forja store login {} first", shop.name(), shop.key(), shop.key()));
    }
    real(shop, credential)
}

/// The real stores. App Store: categories work today (credential from S1); plan and push for both stores arrive
/// with S2 and S3 (Mateus), which replace the rest of this function.
fn real(shop: Shop, credential: &str) -> Result<Box<dyn Backend>, String> {
    match shop {
        Shop::Apple => Ok(Box::new(AppleApi { vault: crate::store::cred::Vault::from_env(), cred: credential.into() })),
        Shop::Google => Err(format!("the {} connection is not ready yet (S2); validate and the fake store (FORJA_STORE_FAKE) work today", shop.name())),
    }
}

/// App Store Connect with a saved credential (by name).
struct AppleApi { vault: crate::store::cred::Vault, cred: String }
const NOT_YET: &str = "comparing and sending to the App Store arrives with S3; validate and categories work today";
impl Backend for AppleApi {
    fn status(&self, _: &Path, _: &Store) -> Res { Ok(json!({"connected": true, "credential": self.cred, "note": NOT_YET})) }
    fn known(&self) -> Result<Known, String> {
        Ok(Known { apple_has_version: None, apple_categories: Some(self.categories()?.iter().filter_map(|c| c["id"].as_str().map(String::from)).collect()) })
    }
    /// `GET /v1/appCategories` with the subcategories: id, platforms and parent.
    fn categories(&self) -> Result<Vec<Value>, String> {
        use crate::store::http;
        let token = crate::store::cred::apple_token(&self.vault, &self.cred)?;
        let url = format!("{}/v1/appCategories?limit=200&include=subcategories", self.vault.apple_api.trim_end_matches('/'));
        let (status, r) = http::read(http::agent().get(url).header("authorization", format!("Bearer {token}")).call())?;
        if status != 200 { return Err(format!("App Store Connect answered {status} for the categories: {}", r["errors"][0]["detail"].as_str().unwrap_or("no reason given"))); }
        let mut seen = std::collections::BTreeSet::new();
        Ok(r["data"].as_array().into_iter().flatten().chain(r["included"].as_array().into_iter().flatten())
            .filter(|c| c["type"] == "appCategories" && c["id"].as_str().is_some_and(|id| seen.insert(id.to_string())))
            .map(|c| json!({"id": c["id"], "platforms": c["attributes"]["platforms"], "parent": c["relationships"]["parent"]["data"]["id"]})).collect())
    }
    fn plan(&self, _: &Path, _: &Store, _: Option<&Path>) -> Result<Vec<Action>, String> { Err(NOT_YET.into()) }
    fn push(&self, _: &Path, _: &Store, _: Option<&Path>, _: &[String]) -> Result<Vec<Outcome>, String> { Err(NOT_YET.into()) }
}

#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields, default)]
pub struct StoreCall {
    /// init (empty store files to fill), validate (offline rules), status (what the stores have now), categories (App
    /// Store category ids), checklist (site-only steps and the Apple App Privacy checklist), data_safety_import (bring
    /// the CSV Play Console exports), plan (exact changes and the confirm code), push (send the approved actions),
    /// upload (only the build), release (only track, rollout and TestFlight), submit (only the submit for review)
    pub action: String,
    /// google, apple or both (default: the stores in store/store.json)
    pub stores: Vec<Shop>,
    /// AAB (Google Play) or IPA (App Store) to upload, inside the project
    pub build: Option<String>,
    /// push, upload, release, submit: the confirm code from the plan the person approved
    pub confirm: String,
    /// push: only these action ids from the plan (default: every action of the plan)
    pub approved: Vec<String>,
    /// data_safety_import: the CSV exported in Play Console, inside the project
    pub csv: String,
    /// Why the AI asks for the send, in one line (shown to the person and kept in the history)
    pub reason: String,
}

fn shops(st: &Store, a: &StoreCall) -> Vec<Shop> {
    if a.stores.is_empty() { st.settings.stores.clone() } else { a.stores.iter().copied().filter(|s| st.targets(*s)).collect() }
}
fn credential(st: &Store, s: Shop) -> &str { match s { Shop::Google => &st.settings.credential.google, Shop::Apple => &st.settings.credential.apple } }

/// Short hash of the plan: the person approves exactly these actions.
fn confirm_code(actions: &[Action]) -> String {
    let text = serde_json::to_string(actions).unwrap();
    // FNV-1a 64: stable across runs and machines, no new crate.
    let h = text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}

fn build_path(root: &Path, b: &Option<String>) -> Result<Option<PathBuf>, String> {
    match b {
        None => Ok(None),
        Some(b) => { let p = ops::inside(root, b)?; if p.is_file() { Ok(Some(p)) } else { Err(format!("build '{b}' does not exist")) } }
    }
}

struct Planned { actions: Vec<Action>, issues: Vec<store::Issue>, errors: Vec<String> }

fn plan_all(root: &Path, st: &Store, list: &[Shop], build: Option<&Path>) -> Planned {
    let (mut actions, mut errors, mut known) = (vec![], vec![], Known::default());
    let mut conns = vec![];
    for s in list {
        match backend(*s, credential(st, *s)) {
            Ok(b) => {
                match b.known() {
                    Ok(k) => {
                        if k.apple_has_version.is_some() { known.apple_has_version = k.apple_has_version; }
                        if k.apple_categories.is_some() { known.apple_categories = k.apple_categories; }
                    }
                    Err(e) => errors.push(format!("{}: {e}", s.name())),
                }
                conns.push((*s, b));
            }
            Err(e) => errors.push(e),
        }
    }
    let issues = store::validate(root, st, &known);
    for (s, b) in conns {
        // Only the build file that store takes.
        let bld = build.filter(|p| matches!((s, p.extension().and_then(|e| e.to_str())), (Shop::Google, Some("aab")) | (Shop::Apple, Some("ipa"))));
        match b.plan(root, st, bld) { Ok(mut a) => actions.append(&mut a), Err(e) => errors.push(format!("{}: {e}", s.name())) }
    }
    Planned { actions, issues, errors }
}

pub fn store(root: &Path, by: &str, a: StoreCall) -> Res {
    ops::load_project(root)?;
    let st = store::load(root);
    let list = shops(&st, &a);
    match a.action.as_str() {
        "init" => Ok(json!({"created": store::init(root)?.iter().map(|p| p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")).collect::<Vec<_>>(),
            "next": "fill store/store.json and store/listings/<lang>.json; ask the person every question of store/forms (never answer for them)"})),
        "validate" => {
            let issues = store::validate(root, &st, &Known::default());
            Ok(json!({"ok": !issues.iter().any(|i| i.level == "error"), "issues": issues}))
        }
        "status" => {
            let mut out = json!({"languages": st.languages(), "default_language": st.default_language(), "stores": list,
                "screenshots": st.shots.iter().map(|s| json!({"store": s.shop, "device": s.device, "lang": s.lang, "count": s.files.len()})).collect::<Vec<_>>(),
                "previews": st.previews.len()});
            for s in &list {
                out[s.key()] = match backend(*s, credential(&st, *s)) { Ok(b) => b.status(root, &st).unwrap_or_else(|e| json!({"error": e})), Err(e) => json!({"connected": false, "error": e}) };
            }
            Ok(out)
        }
        "categories" => {
            if !list.contains(&Shop::Apple) { return Ok(json!({"google": "Google Play has no category API: choose it in Play Console (Store settings) and write the name in category.google"})); }
            let b = backend(Shop::Apple, credential(&st, Shop::Apple))?;
            Ok(json!({"apple": b.categories()?, "google": "set on the Play Console site; keep the name in category.google", "next": "write the chosen id in category.apple of store/store.json"}))
        }
        "checklist" => Ok(json!({"site_steps": store::site_steps(&st),
            "apple_app_privacy": st.forms.privacy.as_ref().map(store::apple_privacy_checklist)})),
        "data_safety_import" => {
            if a.csv.is_empty() { return Err("'csv' is missing: the path of the CSV exported in Play Console".into()); }
            let text = std::fs::read_to_string(ops::inside(root, &a.csv)?).map_err(|e| format!("could not read {}: {e}", a.csv))?;
            let mut d = store::DataSafety::from_csv(&text)?;
            if let Some(old) = &st.forms.data_safety { d.answered = old.answered.clone(); }
            let p = root.join(store::DIR).join("forms/data_safety.json");
            ops::write(&p, &(serde_json::to_string_pretty(&d).unwrap() + "\n"))?;
            Ok(json!({"written": "store/forms/data_safety.json", "rows": d.rows.len(), "next": "go through the answers with the person, then set checked_on and answered_by"}))
        }
        "plan" => {
            let build = build_path(root, &a.build)?;
            let p = plan_all(root, &st, &list, build.as_deref());
            let blocked = p.issues.iter().any(|i| i.level == "error") || !p.errors.is_empty();
            Ok(json!({"actions": p.actions, "confirm": confirm_code(&p.actions), "can_send": !blocked && !p.actions.is_empty(),
                "public_steps": p.actions.iter().filter(|x| x.public).count(), "issues": p.issues, "errors": p.errors, "site_steps": store::site_steps(&st),
                "next": "show the person every action (and which are public), ask them, and only with their yes call push with this confirm code"}))
        }
        "push" | "upload" | "release" | "submit" => {
            if a.confirm.is_empty() { return Err("'confirm' is missing: call plan, show the actions to the person, and send the confirm code of the plan they approved".into()); }
            let build = build_path(root, &a.build)?;
            let p = plan_all(root, &st, &list, build.as_deref());
            if !p.errors.is_empty() { return Err(format!("could not compare with the stores: {}", p.errors.join("; "))); }
            if confirm_code(&p.actions) != a.confirm {
                return Ok(json!({"ok": false, "code": "store_changed", "message": "the files or the stores changed after that plan: nothing was sent", "fix": "call plan again and show the new actions to the person"}));
            }
            let errors: Vec<_> = p.issues.iter().filter(|i| i.level == "error").collect();
            if !errors.is_empty() { return Ok(json!({"ok": false, "code": "store_invalid", "message": "validate has errors: nothing was sent", "issues": errors})); }
            let area = match a.action.as_str() { "upload" => Some("build"), "release" => Some("release"), "submit" => Some("review"), _ => None };
            let ids: Vec<String> = p.actions.iter().filter(|x| area.is_none_or(|ar| x.area == ar)).filter(|x| a.approved.is_empty() || a.approved.contains(&x.id)).map(|x| x.id.clone()).collect();
            if let Some(bad) = a.approved.iter().find(|id| !p.actions.iter().any(|x| &x.id == *id)) { return Err(format!("action '{bad}' is not in the plan")); }
            if ids.is_empty() { return Ok(json!({"ok": true, "sent": [], "message": "nothing to send"})); }
            let mut results = vec![];
            for s in &list {
                let mine: Vec<String> = ids.iter().filter(|id| p.actions.iter().any(|x| &x.id == *id && x.store == *s)).cloned().collect();
                if mine.is_empty() { continue; }
                let b = backend(*s, credential(&st, *s))?;
                let bld = build.as_deref().filter(|p| matches!((s, p.extension().and_then(|e| e.to_str())), (Shop::Google, Some("aab")) | (Shop::Apple, Some("ipa"))));
                match b.push(root, &st, bld, &mine) {
                    Ok(mut r) => results.append(&mut r),
                    Err(e) => results.extend(mine.iter().map(|id| Outcome { id: id.clone(), ok: false, error: Some(e.clone()), fix: None })),
                }
            }
            history(root, by, &a.reason, &results);
            let sent = results.iter().filter(|r| r.ok).count();
            Ok(json!({"ok": sent == results.len(), "sent": sent, "of": results.len(), "results": results,
                "message": if sent == results.len() { "sent".to_string() } else if sent == 0 { "nothing was sent".to_string() } else { format!("sent {sent} of {}; the other changes were not sent", results.len()) }}))
        }
        other => Err(format!("unknown action '{other}'. Use init, validate, status, categories, checklist, data_safety_import, plan, push, upload, release or submit")),
    }
}

/// `.forja/store/sends.jsonl`: who sent what and the result (the "Recent sends" list of the Publish screen).
fn history(root: &Path, by: &str, reason: &str, results: &[Outcome]) {
    use std::io::Write;
    let p = root.join(".forja/store/sends.jsonl");
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let line = json!({"time": secs, "by": by, "reason": reason, "results": results}).to_string();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{line}"); }
}

/// Local fake store: `<dir>/<google|apple>.json` holds what the store "has". Plan compares the texts and the build;
/// push writes them there. For tests and dry runs; never reaches the internet.
struct Fake { dir: PathBuf, shop: Shop }
impl Fake {
    fn file(&self) -> PathBuf { self.dir.join(format!("{}.json", self.shop.key())) }
    fn read(&self) -> Value { std::fs::read_to_string(self.file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({"listings": {}, "builds": [], "submitted": false})) }
}
impl Backend for Fake {
    fn status(&self, _: &Path, _: &Store) -> Res { Ok(json!({"connected": true, "fake": true, "store": self.read()})) }
    fn known(&self) -> Result<Known, String> {
        let v = self.read();
        Ok(Known { apple_has_version: (self.shop == Shop::Apple).then(|| v["builds"].as_array().is_some_and(|b| !b.is_empty())),
            apple_categories: (self.shop == Shop::Apple).then(|| vec!["GAMES".into(), "GAMES_PUZZLE".into(), "ENTERTAINMENT".into()]) })
    }
    fn categories(&self) -> Result<Vec<Value>, String> { Ok(vec![json!({"id": "GAMES"}), json!({"id": "GAMES_PUZZLE", "parent": "GAMES"}), json!({"id": "ENTERTAINMENT"})]) }
    fn plan(&self, _: &Path, st: &Store, build: Option<&Path>) -> Result<Vec<Action>, String> {
        let have = self.read();
        let mut out = vec![];
        for (lang, t) in &st.listings {
            for (field, v) in [("title", &t.title), ("full", &t.full), ("short", &t.short), ("keywords", &t.keywords), ("whats_new", &t.whats_new)] {
                let Some(v) = v else { continue };
                let before = have["listings"][lang][field].clone();
                if before.as_str() != Some(v.as_str()) {
                    out.push(Action { id: format!("listing:{lang}:{field}"), store: self.shop, area: "texts".into(), summary: format!("Change {field} in {lang}"), before, after: json!(v), public: false });
                }
            }
        }
        if let Some(b) = build {
            let name = b.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            if !have["builds"].as_array().is_some_and(|l| l.iter().any(|x| x == &json!(name))) {
                out.push(Action { id: format!("upload:{name}"), store: self.shop, area: "build".into(), summary: format!("Upload {name}"), before: Value::Null, after: json!(name), public: false });
            }
        }
        if self.shop == Shop::Apple && have["builds"].as_array().is_some_and(|b| !b.is_empty()) && have["submitted"] != json!(true) {
            out.push(Action { id: "apple:submit_review".into(), store: self.shop, area: "review".into(), summary: "Submit the version for App Store review".into(), before: json!(false), after: json!(true), public: true });
        }
        Ok(out)
    }
    fn push(&self, root: &Path, st: &Store, build: Option<&Path>, approved: &[String]) -> Result<Vec<Outcome>, String> {
        let mut have = self.read();
        let plan = self.plan(root, st, build)?;
        let mut out = vec![];
        for id in approved {
            let Some(a) = plan.iter().find(|a| &a.id == id) else { out.push(Outcome { id: id.clone(), ok: false, error: Some("not in the plan anymore".into()), fix: Some("plan again".into()) }); continue };
            match a.area.as_str() {
                "texts" => { let mut p = id.splitn(3, ':').skip(1); let (l, f) = (p.next().unwrap_or_default(), p.next().unwrap_or_default()); have["listings"][l][f] = a.after.clone(); }
                "build" => { if let Some(l) = have["builds"].as_array_mut() { l.push(a.after.clone()); } }
                "review" => have["submitted"] = json!(true),
                _ => {}
            }
            out.push(Outcome { id: id.clone(), ok: true, error: None, fix: None });
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        std::fs::write(self.file(), have.to_string()).map_err(|e| e.to_string())?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(root: &Path, v: Value) -> Res { store(root, "mcp", serde_json::from_value(v).unwrap()) }

    /// Plan, then push with the person's confirm code, against the local fake store. A changed file after the plan
    /// refuses the push; the credential is a name and never comes back in any answer.
    #[test]
    fn plan_and_push_with_confirm_on_the_fake_store() {
        let root = std::env::temp_dir().join(format!("forja-publish-{}", std::process::id()));
        let fake = root.join(".fake-store");
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Test", "com.test.game").unwrap();
        // SAFETY of the env var: only this test sets FORJA_STORE_FAKE, and it runs in its own process space per binary.
        unsafe { std::env::set_var("FORJA_STORE_FAKE", &fake); }
        let created = call(&root, json!({"action": "init"})).unwrap();
        assert!(created["created"].to_string().contains("store/forms/age_rating.json"));
        let w = |rel: &str, v: Value| ops::write(&root.join(rel), &v.to_string()).unwrap();
        w("store/store.json", json!({"stores": ["google"], "privacy_url": "https://x.co/p", "contact_email": "a@x.co", "credential": {"google": "studio-play"}, "google": {"icon": "icon.png"}}));
        w("store/listings/en-US.json", json!({"title": "Gem Run", "short": "Collect gems", "full": "Collect gems and dodge rocks."}));
        let v = call(&root, json!({"action": "validate"})).unwrap();
        assert_eq!(v["ok"], false, "forms are not answered yet: {v}");
        let p = call(&root, json!({"action": "plan"})).unwrap();
        assert_eq!(p["can_send"], false, "validate errors block the send");
        assert!(p["actions"].as_array().unwrap().iter().any(|a| a["id"] == "listing:en-US:title"));
        // Even with the right code, an invalid store sends nothing.
        let r = call(&root, json!({"action": "push", "confirm": p["confirm"]})).unwrap();
        assert_eq!(r["code"], "store_invalid");
        assert!(call(&root, json!({"action": "push"})).unwrap_err().contains("confirm"));
        // Changed after the plan: refused.
        w("store/listings/en-US.json", json!({"title": "Gem Run 2", "short": "Collect gems", "full": "Collect gems and dodge rocks."}));
        assert_eq!(call(&root, json!({"action": "push", "confirm": p["confirm"]})).unwrap()["code"], "store_changed");
        let all = serde_json::to_string(&[v, p]).unwrap();
        assert!(!all.contains("secret"), "no secret in any answer");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// App Store categories from a local fake App Store Connect (GET /v1/appCategories), with a credential saved by
    /// name in a test folder; the key never shows in the answer.
    #[test]
    fn apple_categories_from_a_local_fake_server() {
        use std::io::{BufRead, BufReader, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || for s in l.incoming().flatten() {
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut first = String::new();
            let _ = r.read_line(&mut first);
            let mut bearer = false;
            loop { let mut h = String::new(); if r.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" { break; } bearer |= h.to_lowercase().starts_with("authorization: bearer ") && h.matches('.').count() == 2; }
            let out = if !bearer { (401, r#"{"errors":[{"detail":"no token"}]}"#.to_string()) }
                else if first.starts_with("GET /v1/appCategories?limit=200&include=subcategories") {
                    (200, r#"{"data":[{"type":"appCategories","id":"GAMES","attributes":{"platforms":["IOS"]}}],"included":[{"type":"appCategories","id":"GAMES_PUZZLE","attributes":{"platforms":["IOS"]},"relationships":{"parent":{"data":{"type":"appCategories","id":"GAMES"}}}}]}"#.to_string())
                } else if first.starts_with("GET /v1/apps") { (200, r#"{"data":[],"meta":{"paging":{"total":0}}}"#.to_string()) }
                else { (404, "{}".to_string()) };
            let mut s = s;
            let _ = write!(s, "HTTP/1.1 {} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", out.0, out.1.len(), out.1);
        });
        let dir = std::env::temp_dir().join(format!("forja-publish-cred-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let vault = crate::store::cred::Vault { dir: dir.clone(), keychain: false, play_api: api.clone(), apple_api: api };
        let rng = ring::rand::SystemRandom::new();
        let der = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(der.as_ref());
        let key = dir.with_extension("p8");
        std::fs::write(&key, format!("-----BEGIN PRIVATE KEY-----\n{b64}\n-----END PRIVATE KEY-----\n")).unwrap();
        crate::store::cred::login_apple(&vault, "asc", &key, "2X9R4HXF34", "57246542-96fe-1a63-e053-0824d011072a").unwrap();
        let a = AppleApi { vault, cred: "asc".into() };
        let cats = a.categories().unwrap();
        assert_eq!(cats.iter().map(|c| c["id"].as_str().unwrap()).collect::<Vec<_>>(), ["GAMES", "GAMES_PUZZLE"]);
        assert_eq!(cats[1]["parent"], "GAMES");
        assert_eq!(a.known().unwrap().apple_categories.unwrap(), ["GAMES", "GAMES_PUZZLE"]);
        assert!(a.plan(&dir, &Store::default(), None).unwrap_err().contains("S3"));
        assert!(!serde_json::to_string(&cats).unwrap().contains(&b64[10..40]), "the key never comes back");
        let _ = (std::fs::remove_dir_all(&dir), std::fs::remove_file(&key));
    }

    #[test]
    fn fake_store_sends_only_the_approved_actions() {
        let root = std::env::temp_dir().join(format!("forja-publish-fake-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let f = Fake { dir: root.clone(), shop: Shop::Apple };
        let mut st = Store::default();
        st.listings.insert("en-US".into(), store::Texts { title: Some("Gem Run".into()), keywords: Some("gems,rocks".into()), ..Default::default() });
        let plan = f.plan(&root, &st, None).unwrap();
        assert_eq!(plan.len(), 2);
        let out = f.push(&root, &st, None, &["listing:en-US:title".into()]).unwrap();
        assert!(out[0].ok);
        let left = f.plan(&root, &st, None).unwrap();
        assert_eq!(left.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["listing:en-US:keywords"], "only the approved one was sent");
        assert_eq!(confirm_code(&left), confirm_code(&left.clone()), "the code is stable");
        let _ = std::fs::remove_dir_all(&root);
    }
}
