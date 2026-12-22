package com.forja.player;

import android.app.Activity;

import com.google.firebase.crashlytics.FirebaseCrashlytics;

import org.json.JSONObject;

/**
 * Crash reports (Firebase Crashlytics, with the crashes of the engine too). Forja copies this file into the Gradle project only when
 * forja.json has services.firebase.crashlytics, together with the library (crates/forja_cli/src/native.rs); without it, ForjaNative
 * answers "sem_sdk".
 */
final class ForjaCrash {
    private ForjaCrash() {}

    static String call(Activity a, long id, String name, JSONObject in) {
        FirebaseCrashlytics c = FirebaseCrashlytics.getInstance();
        if (name.equals("crash.key")) c.setCustomKey(in.optString("key"), in.optString("value")); else c.log(in.optString("text"));
        return ForjaNative.ok();
    }
}
