import UIKit
#if LOGIN_APPLE
import AuthenticationServices
import CryptoKit
#endif
#if LOGIN_GOOGLE
import GoogleSignIn
#endif

// Sign-in with Google and with Apple. Forja copies this file into the game's Swift package only when forja.json has
// services.login.google_ios_client_id or services.login.apple, with Google's library in the first case
// (crates/forja_cli/src/iphone.rs); without them, ForjaNative answers "sem_sdk". The token goes to the game's server, which checks it.
final class Login: NSObject {
    static let shared = Login()

    /// What this app has.
    private static let providers: [String] = {
        var l: [String] = []
        #if LOGIN_GOOGLE
        l.append("google")
        #endif
        #if LOGIN_APPLE
        l.append("apple")
        #endif
        return l
    }()

    func call(_ ask: Ask) {
        if ask.name == "login.out" {
            #if LOGIN_GOOGLE
            GIDSignIn.sharedInstance.signOut()
            #endif
            ask.ok(["providers": Self.providers])
            return
        }
        switch ask.data["provider"] as? String ?? "google" {
        #if LOGIN_GOOGLE
        case "google": google(ask)
        #endif
        #if LOGIN_APPLE
        case "apple": apple(ask)
        #endif
        case let other: ask.fail("no_provider: This app signs in with \(Self.providers.joined(separator: " and ")); \"\(other)\" isn't available here")
        }
    }

    // Google

    #if LOGIN_GOOGLE
    private func google(_ ask: Ask) {
        let g = GIDSignIn.sharedInstance
        Task {
            do {
                let user: GIDGoogleUser
                if ask.name == "login.start" {
                    guard let over = top() else { ask.fail("login_error: The game is not on the screen yet. Try again in a moment"); return }
                    Cover.open()
                    defer { Cover.close() }
                    user = try await g.signIn(withPresenting: over).user
                } else {
                    // A fresh token of the account already in use, without a window.
                    guard g.hasPreviousSignIn() else { ask.fail("no_account: Nobody signed in with Google in this game"); return }
                    user = try await g.restorePreviousSignIn().refreshTokensIfNeeded()
                }
                guard let id = user.userID, let token = user.idToken?.tokenString else { ask.fail("login_error: Google gave no token"); return }
                ask.ok(["provider": "google", "id_token": token, "player": ["id": id, "name": user.profile?.name ?? ""]])
            } catch GIDSignInError.canceled {
                ask.answer(["ok": false, "cancelled": true]) // Closing the window is not an error.
            } catch {
                warn("login: \(error.localizedDescription)")
                ask.fail("login_error: \(error.localizedDescription)")
            }
        }
    }
    #endif

    // Apple

    #if LOGIN_APPLE
    /// The request on the screen now, its nonce, and Apple's window, which has to stay alive meanwhile.
    private var asking: (ask: Ask, nonce: String, window: ASAuthorizationController)?

    /// Apple has no token without its window, so login.token opens it too.
    private func apple(_ ask: Ask) {
        if asking != nil { ask.fail("login_error: Another sign-in is open"); return }
        let r = ASAuthorizationAppleIDProvider().createRequest()
        // The e-mail comes inside the token, as in Google's: a server uses it to see that the player already has an account.
        if ask.name == "login.start" { r.requestedScopes = [.fullName, .email] }
        // Made for this request alone. Its hash goes inside the token, so a copied token is worth nothing without it.
        let nonce = UUID().uuidString
        r.nonce = SHA256.hash(data: Data(nonce.utf8)).map { String(format: "%02x", $0) }.joined()
        let w = ASAuthorizationController(authorizationRequests: [r])
        w.delegate = self
        w.presentationContextProvider = self
        asking = (ask, nonce, w)
        w.performRequests()
    }
    /// Apple only tells the name the first time, so it stays in the phone for the next ones.
    private func name(_ c: ASAuthorizationAppleIDCredential) -> String {
        let key = "forja_apple_name_\(c.user)"
        let now = c.fullName.map { PersonNameComponentsFormatter.localizedString(from: $0, style: .default) } ?? ""
        if now.isEmpty { return UserDefaults.standard.string(forKey: key) ?? "" }
        UserDefaults.standard.set(now, forKey: key)
        return now
    }
    #endif
}

#if LOGIN_APPLE
extension Login: ASAuthorizationControllerDelegate, ASAuthorizationControllerPresentationContextProviding {
    func presentationAnchor(for controller: ASAuthorizationController) -> ASPresentationAnchor { window() ?? ASPresentationAnchor() }

    func authorizationController(controller: ASAuthorizationController, didCompleteWithAuthorization a: ASAuthorization) {
        guard let (ask, nonce, _) = asking else { return }
        asking = nil
        guard let c = a.credential as? ASAuthorizationAppleIDCredential, let token = c.identityToken else { ask.fail("login_error: Apple gave no token"); return }
        ask.ok(["provider": "apple", "identity_token": String(decoding: token, as: UTF8.self),
                "authorization_code": c.authorizationCode.map { String(decoding: $0, as: UTF8.self) } ?? "", "nonce": nonce,
                "player": ["id": c.user, "name": name(c)]])
    }
    func authorizationController(controller: ASAuthorizationController, didCompleteWithError error: any Error) {
        guard let ask = asking?.ask else { return }
        asking = nil
        // Closing the window is not an error.
        if (error as? ASAuthorizationError)?.code == .canceled { ask.answer(["ok": false, "cancelled": true]); return }
        warn("login: \(error.localizedDescription)")
        ask.fail("login_error: \(error.localizedDescription)")
    }
}
#endif
