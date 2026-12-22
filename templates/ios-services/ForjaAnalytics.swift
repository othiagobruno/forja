import FirebaseAnalytics
import Foundation

// Events (Firebase Analytics). Forja copies this file into the game's Swift package only when forja.json has
// services.firebase.analytics, together with the library (crates/forja_cli/src/iphone.rs); without it, ForjaNative answers "sem_sdk".
// Ad revenue gets to Analytics by itself, and ForjaStore reports the purchases: sending them here too would count them twice
// (docs/MOBILE_SERVICES.md).
enum Events {
    /// Events that came before the start: Firebase would throw them away. The last ones go when it comes.
    private static var early: [() -> Void] = []
    private static let maxEarly = 200
    /// false: Info.plist keeps Analytics off until start(). After that, Firebase remembers that it is on.
    private static var on = UserDefaults.standard.bool(forKey: "forja_analytics")
        || Bundle.main.object(forInfoDictionaryKey: "FIREBASE_ANALYTICS_COLLECTION_ENABLED") as? Bool ?? true

    static func call(_ ask: Ask) {
        let given = ask.data["params"] as? [String: Any] ?? [:]
        // Firebase takes text and numbers; true and false are 1 and 0.
        let parameters = given.compactMapValues { v -> Any? in
            switch v {
            case is NSNull: nil
            case let v as Bool where v as NSNumber === kCFBooleanTrue || v as NSNumber === kCFBooleanFalse: v ? 1 : 0
            case let v as NSNumber: v
            case let v as String: v
            default: (try? JSONSerialization.data(withJSONObject: v)).map { String(decoding: $0, as: UTF8.self) }
            }
        }
        let name = ask.text("name")
        add { Analytics.logEvent(name, parameters: parameters) }
        ask.ok()
    }
    /// Now or, before the start, when it comes.
    static func add(_ event: @escaping () -> Void) {
        if !on && early.count == maxEarly { early.removeFirst() }
        early.append(event)
        if on { send() }
    }
    private static func send() {
        let all = early
        early = []
        for event in all { event() }
    }

    /// A young player's events never serve ads. An adult gets back what this took only in start(), after the privacy message.
    static func audience(_ who: String) {
        if who == "adult" { return }
        serveAds(false)
        UserDefaults.standard.set(true, forKey: "forja_young")
    }

    /// In a game that calls set_audience, Analytics only starts here (Info.plist keeps it off): when the game said who is playing and,
    /// in an app with ads, the privacy message has its answer. The message itself tells Firebase what the player chose.
    static func start(_ who: String) {
        let keep = UserDefaults.standard
        if who != "adult" {
            // The last word about a young player is ours, not of the message.
            serveAds(false)
        } else if keep.bool(forKey: "forja_young") && keep.integer(forKey: "IABTCF_gdprApplies") != 1 {
            // Firebase remembers the choice, and doesn't tell it: an adult only gets back what audience() took. Not where Google's privacy
            // message is the law (it leaves this number for all the libraries): there the choice of the player rules.
            serveAds(true)
            keep.set(false, forKey: "forja_young")
        }
        Analytics.setAnalyticsCollectionEnabled(true)
        keep.set(true, forKey: "forja_analytics")
        on = true
        send()
    }

    private static func serveAds(_ yes: Bool) {
        let now: ConsentStatus = yes ? .granted : .denied
        Analytics.setConsent([.adStorage: now, .adUserData: now, .adPersonalization: now])
        Analytics.setUserProperty(yes ? "true" : "false", forName: AnalyticsUserPropertyAllowAdPersonalizationSignals)
    }
}
