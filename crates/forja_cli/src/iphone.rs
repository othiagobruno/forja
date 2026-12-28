//! The phone side of the iPhone app (docs/MOBILE_SERVICES.md): the Swift package of `templates/ios`, with only the services that the game
//! turned on. xcodebuild compiles it into a framework of its own, and the engine opens it when the app starts
//! (forja_player/src/ios.rs). The libraries of Google and Firebase come into that framework and nowhere else: never into the engine or
//! the repository (LICENSING.md "Platform SDKs"). Without them, ForjaNative.swift answers "sem_sdk".
//!
//! It is only compiled again when something of it changes (the stamp in `.forja/ios-native/<platform>/`).
use crate::{mobile::{Feed, Uses, engine, exec, sync}, native::{plist_value, set}};
use forja_core::{Project, live::net::file_hash};
use serde_json::{Value, json};
use std::{fs, path::{Path, PathBuf}, process::Command};

/// A library of Swift Package Manager: its address, its version and its name in the code.
struct Lib { from: &'static str, version: &'static str, name: &'static str }
const FIREBASE: &str = "https://github.com/firebase/firebase-ios-sdk.git";
/// One version for all of Firebase.
const fn firebase(name: &'static str) -> Lib { Lib { from: FIREBASE, version: "13.3.0", name } }

/// A service: its Swift file (templates/ios-services), its libraries and the word that turns its code on (templates/ios/Package.swift).
/// The versions of the libraries that these ones bring are in templates/ios/Package.resolved.
struct Part { name: &'static str, swift: &'static str, libs: &'static [Lib], word: &'static str, on: fn(&Project, &Uses) -> bool }
const PARTS: [Part; 10] = [
    Part { name: "ads", swift: "ForjaAds", word: "ADS", on: |p, _| set(&p.services.admob.ios_app_id), libs: &[
        Lib { from: "https://github.com/googleads/swift-package-manager-google-mobile-ads.git", version: "13.13.0", name: "GoogleMobileAds" },
        Lib { from: "https://github.com/googleads/swift-package-manager-google-user-messaging-platform.git", version: "3.1.0", name: "GoogleUserMessagingPlatform" }] },
    Part { name: "purchases", swift: "ForjaStore", word: "STORE", libs: &[], on: |p, _| !p.services.store.products.is_empty() },
    Part { name: "Google sign-in", swift: "ForjaLogin", word: "LOGIN_GOOGLE", on: |p, _| set(&p.services.login.google_ios_client_id),
        libs: &[Lib { from: "https://github.com/google/GoogleSignIn-iOS.git", version: "10.1.0", name: "GoogleSignIn" }] },
    Part { name: "Sign in with Apple", swift: "ForjaLogin", word: "LOGIN_APPLE", libs: &[], on: |p, _| p.services.login.apple },
    Part { name: "Analytics", swift: "ForjaAnalytics", word: "ANALYTICS", libs: &[firebase("FirebaseCore"), firebase("FirebaseAnalytics")], on: |p, _| firebase_file(p).is_some() && p.services.firebase.analytics },
    Part { name: "Crashlytics", swift: "ForjaCrash", word: "CRASHLYTICS", libs: &[firebase("FirebaseCore"), firebase("FirebaseCrashlytics")], on: |p, _| firebase_file(p).is_some() && p.services.firebase.crashlytics },
    Part { name: "Remote Config", swift: "ForjaRemote", word: "REMOTE_CONFIG", libs: &[firebase("FirebaseCore"), firebase("FirebaseRemoteConfig")], on: |p, _| firebase_file(p).is_some() && p.services.firebase.remote_config },
    Part { name: "rating window", swift: "ForjaReview", word: "REVIEW", libs: &[], on: |_, u| u.review },
    Part { name: "file packs", swift: "ForjaPacks", word: "PACKS", libs: &[], on: |p, _| crate::iphone_packs::on(p) },
    // Its code is in ForjaNative.swift, but Apple asks why an app touches the photos: only the ones with save_image() do.
    Part { name: "photo gallery", swift: "", word: "GALLERY", libs: &[], on: |_, u| u.gallery },
];
/// The GoogleService-Info.plist of the project, when one of the Firebase services that need it is on.
fn firebase_file(p: &Project) -> Option<&str> {
    let f = &p.services.firebase;
    f.ios.as_deref().map(str::trim).filter(|x| !x.is_empty() && (f.analytics || f.crashlytics || f.remote_config))
}

/// Crash reports are on. Crashlytics holds the ones of an iPhone app until it gets the names of the app's functions ([`names`]).
fn reports(p: &Project) -> bool { firebase_file(p).is_some() && p.services.firebase.crashlytics }

/// The files of the Swift package of this game: path in the package and content.
fn package(p: &Project, u: &Uses) -> Result<Vec<(String, String)>, String> {
    let read = |f: &str| fs::read_to_string(engine().join("templates").join(f)).map_err(|e| format!("templates/{f}: {e}"));
    let on: Vec<&Part> = PARTS.iter().filter(|x| (x.on)(p, u)).collect();
    let (mut from, mut libs) = (vec![], vec![]);
    for l in on.iter().flat_map(|x| x.libs) {
        // `traits: []`: Firebase without its optional parts (Firestore), which would download much more.
        let line = format!(".package(url: \"{}\", exact: \"{}\"{}),", l.from, l.version, if l.from == FIREBASE { ", traits: []" } else { "" });
        if !from.contains(&line) { from.push(line); }
        let id = l.from.rsplit('/').next().unwrap_or("").trim_end_matches(".git");
        let line = format!(".product(name: \"{}\", package: \"{id}\"),", l.name);
        if !libs.contains(&line) { libs.push(line); }
    }
    let firebase = on.iter().any(|x| x.libs.iter().any(|l| l.from == FIREBASE)).then_some("FIREBASE");
    let words: Vec<String> = on.iter().map(|x| x.word).chain(firebase).map(|w| format!(".define(\"{w}\"),")).collect();
    let fill = |t: String, mark: &str, lines: &[String]| {
        let Some(i) = t.find(mark) else { return t };
        let start = t[..i].rfind('\n').map_or(0, |x| x + 1);
        let indent = t[start..i].to_string();
        format!("{}{}{}", &t[..start], lines.iter().map(|l| format!("{indent}{l}\n")).collect::<String>(), t[i + mark.len()..].trim_start_matches('\n'))
    };
    let mut swift = read("ios/Package.swift")?.replace("__MIN_IOS__", &p.ios.min_ios);
    for (mark, lines) in [("__PACKAGES__", &from), ("__PRODUCTS__", &libs), ("__DEFINES__", &words)] { swift = fill(swift, mark, lines); }
    let mut out = vec![("Package.swift".to_string(), swift), ("Sources/ForjaNative/ForjaNative.swift".into(), read("ios/Sources/ForjaNative/ForjaNative.swift")?)];
    if !from.is_empty() { out.push(("Package.resolved".into(), read("ios/Package.resolved")?)); }
    for x in on.iter().filter(|x| !x.swift.is_empty()) {
        let to = format!("Sources/ForjaNative/{}.swift", x.swift);
        if !out.iter().any(|(f, _)| *f == to) { out.push((to, read(&format!("ios-services/{}.swift", x.swift))?)); }
    }
    Ok(out)
}

/// Google's client id as an address: 123-abc.apps.googleusercontent.com -> com.googleusercontent.apps.123-abc. Its window comes back to the
/// game with it.
pub fn url_scheme(p: &Project) -> Option<String> {
    let id = p.services.login.google_ios_client_id.as_deref().map(str::trim).filter(|x| !x.is_empty())?;
    Some(id.rsplit('.').collect::<Vec<_>>().join("."))
}
/// What the services write in Info.plist. A key of the same name in the project (`ios.info_plist`) wins.
pub fn plist(p: &Project, u: &Uses) -> Vec<(&'static str, Value)> {
    let mut v = vec![];
    if let Some(id) = p.services.admob.ios_app_id.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
        v.push(("GADApplicationIdentifier", json!(id)));
        // Who can show ads here and be told by Apple that one brought a player, without knowing who. Google's list.
        let nets: Vec<Value> = include_str!("../../../templates/ios-services/skadnetwork.txt").lines().map(|id| json!({"SKAdNetworkIdentifier": id})).collect();
        v.push(("SKAdNetworkItems", json!(nets)));
    }
    let l = &p.services.login;
    if set(&l.google_ios_client_id) {
        v.push(("GIDClientID", json!(l.google_ios_client_id.as_deref().unwrap_or("").trim())));
        if set(&l.google_web_client_id) { v.push(("GIDServerClientID", json!(l.google_web_client_id.as_deref().unwrap_or("").trim()))); }
    }
    if firebase_file(p).is_some() {
        // The app has no delegate for Firebase to change.
        v.push(("FirebaseAppDelegateProxyEnabled", json!(false)));
        // A game that says who is playing: Analytics only starts after that (ForjaAnalytics.swift).
        if u.audience && p.services.firebase.analytics { v.push(("FIREBASE_ANALYTICS_COLLECTION_ENABLED", json!(false))); }
    }
    // Without a reason the phone closes the game when it asks. The project's own text (`ios.usage.photos_add`) wins.
    if u.gallery && !p.ios.usage.contains_key("photos_add") { v.push(("NSPhotoLibraryAddUsageDescription", json!("To save the pictures you choose in your photos"))); }
    // Only in the simulator (iphone_packs::TRY): forja.json just takes https.
    if crate::iphone_packs::on(p) && p.ios.packs_url.as_deref().is_some_and(|u| u.starts_with("http://")) { v.push(("NSAppTransportSecurity", json!({"NSAllowsLocalNetworking": true}))); }
    v.retain(|(k, _)| !p.ios.info_plist.contains_key(*k));
    v
}

/// Something that the person has to fix before the build: a Firebase file of another app.
pub fn problem(root: &Path, p: &Project) -> Result<Option<Value>, String> {
    let Some(file) = firebase_file(p) else { return Ok(None) };
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let app = text.split_once("<key>BUNDLE_ID</key>").and_then(|(_, x)| x.split_once("<string>")).and_then(|(_, x)| x.split_once("</string>")).map_or("", |(x, _)| x.trim());
    if app == p.bundle_id { return Ok(None); }
    Ok(Some(json!({"id": "firebase_file", "label": "Firebase file", "detail": if app.is_empty() { format!("{file} has no BUNDLE_ID of an app") } else { format!("{file} is for {app}, not for {}", p.bundle_id) },
        "fix": format!("In the Firebase console, add an Apple app with the bundle ID {}, download GoogleService-Info.plist and put it in {file}", p.bundle_id)})))
}

/// The permission of Sign in with Apple. It comes from the App Store profile, never from the game.
pub(crate) const APPLE_SIGN_IN: &str = "com.apple.developer.applesignin";
/// The game has the button and the profile doesn't let it work: the app would go to the store with a sign-in that always fails.
pub(crate) fn no_apple_sign_in(p: &Project) -> Value {
    json!({"id": "apple_sign_in", "label": "Sign in with Apple", "detail": format!("services.login.apple is on, but the App Store profile of {} doesn't have this permission: the sign-in would fail on every iPhone", p.bundle_id),
        "fix": format!("In Certificates, Identifiers & Profiles (developer.apple.com), open the identifier {}, turn on Sign in with Apple and make the App Store profile again", p.bundle_id)})
}

/// A project with every service on, with ids that don't exist.
fn everything() -> Result<(Project, Uses), String> {
    let p = serde_json::from_value(json!({"name": "Game", "bundle_id": "com.studio.game", "start_scene": "main",
        "ios": {"packs_url": "https://files.studio.com/packs"}, "android": {"asset_packs": [{"name": "level_2", "folders": ["models/level2"], "mode": "on_demand"}]}, "services": {
        "firebase": {"ios": "config/GoogleService-Info.plist", "analytics": true, "crashlytics": true, "remote_config": true},
        "admob": {"ios_app_id": "ca-app-pub-1~2"}, "store": {"products": [{"id": "gems", "kind": "consumable"}]},
        "login": {"google_web_client_id": "1-web.apps.googleusercontent.com", "google_ios_client_id": "1-ios.apps.googleusercontent.com", "apple": true}}})).map_err(|e| e.to_string())?;
    Ok((p, Uses { review: true, gallery: true, audience: true, ..Uses::default() }))
}
/// `forja prebuilt --services`: compiles the package without services and with all of them, in a folder that goes away. The pipeline of
/// each game compiles its own with the Xcode of the release, so one that this Xcode refuses can't become a release.
pub fn check() -> Result<Value, String> {
    let mut log = |v: Value| if let Some(l) = v["line"].as_str() { eprintln!("{l}") };
    let mut f = Feed::new(&mut log);
    let d = std::env::temp_dir().join(format!("forja-phone-services-{}", std::process::id()));
    let (all, uses) = everything()?;
    let plain = Project { services: Default::default(), ios: Default::default(), ..all.clone() };
    let r = build(&d, &plain, &Uses::default(), false, &mut f, (0.0, 0.1)).and_then(|_| build(&d, &all, &uses, false, &mut f, (0.1, 1.0)));
    let _ = fs::remove_dir_all(&d);
    r.map(|_| json!({"ok": true}))
}

/// Compiles the framework, if something of it changed, and says where it is: a folder with it and the files that its libraries bring.
pub(crate) fn build(root: &Path, p: &Project, u: &Uses, simulator: bool, f: &mut Feed, span: (f64, f64)) -> Result<PathBuf, String> {
    let (platform, destination) = if simulator { ("iphonesimulator", "generic/platform=iOS Simulator") } else { ("iphoneos", "generic/platform=iOS") };
    let d = root.join(".forja/ios-native");
    let out = d.join(platform);
    let files = package(p, u)?;
    let on: Vec<&str> = PARTS.iter().filter(|x| (x.on)(p, u)).map(|x| x.name).collect();
    if !on.is_empty() { f.line(&format!("phone services in the app: {}", on.join(", "))); }
    if u.gallery && !p.ios.usage.contains_key("photos_add") { f.line("warning: the game saves pictures in the gallery, and the iPhone tells the player why. Write the reason in ios.usage.photos_add, in the language of the game; for now the app goes with a general one"); }
    let xcode = Command::new("xcodebuild").arg("-version").output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let stamp = file_hash(files.iter().map(|(k, t)| format!("{k}\n{t}\n")).chain([xcode, include_str!("iphone.rs").into()]).collect::<String>().as_bytes());
    if fs::read_to_string(out.join("stamp")).is_ok_and(|s| s == stamp) { f.line("phone services: nothing changed since the last build"); return Ok(out); }

    f.stage("compile", "Compiling the phone services (the first time downloads their libraries)", span.0);
    let (work, made) = (d.join("package"), d.join("build"));
    let _ = fs::remove_dir_all(&work);
    for (file, text) in &files {
        let to = work.join(file);
        fs::create_dir_all(to.parent().unwrap_or(&work)).map_err(|e| e.to_string())?;
        fs::write(&to, text).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    let xcodebuild = || {
        let mut c = Command::new("xcodebuild");
        c.current_dir(&work).args(["-scheme", "ForjaNative", "-derivedDataPath"]).arg(&made).arg("-clonedSourcePackagesDirPath").arg(d.join("libraries"));
        c
    };
    let half = span.0 + (span.1 - span.0) * 0.4;
    if files.iter().any(|(k, _)| k == "Package.resolved") {
        exec(xcodebuild().arg("-resolvePackageDependencies"), "download the libraries of the phone services", f, (span.0, half), "Checking out ", 16)?;
    }
    let mut c = xcodebuild();
    // LINKER_DRIVER: linked by swiftc, the file says that it was made with the oldest iOS the game accepts, and not with the kit of this Xcode.
    c.args(["-quiet", "build", "-configuration", "Release", "-destination", destination, "CODE_SIGNING_ALLOWED=NO", "COMPILER_INDEX_STORE_ENABLE=NO", "LINKER_DRIVER=clang"]);
    let names = reports(p) && !simulator;
    c.arg(if names { "DEBUG_INFORMATION_FORMAT=dwarf-with-dsym" } else { "DEBUG_INFORMATION_FORMAT=dwarf" });
    if simulator { c.arg("ARCHS=arm64"); } // The engine is only compiled for this one.
    exec(&mut c, "compile the phone services", f, (half, span.1), "", 1)?;

    // Only what goes into the app stays: with the libraries, the rest is some 2 GB.
    let _ = fs::remove_dir_all(&out);
    let products = made.join(format!("Build/Products/Release-{platform}"));
    let framework = out.join("ForjaNative.framework");
    sync(&products.join("PackageFrameworks/ForjaNative.framework"), &framework, false)?;
    if names {
        sync(&products.join(NAMES), &out.join(NAMES), false)?;
        let from = d.join("libraries/checkouts/firebase-ios-sdk/Crashlytics/upload-symbols");
        fs::copy(&from, out.join("upload-symbols")).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    let run = |c: &mut Command, what: &str| -> Result<Vec<u8>, String> {
        let o = c.output().map_err(|e| format!("{what}: {e}"))?;
        if o.status.success() { Ok(o.stdout) } else { Err(format!("{what} failed: {}", String::from_utf8_lossy(&o.stderr).trim())) }
    };
    run(Command::new("strip").args(["-x", "-S"]).arg(framework.join("ForjaNative")), "make the phone services smaller (strip)")?;
    run(Command::new("plutil").args(["-replace", "CFBundleIdentifier", "-string", "com.forja.native"]).arg(framework.join("Info.plist")), "name the phone services")?;
    // Google's own files (texts and pictures of its windows) go loose in the app, where its code looks for them. The code of all the
    // libraries is inside our framework, so their privacy manifests join in ours.
    let mut privacy = vec![json!({"NSPrivacyAccessedAPITypes": [{"NSPrivacyAccessedAPIType": "NSPrivacyAccessedAPICategoryUserDefaults", "NSPrivacyAccessedAPITypeReasons": ["CA92.1"]}]})];
    for e in fs::read_dir(&products).map_err(|e| format!("{}: {e}", products.display()))?.flatten() {
        let (from, name) = (e.path(), e.file_name().to_string_lossy().to_string());
        if name.ends_with(".bundle") { sync(&from, &out.join(&name), false)?; }
        privacy.extend(manifest(&from.join("PrivacyInfo.xcprivacy"))?);
    }
    write_manifest(&framework, &privacy)?;
    fs::write(out.join("stamp"), &stamp).map_err(|e| e.to_string())?;
    for x in [&work, &made, &d.join("libraries")] { let _ = fs::remove_dir_all(x); }
    Ok(out)
}

/// Puts what `build` made in the app, with the Firebase file and the privacy manifest that Apple asks for. What an earlier build left
/// there leaves.
pub(crate) fn place(made: &Path, root: &Path, p: &Project, app: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(app.join("Frameworks"));
    let list = |d: &Path| -> Vec<PathBuf> { fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|x| x.extension().is_some_and(|e| e == "bundle")).collect() };
    for x in list(app) { let _ = fs::remove_dir_all(x); }
    sync(&made.join("ForjaNative.framework"), &app.join("Frameworks/ForjaNative.framework"), false)?;
    for x in list(made) { sync(&x, &app.join(x.file_name().unwrap_or_default()), false)?; }
    let to = app.join("GoogleService-Info.plist");
    let _ = fs::remove_file(&to);
    if let Some(file) = firebase_file(p) { fs::copy(root.join(file), &to).map_err(|e| format!("{file}: {e}"))?; }
    let mut privacy = vec![engine_manifest()];
    privacy.extend(manifest(&made.join("ForjaNative.framework/PrivacyInfo.xcprivacy"))?);
    privacy.extend(manifest(&root.join("native/ios/PrivacyInfo.xcprivacy"))?);
    write_manifest(app, &privacy)
}

/// The names of the functions of the phone services.
const NAMES: &str = "ForjaNative.framework.dSYM";
/// The names of the functions of this app, for the crash reports, in `.forja/ios/Game.dSYMs.zip`: the ones of the engine (`game`, before
/// they are taken out of it) and of the phone services. With them, the command that sends them to Firebase. What an earlier build left
/// there leaves.
pub(crate) fn names(made: &Path, root: &Path, p: &Project, game: &Path, f: &mut Feed) -> Result<Option<Value>, String> {
    let zip = root.join(".forja/ios/Game.dSYMs.zip");
    let _ = fs::remove_file(&zip);
    let Some(file) = firebase_file(p).filter(|_| reports(p)) else { return Ok(None) };
    let d = root.join(".forja/ios-store/dSYMs");
    let _ = fs::remove_dir_all(&d);
    for x in [&d, &root.join(".forja/ios")] { fs::create_dir_all(x).map_err(|e| format!("{}: {e}", x.display()))?; }
    let what = "keep the names of the functions for the crash reports";
    exec(Command::new("dsymutil").arg(game).arg("-o").arg(d.join("Game.dSYM")), what, f, (0.80, 0.81), "", 1)?;
    sync(&made.join(NAMES), &d.join(NAMES), false)?;
    exec(Command::new("zip").args(["-qry", "-X"]).arg(&zip).arg(".").current_dir(&d), what, f, (0.81, 0.82), "", 1)?;
    let _ = fs::remove_dir_all(&d);
    let send = format!("'{}' -gsp '{}' -p ios '{}'", made.join("upload-symbols").display(), root.join(file).display(), zip.display());
    f.line(&format!("crash reports: Crashlytics only shows the crashes of this version after it gets the names of its functions. To send them: {send}"));
    Ok(Some(json!({"file": zip, "send": send})))
}

// Privacy manifest (PrivacyInfo.xcprivacy)

/// What the engine uses of the functions that Apple asks a reason for: the dates and sizes of the game's own files, and the clock that
/// measures time inside the game.
fn engine_manifest() -> Value {
    let one = |kind: &str, why: &str| json!({"NSPrivacyAccessedAPIType": format!("NSPrivacyAccessedAPICategory{kind}"), "NSPrivacyAccessedAPITypeReasons": [why]});
    json!({"NSPrivacyAccessedAPITypes": [one("FileTimestamp", "C617.1"), one("SystemBootTime", "35F9.1")]})
}
fn manifest(file: &Path) -> Result<Option<Value>, String> {
    if !file.is_file() { return Ok(None); }
    let o = Command::new("plutil").args(["-convert", "json", "-o", "-"]).arg(file).output().map_err(|e| format!("plutil: {e}"))?;
    serde_json::from_slice(&o.stdout).map(Some).map_err(|_| format!("{} is not a property list that plutil can read", file.display()))
}
fn write_manifest(dir: &Path, parts: &[Value]) -> Result<(), String> {
    let text = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">{}</plist>\n", plist_value(&join(parts)));
    fs::write(dir.join("PrivacyInfo.xcprivacy"), text).map_err(|e| e.to_string())
}
/// Several manifests in one: the reasons and the purposes of the same thing join, and a yes of any of them counts.
fn join(parts: &[Value]) -> Value {
    let (mut why, mut data, mut domains): (Vec<Value>, Vec<Value>, Vec<Value>) = Default::default();
    let mut tracking = false;
    let add = |to: &mut Value, more: &Value| { if let (Some(a), Some(b)) = (to.as_array_mut(), more.as_array()) { for x in b { if !a.contains(x) { a.push(x.clone()); } } } };
    let merge = |all: &mut Vec<Value>, x: &Value, name: &str, list: &str| match all.iter_mut().find(|a| a[name] == x[name]) {
        None => all.push(x.clone()),
        Some(a) => {
            add(&mut a[list], &x[list]);
            for (k, v) in x.as_object().into_iter().flatten() { if *v == json!(true) { a[k.as_str()] = json!(true); } }
        }
    };
    for m in parts {
        for x in m["NSPrivacyAccessedAPITypes"].as_array().into_iter().flatten() { merge(&mut why, x, "NSPrivacyAccessedAPIType", "NSPrivacyAccessedAPITypeReasons"); }
        for x in m["NSPrivacyCollectedDataTypes"].as_array().into_iter().flatten() { merge(&mut data, x, "NSPrivacyCollectedDataType", "NSPrivacyCollectedDataTypePurposes"); }
        for x in m["NSPrivacyTrackingDomains"].as_array().into_iter().flatten() { if !domains.contains(x) { domains.push(x.clone()); } }
        tracking |= m["NSPrivacyTracking"] == json!(true);
    }
    json!({"NSPrivacyTracking": tracking, "NSPrivacyTrackingDomains": domains, "NSPrivacyCollectedDataTypes": data, "NSPrivacyAccessedAPITypes": why})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> (Project, Uses) { everything().unwrap() }

    #[test]
    #[ignore = "needs Xcode and the internet: downloads the libraries of the phone services"]
    fn the_phone_services_compile() {
        check().unwrap();
    }

    /// Each service brings its file and its libraries, and only them; a game without services has the plain package.
    #[test]
    fn a_game_only_takes_the_services_it_turned_on() {
        let (p, u) = all();
        let get = |f: &[(String, String)], n: &str| f.iter().find(|(k, _)| k.ends_with(n)).map(|(_, t)| t.clone()).unwrap_or_default();
        let files = package(&p, &u).unwrap();
        let swift = get(&files, "Package.swift");
        for x in ["GoogleMobileAds", "GoogleUserMessagingPlatform", "GoogleSignIn", "FirebaseCore", "FirebaseAnalytics", "FirebaseCrashlytics", "FirebaseRemoteConfig"] {
            assert_eq!(swift.matches(&format!(".product(name: \"{x}\"")).count(), 1, "{x}\n{swift}");
        }
        assert_eq!(swift.matches(".package(url: ").count(), 4, "{swift}");
        for x in PARTS.iter().map(|x| x.word).chain(["FIREBASE"]) { assert_eq!(swift.matches(&format!(".define(\"{x}\")")).count(), 1, "{x}\n{swift}"); }
        assert_eq!(files.iter().filter(|(k, _)| k.ends_with("ForjaLogin.swift")).count(), 1, "one file for the two sign-ins");
        assert!(!swift.contains("__"), "{swift}");
        // The word that turns the code on is really in the code.
        let code: String = files.iter().filter(|(k, _)| k.starts_with("Sources/")).map(|(_, t)| t.as_str()).collect();
        for x in PARTS.iter().map(|x| x.word) { assert!(code.contains(&format!("#if {x}")) || code.contains(&format!("|| {x}")), "{x}"); }
        // Every library that these ones bring has its version written down.
        let pins = get(&files, "Package.resolved");
        for l in PARTS.iter().flat_map(|x| x.libs) { assert!(pins.contains(l.from.trim_end_matches(".git")) && pins.contains(&format!("\"{}\"", l.version)), "{}", l.name); }

        let plain = Project { services: Default::default(), ios: Default::default(), ..p };
        let files = package(&plain, &Uses::default()).unwrap();
        assert_eq!(files.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["Package.swift", "Sources/ForjaNative/ForjaNative.swift"]);
        let swift = get(&files, "Package.swift");
        assert!(!swift.contains(".package(") && !swift.contains(".define(") && swift.contains(".iOS(\"15.0\")"), "{swift}");
        assert!(plist(&plain, &Uses::default()).is_empty() && url_scheme(&plain).is_none());
    }

    #[test]
    fn the_keys_of_info_plist() {
        let (mut p, u) = all();
        let get = |p: &Project, k: &str| plist(p, &u).into_iter().find(|x| x.0 == k).map(|x| x.1);
        assert_eq!(get(&p, "GADApplicationIdentifier"), Some(json!("ca-app-pub-1~2")));
        let nets = get(&p, "SKAdNetworkItems").unwrap();
        assert_eq!(nets[0], json!({"SKAdNetworkIdentifier": "cstr6suwn9.skadnetwork"}), "Google itself comes first");
        assert!(nets.as_array().unwrap().iter().all(|x| x["SKAdNetworkIdentifier"].as_str().unwrap().ends_with(".skadnetwork")));
        assert_eq!((get(&p, "GIDClientID"), get(&p, "GIDServerClientID")), (Some(json!("1-ios.apps.googleusercontent.com")), Some(json!("1-web.apps.googleusercontent.com"))));
        assert_eq!(url_scheme(&p).as_deref(), Some("com.googleusercontent.apps.1-ios"));
        assert_eq!(get(&p, "FIREBASE_ANALYTICS_COLLECTION_ENABLED"), Some(json!(false)));
        assert!(get(&p, "NSPhotoLibraryAddUsageDescription").is_some());
        // The project's own words win.
        p.ios.usage.insert("photos_add".into(), "Para guardar a foto do carro".into());
        p.ios.info_plist.insert("GADApplicationIdentifier".into(), json!("other"));
        assert!(get(&p, "NSPhotoLibraryAddUsageDescription").is_none() && get(&p, "GADApplicationIdentifier").is_none());
    }

    #[test]
    fn a_firebase_file_of_another_app_stops_the_build() {
        let (p, _) = all();
        let d = std::env::temp_dir().join(format!("forja-iphone-{}", std::process::id()));
        fs::create_dir_all(d.join("config")).unwrap();
        let write = |id: &str| fs::write(d.join("config/GoogleService-Info.plist"), format!("<plist><dict><key>BUNDLE_ID</key>\n\t<string>{id}</string></dict></plist>")).unwrap();
        write("com.studio.game");
        assert_eq!(problem(&d, &p).unwrap(), None);
        write("com.other");
        assert_eq!(problem(&d, &p).unwrap().unwrap()["detail"], "config/GoogleService-Info.plist is for com.other, not for com.studio.game");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn privacy_manifests_join() {
        let api = |kind: &str, why: &[&str]| json!({"NSPrivacyAccessedAPIType": kind, "NSPrivacyAccessedAPITypeReasons": why});
        let data = |kind: &str, track: bool, why: &[&str]| json!({"NSPrivacyCollectedDataType": kind, "NSPrivacyCollectedDataTypeLinked": false, "NSPrivacyCollectedDataTypeTracking": track, "NSPrivacyCollectedDataTypePurposes": why});
        let m = join(&[json!({"NSPrivacyAccessedAPITypes": [api("A", &["1"]), api("B", &["2"])], "NSPrivacyCollectedDataTypes": [data("id", false, &["ads"])]}),
            json!({"NSPrivacyTracking": true, "NSPrivacyTrackingDomains": ["x.com"], "NSPrivacyAccessedAPITypes": [api("A", &["1", "3"])], "NSPrivacyCollectedDataTypes": [data("id", true, &["app"])]})]);
        assert_eq!(m, json!({"NSPrivacyTracking": true, "NSPrivacyTrackingDomains": ["x.com"], "NSPrivacyAccessedAPITypes": [api("A", &["1", "3"]), api("B", &["2"])],
            "NSPrivacyCollectedDataTypes": [data("id", true, &["ads", "app"])]}));
    }
}
