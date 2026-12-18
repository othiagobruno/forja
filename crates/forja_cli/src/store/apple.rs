//! App Store Connect (S3): API REST com o JWT ES256 da chave .p8.
//! - `plan` so le: o app pelo bundle id, o build, a versao da App Store, os textos por idioma (versao e app info), os
//!   grupos do TestFlight e o estado da revisao. Devolve as acoes com id estavel, como na Play.
//! - `push` refaz o plano, recusa com `store_changed` se uma acao aprovada nao bate mais, e faz so as aprovadas, na
//!   ordem: build, versao, textos, capturas, formularios (classificacao etaria, dados da revisao, criptografia do
//!   build), TestFlight e envio para revisao. A Apple nao tem rascunho como o edit da Play: o
//!   que deu certo antes de um erro fica feito, e o resultado diz o que foi e o que nao foi.
//! - Envio do .ipa pela API de build uploads (App Store Connect API 4.1): POST /v1/buildUploads, POST
//!   /v1/buildUploadFiles (devolve as `uploadOperations`), cada pedaco para a URL dada e PATCH com `uploaded` e o
//!   SHA-256 do arquivo. O `assetType` "ASSET" e o `uti` "com.apple.ipa" nao estao na pagina da Apple: conferir na
//!   primeira chamada de verdade (que espera o usuario).
//!
//! O endereco da API vem do Vault (FORJA_ASC_API; servidor falso nos testes). Nenhum segredo aparece no resultado.
use super::{cred::{self, Vault}, http, signing};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}, time::Duration};

/// O que o projeto quer na App Store.
#[derive(Debug, Clone, Default)]
pub struct Want {
    pub bundle_id: String,
    /// Versao da App Store (CFBundleShortVersionString), como 1.2.3
    pub version: String,
    /// Numero do build (CFBundleVersion), como 1002003
    pub build: String,
    /// .ipa para enviar (None = so usa um build que ja esta no App Store Connect)
    pub ipa: Option<PathBuf>,
    /// Por idioma da loja (en-US, pt-BR...). None = nao mexe.
    pub locales: BTreeMap<String, Texts>,
    /// Grupos do TestFlight que recebem o build
    pub testflight: Vec<String>,
    /// Enviar a versao para a revisao da Apple
    pub submit: bool,
    /// Sem build na Apple e sem .ipa: pula TestFlight e revisao em vez de parar o plano (ferramenta `store`)
    pub optional: bool,
    /// Capturas por idioma e tela; cada conjunto troca inteiro quando muda
    pub shots: Vec<Shots>,
    /// Classificacao etaria com os nomes da Apple (ageRatingDeclarations). None = nao mexe
    pub age_rating: Option<serde_json::Map<String, Value>>,
    /// Dados para a revisao da Apple. None = nao mexe
    pub review: Option<Review>,
    /// O jogo usa criptografia nao isenta (exportacao), gravado no build. None = nao mexe
    pub non_exempt_encryption: Option<bool>,
}
/// Um conjunto de capturas: idioma, tipo de tela da Apple (APP_IPHONE_67...) e as imagens na ordem da loja.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shots { pub locale: String, pub display: String, pub files: Vec<PathBuf> }
/// Dados da revisao. A senha da conta de demonstracao fica numa credencial (forja store login password), so o nome aqui.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Review {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub notes: String,
    pub demo_required: bool,
    pub demo_name: String,
    pub demo_password_credential: String,
}
impl Review {
    /// Os campos como a Apple chama, sem a senha. Campo vazio nao vai (a Apple devolve null e o plano nunca fecharia).
    fn attrs(&self) -> serde_json::Map<String, Value> {
        let mut m = serde_json::Map::new();
        for (k, v) in [("contactFirstName", &self.first_name), ("contactLastName", &self.last_name), ("contactEmail", &self.email), ("contactPhone", &self.phone), ("notes", &self.notes)] {
            if !v.is_empty() { m.insert(k.into(), json!(v)); }
        }
        m.insert("demoAccountRequired".into(), json!(self.demo_required));
        if self.demo_required && !self.demo_name.is_empty() { m.insert("demoAccountName".into(), json!(self.demo_name)); }
        m
    }
}

/// MD5 (RFC 1321): a Apple confere as capturas pelo MD5 do arquivo inteiro (`sourceFileChecksum`), e o ring nao tem MD5.
pub(crate) fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21];
    let k: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32).collect();
    let mut h: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_le_bytes());
    for chunk in msg.chunks(64) {
        let m: Vec<u32> = chunk.chunks(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 { 0 => ((b & c) | (!b & d), i), 1 => ((d & b) | (!d & c), (5 * i + 1) % 16), 2 => (b ^ c ^ d, (3 * i + 5) % 16), _ => (c ^ (b | !d), (7 * i) % 16) };
            let t = d;
            d = c;
            c = b;
            b = b.wrapping_add(a.wrapping_add(f).wrapping_add(k[i]).wrapping_add(m[g]).rotate_left(S[i]));
            a = t;
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d]) { *x = x.wrapping_add(y); }
    }
    h.iter().flat_map(|x| x.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}
fn md5_file(p: &Path) -> Result<String, String> { fs::read(p).map(|d| md5_hex(&d)).map_err(|e| format!("{}: {e}", p.display())) }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Texts {
    pub name: Option<String>,
    pub subtitle: Option<String>,
    pub keywords: Option<String>,
    pub description: Option<String>,
    pub promo: Option<String>,
    pub whats_new: Option<String>,
}
/// Campo: (nome no id da acao, onde mora, nome na API, como a pessoa le).
const FIELDS: [(&str, bool, &str, &str); 6] = [("name", true, "name", "name"), ("subtitle", true, "subtitle", "subtitle"), ("keywords", false, "keywords", "keywords"),
    ("description", false, "description", "description"), ("promo", false, "promotionalText", "promotional text"), ("whats_new", false, "whatsNew", "what's new")];
fn field<'a>(t: &'a Texts, k: &str) -> Option<&'a String> {
    match k { "name" => t.name.as_ref(), "subtitle" => t.subtitle.as_ref(), "keywords" => t.keywords.as_ref(), "description" => t.description.as_ref(), "promo" => t.promo.as_ref(), _ => t.whats_new.as_ref() }
}

/// Versao, build e .ipa do forja.json (o .ipa sai do `forja build ios_release`).
pub fn want_from_project(root: &Path, testflight: Vec<String>, submit: bool) -> Result<Want, String> {
    let p = forja_core::ops::load_project(root)?;
    let code = forja_core::project::version_code(&p.version).ok_or_else(|| format!("invalid version '{}' in forja.json", p.version))?;
    let ipa = root.join(".forja/ios/Game.ipa");
    Ok(Want { bundle_id: p.bundle_id, version: p.version, build: code.to_string(), ipa: ipa.is_file().then_some(ipa), testflight, submit, ..Default::default() })
}

pub(super) struct Api { base: String, token: String }
impl Api {
    pub(super) fn new(v: &Vault, credential: &str) -> Result<Api, String> { Ok(Api { base: v.apple_api.trim_end_matches('/').into(), token: cred::apple_token(v, credential)? }) }
    pub(super) fn call(&self, method: &str, path: &str, body: Option<&Value>, what: &str) -> Result<Value, String> {
        let url = format!("{}{path}", self.base);
        let auth = format!("Bearer {}", self.token);
        let a = http::agent();
        let r = match (method, body) {
            ("GET", _) => a.get(&url).header("authorization", &auth).call(),
            ("DELETE", _) => a.delete(&url).header("authorization", &auth).call(),
            ("POST", b) => a.post(&url).header("authorization", &auth).header("content-type", "application/json").send(b.map(Value::to_string).unwrap_or_default().as_str()),
            (_, b) => a.patch(&url).header("authorization", &auth).header("content-type", "application/json").send(b.map(Value::to_string).unwrap_or_default().as_str()),
        };
        let (status, v) = http::read(r)?;
        if (200..300).contains(&status) { return Ok(v); }
        let d = v["errors"][0]["detail"].as_str().or(v["errors"][0]["title"].as_str()).unwrap_or("no reason given");
        Err(match status {
            401 => format!("could not {what}: App Store Connect refused the key (401). Run forja store check"),
            403 => format!("could not {what}: the key has no permission (403). It needs the App Manager role"),
            409 => format!("could not {what}: App Store Connect did not accept it (409): {d}"),
            _ => format!("could not {what}: App Store Connect answered {status}: {d}"),
        })
    }
    pub(super) fn get(&self, path: &str, what: &str) -> Result<Value, String> { self.call("GET", path, None, what) }
}
pub(super) fn enc(s: &str) -> String { s.chars().map(|c| if c.is_ascii_alphanumeric() || "-._~".contains(c) { c.to_string() } else { format!("%{:02X}", c as u32) }).collect() }
pub(super) fn rel(kind: &str, id: &str) -> Value { json!({"data": {"type": kind, "id": id}}) }

/// Conjunto de capturas na Apple: id e [(id da captura, MD5)].
type ShotSet = (String, Vec<(String, String)>);

/// O que a Apple tem agora.
#[derive(Default)]
struct Now {
    app: String,
    build: Option<String>,
    version: Option<(String, String)>,
    version_locs: BTreeMap<String, Value>,
    info: Option<String>,
    info_locs: BTreeMap<String, Value>,
    groups: BTreeMap<String, (String, bool, bool)>,
    in_review: bool,
    /// (idioma, tela) -> (id do conjunto, [(id da captura, MD5)])
    shots: BTreeMap<(String, String), ShotSet>,
    /// Classificacao etaria: id e atributos
    age: Option<(String, Value)>,
    /// Dados da revisao da versao: id e atributos (None = ainda nao criados)
    review: Option<(String, Value)>,
    /// usesNonExemptEncryption do build
    build_encryption: Value,
    /// Certificado e perfil para assinar o .ipa (lido so quando ainda falta o build)
    signing: Option<signing::State>,
}

fn read_now(a: &Api, w: &Want) -> Result<Now, String> {
    let mut n = Now::default();
    let apps = a.get(&format!("/v1/apps?filter[bundleId]={}&limit=1", enc(&w.bundle_id)), "find the app")?;
    n.app = apps["data"][0]["id"].as_str().ok_or_else(|| format!("{} is not in App Store Connect. Create the app there first (Apps > + > New App), with this bundle id", w.bundle_id))?.to_string();
    let b = a.get(&format!("/v1/builds?filter[app]={}&filter[version]={}&filter[preReleaseVersion.version]={}&limit=1", n.app, enc(&w.build), enc(&w.version)), "read the builds")?;
    n.build = b["data"][0]["id"].as_str().map(String::from);
    n.build_encryption = b["data"][0]["attributes"]["usesNonExemptEncryption"].clone();
    let v = a.get(&format!("/v1/apps/{}/appStoreVersions?filter[platform]=IOS&filter[versionString]={}&limit=1", n.app, enc(&w.version)), "read the App Store versions")?;
    if let Some(id) = v["data"][0]["id"].as_str() {
        let state = v["data"][0]["attributes"]["appStoreState"].as_str().unwrap_or("").to_string();
        n.in_review = matches!(state.as_str(), "WAITING_FOR_REVIEW" | "IN_REVIEW" | "PENDING_DEVELOPER_RELEASE" | "READY_FOR_SALE");
        for l in a.get(&format!("/v1/appStoreVersions/{id}/appStoreVersionLocalizations?limit=50"), "read the version texts")?["data"].as_array().into_iter().flatten() {
            if let Some(loc) = l["attributes"]["locale"].as_str() { n.version_locs.insert(loc.into(), l.clone()); }
        }
        if w.review.is_some() {
            let r = a.get(&format!("/v1/appStoreVersions/{id}/appStoreReviewDetail"), "read the review details")?;
            n.review = r["data"]["id"].as_str().map(|i| (i.to_string(), r["data"]["attributes"].clone()));
        }
        let mut seen = std::collections::BTreeSet::new();
        for s in &w.shots {
            let Some(lid) = n.version_locs.get(&s.locale).and_then(|l| l["id"].as_str()).map(String::from) else { continue };
            if !seen.insert(s.locale.clone()) { continue; }
            for set in a.get(&format!("/v1/appStoreVersionLocalizations/{lid}/appScreenshotSets?limit=50"), "read the screenshots")?["data"].as_array().into_iter().flatten() {
                let (Some(sid), Some(disp)) = (set["id"].as_str(), set["attributes"]["screenshotDisplayType"].as_str()) else { continue };
                let list = a.get(&format!("/v1/appScreenshotSets/{sid}/appScreenshots?limit=50"), "read the screenshots")?["data"].as_array().cloned().unwrap_or_default();
                let shots = list.iter().map(|x| (x["id"].as_str().unwrap_or("").to_string(), x["attributes"]["sourceFileChecksum"].as_str().unwrap_or("").to_string())).collect();
                n.shots.insert((s.locale.clone(), disp.to_string()), (sid.to_string(), shots));
            }
        }
        n.version = Some((id.to_string(), state));
    }
    if w.age_rating.is_some() || w.locales.values().any(|t| t.name.is_some() || t.subtitle.is_some()) {
        let infos = a.get(&format!("/v1/apps/{}/appInfos", n.app), "read the app info")?;
        // A editavel e a que ainda nao esta a venda; sem ela, a primeira.
        let list = infos["data"].as_array().cloned().unwrap_or_default();
        let pick = list.iter().find(|i| i["attributes"]["appStoreState"].as_str().is_some_and(|s| s != "READY_FOR_SALE")).or(list.first());
        if let Some(id) = pick.and_then(|i| i["id"].as_str()) {
            for l in a.get(&format!("/v1/appInfos/{id}/appInfoLocalizations?limit=50"), "read the app names")?["data"].as_array().into_iter().flatten() {
                if let Some(loc) = l["attributes"]["locale"].as_str() { n.info_locs.insert(loc.into(), l.clone()); }
            }
            if w.age_rating.is_some() {
                let r = a.get(&format!("/v1/appInfos/{id}/ageRatingDeclaration"), "read the age rating")?;
                n.age = r["data"]["id"].as_str().map(|i| (i.to_string(), r["data"]["attributes"].clone()));
            }
            n.info = Some(id.to_string());
        }
    }
    if !w.testflight.is_empty() {
        for g in a.get(&format!("/v1/apps/{}/betaGroups?limit=200", n.app), "read the TestFlight groups")?["data"].as_array().into_iter().flatten() {
            let (Some(id), Some(name)) = (g["id"].as_str(), g["attributes"]["name"].as_str()) else { continue };
            let has = match &n.build {
                Some(b) => a.get(&format!("/v1/betaGroups/{id}/builds?limit=200"), "read the TestFlight builds")?["data"].as_array().is_some_and(|l| l.iter().any(|x| x["id"] == b.as_str())),
                None => false,
            };
            n.groups.insert(name.into(), (id.into(), g["attributes"]["isInternalGroup"].as_bool().unwrap_or(false), has));
        }
    }
    Ok(n)
}

fn action(id: String, area: &str, public: bool, summary: String, before: Value, after: Value) -> Value {
    json!({"id": id, "store": "apple", "area": area, "public": public, "reaches_store": true, "summary": summary, "before": before, "after": after})
}

/// Antes e depois so dos campos que mudam.
fn changed(want: &serde_json::Map<String, Value>, have: &Value) -> (serde_json::Map<String, Value>, serde_json::Map<String, Value>) {
    let (mut b, mut a) = (serde_json::Map::new(), serde_json::Map::new());
    for (k, v) in want { if &have[k] != v { b.insert(k.clone(), have[k].clone()); a.insert(k.clone(), v.clone()); } }
    (b, a)
}

/// A senha da conta de demonstracao, so quando a revisao pede conta. Nunca vai para o resultado.
fn demo_password(v: &Vault, w: &Want) -> Result<Option<String>, String> {
    match &w.review {
        Some(r) if r.demo_required => {
            if r.demo_password_credential.is_empty() {
                return Err("review.json says the reviewer needs an account, but demo_account_password_credential is empty. Save the password with forja store login password --name <name> and put that name there".into());
            }
            cred::password(v, &r.demo_password_credential).map(Some)
        }
        _ => Ok(None),
    }
}

fn diff(w: &Want, n: &Now, demo_pw: Option<&str>) -> Result<Vec<Value>, String> {
    let mut out = n.signing.as_ref().map(|s| signing::actions(s, &w.bundle_id)).unwrap_or_default();
    if n.build.is_none() {
        match &w.ipa {
            Some(ipa) => {
                let bytes = fs::metadata(ipa).map_err(|e| format!("{}: {e}", ipa.display()))?.len();
                out.push(action("build:upload_ipa".into(), "build", false, format!("Upload the app {} ({:.1} MB), version {} build {}",
                    ipa.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), bytes as f64 / 1048576.0, w.version, w.build),
                    Value::Null, json!({"path": ipa, "bytes": bytes, "sha256": super::play::sha256(ipa)?})));
            }
            None if w.optional => return diff(&Want { testflight: vec![], submit: false, optional: false, ..w.clone() }, n, demo_pw),
            None if !w.testflight.is_empty() || w.submit => return Err(format!("build {} of version {} is not in App Store Connect yet: build the .ipa first (forja build ios_release)", w.build, w.version)),
            None => {}
        }
    }
    let editable = !n.in_review;
    if n.version.is_none() && (w.submit || !w.shots.is_empty() || w.review.is_some() || w.locales.values().any(|t| FIELDS.iter().any(|f| !f.1 && field(t, f.0).is_some()))) {
        out.push(action(format!("version:create:{}", w.version), "release", false, format!("Create version {} on the App Store", w.version), Value::Null, json!({"versionString": w.version, "platform": "IOS"})));
    }
    for (loc, t) in &w.locales {
        for (k, info, api, says) in FIELDS {
            let Some(want) = field(t, k) else { continue };
            let cur = if info { n.info_locs.get(loc) } else { n.version_locs.get(loc) };
            let have = cur.and_then(|c| c["attributes"][api].as_str()).unwrap_or("");
            if have == want { continue; }
            if !info && !editable { return Err(format!("version {} is already in review or on sale: its texts cannot change. Raise the version in forja.json", w.version)); }
            out.push(action(format!("texts:{loc}:{k}"), "texts", true, format!("Change the {says} in {loc}"), json!(have), json!(want)));
        }
    }
    let locked = |what: &str| format!("version {} is already in review or on sale: its {what} cannot change. Raise the version in forja.json", w.version);
    for s in &w.shots {
        let want = s.files.iter().map(|f| md5_file(f)).collect::<Result<Vec<_>, _>>()?;
        let have: Vec<&str> = n.shots.get(&(s.locale.clone(), s.display.clone())).map(|h| h.1.iter().map(|x| x.1.as_str()).collect()).unwrap_or_default();
        if have == want.iter().map(String::as_str).collect::<Vec<_>>() { continue; }
        if !editable { return Err(locked("screenshots")); }
        let names: Vec<String> = s.files.iter().map(|f| f.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()).collect();
        out.push(action(format!("screenshots:{}:{}", s.locale, s.display), "screenshots", true,
            format!("Replace the {} screenshots in {}: {} now, {} new", s.display, s.locale, have.len(), want.len()), json!(have.len()), json!(names)));
    }
    if let (Some(want), Some((_, have))) = (&w.age_rating, &n.age) {
        let (b, a) = changed(want, have);
        if !a.is_empty() { out.push(action("forms:age_rating".into(), "forms", false, format!("Change {} age rating answers", a.len()), Value::Object(b), Value::Object(a))); }
    }
    if let Some(r) = &w.review {
        let have = n.review.as_ref().map(|x| x.1.clone()).unwrap_or(Value::Null);
        let (mut b, mut a) = changed(&r.attrs(), &have);
        // A senha nunca aparece: so se ela muda.
        if let Some(pw) = demo_pw && have["demoAccountPassword"].as_str() != Some(pw) {
            b.insert("demoAccountPassword".into(), json!(if have["demoAccountPassword"].is_string() { "(hidden)" } else { "" }));
            a.insert("demoAccountPassword".into(), json!(format!("(from credential {})", r.demo_password_credential)));
        }
        if !a.is_empty() {
            if !editable { return Err(locked("review details")); }
            out.push(action("forms:review".into(), "forms", false, "Set the contact and sign-in details for App Review".into(), Value::Object(b), Value::Object(a)));
        }
    }
    if let (Some(want), Some(_)) = (w.non_exempt_encryption, &n.build) && n.build_encryption.as_bool() != Some(want) {
        out.push(action("forms:export_compliance".into(), "forms", false, format!("Tell Apple that build {} {}", w.build, if want { "uses encryption that is not exempt" } else { "uses no encryption that needs export papers" }),
            n.build_encryption.clone(), json!(want)));
    }
    for g in &w.testflight {
        let Some((_, internal, has)) = n.groups.get(g) else { return Err(format!("there is no TestFlight group named '{g}' in App Store Connect. Create it there, or use one of: {}", n.groups.keys().cloned().collect::<Vec<_>>().join(", "))) };
        if !has { out.push(action(format!("testflight:{g}"), "release", !internal, format!("Give build {} to the TestFlight group '{g}'{}", w.build, if *internal { "" } else { " (external testers; Apple reviews the first build)" }), Value::Null, json!({"group": g}))); }
    }
    if w.submit && !n.in_review {
        out.push(action("review:submit".into(), "review", true, format!("Send version {} (build {}) to App Review", w.version, w.build), Value::Null, json!({"version": w.version, "build": w.build})));
    }
    Ok(out)
}

/// Sem build na Apple e sem .ipa, le tambem o que falta para assinar o .ipa. Se a chave nao pode ler certificados
/// (403), o resto do plano segue sem as acoes de assinatura.
fn read_signing(a: &Api, v: &Vault, credential: &str, w: &Want, n: &mut Now) {
    if n.build.is_none() && w.ipa.is_none() { n.signing = signing::read(a, v, credential, &w.bundle_id).ok(); }
}

/// Diferenca exata entre o projeto e o App Store Connect, so lendo.
pub fn plan(v: &Vault, credential: &str, w: &Want) -> Result<Value, String> {
    let a = Api::new(v, credential)?;
    let pw = demo_password(v, w)?;
    let mut n = read_now(&a, w)?;
    read_signing(&a, v, credential, w, &mut n);
    let actions = diff(w, &n, pw.as_deref())?;
    Ok(json!({"ok": true, "store": "apple", "bundle_id": w.bundle_id, "actions": actions,
        "next": if actions.is_empty() { "App Store Connect already matches the project." } else { "Nothing was sent. Ask the person to approve each action, then push only the approved ids." }}))
}

/// Manda o arquivo em pedacos para as URLs que a Apple deu (`uploadOperations`), ja assinadas: sem o JWT.
fn send_parts(ops: &Value, path: &Path) -> Result<(), String> {
    let mut f = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    for op in ops.as_array().into_iter().flatten() {
        let (Some(url), Some(off), Some(len)) = (op["url"].as_str(), op["offset"].as_u64(), op["length"].as_u64()) else { return Err("App Store Connect sent an upload step without url, offset or length".into()) };
        f.seek(SeekFrom::Start(off)).map_err(|e| e.to_string())?;
        let mut part = vec![0u8; len as usize];
        f.read_exact(&mut part).map_err(|e| e.to_string())?;
        let mut req = match op["method"].as_str().unwrap_or("PUT") { "POST" => http::agent().post(url), _ => http::agent().put(url) }.config().timeout_global(Some(Duration::from_secs(1800))).build();
        for h in op["requestHeaders"].as_array().into_iter().flatten() { if let (Some(k), Some(v)) = (h["name"].as_str(), h["value"].as_str()) { req = req.header(k, v); } }
        let (status, _) = http::read(req.send(&part[..]))?;
        if !(200..300).contains(&status) { return Err(format!("a part of {} was refused ({status}); run push again", path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default())); }
    }
    Ok(())
}

/// Envia o .ipa pela API de build uploads: reserva, pedacos e confirmacao com o SHA-256.
fn upload_ipa(a: &Api, app: &str, w: &Want, ipa: &Path) -> Result<(), String> {
    let up = a.call("POST", "/v1/buildUploads", Some(&json!({"data": {"type": "buildUploads", "attributes": {"cfBundleShortVersionString": w.version, "cfBundleVersion": w.build, "platform": "IOS"},
        "relationships": {"app": rel("apps", app)}}})), "start the build upload")?;
    let up_id = up["data"]["id"].as_str().ok_or("App Store Connect did not return the upload id")?;
    let size = fs::metadata(ipa).map_err(|e| e.to_string())?.len();
    let name = ipa.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| "Game.ipa".into());
    let file = a.call("POST", "/v1/buildUploadFiles", Some(&json!({"data": {"type": "buildUploadFiles", "attributes": {"assetType": "ASSET", "fileName": name, "fileSize": size, "uti": "com.apple.ipa"},
        "relationships": {"buildUpload": rel("buildUploads", up_id)}}})), "reserve the build file")?;
    let file_id = file["data"]["id"].as_str().ok_or("App Store Connect did not return the file id")?;
    send_parts(&file["data"]["attributes"]["uploadOperations"], ipa)?;
    a.call("PATCH", &format!("/v1/buildUploadFiles/{file_id}"), Some(&json!({"data": {"type": "buildUploadFiles", "id": file_id,
        "attributes": {"uploaded": true, "sourceFileChecksums": {"file": {"algorithm": "SHA_256", "hash": super::play::sha256(ipa)?}}}}})), "finish the build upload")?;
    Ok(())
}

/// Faz so as acoes aprovadas, na ordem. Recusa (store_changed) se alguma aprovada nao bate mais com a loja.
pub fn push(v: &Vault, credential: &str, w: &Want, approved: &[String]) -> Result<Value, String> {
    if approved.is_empty() { return Ok(json!({"ok": true, "store": "apple", "results": [], "next": "Nothing approved, nothing sent."})); }
    let a = Api::new(v, credential)?;
    let mut n = read_now(&a, w)?;
    read_signing(&a, v, credential, w, &mut n);
    let demo_pw = demo_password(v, w)?;
    let actions = diff(w, &n, demo_pw.as_deref())?;
    let by_id: BTreeMap<String, Value> = actions.iter().map(|x| (x["id"].as_str().unwrap_or("").to_string(), x.clone())).collect();
    let stale: Vec<&String> = approved.iter().filter(|id| !by_id.contains_key(id.as_str())).collect();
    if !stale.is_empty() {
        return Ok(json!({"ok": false, "store": "apple", "code": "store_changed", "stale": stale,
            "error": "App Store Connect changed after the plan (or the action was already done). Nothing was sent.", "fix": "Run plan again and ask for approval again."}));
    }
    let order = |id: &str| ["signing:certificate", "signing:profile", "build:", "version:", "texts:", "screenshots:", "forms:", "testflight:", "review:"].iter().position(|p| id.starts_with(p)).unwrap_or(9);
    let mut todo: Vec<&String> = approved.iter().collect();
    todo.sort_by_key(|id| order(id));
    let mut results = Vec::new();
    let mut failed = false;
    for id in todo {
        if failed { results.push(json!({"id": id, "ok": false, "error": "not sent: an earlier step failed"})); continue; }
        let r = (|| -> Result<(), String> {
            if id == "signing:certificate" {
                signing::create_certificate(&a, v, credential, n.signing.get_or_insert_default())
            } else if id == "signing:profile" {
                signing::create_profile(&a, v, &w.bundle_id, n.signing.get_or_insert_default())
            } else if id == "build:upload_ipa" {
                upload_ipa(&a, &n.app, w, w.ipa.as_deref().ok_or("no .ipa")?)
            } else if id.starts_with("version:create:") {
                let r = a.call("POST", "/v1/appStoreVersions", Some(&json!({"data": {"type": "appStoreVersions", "attributes": {"platform": "IOS", "versionString": w.version},
                    "relationships": {"app": rel("apps", &n.app)}}})), "create the App Store version")?;
                n.version = Some((r["data"]["id"].as_str().unwrap_or("").to_string(), "PREPARE_FOR_SUBMISSION".into()));
                Ok(())
            } else if let Some(rest) = id.strip_prefix("texts:") {
                let (loc, k) = rest.rsplit_once(':').ok_or("bad action id")?;
                let (_, info, api, _) = FIELDS.iter().find(|f| f.0 == k).copied().ok_or("bad action id")?;
                let val = &by_id[id.as_str()]["after"];
                let (kind, locs, parent, parent_kind) = if info { ("appInfoLocalizations", &mut n.info_locs, n.info.clone(), "appInfo") }
                    else { ("appStoreVersionLocalizations", &mut n.version_locs, n.version.as_ref().map(|x| x.0.clone()), "appStoreVersion") };
                match locs.get(loc).and_then(|l| l["id"].as_str()).map(String::from) {
                    Some(lid) => { a.call("PATCH", &format!("/v1/{kind}/{lid}"), Some(&json!({"data": {"type": kind, "id": lid, "attributes": {api: val}}})), "change a text")?; }
                    None => {
                        let p = parent.ok_or("the App Store version does not exist yet: approve version:create too")?;
                        let r = a.call("POST", &format!("/v1/{kind}"), Some(&json!({"data": {"type": kind, "attributes": {"locale": loc, api: val},
                            "relationships": {parent_kind: rel(if info { "appInfos" } else { "appStoreVersions" }, &p)}}})), "add a language")?;
                        locs.insert(loc.into(), r["data"].clone());
                    }
                }
                Ok(())
            } else if let Some(rest) = id.strip_prefix("screenshots:") {
                let (loc, disp) = rest.split_once(':').ok_or("bad action id")?;
                let s = w.shots.iter().find(|s| s.locale == loc && s.display == disp).ok_or("bad action id")?;
                let lid = match n.version_locs.get(loc).and_then(|l| l["id"].as_str()).map(String::from) {
                    Some(l) => l,
                    None => {
                        let vid = n.version.as_ref().map(|x| x.0.clone()).ok_or("the App Store version does not exist yet: approve version:create too")?;
                        let r = a.call("POST", "/v1/appStoreVersionLocalizations", Some(&json!({"data": {"type": "appStoreVersionLocalizations", "attributes": {"locale": loc},
                            "relationships": {"appStoreVersion": rel("appStoreVersions", &vid)}}})), "add a language")?;
                        n.version_locs.insert(loc.into(), r["data"].clone());
                        r["data"]["id"].as_str().ok_or("App Store Connect did not return the language id")?.to_string()
                    }
                };
                let key = (loc.to_string(), disp.to_string());
                // O conjunto troca inteiro: as antigas saem e as novas entram na ordem da pasta.
                let sid = match n.shots.get(&key) {
                    Some((sid, old)) => {
                        for (shot, _) in old { a.call("DELETE", &format!("/v1/appScreenshots/{shot}"), None, "remove an old screenshot")?; }
                        sid.clone()
                    }
                    None => a.call("POST", "/v1/appScreenshotSets", Some(&json!({"data": {"type": "appScreenshotSets", "attributes": {"screenshotDisplayType": disp},
                        "relationships": {"appStoreVersionLocalization": rel("appStoreVersionLocalizations", &lid)}}})), "add a screenshot set")?["data"]["id"].as_str()
                        .ok_or("App Store Connect did not return the screenshot set id")?.to_string(),
                };
                n.shots.insert(key.clone(), (sid.clone(), vec![]));
                for f in &s.files {
                    let size = fs::metadata(f).map_err(|e| format!("{}: {e}", f.display()))?.len();
                    let name = f.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                    let r = a.call("POST", "/v1/appScreenshots", Some(&json!({"data": {"type": "appScreenshots", "attributes": {"fileName": name, "fileSize": size},
                        "relationships": {"appScreenshotSet": rel("appScreenshotSets", &sid)}}})), "reserve a screenshot")?;
                    let shot = r["data"]["id"].as_str().ok_or("App Store Connect did not return the screenshot id")?.to_string();
                    send_parts(&r["data"]["attributes"]["uploadOperations"], f)?;
                    let sum = md5_file(f)?;
                    a.call("PATCH", &format!("/v1/appScreenshots/{shot}"), Some(&json!({"data": {"type": "appScreenshots", "id": shot, "attributes": {"uploaded": true, "sourceFileChecksum": sum}}})), "finish a screenshot")?;
                    if let Some(x) = n.shots.get_mut(&key) { x.1.push((shot, sum)); }
                }
                Ok(())
            } else if id == "forms:age_rating" {
                let aid = n.age.as_ref().map(|x| x.0.clone()).ok_or("App Store Connect has no age rating for this app")?;
                a.call("PATCH", &format!("/v1/ageRatingDeclarations/{aid}"), Some(&json!({"data": {"type": "ageRatingDeclarations", "id": aid, "attributes": w.age_rating}})), "change the age rating").map(|_| ())
            } else if id == "forms:review" {
                let r = w.review.as_ref().ok_or("bad action id")?;
                let mut attrs = r.attrs();
                if let Some(pw) = &demo_pw { attrs.insert("demoAccountPassword".into(), json!(pw)); }
                match n.review.clone() {
                    Some((rid, _)) => a.call("PATCH", &format!("/v1/appStoreReviewDetails/{rid}"), Some(&json!({"data": {"type": "appStoreReviewDetails", "id": rid, "attributes": attrs}})), "change the review details").map(|_| ()),
                    None => {
                        let vid = n.version.as_ref().map(|x| x.0.clone()).ok_or("the App Store version does not exist yet: approve version:create too")?;
                        a.call("POST", "/v1/appStoreReviewDetails", Some(&json!({"data": {"type": "appStoreReviewDetails", "attributes": attrs,
                            "relationships": {"appStoreVersion": rel("appStoreVersions", &vid)}}})), "add the review details").map(|_| ())
                    }
                }
            } else if id == "forms:export_compliance" {
                let b = n.build.clone().ok_or("Apple is still processing the build; run push again in a few minutes")?;
                a.call("PATCH", &format!("/v1/builds/{b}"), Some(&json!({"data": {"type": "builds", "id": b, "attributes": {"usesNonExemptEncryption": w.non_exempt_encryption}}})), "answer the encryption question").map(|_| ())
            } else if let Some(g) = id.strip_prefix("testflight:") {
                let b = n.build.clone().ok_or("Apple is still processing the build; run push again in a few minutes")?;
                let gid = n.groups.get(g).map(|x| x.0.clone()).ok_or("group not found")?;
                a.call("POST", &format!("/v1/betaGroups/{gid}/relationships/builds"), Some(&json!({"data": [{"type": "builds", "id": b}]})), "add the build to the TestFlight group").map(|_| ())
            } else if id == "review:submit" {
                let b = n.build.clone().ok_or("Apple is still processing the build; run push again in a few minutes")?;
                let vid = n.version.as_ref().map(|x| x.0.clone()).ok_or("the App Store version does not exist yet: approve version:create too")?;
                a.call("PATCH", &format!("/v1/appStoreVersions/{vid}/relationships/build"), Some(&json!({"data": {"type": "builds", "id": b}})), "choose the build for the version")?;
                let s = a.call("POST", "/v1/reviewSubmissions", Some(&json!({"data": {"type": "reviewSubmissions", "attributes": {"platform": "IOS"}, "relationships": {"app": rel("apps", &n.app)}}})), "start the review submission")?;
                let sid = s["data"]["id"].as_str().ok_or("App Store Connect did not return the submission id")?.to_string();
                a.call("POST", "/v1/reviewSubmissionItems", Some(&json!({"data": {"type": "reviewSubmissionItems", "relationships": {"reviewSubmission": rel("reviewSubmissions", &sid), "appStoreVersion": rel("appStoreVersions", &vid)}}})), "add the version to the submission")?;
                a.call("PATCH", &format!("/v1/reviewSubmissions/{sid}"), Some(&json!({"data": {"type": "reviewSubmissions", "id": sid, "attributes": {"submitted": true}}})), "send it to App Review").map(|_| ())
            } else { Err("unknown action".into()) }
        })();
        match r { Ok(()) => results.push(json!({"id": id, "ok": true})), Err(e) => { failed = true; results.push(json!({"id": id, "ok": false, "error": e, "fix": "Run plan again: what was done stays done, and the plan shows what is left."})); } }
    }
    Ok(json!({"ok": !failed, "store": "apple", "results": results,
        "next": if failed { "Some steps were not sent. App Store Connect keeps what was done before the error." } else { "Sent to App Store Connect. A new build takes some minutes to process before TestFlight and review." }}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{cred::tests::vault, fake};
    use std::sync::{Arc, Mutex};

    /// App Store Connect falso, com o minimo para o plano e o envio.
    #[derive(Default)]
    struct Asc { builds: Vec<(String, String)>, versions: Vec<(String, String, String)>, vlocs: BTreeMap<String, Value>, ilocs: BTreeMap<String, Value>, group_builds: Vec<String>, uploaded: Vec<u8>, committed: Option<Value>, submitted: bool, n: u32,
        /// conjunto -> (idioma da versao, tela); capturas: (id, conjunto, MD5)
        sets: BTreeMap<String, (String, String)>, shots: Vec<(String, String, String)>, age: Value, review: Option<Value>, encryption: Value, deleted: u32,
        certs: Vec<Value>, csr: String, profile_body: Option<Value> }
    fn fake_asc(s: Arc<Mutex<Asc>>) -> String {
        let me: Arc<Mutex<String>> = Default::default();
        let base = fake::serve({ let me = me.clone(); move |r| {
            let mut st = s.lock().unwrap();
            // Os pedacos do .ipa vao para URLs ja assinadas pela Apple: sem o JWT.
            if r.method == "PUT" && r.path.starts_with("/part/") { st.uploaded.extend_from_slice(&r.body); return (200, "{}".into()); }
            if r.bearer().is_none_or(|t| t.split('.').count() != 3) { return (401, r#"{"errors":[{"detail":"no"}]}"#.into()); }
            st.n += 1;
            let id = format!("id{}", st.n);
            let (path, q) = r.path.split_once('?').unwrap_or((&r.path, ""));
            let body = r.json();
            let list = |v: Vec<Value>| (200u16, json!({"data": v}).to_string());
            match (r.method.as_str(), path) {
                ("GET", "/v1/apps") => if q.contains("com.test.game") { list(vec![json!({"id": "app1"})]) } else { list(vec![]) },
                ("GET", "/v1/builds") => list(st.builds.iter().filter(|(_, v)| q.contains(&format!("filter[version]={v}"))).map(|(i, _)| json!({"id": i, "attributes": {"usesNonExemptEncryption": st.encryption}})).collect()),
                ("PATCH", "/v1/builds/b1") => { st.encryption = body["data"]["attributes"]["usesNonExemptEncryption"].clone(); (200, "{}".into()) }
                ("GET", p) if p.ends_with("/appScreenshotSets") => {
                    let lid = p.split('/').nth(3).unwrap().to_string();
                    list(st.sets.iter().filter(|(_, (l, _))| *l == lid).map(|(i, (_, d))| json!({"id": i, "attributes": {"screenshotDisplayType": d}})).collect())
                }
                ("GET", p) if p.ends_with("/appScreenshots") => {
                    let sid = p.split('/').nth(3).unwrap().to_string();
                    list(st.shots.iter().filter(|(_, s, _)| *s == sid).map(|(i, _, m)| json!({"id": i, "attributes": {"sourceFileChecksum": m}})).collect())
                }
                ("POST", "/v1/appScreenshotSets") => {
                    let d = &body["data"];
                    st.sets.insert(id.clone(), (d["relationships"]["appStoreVersionLocalization"]["data"]["id"].as_str().unwrap().into(), d["attributes"]["screenshotDisplayType"].as_str().unwrap().into()));
                    (201, json!({"data": {"id": id}}).to_string())
                }
                ("POST", "/v1/appScreenshots") => {
                    let sid = body["data"]["relationships"]["appScreenshotSet"]["data"]["id"].as_str().unwrap().to_string();
                    let size = body["data"]["attributes"]["fileSize"].as_u64().unwrap();
                    st.shots.push((id.clone(), sid, String::new()));
                    let base = me.lock().unwrap().clone();
                    (201, json!({"data": {"id": id, "attributes": {"uploadOperations": [{"method": "PUT", "url": format!("{base}/part/{id}"), "offset": 0, "length": size, "requestHeaders": []}]}}}).to_string())
                }
                ("PATCH", p) if p.starts_with("/v1/appScreenshots/") => {
                    let sid = p.rsplit('/').next().unwrap();
                    let sum = body["data"]["attributes"]["sourceFileChecksum"].as_str().unwrap().to_string();
                    for s in st.shots.iter_mut() { if s.0 == sid { s.2 = sum.clone(); } }
                    (200, "{}".into())
                }
                ("DELETE", p) if p.starts_with("/v1/appScreenshots/") => { let sid = p.rsplit('/').next().unwrap().to_string(); st.shots.retain(|s| s.0 != sid); st.deleted += 1; (204, String::new()) }
                ("GET", "/v1/certificates") => list(st.certs.iter().filter(|c| q.contains(&format!("filter[serialNumber]={}", c["attributes"]["serialNumber"].as_str().unwrap()))).cloned().collect()),
                ("POST", "/v1/certificates") => {
                    use base64::Engine;
                    st.csr = body["data"]["attributes"]["csrContent"].as_str().unwrap_or("").to_string();
                    let c = json!({"id": "cert1", "attributes": {"serialNumber": "5A1B", "expirationDate": "2099-01-01T00:00:00.000+00:00",
                        "certificateContent": base64::engine::general_purpose::STANDARD.encode(b"fake-der")}});
                    st.certs.push(c.clone());
                    (201, json!({"data": c}).to_string())
                }
                ("GET", "/v1/bundleIds") => list(vec![json!({"id": "bid0", "attributes": {"identifier": "com.test.game.extra"}}), json!({"id": "bid1", "attributes": {"identifier": "com.test.game"}})]),
                ("POST", "/v1/profiles") => {
                    use base64::Engine;
                    st.profile_body = Some(body.clone());
                    (201, json!({"data": {"id": "prof1", "attributes": {"profileState": "ACTIVE", "profileContent": base64::engine::general_purpose::STANDARD.encode(b"profile-bytes")}}}).to_string())
                }
                ("GET", "/v1/profiles/prof1") => (200, json!({"data": {"id": "prof1", "attributes": {"profileState": "ACTIVE"}}}).to_string()),
                ("GET", "/v1/appInfos/info1/ageRatingDeclaration") => (200, json!({"data": {"id": "age1", "attributes": st.age}}).to_string()),
                ("PATCH", "/v1/ageRatingDeclarations/age1") => { for (k, v) in body["data"]["attributes"].as_object().unwrap() { st.age[k] = v.clone(); } (200, "{}".into()) }
                ("GET", p) if p.ends_with("/appStoreReviewDetail") => (200, json!({"data": st.review}).to_string()),
                ("POST", "/v1/appStoreReviewDetails") => { st.review = Some(json!({"id": "rev1", "attributes": body["data"]["attributes"]})); (201, json!({"data": {"id": "rev1"}}).to_string()) }
                ("PATCH", "/v1/appStoreReviewDetails/rev1") => {
                    let r = st.review.as_mut().unwrap();
                    for (k, v) in body["data"]["attributes"].as_object().unwrap() { r["attributes"][k] = v.clone(); }
                    (200, "{}".into())
                }
                ("GET", "/v1/apps/app1/appStoreVersions") => list(st.versions.iter().map(|(i, v, s)| json!({"id": i, "attributes": {"versionString": v, "appStoreState": s}})).collect()),
                ("POST", "/v1/appStoreVersions") => { st.versions.push((id.clone(), body["data"]["attributes"]["versionString"].as_str().unwrap().into(), "PREPARE_FOR_SUBMISSION".into())); (201, json!({"data": {"id": id}}).to_string()) }
                ("GET", p) if p.ends_with("/appStoreVersionLocalizations") => list(st.vlocs.values().cloned().collect()),
                ("GET", "/v1/apps/app1/appInfos") => list(vec![json!({"id": "info1", "attributes": {"appStoreState": "PREPARE_FOR_SUBMISSION"}})]),
                ("GET", "/v1/appInfos/info1/appInfoLocalizations") => list(st.ilocs.values().cloned().collect()),
                ("POST", "/v1/appStoreVersionLocalizations") | ("POST", "/v1/appInfoLocalizations") => {
                    let a = &body["data"]["attributes"];
                    let v = json!({"id": id, "attributes": a});
                    let loc = a["locale"].as_str().unwrap().to_string();
                    if path.contains("Version") { st.vlocs.insert(loc, v.clone()); } else { st.ilocs.insert(loc, v.clone()); }
                    (201, json!({"data": v}).to_string())
                }
                ("PATCH", p) if p.starts_with("/v1/appStoreVersionLocalizations/") || p.starts_with("/v1/appInfoLocalizations/") => {
                    let lid = p.rsplit('/').next().unwrap().to_string();
                    let m = if p.contains("Version") { &mut st.vlocs } else { &mut st.ilocs };
                    for l in m.values_mut() { if l["id"] == lid.as_str() { for (k, v) in body["data"]["attributes"].as_object().unwrap() { l["attributes"][k] = v.clone(); } } }
                    (200, "{}".into())
                }
                ("GET", "/v1/apps/app1/betaGroups") => list(vec![json!({"id": "g1", "attributes": {"name": "Friends", "isInternalGroup": true}}), json!({"id": "g2", "attributes": {"name": "Public", "isInternalGroup": false}})]),
                ("GET", "/v1/betaGroups/g1/builds") | ("GET", "/v1/betaGroups/g2/builds") => list(st.group_builds.iter().map(|b| json!({"id": b})).collect()),
                ("POST", "/v1/betaGroups/g1/relationships/builds") => { st.group_builds.push(body["data"][0]["id"].as_str().unwrap().into()); (204, String::new()) }
                ("POST", "/v1/buildUploads") => (201, json!({"data": {"id": "up1"}}).to_string()),
                ("POST", "/v1/buildUploadFiles") => {
                    let size = body["data"]["attributes"]["fileSize"].as_u64().unwrap();
                    let half = size / 2;
                    let base = me.lock().unwrap().clone();
                    (201, json!({"data": {"id": "f1", "attributes": {"uploadOperations": [
                        {"method": "PUT", "url": format!("{base}/part/1"), "offset": 0, "length": half, "requestHeaders": [{"name": "content-type", "value": "application/octet-stream"}]},
                        {"method": "PUT", "url": format!("{base}/part/2"), "offset": half, "length": size - half, "requestHeaders": []}]}}}).to_string())
                }
                ("PATCH", "/v1/buildUploadFiles/f1") => { st.committed = Some(body); st.builds.push(("b1".into(), "1002003".into())); (200, "{}".into()) }
                ("PATCH", p) if p.ends_with("/relationships/build") => (204, String::new()),
                ("POST", "/v1/reviewSubmissions") => (201, json!({"data": {"id": "rs1"}}).to_string()),
                ("POST", "/v1/reviewSubmissionItems") => (201, json!({"data": {"id": "rsi1"}}).to_string()),
                ("PATCH", "/v1/reviewSubmissions/rs1") => { st.submitted = body["data"]["attributes"]["submitted"] == true; for v in st.versions.iter_mut() { v.2 = "WAITING_FOR_REVIEW".into(); } (200, "{}".into()) }
                _ => (404, json!({"errors": [{"detail": format!("fake: {} {path}", r.method)}]}).to_string()),
            }
        }});
        *me.lock().unwrap() = base.clone();
        base
    }

    fn setup(tag: &str) -> (Vault, Arc<Mutex<Asc>>, PathBuf) {
        let s: Arc<Mutex<Asc>> = Default::default();
        let api = fake_asc(s.clone());
        let v = vault(tag, &api);
        let rng = ring::rand::SystemRandom::new();
        let der = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        use base64::Engine;
        let f = v.dir.with_extension("p8");
        fs::write(&f, format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64::engine::general_purpose::STANDARD.encode(der.as_ref()))).unwrap();
        assert_eq!(cred::login_apple(&v, "apple", &f, "2X9R4HXF34", "57246542-96fe-1a63-e053-0824d011072a").unwrap()["ok"], true);
        let _ = fs::remove_file(&f);
        let d = v.dir.with_extension("files");
        fs::create_dir_all(&d).unwrap();
        (v, s, d)
    }

    /// Plano so lendo; push so do aprovado; envio do .ipa em pedacos com o SHA-256; TestFlight e revisao depois do build.
    #[test]
    fn plan_upload_texts_testflight_and_review() {
        let (v, s, d) = setup("asc");
        let ipa = d.join("Game.ipa");
        fs::write(&ipa, vec![9u8; 1001]).unwrap();
        let w = Want { bundle_id: "com.test.game".into(), version: "1.0.3".into(), build: "1002003".into(), ipa: Some(ipa.clone()),
            locales: [("pt-BR".to_string(), Texts { name: Some("Meu Jogo".into()), keywords: Some("corrida,carro".into()), ..Default::default() })].into(),
            testflight: vec!["Friends".into()], ..Default::default() };
        // Sem build ainda, TestFlight pede o build: o plano mostra o envio e o TestFlight.
        let p = plan(&v, "apple", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["build:upload_ipa", "version:create:1.0.3", "texts:pt-BR:name", "texts:pt-BR:keywords", "testflight:Friends"]);
        assert_eq!(p["actions"][4]["public"], false, "grupo interno nao e publico");
        assert!(s.lock().unwrap().versions.is_empty(), "plan nao muda nada");
        let r = push(&v, "apple", &w, &["build:upload_ipa", "version:create:1.0.3", "texts:pt-BR:keywords"].map(String::from)).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        {
            let st = s.lock().unwrap();
            let sum = &st.committed.as_ref().unwrap()["data"]["attributes"]["sourceFileChecksums"]["file"];
            assert_eq!(sum["algorithm"], "SHA_256");
            assert_eq!(sum["hash"].as_str().unwrap(), super::super::play::sha256(&ipa).unwrap());
            assert_eq!(st.uploaded, fs::read(&ipa).unwrap(), "os dois pedacos, na ordem, sao o .ipa inteiro");
            assert_eq!(st.vlocs["pt-BR"]["attributes"]["keywords"], "corrida,carro");
            assert!(st.ilocs.is_empty(), "o nome nao foi aprovado");
        }
        let p = plan(&v, "apple", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["texts:pt-BR:name", "testflight:Friends"]);
        assert_eq!(push(&v, "apple", &w, &["build:upload_ipa".to_string()]).unwrap()["code"], "store_changed");
        let w2 = Want { submit: true, ..w.clone() };
        let r = push(&v, "apple", &w2, &["texts:pt-BR:name", "testflight:Friends", "review:submit"].map(String::from)).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        let st = s.lock().unwrap();
        assert!(st.submitted && st.group_builds == ["b1"] && st.ilocs["pt-BR"]["attributes"]["name"] == "Meu Jogo");
        drop(st);
        // Em revisao: os textos da versao nao mudam mais.
        let w3 = Want { locales: [("pt-BR".to_string(), Texts { description: Some("nova".into()), ..Default::default() })].into(), ..w2 };
        assert!(plan(&v, "apple", &w3).unwrap_err().contains("already in review"));
        let out = format!("{p}{r}");
        assert!(!out.contains("PRIVATE KEY") && !out.contains("2X9R4HXF34"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }

    /// Capturas trocadas pelo MD5, so os campos da classificacao que mudam, dados da revisao com a senha da credencial
    /// (que chega a Apple e nunca aparece no plano nem no resultado) e a criptografia do build.
    #[test]
    fn screenshots_forms_and_review_password() {
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(&[b'x'; 1000]), "398533d48111e9f664b1f64cb10c4b63");
        let (v, s, d) = setup("ascforms");
        {
            let mut st = s.lock().unwrap();
            st.builds.push(("b1".into(), "1002003".into()));
            st.versions.push(("v1".into(), "1.0.3".into(), "PREPARE_FOR_SUBMISSION".into()));
            st.vlocs.insert("en-US".into(), json!({"id": "loc1", "attributes": {"locale": "en-US"}}));
            st.age = json!({"gambling": false, "violenceCartoonOrFantasy": "NONE"});
        }
        assert_eq!(cred::login_password(&v, "demo", "s3cret-PW").unwrap()["ok"], true);
        let (a, b) = (d.join("01.png"), d.join("02.png"));
        fs::write(&a, b"first image").unwrap();
        fs::write(&b, b"second image").unwrap();
        let age: serde_json::Map<String, Value> = serde_json::from_value(json!({"gambling": false, "violenceCartoonOrFantasy": "INFREQUENT_OR_MILD"})).unwrap();
        let w = Want { bundle_id: "com.test.game".into(), version: "1.0.3".into(), build: "1002003".into(),
            shots: vec![Shots { locale: "en-US".into(), display: "APP_IPHONE_67".into(), files: vec![a.clone(), b.clone()] }], age_rating: Some(age),
            review: Some(Review { first_name: "Ana".into(), last_name: "Lima".into(), email: "ana@example.com".into(), phone: "+55 11 90000 0000".into(), demo_required: true,
                demo_name: "tester".into(), demo_password_credential: "demo".into(), ..Default::default() }),
            non_exempt_encryption: Some(false), ..Default::default() };
        let p = plan(&v, "apple", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["screenshots:en-US:APP_IPHONE_67", "forms:age_rating", "forms:review", "forms:export_compliance"]);
        assert_eq!(p["actions"][1]["after"], json!({"violenceCartoonOrFantasy": "INFREQUENT_OR_MILD"}), "so o que muda");
        assert_eq!(p["actions"][2]["after"]["demoAccountPassword"], "(from credential demo)");
        let all: Vec<String> = ids.iter().map(|x| x.to_string()).collect();
        let r = push(&v, "apple", &w, &all).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        {
            let st = s.lock().unwrap();
            let sums: Vec<&str> = st.shots.iter().map(|x| x.2.as_str()).collect();
            assert_eq!(sums, [md5_hex(b"first image"), md5_hex(b"second image")]);
            assert_eq!(st.sets.values().next().unwrap(), &("loc1".to_string(), "APP_IPHONE_67".to_string()));
            assert_eq!(st.uploaded, b"first imagesecond image");
            assert_eq!(st.age["violenceCartoonOrFantasy"], "INFREQUENT_OR_MILD");
            let rev = &st.review.as_ref().unwrap()["attributes"];
            assert_eq!((rev["demoAccountPassword"].as_str(), rev["contactFirstName"].as_str()), (Some("s3cret-PW"), Some("Ana")), "a senha chega a Apple");
            assert_eq!(st.encryption, false);
        }
        assert_eq!(plan(&v, "apple", &w).unwrap()["actions"], json!([]), "nada mais a fazer");
        // Trocar uma imagem troca o conjunto inteiro, na ordem.
        fs::write(&b, b"second image v2").unwrap();
        let p2 = plan(&v, "apple", &w).unwrap();
        assert_eq!(p2["actions"][0]["id"], "screenshots:en-US:APP_IPHONE_67");
        assert_eq!(push(&v, "apple", &w, &["screenshots:en-US:APP_IPHONE_67".to_string()]).unwrap()["ok"], true);
        {
            let st = s.lock().unwrap();
            assert_eq!(st.deleted, 2);
            assert_eq!(st.shots.iter().map(|x| x.2.clone()).collect::<Vec<_>>(), [md5_hex(b"first image"), md5_hex(b"second image v2")]);
        }
        let out = format!("{p}{r}{p2}");
        assert!(!out.contains("s3cret-PW") && !out.contains("PRIVATE KEY"), "nenhum segredo no plano ou no resultado");
        // Sem o nome da credencial, o plano explica o que falta.
        let w2 = Want { review: Some(Review { demo_required: true, ..Default::default() }), ..w };
        assert!(plan(&v, "apple", &w2).unwrap_err().contains("forja store login password"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }

    /// Sem build: o plano pede certificado e perfil. O push cria a chave aqui, manda so o CSR, guarda a chave (arquivo
    /// 600 no teste; Keychain no uso normal) e o perfil. Depois, nada mais falta.
    #[test]
    fn signing_certificate_and_profile() {
        if cred::run(cred::openssl().arg("version"), None, "run openssl").is_err() { eprintln!("sem openssl: assinatura nao conferida"); return; }
        let (v, s, d) = setup("ascsign");
        let w = Want { bundle_id: "com.test.game".into(), version: "1.0.3".into(), build: "1002003".into(), submit: true, optional: true, ..Default::default() };
        let p = plan(&v, "apple", &w).unwrap();
        let ids: Vec<&str> = p["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["signing:certificate", "signing:profile"], "{p}");
        let r = push(&v, "apple", &w, &["signing:profile", "signing:certificate"].map(String::from)).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        {
            let st = s.lock().unwrap();
            assert!(st.csr.contains("BEGIN CERTIFICATE REQUEST") && !st.csr.contains("PRIVATE KEY"), "a Apple recebe so o pedido");
            let pb = &st.profile_body.as_ref().unwrap()["data"];
            assert_eq!((pb["attributes"]["profileType"].as_str(), pb["relationships"]["bundleId"]["data"]["id"].as_str(), pb["relationships"]["certificates"]["data"][0]["id"].as_str()),
                (Some("IOS_APP_STORE"), Some("bid1"), Some("cert1")));
        }
        let key = v.dir.join("apple-distribution.secret");
        assert!(fs::read_to_string(&key).unwrap().contains("PRIVATE KEY"));
        #[cfg(unix)]
        { use std::os::unix::fs::PermissionsExt; assert_eq!(fs::metadata(&key).unwrap().permissions().mode() & 0o777, 0o600); }
        let m = cred::identity(&v, "apple-distribution").unwrap();
        assert_eq!((m["serial"].as_str(), m["certificate_id"].as_str()), (Some("5A1B"), Some("cert1")));
        assert_eq!(fs::read(signing::profile_file(&v, "com.test.game").unwrap()).unwrap(), b"profile-bytes");
        assert_eq!(plan(&v, "apple", &w).unwrap()["actions"], json!([]), "nada mais falta");
        let out = format!("{p}{r}{}", cred::list(&v));
        assert!(!out.contains("PRIVATE KEY") && !out.contains("ZmFrZS1kZXI"), "nem chave nem certificado no resultado: {out}");
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }

    /// Certificado que a pessoa ja tem: o .p12 abre com a senha pelo stdin e vira a identidade "<nome>-distribution".
    #[test]
    fn p12_import_keeps_the_password_out() {
        if cred::run(cred::openssl().arg("version"), None, "run openssl").is_err() { eprintln!("sem openssl: .p12 nao conferido"); return; }
        let (v, _, d) = setup("ascp12");
        let (k, c, p12) = (d.join("k.pem"), d.join("c.pem"), d.join("dist.p12"));
        cred::run(cred::openssl().args(["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-subj", "/CN=Test Dist", "-days", "2", "-keyout"]).arg(&k).arg("-out").arg(&c), None, "make a test certificate").unwrap();
        cred::run(cred::openssl().args(["pkcs12", "-export", "-passout", "pass:p12-Pass", "-inkey"]).arg(&k).arg("-in").arg(&c).arg("-out").arg(&p12), None, "make a test .p12").unwrap();
        let serial = String::from_utf8(cred::run(cred::openssl().args(["x509", "-noout", "-serial", "-in"]).arg(&c), None, "read serial").unwrap()).unwrap();
        assert!(cred::login_apple_cert(&v, "apple", &p12, "wrong").unwrap_err().contains("check the password"));
        let r = cred::login_apple_cert(&v, "apple", &p12, "p12-Pass").unwrap();
        assert_eq!(r["name"], "apple-distribution");
        assert_eq!(cred::identity(&v, "apple-distribution").unwrap()["serial"].as_str().unwrap(), serial.trim().trim_start_matches("serial="));
        assert!(!r.to_string().contains("p12-Pass") && !r.to_string().contains("PRIVATE KEY"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }

    #[test]
    fn missing_app_build_and_group() {
        let (v, _, d) = setup("ascerr");
        let w = Want { bundle_id: "com.other".into(), version: "1.0".into(), build: "1000000".into(), ..Default::default() };
        assert!(plan(&v, "apple", &w).unwrap_err().contains("Create the app there first"));
        let w = Want { bundle_id: "com.test.game".into(), testflight: vec!["Friends".into()], ..w };
        assert!(plan(&v, "apple", &w).unwrap_err().contains("build the .ipa first"));
        let ipa = d.join("x.ipa");
        fs::write(&ipa, b"x").unwrap();
        let w = Want { ipa: Some(ipa), testflight: vec!["Nobody".into()], ..w };
        assert!(plan(&v, "apple", &w).unwrap_err().contains("no TestFlight group named 'Nobody'"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_dir_all(&d));
    }
}
