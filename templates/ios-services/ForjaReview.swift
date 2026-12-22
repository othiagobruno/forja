import StoreKit

// The App Store's rating window over the game. Forja copies this file into the game's Swift package only when a script calls
// ask_review(). Apple decides whether the window shows up (at most 3 times a year) and never says what the player did, so the answer is
// always the same.
enum Review {
    static func call(_ ask: Ask) {
        guard let scene = window()?.windowScene else { ask.fail("no_store: The game is not on the screen yet"); return }
        if #available(iOS 16, *) { AppStore.requestReview(in: scene) } else { SKStoreReviewController.requestReview(in: scene) }
        ask.ok()
    }
}
