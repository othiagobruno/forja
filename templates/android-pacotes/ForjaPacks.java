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
            default: return "{\"ok\":false,\"error\":\"pacotes: pedido desconhecido " + name + "\"}";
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
        String err = st.equals("failed") ? (s.status() == AssetPackStatus.CANCELED ? "cancelado" : words(s.errorCode())) : "";
        ForjaNative.onPack(s.name(), st, s.bytesDownloaded(), s.totalBytesToDownload(), path, err);
    }

    /** Motivo em palavras simples (o Console e o script mostram). */
    private static String words(int code) {
        switch (code) {
            case AssetPackErrorCode.NETWORK_ERROR: return "sem internet";
            case AssetPackErrorCode.INSUFFICIENT_STORAGE: return "sem espaco no aparelho";
            case AssetPackErrorCode.ACCESS_DENIED: return "a Play nao deixou baixar agora (app em segundo plano?)";
            case AssetPackErrorCode.APP_NOT_OWNED: case AssetPackErrorCode.UNRECOGNIZED_INSTALLATION: return "o app nao veio da Play";
            case AssetPackErrorCode.API_NOT_AVAILABLE: return "a Play deste aparelho nao entrega pacotes";
            case AssetPackErrorCode.PACK_UNAVAILABLE: case AssetPackErrorCode.APP_UNAVAILABLE: return "pacote nao encontrado na Play";
            default: return "erro " + code + " da Play";
        }
    }
    private static String words(Exception e) {
        if (e instanceof com.google.android.play.core.assetpacks.AssetPackException) return words(((com.google.android.play.core.assetpacks.AssetPackException) e).getErrorCode());
        return String.valueOf(e.getMessage());
    }

    private static List<String> list(JSONArray a) {
        List<String> out = new ArrayList<>();
        if (a != null) for (int i = 0; i < a.length(); i++) out.add(a.optString(i));
        return out;
    }
    private static String ok() { return "{\"ok\":true}"; }
}
