package com.forja.player;

import android.app.Activity;
import android.util.Base64;
import android.util.Log;

import androidx.credentials.ClearCredentialStateRequest;
import androidx.credentials.Credential;
import androidx.credentials.CredentialManager;
import androidx.credentials.CredentialManagerCallback;
import androidx.credentials.CredentialOption;
import androidx.credentials.CustomCredential;
import androidx.credentials.GetCredentialRequest;
import androidx.credentials.GetCredentialResponse;
import androidx.credentials.exceptions.ClearCredentialException;
import androidx.credentials.exceptions.GetCredentialCancellationException;
import androidx.credentials.exceptions.GetCredentialException;
import androidx.credentials.exceptions.NoCredentialException;

import com.google.android.libraries.identity.googleid.GetGoogleIdOption;
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption;
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential;

import org.json.JSONArray;
import org.json.JSONObject;

import java.nio.charset.StandardCharsets;
import java.util.concurrent.Executor;

/**
 * Sign-in with Google, in Android's own window (Credential Manager). Forja copies this file into the Gradle project only when
 * forja.json has services.login.google_web_client_id, together with the libraries (crates/forja_cli/src/native.rs); without it,
 * ForjaNative answers "sem_sdk". The token goes to the game's server, which checks it; nothing is kept on the phone.
 */
final class ForjaLogin {
    private ForjaLogin() {}

    private static final Executor MAIN = r -> ForjaNative.UI.post(r);

    static String call(Activity a, long id, String name, JSONObject in) throws Exception {
        if (name.equals("login.out")) return out(a, id);
        String provider = in.isNull("provider") ? "google" : in.optString("provider", "google");
        if (!provider.equals("google")) return ForjaNative.err("no_provider: On Android the sign-in is with \"google\"; \"" + provider + "\" isn't available here");
        String web = ForjaNative.services(a).getJSONObject("login").getString("google_web_client_id").trim();
        // The button opens Google's window. A fresh token comes from the account already in use, without a window when there is one.
        final CredentialOption option = name.equals("login.start") ? new GetSignInWithGoogleOption.Builder(web).build()
                : new GetGoogleIdOption.Builder().setServerClientId(web).setFilterByAuthorizedAccounts(true).setAutoSelectEnabled(true).build();
        ForjaNative.main(id, () -> CredentialManager.create(a).getCredentialAsync(a, new GetCredentialRequest.Builder().addCredentialOption(option).build(), null, MAIN,
                new CredentialManagerCallback<GetCredentialResponse, GetCredentialException>() {
                    @Override public void onResult(GetCredentialResponse r) { ForjaNative.main(id, () -> ForjaNative.onResult(id, player(r.getCredential()))); }
                    @Override public void onError(GetCredentialException e) { ForjaNative.onResult(id, refused(e)); }
                }));
        return null;
    }

    private static String player(Credential c) throws Exception {
        boolean google = c instanceof CustomCredential && (c.getType().equals(GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL) || c.getType().equals(GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_SIWG_CREDENTIAL));
        if (!google) return ForjaNative.err("login_error: Google answered with another kind of account (" + c.getType() + ")");
        GoogleIdTokenCredential g = GoogleIdTokenCredential.createFrom(c.getData());
        // The account's fixed number, the same one that the server reads in the token. getId() is the e-mail, which can change.
        String body = new String(Base64.decode(g.getIdToken().split("\\.")[1], Base64.URL_SAFE | Base64.NO_WRAP | Base64.NO_PADDING), StandardCharsets.UTF_8);
        String who = g.getDisplayName() != null ? g.getDisplayName() : g.getGivenName();
        return new JSONObject().put("ok", true).put("provider", "google").put("id_token", g.getIdToken())
                .put("player", new JSONObject().put("id", new JSONObject(body).getString("sub")).put("name", who == null ? "" : who)).toString();
    }

    private static String refused(GetCredentialException e) {
        // Google also calls "cancelled" a client id or a SHA-1 that isn't the one of this app: the reason stays in the log.
        Log.w("Forja", "login: " + e.getType() + " " + e.getMessage());
        // Closing the window is not an error.
        if (e instanceof GetCredentialCancellationException) return "{\"ok\":false,\"cancelled\":true}";
        if (e instanceof NoCredentialException) return ForjaNative.err("no_account: There is no Google account signed in on this device");
        return ForjaNative.err("login_error: " + e.getMessage());
    }

    /** Signs out, and says which providers this app has. */
    private static String out(Activity a, long id) {
        ForjaNative.main(id, () -> CredentialManager.create(a).clearCredentialStateAsync(new ClearCredentialStateRequest(), null, MAIN,
                new CredentialManagerCallback<Void, ClearCredentialException>() {
                    @Override public void onResult(Void v) { done(); }
                    @Override public void onError(ClearCredentialException e) { Log.w("Forja", "login: " + e.getMessage()); done(); }
                    private void done() { ForjaNative.main(id, () -> ForjaNative.onResult(id, new JSONObject().put("ok", true).put("providers", new JSONArray().put("google")).toString())); }
                }));
        return null;
    }
}
