import StoreKit
#if ANALYTICS
import FirebaseAnalytics
#endif

// Purchases (StoreKit 2, which is in the iPhone itself). Forja copies this file into the game's Swift package only when forja.json has
// products (services.store.products); without it, ForjaNative answers "sem_sdk".
//
// The way of a purchase: iap.buy opens Apple's window and answers with the receipt; the game (or its server) gives the product;
// iap.finish tells Apple that it was given. What nobody finished comes back each time the game opens. A purchase can also arrive with
// nobody waiting: approved by a parent later, or the game closed in the middle. It goes in iap.watch.
final class Store {
    static let shared = Store()

    private var products: [String: Product] = [:]
    /// The product of the iap.buy in progress.
    private var buying: String?
    /// The open iap.watch, and the purchases that wait for the next one.
    private var watching: Ask?
    private var late: [[String: Any]] = []
    /// Purchases that the game already has in this session.
    private var told: Set<UInt64> = []
    private var listening: Task<Void, Never>?

    private init() {
        App.shared.back.append { [weak self] in if self?.watching != nil { self?.look() } }
    }

    func call(_ ask: Ask) {
        switch ask.name {
        case "iap.products": Task { await products(ask) }
        case "iap.buy": buy(ask)
        case "iap.owned": Task { await owned(ask, restore: false) }
        case "iap.restore": Task { await owned(ask, restore: true) }
        case "iap.finish": finish(ask)
        default:
            watching = ask
            send()
            listen()
            look()
        }
    }

    // Products

    private func products(_ ask: Ask) async {
        let ids = ask.data["ids"] as? [String] ?? []
        do {
            for p in try await Product.products(for: ids) { products[p.id] = p }
            ask.ok(["products": ids.compactMap { products[$0] }.map { ["id": $0.id, "title": $0.displayName, "price": $0.displayPrice] }])
        } catch {
            ask.fail(Self.words(error))
        }
    }

    // Buying

    private func buy(_ ask: Ask) {
        let id = ask.text("id")
        // Taken now: two quick taps don't open two windows.
        if buying != nil { ask.fail("busy: another purchase is open", ["result": "failed"]); return }
        buying = id
        Task {
            defer { buying = nil }
            do {
                guard AppStore.canMakePayments else { throw Product.PurchaseError.purchaseNotAllowed }
                if products[id] == nil { products[id] = try await Product.products(for: [id]).first }
                guard let product = products[id] else {
                    ask.fail("not_for_sale: The App Store doesn't know the product '\(id)'. Create it in App Store Connect, with the paid apps agreement signed", ["result": "failed"])
                    return
                }
                // Given another day, and Apple didn't hear about it: open, it would come back now in place of a new one.
                for await case .verified(let t) in Transaction.unfinished where Kept.given.has(t) { await t.finish() }
                switch try await open(product) {
                case .success(let sealed):
                    guard case .verified(let t) = sealed else { ask.fail("store_error: The signature of this purchase isn't Apple's", ["result": "failed"]); return }
                    // Nothing was paid now: Apple brought back one that the game already gave.
                    if Kept.given.has(t) {
                        await t.finish()
                        ask.fail(t.productType == .consumable ? "busy: The App Store is still closing the last purchase of this product. Try again in a minute"
                            : "owned: this player already has this product; restore_purchases() brings it back", ["result": "failed"])
                        return
                    }
                    told.insert(t.id)
                    report(t)
                    ask.ok(["result": "ok", "receipt": Self.receipt(sealed, t)])
                case .pending: ask.ok(["result": "pending"])
                case .userCancelled: ask.answer(["ok": false, "result": "cancelled"])
                @unknown default: ask.fail("store_error: The App Store gave an answer that this app doesn't know", ["result": "failed"])
                }
            } catch StoreKitError.userCancelled {
                ask.answer(["ok": false, "result": "cancelled"])
            } catch {
                ask.fail(Self.words(error), ["result": "failed"])
            }
        }
    }
    /// Apple's window opens over the screen of the game.
    private func open(_ product: Product) async throws -> Product.PurchaseResult {
        if #available(iOS 18.2, *), let over = top() { return try await product.purchase(confirmIn: over) }
        if #available(iOS 17, *), let scene = window()?.windowScene { return try await product.purchase(confirmIn: scene) }
        return try await product.purchase()
    }
    /// "code: what happened and what to do".
    private static func words(_ error: Error) -> String {
        switch error {
        case StoreKitError.networkError: "no_internet: The App Store didn't answer. Check the internet connection and try again"
        case StoreKitError.notAvailableInStorefront, Product.PurchaseError.productUnavailable:
            "not_for_sale: The App Store doesn't sell this product here. Check its state and its countries in App Store Connect"
        case Product.PurchaseError.purchaseNotAllowed: "no_store: Purchases are turned off on this device, in the settings (Screen Time)"
        default: "store_error: The App Store answered \(error.localizedDescription)"
        }
    }

    // Purchases already made

    private static func receipt(_ sealed: VerificationResult<Transaction>, _ t: Transaction) -> [String: Any] {
        // The numbers go as text: they are too long for the ones of a script.
        ["store": "apple", "product": t.productID, "signed_transaction": sealed.jwsRepresentation, "transaction_id": String(t.id),
         "original_transaction_id": String(t.originalID), "quantity": t.purchasedQuantity]
    }
    /// The subscription went on by itself: nothing for the game to give.
    private static func renewed(_ t: Transaction) -> Bool {
        if #available(iOS 17, *) { return t.reason == .renewal }
        // Who subscribes again after a while gets a new number too: only the reason tells it from a renewal.
        return t.reasonStringRepresentation == "RENEWAL"
    }

    /// Permanent products and active subscriptions. When restoring, with the receipts and also what the game didn't finish yet.
    private func owned(_ ask: Ask, restore: Bool) async {
        if restore {
            // Asks for the password of the Apple account, so it is only for the button that the player touches.
            do { try await AppStore.sync() } catch { ask.fail(Self.words(error)); return }
        }
        var open: Set<UInt64> = []
        for await case .verified(let t) in Transaction.unfinished where !Self.renewed(t) && !Kept.given.has(t) { open.insert(t.id) }
        var owned: [String] = [], receipts: [[String: Any]] = [], doubt = false
        for await sealed in Transaction.currentEntitlements {
            guard case .verified(let t) = sealed else { doubt = true; continue }
            guard t.productType != .consumable, t.revocationDate == nil, restore || !open.contains(t.id) else { continue }
            owned.append(t.productID)
            receipts.append(Self.receipt(sealed, t))
            if restore { told.insert(t.id) }
        }
        if doubt && owned.isEmpty { ask.fail("store_error: The signature of a purchase isn't Apple's"); return }
        // "partial": the game doesn't take away what isn't in the list, because the player may have paid for it.
        var answer: [String: Any] = ["owned": owned, "partial": doubt]
        if restore { answer["receipts"] = receipts }
        ask.ok(answer)
    }

    /// What Apple tells while the game is open: paid later, bought on another device, subscribed again in the settings.
    private func listen() {
        if listening != nil { return }
        listening = Task {
            for await t in Transaction.updates {
                await arrived(t)
                send()
            }
        }
    }
    /// Purchases that were paid and that nobody finished: the ones the game doesn't know yet go to it.
    private func look() {
        Task {
            for await t in Transaction.unfinished { await arrived(t) }
            send()
        }
    }
    private func arrived(_ sealed: VerificationResult<Transaction>) async {
        guard case .verified(let t) = sealed else { warn("store: a purchase whose signature isn't Apple's was left out"); return }
        // The money went back, the subscription went on by itself, or the game already gave it: nothing more to give.
        if t.revocationDate != nil || Self.renewed(t) || Kept.given.has(t) { await t.finish(); return }
        // The one being bought now answers its own iap.buy.
        if t.productID == buying || !told.insert(t.id).inserted { return }
        report(t)
        late.append(["id": t.productID, "receipt": Self.receipt(sealed, t)])
    }
    private func send() {
        guard let ask = watching, !late.isEmpty else { return }
        watching = nil
        ask.ok(["purchases": late])
        late = []
    }

    /// Tells Analytics, once for each purchase and only when it is on. Its library only sees by itself the ones of Apple's old store.
    private func report(_ t: Transaction) {
        #if ANALYTICS
        Events.add { if Kept.reported.add(t.id) { Analytics.logTransaction(t) } }
        #endif
    }

    // Finishing

    /// Purchases, by number, kept from one session to the next, the newest last. They stay after Apple knows: it can still bring one that
    /// was finished.
    private enum Kept: String {
        /// The game already gave them to the player.
        case given = "forja_store_given"
        /// Analytics already knows about them.
        case reported = "forja_store_reported"

        /// Far more than a player has open.
        private static let most = 500
        private var all: [String] { UserDefaults.standard.stringArray(forKey: rawValue) ?? [] }

        func has(_ t: Transaction) -> Bool { all.contains(String(t.id)) }
        /// false: it was already there.
        @discardableResult func add(_ id: UInt64) -> Bool {
            let now = all
            if now.contains(String(id)) { return false }
            UserDefaults.standard.set(Array((now + [String(id)]).suffix(Self.most)), forKey: rawValue)
            return true
        }
    }
    private func finish(_ ask: Ask) {
        let id = ((ask.data["receipt"] as? [String: Any])?["transaction_id"] as? String).flatMap { UInt64($0) }
        // Marked before anything else happens: a game that closes now can't give it again.
        if let id { Kept.given.add(id) }
        Task {
            // Without the receipt (the game opened again after its server approved), it is the one still open.
            for await case .verified(let t) in Transaction.unfinished where id == t.id || id == nil && t.productID == ask.text("id") {
                Kept.given.add(t.id)
                await t.finish()
                break
            }
            ask.ok() // Nothing open: it was finished before.
        }
    }
}
