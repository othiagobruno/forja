import CoreHaptics
import CoreMotion
import UIKit
import UserNotifications
#if GALLERY
import Photos
#endif
#if FIREBASE
import FirebaseCore
#endif

// The iPhone side of the bridge (forja_runtime/src/device.rs and forja_player/src/ios.rs). Each request of the engine has a number,
// a name and its data in JSON, and gets one answer, now or later: {"ok": true|false, ...}. The names and the answers are the ones of
// the Android app (ForjaNative.java); docs/MOBILE_SERVICES.md has the list.
//
// Everything here is on the main thread, where the phone's libraries want to be called. It is also the one that draws the game, so
// what takes long goes to another one.

/// The way back to the engine: a C function for each thing.
public struct Engine {
    public typealias Result = @convention(c) @Sendable (Int64, UnsafePointer<CChar>) -> Void
    public typealias Typed = @convention(c) @Sendable (UnsafePointer<CChar>, Int32) -> Void
    public typealias Keyboard = @convention(c) @Sendable (Float) -> Void
    public typealias Tilt = @convention(c) @Sendable (Float, Float, Float) -> Void
    public typealias Away = @convention(c) @Sendable (Bool) -> Void
    public typealias Warn = @convention(c) @Sendable (UnsafePointer<CChar>) -> Void
    public typealias Pack = @convention(c) @Sendable (UnsafePointer<CChar>, UnsafePointer<CChar>, Int64, Int64, UnsafePointer<CChar>, UnsafePointer<CChar>) -> Void

    /// The answer of a request.
    let result: Result
    /// Whole text of the open field. How: 0 typing, 1 confirmed, 2 closed the keyboard.
    let typed: Typed
    /// Height of the open keyboard, as a part of the height of the screen (0 = closed).
    let keyboard: Keyboard
    /// Gravity in the axes of the screen (x right, y up, z out of it), in m/s².
    let tilt: Tilt
    /// Something covers the game (an ad, a window of the phone), or it is back: the clock and the sound wait meanwhile.
    let away: Away
    /// A line in the Console.
    let warn: Warn
    /// How an extra file pack is: its name, state, bytes that arrived, total bytes, the folder with its files (empty = in the app) and the error.
    let pack: Pack
}
private(set) var engine: Engine?
func warn(_ text: String) { engine?.warn(text) }

/// The engine calls it once, on the main thread, before the app opens.
@c(forja_start)
public nonisolated func forjaStart(result: @escaping Engine.Result, typed: @escaping Engine.Typed, keyboard: @escaping Engine.Keyboard, tilt: @escaping Engine.Tilt,
                                   away: @escaping Engine.Away, warn: @escaping Engine.Warn, pack: @escaping Engine.Pack) {
    MainActor.assumeIsolated {
        engine = Engine(result: result, typed: typed, keyboard: keyboard, tilt: tilt, away: away, warn: warn, pack: pack)
        App.shared.listen()
    }
}

/// A request, from any thread. They are attended to in the order they came.
@c(forja_call)
public nonisolated func forjaCall(id: Int64, name: UnsafePointer<CChar>, json: UnsafePointer<CChar>) {
    let name = String(cString: name), json = String(cString: json)
    DispatchQueue.main.async {
        let data = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any]
        attend(Ask(id: id, name: name, data: data ?? [:]))
    }
}

/// A request of the game. It gets one answer, also when something goes wrong. Number 0: nobody waits for it.
struct Ask {
    let id: Int64
    let name: String
    let data: [String: Any]

    func text(_ key: String) -> String { data[key] as? String ?? "" }
    func number(_ key: String, _ otherwise: Double) -> Double { data[key] as? Double ?? otherwise }
    func yes(_ key: String) -> Bool { data[key] as? Bool ?? false }

    func ok(_ more: [String: Any] = [:]) { answer(more.merging(["ok": true]) { $1 }) }
    /// Why = "code: what happened and what to do", or only the sentence.
    func fail(_ why: String, _ more: [String: Any] = [:]) { answer(more.merging(["ok": false, "error": why]) { $1 }) }
    func answer(_ value: [String: Any]) {
        if id == 0 {
            if value["ok"] as? Bool == false { warn("\(name) failed: \(value["error"] ?? "")") }
            return
        }
        let json = try? JSONSerialization.data(withJSONObject: value)
        engine?.result(id, json.map { String(decoding: $0, as: UTF8.self) } ?? #"{"ok":false,"error":"the answer could not be written"}"#)
    }
}

private func attend(_ ask: Ask) {
    switch ask.name {
    case "vibrate": vibrate(ask)
    case "save_image": saveImage(ask)
    case "share": share(ask)
    case "open_url": open(ask, URL(string: ask.text("url")), none: "no app on this device opens this address")
    case "open_settings": open(ask, URL(string: UIApplication.openSettingsURLString), none: "this device didn't open the settings")
    case "copy_text":
        UIPasteboard.general.string = ask.text("text")
        ask.ok()
    case "tilt_start": Tilt.start(ask)
    case "tilt_stop": Tilt.stop(ask)
    case "keyboard.show": Keys.shared.show(ask)
    case "keyboard.hide": Keys.shared.hide(ask)
    case "notify.schedule": Notices.shared.schedule(ask)
    case "notify.cancel": Notices.shared.cancel(ask)
    case "push.ask": Notices.shared.allow(ask)
    case "push.opened": Notices.shared.opened(ask)
    case "audience.set": audience(ask)
    case "pack.states", "pack.fetch", "pack.remove": packs(ask)
    default: service(ask)
    }
}

/// Extra file packs. Without an address to download them from (ios.packs_url), in the simulator and in Test mode, the files came inside the
/// app: everything is ready at once.
private func packs(_ ask: Ask) {
    #if PACKS
    Packs.shared.call(ask)
    #else
    for name in ask.data["names"] as? [String] ?? [ask.text("name")] { engine?.pack(name, ask.name == "pack.remove" ? "not_installed" : "ready", 0, 0, "", "") }
    ask.ok()
    #endif
}

/// The services with a library of their own. Each one is a file that only goes into the games that turned it on (templates/ios-services).
private func service(_ ask: Ask) {
    let kind = String(ask.name.prefix { $0 != "." })
    switch kind {
    #if ADS
    case "ad", "consent": Ads.shared.call(ask)
    #endif
    #if STORE
    case "iap": Store.shared.call(ask)
    #endif
    #if LOGIN_GOOGLE || LOGIN_APPLE
    case "login": Login.shared.call(ask)
    #endif
    #if ANALYTICS
    case "analytics": Events.call(ask)
    #endif
    #if CRASHLYTICS
    case "crash": Crash.call(ask)
    #endif
    #if REMOTE_CONFIG
    case "remote": Remote.call(ask)
    #endif
    #if REVIEW
    case "review": Review.call(ask)
    #endif
    default:
        guard let (what, needs) = without[kind] else { ask.fail("This app does not have the '\(ask.name)' service"); return }
        ask.fail("sem_sdk: This app was made without \(what). It needs \(needs) in the project; build the app again after that (Test mode never has it)")
    }
}
/// What each service is called and what turns it on, for an app made without it.
private let without = [
    "ad": ("ads", "services.admob.ios_app_id"), "consent": ("ads", "services.admob.ios_app_id"),
    "iap": ("purchases", "services.store.products"),
    "login": ("sign-in", "services.login.google_ios_client_id or services.login.apple"),
    "analytics": ("Analytics", "services.firebase.ios and analytics"),
    "crash": ("Crashlytics", "services.firebase.ios and crashlytics"),
    "remote": ("Remote Config", "services.firebase.ios and remote_config"),
    "review": ("the rating window", "a script with ask_review()"),
]

/// Who is playing ("adult", "teen" or "child"): ads and Analytics each follow the rules of that age.
private func audience(_ ask: Ask) {
    let who = ask.text("who")
    #if ADS
    Ads.shared.audience(who)
    #endif
    #if ANALYTICS
    Events.audience(who)
    #if !ADS
    // With ads, Google's privacy message comes first, as its answer is also about Analytics: Ads starts it after that.
    Events.start(who)
    #endif
    #endif
    ask.ok()
}

// The app

/// A test app (`forja build ios_simulator`), not the one that goes to the App Store.
#if targetEnvironment(simulator)
let testApp = true
#else
let testApp = false
#endif

/// The services block of the game's forja.json (public ids only).
let services: [String: Any] = {
    let file = try? Data(contentsOf: Bundle.main.bundleURL.appendingPathComponent("assets/forja.json"))
    let all = file.flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]
    return all?["services"] as? [String: Any] ?? [:]
}()

/// What the phone tells about the app.
final class App: NSObject {
    static let shared = App()
    private var active = true
    /// What the services do when the player comes back to the game.
    var back: [() -> Void] = []

    func listen() {
        let n = NotificationCenter.default
        n.addObserver(self, selector: #selector(opened), name: UIApplication.didFinishLaunchingNotification, object: nil)
        n.addObserver(self, selector: #selector(left), name: UIApplication.willResignActiveNotification, object: nil)
        n.addObserver(self, selector: #selector(returned), name: UIApplication.didBecomeActiveNotification, object: nil)
        n.addObserver(Keys.shared, selector: #selector(Keys.moved), name: UIResponder.keyboardWillChangeFrameNotification, object: nil)
    }
    @objc private func opened() {
        #if FIREBASE
        // First of all: from here on Crashlytics sees the crashes. It reads GoogleService-Info.plist.
        FirebaseApp.configure()
        #endif
        Notices.shared.listen()
    }
    @objc private func left() {
        active = false
        away()
        Tilt.off()
    }
    @objc private func returned() {
        active = true
        away()
        Tilt.on()
        for f in back { f() }
    }
    func away() { engine?.away(!active || Cover.isOpen) }
}

/// The window of the game, which the engine made.
func window() -> UIWindow? {
    UIApplication.shared.connectedScenes.lazy.compactMap { ($0 as? UIWindowScene)?.windows.first }.first
}
/// The screen on top of all the others: the next one opens over it.
func top() -> UIViewController? {
    var v = window()?.rootViewController
    while let next = v?.presentedViewController, !next.isBeingDismissed { v = next }
    return v
}
/// Something for later, still on the main thread.
@discardableResult
func after(_ seconds: Double, _ f: @escaping () -> Void) -> Task<Void, Never> {
    Task {
        try? await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
        if !Task.isCancelled { f() }
    }
}

/// A screen of this same app over the game: an ad, the privacy message, Google's window, sharing. The game would go on under it, so the
/// engine is told to wait. The phone's own windows (buying, a permission) don't need this: they pause the app by themselves.
enum Cover {
    private(set) static var isOpen = false
    private static var look: Task<Void, Never>?

    /// Silent = what to do if that screen goes away without a word. The game never stays waiting.
    static func open(silent: @escaping () -> Void = {}) {
        isOpen = true
        App.shared.away()
        watch(2, clear: 0, silent)
    }
    static func close() {
        look?.cancel()
        look = nil
        isOpen = false
        App.shared.away()
    }
    private static func watch(_ seconds: Double, clear: Int, _ silent: @escaping () -> Void) {
        look?.cancel()
        look = after(seconds) {
            let nothing = UIApplication.shared.applicationState == .active && window()?.rootViewController?.presentedViewController == nil
            if nothing && clear == 3 {
                close()
                silent()
            } else {
                watch(0.5, clear: nothing ? clear + 1 : 0, silent)
            }
        }
    }
}

// Vibration

private func vibrate(_ ask: Ask) {
    let seconds = min(max(ask.number("ms", 35), 5), 1000) / 1000, strength = Float(min(max(ask.number("strength", 0.6), 0), 1))
    Task {
        do {
            try await Haptics.shared.play(seconds: seconds, strength: strength)
            ask.ok()
        } catch {
            ask.fail(error.localizedDescription)
        }
    }
}
/// Away from the main thread: waking up the motor takes a moment, and the game would skip a frame.
private actor Haptics {
    static let shared = Haptics()
    private var motor: CHHapticEngine?

    func play(seconds: Double, strength: Float) throws {
        // An iPad has none, and that is not an error of the game.
        guard CHHapticEngine.capabilitiesForHardware().supportsHaptics else { return }
        do {
            let motor = try self.motor ?? CHHapticEngine()
            self.motor = motor
            motor.playsHapticsOnly = true
            motor.isAutoShutdownEnabled = true
            try motor.start()
            let force = CHHapticEventParameter(parameterID: .hapticIntensity, value: strength)
            let buzz = CHHapticEvent(eventType: .hapticContinuous, parameters: [force], relativeTime: 0, duration: seconds)
            try motor.makePlayer(with: CHHapticPattern(events: [buzz], parameters: [])).start(atTime: CHHapticTimeImmediate)
        } catch {
            motor = nil // The next one starts from zero.
            throw error
        }
    }
}

// Pictures, sharing and links

/// The picture of the request: a file (a photo of the screen) or one of the game's, inside the app.
private func picture(_ ask: Ask) -> URL {
    ask.yes("asset") ? Bundle.main.bundleURL.appendingPathComponent("assets/" + ask.text("path")) : URL(fileURLWithPath: ask.text("path"))
}

private func saveImage(_ ask: Ask) {
    #if GALLERY
    let from = picture(ask), name = "\(ask.text("name"))_\(Int(Date().timeIntervalSince1970 * 1000)).\(from.pathExtension)"
    Task {
        // Only to add: the game never sees the photos of the player.
        guard await PHPhotoLibrary.requestAuthorization(for: .addOnly) == .authorized else { ask.fail("permission"); return }
        do {
            try await PHPhotoLibrary.shared().performChanges { @Sendable in
                let options = PHAssetResourceCreationOptions()
                options.originalFilename = name
                PHAssetCreationRequest.forAsset().addResource(with: .photo, fileURL: from, options: options)
            }
            ask.ok()
        } catch {
            ask.fail("The gallery did not accept the image: \(error.localizedDescription)")
        }
    }
    #else
    ask.fail("sem_sdk: This app was made without the gallery. It needs a script with save_image() in the project; build the app again after that")
    #endif
}

private func share(_ ask: Ask) {
    guard let over = top() else { ask.fail("The game is not on the screen yet. Try again in a moment"); return }
    var items: [Any] = []
    if !ask.text("text").isEmpty { items.append(ask.text("text")) }
    if !ask.text("path").isEmpty {
        // A copy with the name that the other person gets.
        let from = picture(ask), dir = FileManager.default.temporaryDirectory.appendingPathComponent("forja_share")
        let to = dir.appendingPathComponent("\(ask.text("name")).\(from.pathExtension)")
        do {
            try? FileManager.default.removeItem(at: dir)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            try FileManager.default.copyItem(at: from, to: to)
        } catch {
            ask.fail("Could not prepare the image: \(error.localizedDescription)")
            return
        }
        items.append(to)
    }
    let sheet = UIActivityViewController(activityItems: items, applicationActivities: nil)
    // Without the reason in forja.json (ios.usage.photos_add), the iPhone closes the game of who chooses to save the image.
    if Bundle.main.object(forInfoDictionaryKey: "NSPhotoLibraryAddUsageDescription") == nil { sheet.excludedActivityTypes = [.saveToCameraRoll] }
    // On an iPad it is a balloon, which has to come out of somewhere: the middle of the screen.
    sheet.popoverPresentationController?.sourceView = over.view
    sheet.popoverPresentationController?.sourceRect = CGRect(x: over.view.bounds.midX, y: over.view.bounds.midY, width: 0, height: 0)
    sheet.popoverPresentationController?.permittedArrowDirections = []
    sheet.completionWithItemsHandler = { _, _, _, _ in Cover.close() }
    Cover.open()
    over.present(sheet, animated: true)
    ask.ok()
}

/// A web page, an e-mail or the settings, in the app that the person uses for it. The engine only lets http, https and mailto through.
private func open(_ ask: Ask, _ url: URL?, none: String) {
    guard let url else { ask.fail(none); return }
    Task {
        if await UIApplication.shared.open(url) { ask.ok() } else { ask.fail(none) }
    }
}

// Tilt

/// The gravity sensor. It is only on while a tilt component of the scene wants it and the game is on the screen.
enum Tilt {
    private static let motion = CMMotionManager()
    private static var wanted = false

    fileprivate static func start(_ ask: Ask) {
        guard motion.isDeviceMotionAvailable else { ask.fail("This device has no tilt sensor"); return }
        wanted = true
        on()
        ask.ok()
    }
    fileprivate static func stop(_ ask: Ask) {
        wanted = false
        off()
        ask.ok()
    }
    static func on() {
        guard wanted, !motion.isDeviceMotionActive else { return }
        motion.deviceMotionUpdateInterval = 1 / 60
        motion.startDeviceMotionUpdates(to: .main) { now, _ in
            if let g = now?.gravity { send(g) }
        }
    }
    static func off() { motion.stopDeviceMotionUpdates() }

    /// From the axes of the phone to the ones of the screen, with Android's numbers: a phone standing up has +9.8 in y.
    private static func send(_ g: CMAcceleration) {
        let scene = window()?.windowScene
        let side = if #available(iOS 16, *) { scene?.effectiveGeometry.interfaceOrientation } else { scene?.interfaceOrientation }
        let (x, y) = switch side {
        case .landscapeRight: (-g.y, g.x)
        case .landscapeLeft: (g.y, -g.x)
        case .portraitUpsideDown: (-g.x, -g.y)
        default: (g.x, g.y)
        }
        engine?.tilt(Float(x * -9.81), Float(y * -9.81), Float(g.z * -9.81))
    }
}

// Keyboard

/// The phone's keyboard for the text_field of the game: a field that nobody sees gets the letters (with accents, correction and paste)
/// and its whole text goes to the engine at each change.
final class Keys: NSObject, UITextFieldDelegate {
    static let shared = Keys()
    /// Made at the first use: this object exists before the app opens, and the phone's screens can't.
    private lazy var field = UITextField(frame: CGRect(x: 0, y: 0, width: 1, height: 1))
    private var most = 64
    private var isOpen = false
    private var covered: Float = 0

    fileprivate func show(_ ask: Ask) {
        guard let view = window()?.rootViewController?.view else { ask.fail("The game is not on the screen yet. Try again in a moment"); return }
        if field.superview == nil {
            field.delegate = self
            field.textColor = .clear
            field.tintColor = .clear
            field.returnKeyType = .done
            field.addTarget(self, action: #selector(changed), for: .editingChanged)
            view.addSubview(field)
        }
        most = max(1, Int(ask.number("max", 64)))
        let number = ask.yes("number"), secret = ask.yes("password")
        field.isSecureTextEntry = secret
        field.keyboardType = number ? .numberPad : .default
        field.autocorrectionType = secret ? .no : .default
        // The keyboard of numbers has no key to finish.
        field.inputAccessoryView = number ? bar() : nil
        field.text = ask.text("text")
        isOpen = true
        if field.isFirstResponder { field.reloadInputViews() } else { field.becomeFirstResponder() }
        ask.ok()
    }
    fileprivate func hide(_ ask: Ask) {
        if isOpen {
            isOpen = false
            field.resignFirstResponder()
        }
        ask.ok()
    }
    private func bar() -> UIToolbar {
        let b = UIToolbar(frame: CGRect(x: 0, y: 0, width: 320, height: 44))
        b.items = [UIBarButtonItem(systemItem: .flexibleSpace), UIBarButtonItem(barButtonSystemItem: .done, target: self, action: #selector(done))]
        return b
    }

    @objc private func changed() {
        // While an accent or a Chinese word is being made, the text is not cut.
        if field.markedTextRange == nil, let t = field.text, t.count > most { field.text = String(t.prefix(most)) }
        if isOpen { engine?.typed(field.text ?? "", 0) }
    }
    @objc private func done() { close(1) }
    func textFieldShouldReturn(_ field: UITextField) -> Bool {
        close(1)
        return false
    }
    /// The person hid the keyboard: the field of the game closes without confirming, and keeps the text.
    func textFieldDidEndEditing(_ field: UITextField) { close(2) }
    private func close(_ how: Int32) {
        guard isOpen else { return }
        isOpen = false
        engine?.typed(field.text ?? "", how)
        field.resignFirstResponder()
    }

    /// How much of the screen the keyboard covers from now on.
    @objc func moved(_ n: Notification) {
        guard let w = window(), let r = n.userInfo?[UIResponder.keyboardFrameEndUserInfoKey] as? CGRect else { return }
        let keys = w.convert(r, from: w.screen.coordinateSpace), screen = w.bounds
        // A small keyboard that floats on the iPad covers no field.
        let now = screen.height > 0 && keys.width > screen.width * 0.9 ? Float(max(0, screen.maxY - keys.minY) / screen.height) : 0
        if now != covered {
            covered = now
            engine?.keyboard(now)
        }
    }
}

// Notifications

final class Notices: NSObject, UNUserNotificationCenterDelegate {
    static let shared = Notices()
    private let center = UNUserNotificationCenter.current()
    /// Data of the notification that opened the game, read once by push.opened.
    private var data: String?

    func listen() { center.delegate = self }

    fileprivate func schedule(_ ask: Ask) {
        let id = Int(ask.number("id", Double(Int(Date().timeIntervalSince1970 * 1000) & 0x7fff_ffff)))
        let c = UNMutableNotificationContent()
        c.title = ask.text("title")
        c.body = ask.text("text")
        c.sound = .default
        let data = try? JSONSerialization.data(withJSONObject: ask.data["data"] as? [String: Any] ?? [:])
        c.userInfo = [Self.key: String(decoding: data ?? Data("{}".utf8), as: UTF8.self)]
        let when = UNTimeIntervalNotificationTrigger(timeInterval: max(1, ask.number("seconds", 60)), repeats: false)
        Task {
            do {
                try await center.add(UNNotificationRequest(identifier: "forja-\(id)", content: c, trigger: when))
                ask.ok(["id": id])
            } catch {
                ask.fail("The notification was not scheduled: \(error.localizedDescription)")
            }
        }
    }
    fileprivate func cancel(_ ask: Ask) {
        center.removeAllPendingNotificationRequests()
        center.removeAllDeliveredNotifications()
        ask.ok()
    }
    /// The iPhone asks only once. After that, it answers what the person chose, there or in the settings.
    fileprivate func allow(_ ask: Ask) {
        Task {
            do { ask.ok(["granted": try await center.requestAuthorization(options: [.alert, .sound, .badge])]) } catch { ask.fail(error.localizedDescription) }
        }
    }
    fileprivate func opened(_ ask: Ask) {
        let o = data.flatMap { try? JSONSerialization.jsonObject(with: Data($0.utf8)) }
        data = nil
        ask.ok(["data": o ?? NSNull()])
    }

    private static nonisolated let key = "forja_push"
    /// It also shows up with the game open, as on Android.
    nonisolated func userNotificationCenter(_ c: UNUserNotificationCenter, willPresent n: UNNotification, withCompletionHandler show: @escaping (UNNotificationPresentationOptions) -> Void) {
        show([.banner, .list, .sound])
    }
    nonisolated func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        let text = r.notification.request.content.userInfo[Self.key] as? String
        if Thread.isMainThread { MainActor.assumeIsolated { data = text } } else { DispatchQueue.main.async { self.data = text } }
        done()
    }
}
