import FirebaseCrashlytics

// Crash reports (Firebase Crashlytics, with the crashes of the engine too). Forja copies this file into the game's Swift package only
// when forja.json has services.firebase.crashlytics, together with the library (crates/forja_cli/src/iphone.rs); without it,
// ForjaNative answers "sem_sdk".
enum Crash {
    static func call(_ ask: Ask) {
        let c = Crashlytics.crashlytics()
        if ask.name == "crash.key" { c.setCustomValue(ask.text("value"), forKey: ask.text("key")) } else { c.log(ask.text("text")) }
        ask.ok()
    }
}
