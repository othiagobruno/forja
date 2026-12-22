package com.forja.player;

import android.app.Activity;
import android.util.Log;

import com.google.firebase.remoteconfig.FirebaseRemoteConfig;
import com.google.firebase.remoteconfig.FirebaseRemoteConfigSettings;
import com.google.firebase.remoteconfig.FirebaseRemoteConfigValue;

import org.json.JSONObject;

import java.util.Map;

/**
 * Values that change without a new version (Firebase Remote Config). Forja copies this file into the Gradle project only when
 * forja.json has services.firebase.remote_config, together with the library (crates/forja_cli/src/native.rs); without it,
 * ForjaNative answers "sem_sdk". Only what came from the server is sent, as text: the engine gives it the type of the default.
 */
final class ForjaRemote {
    private ForjaRemote() {}

    static String call(Activity a, long id, String name, JSONObject in) {
        FirebaseRemoteConfig c = FirebaseRemoteConfig.getInstance();
        // Google answers a published game at most every 12 hours; while testing, each time it opens.
        if (ForjaNative.testApp(a)) c.setConfigSettingsAsync(new FirebaseRemoteConfigSettings.Builder().setMinimumFetchIntervalInSeconds(0).build());
        c.fetchAndActivate().addOnCompleteListener(t -> ForjaNative.main(id, () -> {
            // Offline: the values of the last time still count.
            if (!t.isSuccessful()) Log.w("Forja", "remote config: " + t.getException());
            JSONObject values = new JSONObject();
            for (Map.Entry<String, FirebaseRemoteConfigValue> e : c.getAll().entrySet())
                if (e.getValue().getSource() == FirebaseRemoteConfig.VALUE_SOURCE_REMOTE) values.put(e.getKey(), e.getValue().asString());
            ForjaNative.onResult(id, new JSONObject().put("ok", true).put("values", values).toString());
        }));
        return null;
    }
}
