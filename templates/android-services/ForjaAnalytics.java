package com.forja.player;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Bundle;

import com.google.firebase.analytics.FirebaseAnalytics;
import com.google.firebase.analytics.FirebaseAnalytics.ConsentStatus;
import com.google.firebase.analytics.FirebaseAnalytics.ConsentType;

import org.json.JSONObject;

import java.util.ArrayDeque;
import java.util.EnumMap;
import java.util.Iterator;
import java.util.Map;

/**
 * Events (Firebase Analytics). Forja copies this file into the Gradle project only when forja.json has services.firebase.analytics,
 * together with the library (crates/forja_cli/src/native.rs); without it, ForjaNative answers "sem_sdk".
 * Ad revenue and purchases get to Analytics by themselves when AdMob and Google Play are linked to Firebase: sending them here too
 * would count them twice (docs/MOBILE_SERVICES.md).
 */
final class ForjaAnalytics {
    private ForjaAnalytics() {}

    /** Events that came before the start: Firebase would throw them away. The last ones go when it comes. */
    private static final ArrayDeque<Runnable> early = new ArrayDeque<>();
    private static final int MAX_EARLY = 200;
    /** null = nobody looked yet. */
    private static Boolean on;

    static String call(Activity a, long id, String name, JSONObject in) throws Exception {
        final Context c = a.getApplicationContext();
        final String event = in.optString("name");
        final Bundle b = new Bundle();
        JSONObject p = in.optJSONObject("params");
        if (p != null) for (Iterator<String> k = p.keys(); k.hasNext(); ) {
            String key = k.next();
            Object v = p.opt(key);
            if (v instanceof Integer || v instanceof Long) b.putLong(key, ((Number) v).longValue());
            else if (v instanceof Number) b.putDouble(key, ((Number) v).doubleValue());
            else if (v instanceof Boolean) b.putLong(key, (Boolean) v ? 1 : 0);
            else if (v != null && v != JSONObject.NULL) b.putString(key, v.toString());
        }
        synchronized (early) {
            if (on == null) on = startsByItself(c);
            if (!on && early.size() == MAX_EARLY) early.removeFirst();
            early.add(() -> FirebaseAnalytics.getInstance(c).logEvent(event, b));
            if (on) send();
        }
        return ForjaNative.ok();
    }
    private static void send() { while (!early.isEmpty()) early.removeFirst().run(); }
    /** false: the manifest keeps Analytics off until start(). After that, Firebase remembers that it is on. */
    private static boolean startsByItself(Context c) throws Exception {
        if (kept(c).getBoolean("analytics", false)) return true;
        Bundle m = c.getPackageManager().getApplicationInfo(c.getPackageName(), PackageManager.GET_META_DATA).metaData;
        return m == null || m.getBoolean("firebase_analytics_collection_enabled", true);
    }
    private static SharedPreferences kept(Context c) { return c.getSharedPreferences("forja", Context.MODE_PRIVATE); }

    /** A young player's events never serve ads. An adult gets back what this took only in start(), after the privacy message. */
    static void audience(Activity a, String who) {
        if (who.equals("adult")) return;
        serveAds(a, false);
        kept(a).edit().putBoolean("young", true).apply();
    }
    /** The privacy message leaves this number for all the libraries of the app (IAB's standard). */
    private static boolean messageRules(Context c) { return c.getSharedPreferences(c.getPackageName() + "_preferences", Context.MODE_PRIVATE).getInt("IABTCF_gdprApplies", 0) == 1; }

    /**
     * In a game that calls set_audience, Analytics only starts here (the manifest keeps it off): when the game said who is playing
     * and, in an app with ads, the privacy message has its answer. The message itself tells Firebase what the player chose.
     */
    static void start(Activity a, String who) {
        if (!who.equals("adult")) {
            // The last word about a young player is ours, not of the message.
            serveAds(a, false);
        } else if (kept(a).getBoolean("young", false) && !messageRules(a)) {
            // Firebase remembers the choice, and doesn't tell it: an adult only gets back what audience() took. Not where Google's privacy
            // message is the law: there the choice of the player rules.
            serveAds(a, true);
            kept(a).edit().putBoolean("young", false).apply();
        }
        FirebaseAnalytics.getInstance(a).setAnalyticsCollectionEnabled(true);
        kept(a).edit().putBoolean("analytics", true).apply();
        synchronized (early) {
            on = true;
            send();
        }
    }

    private static void serveAds(Activity a, boolean yes) {
        Map<ConsentType, ConsentStatus> m = new EnumMap<>(ConsentType.class);
        for (ConsentType t : new ConsentType[]{ConsentType.AD_STORAGE, ConsentType.AD_USER_DATA, ConsentType.AD_PERSONALIZATION}) m.put(t, yes ? ConsentStatus.GRANTED : ConsentStatus.DENIED);
        FirebaseAnalytics f = FirebaseAnalytics.getInstance(a);
        f.setConsent(m);
        f.setUserProperty(FirebaseAnalytics.UserProperty.ALLOW_AD_PERSONALIZATION_SIGNALS, yes ? "true" : "false");
    }
}
