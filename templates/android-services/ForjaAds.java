package com.forja.player;

import android.app.Activity;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.util.Log;
import android.view.DisplayCutout;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.FrameLayout;

import com.google.android.libraries.ads.mobile.sdk.MobileAds;
import com.google.android.libraries.ads.mobile.sdk.banner.AdSize;
import com.google.android.libraries.ads.mobile.sdk.banner.AdView;
import com.google.android.libraries.ads.mobile.sdk.banner.BannerAd;
import com.google.android.libraries.ads.mobile.sdk.banner.BannerAdRequest;
import com.google.android.libraries.ads.mobile.sdk.common.AdLoadCallback;
import com.google.android.libraries.ads.mobile.sdk.common.AdRequest;
import com.google.android.libraries.ads.mobile.sdk.common.AgeRestrictedTreatment;
import com.google.android.libraries.ads.mobile.sdk.common.BaseAdRequestBuilder;
import com.google.android.libraries.ads.mobile.sdk.common.FullScreenContentError;
import com.google.android.libraries.ads.mobile.sdk.common.LoadAdError;
import com.google.android.libraries.ads.mobile.sdk.common.PreloadCallback;
import com.google.android.libraries.ads.mobile.sdk.common.PreloadConfiguration;
import com.google.android.libraries.ads.mobile.sdk.common.RequestConfiguration;
import com.google.android.libraries.ads.mobile.sdk.common.ResponseInfo;
import com.google.android.libraries.ads.mobile.sdk.initialization.InitializationConfig;
import com.google.android.libraries.ads.mobile.sdk.interstitial.InterstitialAd;
import com.google.android.libraries.ads.mobile.sdk.interstitial.InterstitialAdEventCallback;
import com.google.android.libraries.ads.mobile.sdk.interstitial.InterstitialAdPreloader;
import com.google.android.libraries.ads.mobile.sdk.rewarded.RewardedAd;
import com.google.android.libraries.ads.mobile.sdk.rewarded.RewardedAdEventCallback;
import com.google.android.libraries.ads.mobile.sdk.rewarded.RewardedAdPreloader;
import com.google.android.ump.ConsentInformation;
import com.google.android.ump.ConsentInformation.PrivacyOptionsRequirementStatus;
import com.google.android.ump.ConsentRequestParameters;
import com.google.android.ump.FormError;
import com.google.android.ump.UserMessagingPlatform;

import org.json.JSONObject;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Ads (AdMob, GMA Next-Gen SDK) and Google's privacy message (UMP). Forja copies this file into the Gradle project only when
 * forja.json has services.admob.android_app_id, together with the two libraries (crates/forja_cli/src/native.rs); without it,
 * ForjaNative answers "sem_sdk". What each request answers: docs/MOBILE_SERVICES.md.
 *
 * The order is always who is playing, the privacy message, the library and then the first ad. What is asked too early waits.
 * Everything here is on the main thread, except the start of the library, which Google wants on another one.
 */
final class ForjaAds {
    private ForjaAds() {}

    private static final String TAG = "Forja";
    /** Google's test ads. A test app never shows the game's own ones: clicking on them can suspend the AdMob account. */
    private static final Map<String, String> TEST = new HashMap<>();
    static {
        TEST.put("banner", "ca-app-pub-3940256099942544/6300978111");
        TEST.put("interstitial", "ca-app-pub-3940256099942544/1033173712");
        TEST.put("rewarded", "ca-app-pub-3940256099942544/5224354917");
        ForjaNative.BACK.add(ForjaAds::back);
    }

    /** "adult", "teen" or "child"; empty while the game says nothing. */
    private static String who = "";
    /** The privacy message is being asked for or is on the screen, and the consent.ask requests that wait for its answer. */
    private static boolean asking;
    private static final List<Long> consents = new ArrayList<>();
    private enum Library { OFF, STARTING, ON }
    private static Library library = Library.OFF;
    /** ad.load requests whose ad didn't come yet, by kind. */
    private static final Map<String, List<Long>> waiting = new HashMap<>();
    /** The ad.show of the ad on the screen now (0 = none) and whether it already gave the reward. */
    private static long showing;
    private static boolean earned;

    private static AdView banner;
    /** Where the banner goes; null = the game doesn't want it now. */
    private static String place;
    private static boolean bannerHere;
    /** Counts the failures: only the last one, with nothing after it, makes us try again. */
    private static int bannerFailures;
    private static final List<Long> bannerAsks = new ArrayList<>();
    /** A banner hidden for a while leaves the memory; a menu that closes and opens again keeps the same one. */
    private static final long KEEP_HIDDEN_MS = 60_000;
    /** With automatic refresh in AdMob (30 to 120 s) the library tries a banner that failed again; without it, we do. */
    private static final long BANNER_AGAIN_MS = 150_000;

    static String call(Activity a, long id, String name, JSONObject in) {
        final String kind = in.optString("type", "");
        ForjaNative.main(id, () -> {
            switch (name) {
                case "consent.ask": consent(a, id); break;
                case "consent.options": options(a, id); break;
                case "ad.load": load(a, id, kind); break;
                case "ad.show": if (kind.equals("banner")) showBanner(a, id, in.optString("place", "bottom")); else show(a, id, kind); break;
                default: hideBanner(); ForjaNative.onResult(id, ForjaNative.ok());
            }
        });
        return null;
    }

    static void audience(Activity a, String now) {
        ForjaNative.main(0, () -> {
            if (now.equals(who)) return;
            who = now;
            startOver(a);
        });
    }
    private static boolean young() { return who.equals("teen") || who.equals("child"); }

    // Privacy message

    /** Asks Google whether this player has to choose, and shows the message if so. AdMob only starts after a yes. */
    private static void consent(Activity a, long id) {
        final ConsentInformation info = UserMessagingPlatform.getConsentInformation(a);
        if (id != 0) consents.add(id);
        if (asking) return;
        asking = true;
        final String about = who;
        try {
            info.requestConsentInfoUpdate(a, new ConsentRequestParameters.Builder().setTagForUnderAgeOfConsent(young()).build(),
                    () -> message(a, about, info),
                    e -> asked(a, about, info, e));
        } catch (RuntimeException e) {
            asking = false;
            consents.remove(Long.valueOf(id));
            throw e;
        }
        // What the player chose another day already counts while the update comes.
        if (info.canRequestAds()) start(a);
    }

    private static void message(Activity a, String about, ConsentInformation info) {
        if (info.getConsentStatus() != ConsentInformation.ConsentStatus.REQUIRED || !info.isConsentFormAvailable()) { asked(a, about, info, null); return; }
        UserMessagingPlatform.loadConsentForm(a, form -> {
            ForjaNative.cover(true);
            try {
                form.show(a, e -> { ForjaNative.cover(false); asked(a, about, info, e); });
            } catch (RuntimeException e) {
                ForjaNative.cover(false);
                asked(a, about, info, new FormError(FormError.ErrorCode.INTERNAL_ERROR, e.toString()));
            }
        }, e -> asked(a, about, info, e));
    }
    private static void asked(Activity a, String about, ConsentInformation info, FormError e) {
        asking = false;
        // Another age in the meantime: the rules are other ones, so Google is asked again.
        if (!about.equals(who)) { ForjaNative.main(0, () -> consent(a, 0)); return; }
        if (e != null) Log.w(TAG, "privacy message: " + e.getMessage());
        // Without an answer nothing starts, Analytics included. Whoever asks for an ad later (or the next time the game opens) tries again.
        if (info.canRequestAds()) { measure(a); start(a); } else none("no_consent: " + (e == null ? "The player didn't choose in the privacy message" : e.getMessage()));
        for (long id : consents) ForjaNative.onResult(id, privacy(info));
        consents.clear();
    }
    /** Analytics starts here, not before: the message is also about it. In a game that never says who is playing, it started by itself. */
    private static void measure(Activity a) {
        if (who.isEmpty()) return;
        try {
            ForjaNative.tell(a, "ForjaAnalytics", "start", who);
        } catch (Throwable e) {
            Log.w(TAG, "Analytics didn't start: " + e);
        }
    }
    private static String privacy(ConsentInformation info) {
        return "{\"ok\":true,\"ads\":" + info.canRequestAds() + ",\"privacy_options\":" + (info.getPrivacyOptionsRequirementStatus() == PrivacyOptionsRequirementStatus.REQUIRED) + "}";
    }

    /** The button of the options menu: the player changes the choice. */
    private static void options(Activity a, long id) {
        ForjaNative.cover(true);
        try {
            UserMessagingPlatform.showPrivacyOptionsForm(a, e -> {
                ForjaNative.cover(false);
                if (e != null) { ForjaNative.onResult(id, ForjaNative.err(e.getMessage())); return; }
                startOver(a);
                ForjaNative.onResult(id, privacy(UserMessagingPlatform.getConsentInformation(a)));
            });
        } catch (RuntimeException e) {
            ForjaNative.cover(false);
            throw e;
        }
    }

    /** Another age or another choice: the ads already here were asked for with the old one. */
    private static void startOver(Activity a) {
        if (library != Library.ON) return;
        MobileAds.setRequestConfiguration(configuration());
        RewardedAdPreloader.destroy("rewarded");
        InterstitialAdPreloader.destroy("interstitial");
        for (String kind : new ArrayList<>(waiting.keySet())) preload(a, kind);
        if (banner != null) {
            dropBanner();
            if (place != null) newBanner(a);
        }
    }

    // Library

    private static void start(Activity a) {
        if (library != Library.OFF) return;
        library = Library.STARTING;
        final Context c = a.getApplicationContext();
        final RequestConfiguration r = configuration();
        new Thread(() -> {
            String bad = null;
            try {
                // The same id that the privacy message reads, from the manifest.
                Bundle meta = c.getPackageManager().getApplicationInfo(c.getPackageName(), PackageManager.GET_META_DATA).metaData;
                MobileAds.initialize(c, new InitializationConfig.Builder(meta.getString("com.google.android.gms.ads.APPLICATION_ID")).setRequestConfiguration(r).build());
            } catch (Throwable e) {
                bad = e.toString();
            }
            final String why = bad;
            ForjaNative.main(0, () -> started(a, why));
        }, "forja-ads").start();
    }
    private static void started(Activity a, String why) {
        if (why != null) {
            library = Library.OFF;
            Log.w(TAG, "ads: " + why);
            none(why);
            return;
        }
        library = Library.ON;
        MobileAds.setRequestConfiguration(configuration());
        for (String kind : new ArrayList<>(waiting.keySet())) preload(a, kind);
        if (place != null) newBanner(a);
    }

    private static RequestConfiguration configuration() {
        RequestConfiguration.Builder b = new RequestConfiguration.Builder();
        if (who.equals("child")) b.setAgeRestrictedTreatment(AgeRestrictedTreatment.CHILD).setMaxAdContentRating(RequestConfiguration.MaxAdContentRating.MAX_AD_CONTENT_RATING_G);
        if (who.equals("teen")) b.setAgeRestrictedTreatment(AgeRestrictedTreatment.TEEN);
        if (young()) b.setPublisherPrivacyPersonalizationState(RequestConfiguration.PublisherPrivacyPersonalizationState.DISABLED);
        return b.build();
    }
    /** Young players: no ad chosen by what the person did in other apps. */
    private static <T extends BaseAdRequestBuilder<T>> T marked(T b) {
        if (!young()) return b;
        Bundle x = new Bundle();
        x.putString("npa", "1");
        return b.setGoogleExtrasBundle(x);
    }
    private static String unit(Activity a, String kind) throws Exception {
        if (ForjaNative.testApp(a)) return TEST.get(kind);
        JSONObject units = ForjaNative.services(a).getJSONObject("admob").optJSONObject("units");
        JSONObject unit = units == null ? null : units.optJSONObject(kind);
        String s = unit == null ? "" : unit.optString("android", "").trim();
        if (s.isEmpty()) throw new Exception("no_unit: forja.json has no AdMob ad unit for this on Android (services.admob.units." + kind + ".android)");
        return s;
    }

    // Interstitial and rewarded

    private static void load(Activity a, long id, String kind) {
        waiting.computeIfAbsent(kind, k -> new ArrayList<>()).add(id);
        if (library == Library.ON) preload(a, kind);
        // The privacy message didn't work last time (no internet, for example): another try.
        else if (library == Library.OFF && !asking) consent(a, 0);
    }

    /** Keeps one ad of this kind ready. The library tries again when it fails, gets the next one after each showing and changes the ones that got old. */
    private static void preload(Activity a, String kind) {
        try {
            if (kind.equals("banner") || available(kind)) { answer(kind, ForjaNative.ok()); return; }
            AdRequest r = marked(new AdRequest.Builder(unit(a, kind))).build();
            // One at a time: each one waiting is a page with a video in the memory of the game.
            PreloadConfiguration c = new PreloadConfiguration(r, 1);
            if (kind.equals("rewarded")) RewardedAdPreloader.start(kind, c, LOADED); else InterstitialAdPreloader.start(kind, c, LOADED);
        } catch (Exception e) {
            answer(kind, ForjaNative.err(e.getMessage()));
        }
    }
    private static boolean available(String kind) { return kind.equals("rewarded") ? RewardedAdPreloader.isAdAvailable(kind) : InterstitialAdPreloader.isAdAvailable(kind); }
    private static final PreloadCallback LOADED = new PreloadCallback() {
        @Override public void onAdPreloaded(String kind, ResponseInfo info) { ForjaNative.main(0, () -> answer(kind, ForjaNative.ok())); }
        @Override public void onAdFailedToPreload(String kind, LoadAdError e) { Log.w(TAG, "ad " + kind + ": " + e.getMessage() + " (tries again by itself)"); }
    };
    /** To everyone waiting for an ad of this kind. */
    private static void answer(String kind, String json) {
        List<Long> ids = waiting.remove(kind);
        if (ids != null) for (long id : ids) ForjaNative.onResult(id, json);
    }
    /** There will be no ads for now: who waits for one knows it, and the game asks again later. */
    private static void none(String why) {
        for (String kind : new ArrayList<>(waiting.keySet())) answer(kind, ForjaNative.err(why));
        bannerAnswer(why);
    }

    private static final class Shown implements RewardedAdEventCallback, InterstitialAdEventCallback {
        final long id;
        Shown(long id) { this.id = id; }
        @Override public void onAdDismissedFullScreenContent() {
            // The reward can still come a moment after the ad closes.
            ForjaNative.main(0, () -> { if (earned) end(id, "rewarded"); else ForjaNative.UI.postDelayed(() -> end(id, earned ? "rewarded" : "closed"), 300); });
        }
        @Override public void onAdFailedToShowFullScreenContent(FullScreenContentError e) { ForjaNative.main(0, () -> { Log.w(TAG, "ad: " + e.getMessage()); end(id, "failed"); }); }
    }

    private static void show(Activity a, long id, String kind) {
        boolean free = showing == 0 && library == Library.ON;
        Shown shown = new Shown(id);
        if (kind.equals("rewarded")) {
            RewardedAd ad = free ? RewardedAdPreloader.pollAd(kind) : null;
            if (ad != null) {
                showing = id;
                earned = false;
                ad.setAdEventCallback(shown);
                ad.show(a, item -> ForjaNative.main(0, () -> { if (showing == id) earned = true; }));
                return;
            }
        } else {
            InterstitialAd ad = free ? InterstitialAdPreloader.pollAd(kind) : null;
            if (ad != null) {
                showing = id;
                earned = false;
                ad.setAdEventCallback(shown);
                ad.show(a);
                return;
            }
        }
        ForjaNative.onResult(id, failed(showing != 0 ? "another ad is on the screen" : "no ad is ready; ask ad_ready(\"" + kind + "\") first"));
    }
    private static void end(long id, String result) {
        if (showing != id) return;
        showing = 0;
        ForjaNative.onResult(id, result.equals("failed") ? failed("the ad didn't open") : "{\"ok\":true,\"result\":\"" + result + "\"}");
    }
    private static String failed(String why) {
        try { return new JSONObject().put("ok", false).put("result", "failed").put("error", why).toString(); } catch (Exception e) { return "{\"ok\":false}"; }
    }
    /** The game is on the screen again. An ad that closed without a word doesn't leave the game waiting. */
    private static void back() {
        final long id = showing;
        if (id != 0) ForjaNative.UI.postDelayed(() -> end(id, earned ? "rewarded" : "closed"), 3000);
    }

    // Banner

    private static void showBanner(Activity a, long id, String where) {
        place = where;
        bannerAsks.add(id);
        if (library != Library.ON) {
            if (library == Library.OFF && !asking) consent(a, 0);
            return; // It shows up by itself when the library starts.
        }
        if (banner == null) { newBanner(a); return; }
        banner.setLayoutParams(spot(a));
        banner.setVisibility(View.VISIBLE);
        if (bannerHere) bannerAnswer(null);
    }

    private static void newBanner(Activity a) {
        final BannerAdRequest r;
        try {
            r = marked(new BannerAdRequest.Builder(unit(a, "banner"), AdSize.BANNER)).build();
        } catch (Exception e) {
            bannerAnswer(e.getMessage());
            return;
        }
        final AdView v = new AdView(a);
        banner = v;
        bannerHere = false;
        a.addContentView(v, spot(a));
        // The phone turned to the other side: the notch changed place.
        v.setOnApplyWindowInsetsListener((x, in) -> { if (banner == v && place != null) v.setLayoutParams(spot(a)); return in; });
        loadBanner(v, r);
    }
    private static void loadBanner(AdView v, BannerAdRequest r) {
        v.loadAd(r, new AdLoadCallback<BannerAd>() {
            @Override public void onAdLoaded(BannerAd ad) {
                ForjaNative.main(0, () -> { if (banner == v) { bannerHere = true; bannerAnswer(null); } });
            }
            @Override public void onAdFailedToLoad(LoadAdError e) {
                ForjaNative.main(0, () -> {
                    if (banner != v) return;
                    bannerAnswer(e.getMessage());
                    final int n = ++bannerFailures;
                    ForjaNative.UI.postDelayed(() -> { if (banner == v && place != null && !bannerHere && n == bannerFailures) loadBanner(v, r); }, BANNER_AGAIN_MS);
                });
            }
        });
    }
    /** null = the banner is on the screen. */
    private static void bannerAnswer(String why) {
        for (long id : bannerAsks) ForjaNative.onResult(id, why == null ? ForjaNative.ok() : failed(why));
        bannerAsks.clear();
    }

    private static void hideBanner() {
        place = null;
        bannerAnswer(null);
        final AdView v = banner;
        if (v == null) return;
        v.setVisibility(View.GONE);
        ForjaNative.UI.postDelayed(() -> { if (banner == v && place == null) dropBanner(); }, KEEP_HIDDEN_MS);
    }
    private static void dropBanner() {
        if (banner.getParent() instanceof ViewGroup) ((ViewGroup) banner.getParent()).removeView(banner);
        banner.destroy();
        banner = null;
    }

    /** The side or the corner of the screen that the game chose, out of the notch. */
    private static FrameLayout.LayoutParams spot(Activity a) {
        FrameLayout.LayoutParams p = new FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        p.gravity = (place.startsWith("top") ? Gravity.TOP : Gravity.BOTTOM)
                | (place.endsWith("left") ? Gravity.LEFT : place.endsWith("right") ? Gravity.RIGHT : Gravity.CENTER_HORIZONTAL);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowInsets in = a.getWindow().getDecorView().getRootWindowInsets();
            DisplayCutout c = in == null ? null : in.getDisplayCutout();
            if (c != null) p.setMargins(c.getSafeInsetLeft(), c.getSafeInsetTop(), c.getSafeInsetRight(), c.getSafeInsetBottom());
        }
        return p;
    }
}
