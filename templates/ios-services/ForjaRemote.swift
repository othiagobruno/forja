import FirebaseRemoteConfig

// Values that change without a new version (Firebase Remote Config). Forja copies this file into the game's Swift package only when
// forja.json has services.firebase.remote_config, together with the library (crates/forja_cli/src/iphone.rs); without it, ForjaNative
// answers "sem_sdk". Only what came from the server is sent, as text: the engine gives it the type of the default.
enum Remote {
    static func call(_ ask: Ask) {
        let c = RemoteConfig.remoteConfig()
        // Google answers a published game at most every 12 hours; while testing, each time it opens.
        if testApp {
            let s = RemoteConfigSettings()
            s.minimumFetchInterval = 0
            c.configSettings = s
        }
        Task {
            // Offline: the values of the last time still count.
            do { _ = try await c.fetchAndActivate() } catch { warn("remote config: \(error.localizedDescription)") }
            let keys = c.allKeys(from: .remote)
            ask.ok(["values": Dictionary(uniqueKeysWithValues: keys.map { ($0, c.configValue(forKey: $0, source: .remote).stringValue) })])
        }
    }
}
