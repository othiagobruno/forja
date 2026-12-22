import AppTrackingTransparency
import GoogleMobileAds
import UIKit
import UserMessagingPlatform

// Ads (AdMob) and Google's privacy message (UMP). Forja copies this file into the game's Swift package only when forja.json has
// services.admob.ios_app_id, together with the two libraries (crates/forja_cli/src/iphone.rs); without it, ForjaNative answers
// "sem_sdk". What each request answers: docs/MOBILE_SERVICES.md.
//
// The order is always who is playing, the privacy message, Apple's question about tracking, the library and then the first ad. What is
// asked too early waits.
final class Ads: NSObject {
    static let shared = Ads()

    private enum Kind: String { case banner, interstitial, rewarded }
    /// Google's test ads. A test app never shows the game's own ones: clicking on them can suspend the AdMob account.
    private static let test: [Kind: String] = [
        .banner: "ca-app-pub-3940256099942544/2934735716",
        .interstitial: "ca-app-pub-3940256099942544/4411468910",
        .rewarded: "ca-app-pub-3940256099942544/1712485313",
    ]

    /// "adult", "teen" or "child"; empty while the game says nothing.
    private var who = ""
    private var young: Bool { who == "teen" || who == "child" }
    /// The privacy message is being asked for or is on the screen, and the consent.ask requests that wait for it.
    private var asking = false
    /// Counts the times the message was asked for: an answer that comes twice only counts once.
    private var round = 0
    private var consents: [Ask] = []
    private enum Library { case off, starting, on }
    private var library = Library.off
    /// Goes up with another age or another choice: an ad that was asked for before doesn't count any more.
    private var turn = 0

    private struct Ad {
        let screen: any FullScreenPresentingAd
        let since = Date()
        var age: TimeInterval { Date().timeIntervalSince(since) }
    }
    /// The ad of each kind that is ready. One at a time: each one waiting is a page with a video in the memory of the game.
    private var ready: [Kind: Ad] = [:]
    private var loading: Set<Kind> = []
    private var failures: [Kind: Int] = [:]
    /// ad.load requests whose ad didn't come yet.
    private var waiting: [Kind: [Ask]] = [:]
    /// An ad older than an hour is not paid. Another one takes its place a little before that.
    private static let old: TimeInterval = 60 * 60, renew: TimeInterval = 55 * 60

    /// The ad.show of the ad on the screen now, the ad and whether it already gave the reward.
    private var showing: (ask: Ask, ad: Ad)?
    private var earned = false

    private var banner: BannerView?
    /// Where the banner goes; nil = the game doesn't want it now.
    private var place: String?
    private var bannerHere = false
    private var bannerFailures = 0
    private var bannerAsks: [Ask] = []
    private var bannerPins: [NSLayoutConstraint] = []
    /// A banner hidden for a while leaves the memory; a menu that closes and opens again keeps the same one.
    private static let keepHidden = 60.0
    /// With automatic refresh in AdMob (30 to 120 s) the library tries a banner that failed again; without it, we do.
    private static let bannerAgain = 150.0

    private override init() {
        super.init()
        App.shared.back.append { [weak self] in self?.renewOld() }
    }

    func call(_ ask: Ask) {
        let kind = Kind(rawValue: ask.text("type"))
        switch (ask.name, kind) {
        case ("consent.ask", _): consent(ask)
        case ("consent.options", _): options(ask)
        case ("ad.load", let kind?): load(ask, kind)
        case ("ad.show", .banner): showBanner(ask)
        case ("ad.show", let kind?): show(ask, kind)
        case ("ad.hide", _):
            hideBanner()
            ask.ok()
        default: ask.fail("Unknown ad request: \(ask.name) \(ask.text("type"))")
        }
    }

    func audience(_ now: String) {
        if now == who { return }
        who = now
        startOver()
    }

    // Privacy message

    /// Asks Google whether this player has to choose, and shows the message if so. AdMob only starts after a yes.
    private func consent(_ ask: Ask?) {
        if let ask { consents.append(ask) }
        if asking { return }
        asking = true
        round += 1
        let info = ConsentInformation.shared, about = RequestParameters(), round = round, who = who
        about.isTaggedForUnderAgeOfConsent = young
        info.requestConsentInfoUpdate(with: about) { error in Task { @MainActor in await self.updated(error, round, who) } }
        // What the player chose another day already counts while the update comes.
        if info.canRequestAds { start() }
    }
    private func updated(_ error: Error?, _ round: Int, _ about: String) async {
        let info = ConsentInformation.shared
        guard error == nil && info.consentStatus == .required && info.formStatus == .available else { asked(error, round, about); return }
        do {
            let form = try await ConsentForm.load()
            // Closed without a word: what the player chose, if anything, is in ConsentInformation.
            Cover.open { self.asked(nil, round, about) }
            defer { Cover.close() }
            try await form.present(from: top())
            asked(nil, round, about)
        } catch {
            asked(error, round, about)
        }
    }
    private func asked(_ error: Error?, _ round: Int, _ about: String) {
        if !asking || round != self.round { return }
        asking = false
        // Another age in the meantime: the rules are other ones, so Google is asked again.
        if about != who { consent(nil); return }
        if let error { warn("privacy message: \(error.localizedDescription)") }
        // Without an answer nothing starts, Analytics included. Whoever asks for an ad later (or the next time the game opens) tries again.
        if ConsentInformation.shared.canRequestAds {
            #if ANALYTICS
            // Here and not before: the message is also about it. In a game that never says who is playing, it started by itself.
            if !who.isEmpty { Events.start(who) }
            #endif
            start()
        } else {
            none("no_consent: \(error?.localizedDescription ?? "The player didn't choose in the privacy message")")
        }
        for ask in consents { ask.ok(privacy()) }
        consents = []
    }
    private func privacy() -> [String: Any] {
        let info = ConsentInformation.shared
        return ["ads": info.canRequestAds, "privacy_options": info.privacyOptionsRequirementStatus == .required]
    }

    /// The button of the options menu: the player changes the choice.
    private func options(_ ask: Ask) {
        Task {
            Cover.open()
            defer { Cover.close() }
            do {
                try await ConsentForm.presentPrivacyOptionsForm(from: top())
                startOver()
                ask.ok(privacy())
            } catch {
                ask.fail(error.localizedDescription)
            }
        }
    }

    /// Another age or another choice: the ads already here were asked for with the old one.
    private func startOver() {
        turn += 1
        guard library == .on else { return }
        configure()
        ready = [:]
        loading = []
        failures = [:]
        for kind in waiting.keys { fetch(kind) }
        if banner != nil {
            dropBanner()
            if place != nil { newBanner() }
        }
    }

    // Library

    private func start() {
        guard library == .off else { return }
        library = .starting
        Task {
            await tracking()
            configure()
            // The game takes care of the sound: an ad doesn't change how the phone plays it.
            MobileAds.shared.audioVideoManager.isAudioSessionApplicationManaged = true
            _ = await MobileAds.shared.start()
            library = .on
            configure()
            for kind in waiting.keys { fetch(kind) }
            if place != nil { newBanner() }
        }
    }
    /// Apple's question about tracking. Only for adults, once, and only if the game says why (ios.usage.tracking in forja.json).
    private func tracking() async {
        guard !young, Bundle.main.object(forInfoDictionaryKey: "NSUserTrackingUsageDescription") != nil else { return }
        // It only shows up with nothing over the game; asked too early, the iPhone answers by itself.
        while ATTrackingManager.trackingAuthorizationStatus == .notDetermined {
            if UIApplication.shared.applicationState == .active && !Cover.isOpen { _ = await ATTrackingManager.requestTrackingAuthorization(); return }
            try? await Task.sleep(nanoseconds: 500_000_000)
        }
    }

    private func configure() {
        let c = MobileAds.shared.requestConfiguration
        c.ageRestrictedTreatment = who == "child" ? .child : who == "teen" ? .teen : .unspecified
        c.maxAdContentRating = who == "child" ? .general : nil
        c.publisherPrivacyPersonalizationState = young ? .disabled : .default
        // A game that knows where the player is, for another reason, doesn't tell the ads.
        c.coarseLocationCollectionEnabled = false
    }
    private func request() -> Request {
        let r = Request()
        if young {
            // No ad chosen by what the person did in other apps.
            let x = Extras()
            x.additionalParameters = ["npa": "1"]
            r.register(x)
        }
        return r
    }
    private func unit(_ kind: Kind) -> String? {
        if testApp { return Self.test[kind] }
        let unit = (services["admob"] as? [String: Any])?["units"] as? [String: [String: String]]
        return unit?[kind.rawValue]?["ios"]?.trimmingCharacters(in: .whitespaces).nonEmpty
    }
    private func noUnit(_ kind: Kind) -> String { "no_unit: forja.json has no AdMob ad unit for this on iPhone (services.admob.units.\(kind.rawValue).ios)" }

    // Interstitial and rewarded

    private func load(_ ask: Ask, _ kind: Kind) {
        waiting[kind, default: []].append(ask)
        if library == .on { fetch(kind) }
        // The privacy message didn't work last time (no internet, for example): another try.
        else if library == .off && !asking { consent(nil) }
    }

    /// Gets an ad of this kind, if there isn't a good one already. When it fails it tries again, less and less often.
    private func fetch(_ kind: Kind) {
        if kind == .banner || ready[kind].map({ $0.age < Self.renew }) == true { answer(kind); return }
        guard let unit = unit(kind) else { answer(kind, noUnit(kind)); return }
        if !loading.insert(kind).inserted { return }
        let turn = turn, request = request()
        Task {
            do {
                let screen: any FullScreenPresentingAd = kind == .rewarded ? try await RewardedAd.load(with: unit, request: request) : try await InterstitialAd.load(with: unit, request: request)
                if turn != self.turn { return }
                loading.remove(kind)
                failures[kind] = nil
                ready[kind] = Ad(screen: screen)
                answer(kind)
                after(Self.renew) { if turn == self.turn { self.renewOld() } }
            } catch {
                if turn != self.turn { return }
                loading.remove(kind)
                let n = failures[kind, default: 0]
                failures[kind] = n + 1
                warn("ad \(kind.rawValue): \(error.localizedDescription) (tries again by itself)")
                after(min(30 * pow(2, Double(n)), 600)) { if turn == self.turn && (self.waiting[kind] != nil || self.ready[kind] != nil) { self.fetch(kind) } }
            }
        }
    }
    /// The ads that got old while they waited, also with the phone asleep.
    private func renewOld() {
        guard library == .on else { return }
        for (kind, ad) in ready where ad.age >= Self.renew { fetch(kind) }
    }
    /// To everyone waiting for an ad of this kind.
    private func answer(_ kind: Kind, _ why: String? = nil) {
        for ask in waiting.removeValue(forKey: kind) ?? [] { if let why { ask.fail(why) } else { ask.ok() } }
    }
    /// There will be no ads for now: who waits for one knows it, and the game asks again later.
    private func none(_ why: String) {
        for kind in waiting.keys { answer(kind, why) }
        bannerAnswer(why)
    }

    private func show(_ ask: Ask, _ kind: Kind) {
        if showing != nil { ask.fail("another ad is on the screen", ["result": "failed"]); return }
        guard library == .on, let over = top(), let ad = ready.removeValue(forKey: kind), ad.age < Self.old else {
            ask.fail("no ad is ready; ask ad_ready(\"\(kind.rawValue)\") first", ["result": "failed"])
            return
        }
        showing = (ask, ad)
        earned = false
        ad.screen.fullScreenContentDelegate = self
        // An ad that closed without a word doesn't leave the game waiting.
        Cover.open { self.end(ad, self.earned ? "rewarded" : "closed") }
        if let ad = ad.screen as? RewardedAd { ad.present(from: over) { self.earned = true } } else { (ad.screen as? InterstitialAd)?.present(from: over) }
    }
    private func end(_ ad: Ad, _ result: String) {
        guard let now = showing, now.ad.screen === ad.screen else { return }
        showing = nil
        Cover.close()
        if result == "failed" { now.ask.fail("the ad didn't open", ["result": result]) } else { now.ask.ok(["result": result]) }
    }

    // Banner

    private func showBanner(_ ask: Ask) {
        place = ask.text("place")
        bannerAsks.append(ask)
        guard library == .on else {
            if library == .off && !asking { consent(nil) }
            return // It shows up by itself when the library starts.
        }
        guard let banner else { newBanner(); return }
        pin(banner)
        banner.isHidden = false
        if bannerHere { bannerAnswer(nil) }
    }

    private func newBanner() {
        guard let unit = unit(.banner) else { bannerAnswer(noUnit(.banner)); return }
        guard let screen = window()?.rootViewController else { bannerAnswer("The game is not on the screen yet"); return }
        let v = BannerView(adSize: AdSizeBanner)
        v.adUnitID = unit
        v.rootViewController = screen
        v.delegate = self
        v.translatesAutoresizingMaskIntoConstraints = false
        banner = v
        bannerHere = false
        screen.view.addSubview(v)
        pin(v)
        v.load(request())
    }
    /// The side or the corner of the screen that the game chose, out of the notch and of the line at the bottom.
    private func pin(_ v: BannerView) {
        guard let area = v.superview?.safeAreaLayoutGuide else { return }
        let place = place ?? "bottom"
        NSLayoutConstraint.deactivate(bannerPins)
        bannerPins = [
            place.hasPrefix("top") ? v.topAnchor.constraint(equalTo: area.topAnchor) : v.bottomAnchor.constraint(equalTo: area.bottomAnchor),
            place.hasSuffix("left") ? v.leftAnchor.constraint(equalTo: area.leftAnchor)
                : place.hasSuffix("right") ? v.rightAnchor.constraint(equalTo: area.rightAnchor) : v.centerXAnchor.constraint(equalTo: area.centerXAnchor),
        ]
        NSLayoutConstraint.activate(bannerPins)
    }
    /// nil = the banner is on the screen.
    private func bannerAnswer(_ why: String?) {
        let asks = bannerAsks
        bannerAsks = []
        for ask in asks { if let why { ask.fail(why, ["result": "failed"]) } else { ask.ok() } }
    }

    private func hideBanner() {
        place = nil
        bannerAnswer(nil)
        guard let v = banner else { return }
        v.isHidden = true
        after(Self.keepHidden) { if self.banner === v && self.place == nil { self.dropBanner() } }
    }
    private func dropBanner() {
        banner?.removeFromSuperview()
        banner = nil
        bannerPins = []
    }
}

extension Ads: FullScreenContentDelegate {
    func adDidDismissFullScreenContent(_ screen: any FullScreenPresentingAd) {
        guard let ad = showing?.ad, ad.screen === screen else { return }
        // The reward can still come a moment after the ad closes.
        if earned { end(ad, "rewarded") } else { after(0.3) { self.end(ad, self.earned ? "rewarded" : "closed") } }
    }
    func ad(_ screen: any FullScreenPresentingAd, didFailToPresentFullScreenContentWithError error: any Error) {
        warn("ad: \(error.localizedDescription)")
        if let ad = showing?.ad, ad.screen === screen { end(ad, "failed") }
    }
}

extension Ads: BannerViewDelegate {
    func bannerViewDidReceiveAd(_ v: BannerView) {
        guard v === banner else { return }
        bannerHere = true
        bannerAnswer(nil)
    }
    func bannerView(_ v: BannerView, didFailToReceiveAdWithError error: any Error) {
        guard v === banner else { return }
        bannerAnswer(error.localizedDescription)
        // Only the last failure, with nothing after it, makes us try again.
        bannerFailures += 1
        let n = bannerFailures
        after(Self.bannerAgain) { if v === self.banner && self.place != nil && !self.bannerHere && n == self.bannerFailures { v.load(self.request()) } }
    }
}

private extension String {
    var nonEmpty: String? { isEmpty ? nil : self }
}
