package com.forja.player;

import android.app.Activity;

import com.google.android.play.core.assetpacks.AssetPackLocation;
import com.google.android.play.core.assetpacks.AssetPackManager;
import com.google.android.play.core.assetpacks.AssetPackManagerFactory;
import com.google.android.play.core.assetpacks.AssetPackState;
import com.google.android.play.core.assetpacks.AssetPackStates;
import com.google.android.play.core.assetpacks.model.AssetPackErrorCode;
import com.google.android.play.core.assetpacks.model.AssetPackStatus;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * Pacotes extras que chegam depois da instalacao (fast_follow e on_demand), pela biblioteca Play Asset Delivery
 * do Google. O Forja so copia este arquivo para o projeto Gradle quando o forja.json tem um pacote desses, junto
 * com a linha da biblioteca (crates/forja_cli/src/mobile.rs); sem ele, ForjaNative responde que tudo ja esta no app.
 * Cada mudanca vai ao Rust por ForjaNative.onPack(nome, estado, baixado, total, pasta, erro): forja_runtime/src/packs.rs.
 */
final class ForjaPacks {
    private ForjaPacks() {}

    private static AssetPackManager manager;
    private static boolean asked;

    private static synchronized AssetPackManager get(final Activity a) {
        if (manager == null) {
            manager = AssetPackManagerFactory.getInstance(a.getApplicationContext());
            manager.registerListener(s -> {
                // Pacote grande sem Wi-Fi: a propria Play pergunta a pessoa; o jogo so espera.
                if ((s.status() == AssetPackStatus.WAITING_FOR_WIFI || s.status() == AssetPackStatus.REQUIRES_USER_CONFIRMATION) && !asked) {
                    asked = true;
                    manager.showConfirmationDialog(a);
                }
                tell(s);
            });
        }
        return manager;
    }

    static String call(Activity a, String name, JSONObject in) {
        AssetPackManager m = get(a);
        switch (name) {
            case "pack.states": {
                List<String> names = list(in.optJSONArray("names"));
                if (names.isEmpty()) return ok();
                m.getPackStates(names).addOnSuccessListener(ForjaPacks::tellAll)
                    .addOnFailureListener(e -> { for (String n : names) ForjaNative.onPack(n, "failed", 0, 0, "", words(e)); });
                return ok();
            }
            case "pack.fetch": {
                final String n = in.optString("name", "");
                asked = false;
                m.fetch(Collections.singletonList(n)).addOnSuccessListener(ForjaPacks::tellAll)
                    .addOnFailureListener(e -> ForjaNative.onPack(n, "failed", 0, 0, "", words(e)));
                return ok();
            }
            case "pack.remove": {
                final String n = in.optString("name", "");
                m.cancel(Collections.singletonList(n));
                m.removePack(n).addOnCompleteListener(t -> ForjaNative.onPack(n, "not_installed", 0, 0, "", ""));
                return ok();
            }
            default: return "{\"ok\":false,\"error\":\"packs: unknown request " + name + "\"}";
        }
    }

    private static void tellAll(AssetPackStates all) { for (AssetPackState s : all.packStates().values()) tell(s); }

    private static void tell(AssetPackState s) {
        String path = "";
        String st;
        switch (s.status()) {
            case AssetPackStatus.PENDING: st = "pending"; break;
            case AssetPackStatus.DOWNLOADING: case AssetPackStatus.TRANSFERRING: st = "downloading"; break;
            case AssetPackStatus.WAITING_FOR_WIFI: case AssetPackStatus.REQUIRES_USER_CONFIRMATION: st = "waiting_wifi"; break;
            case AssetPackStatus.COMPLETED: {
                st = "ready";
                AssetPackLocation l = manager == null ? null : manager.getPackLocation(s.name());
                if (l != null && l.assetsPath() != null) path = l.assetsPath();
                break;
            }
            case AssetPackStatus.FAILED: case AssetPackStatus.CANCELED: st = "failed"; break;
            default: st = "not_installed"; break;
        }
        String err = st.equals("failed") ? (s.status() == AssetPackStatus.CANCELED ? "canceled: The download was canceled." : words(s.errorCode())) : "";
        ForjaNative.onPack(s.name(), st, s.bytesDownloaded(), s.totalBytesToDownload(), path, err);
    }

    /** Stable code, then the reason in plain words (the Console and the script show it): "no_internet: ...". */
    private static String words(int code) {
        switch (code) {
            case AssetPackErrorCode.NETWORK_ERROR: return "no_internet: No internet connection. Try again when the device is online.";
            case AssetPackErrorCode.INSUFFICIENT_STORAGE: return "no_space: Not enough space on the device. Free up some space and try again.";
            case AssetPackErrorCode.ACCESS_DENIED: return "not_allowed: Google Play did not allow the download now. Try again with the game open.";
            case AssetPackErrorCode.APP_NOT_OWNED: case AssetPackErrorCode.UNRECOGNIZED_INSTALLATION: return "not_from_play: The app was not installed from Google Play, so it cannot download packs.";
            case AssetPackErrorCode.API_NOT_AVAILABLE: return "play_unavailable: Google Play on this device cannot deliver packs. Update Google Play and try again.";
            case AssetPackErrorCode.PACK_UNAVAILABLE: case AssetPackErrorCode.APP_UNAVAILABLE: return "pack_not_found: Google Play does not have this pack. Check that this app version was published with it.";
            default: return "play_error: Google Play error " + code + ". Try again later.";
        }
    }
    private static String words(Exception e) {
        if (e instanceof com.google.android.play.core.assetpacks.AssetPackException) return words(((com.google.android.play.core.assetpacks.AssetPackException) e).getErrorCode());
        return "play_error: " + e.getMessage();
    }

    private static List<String> list(JSONArray a) {
        List<String> out = new ArrayList<>();
        if (a != null) for (int i = 0; i < a.length(); i++) out.add(a.optString(i));
        return out;
    }
    private static String ok() { return "{\"ok\":true}"; }
}
