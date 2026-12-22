package com.forja.player;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.util.Log;

import com.android.billingclient.api.AcknowledgePurchaseParams;
import com.android.billingclient.api.BillingClient;
import com.android.billingclient.api.BillingClient.BillingResponseCode;
import com.android.billingclient.api.BillingClient.ProductType;
import com.android.billingclient.api.BillingClientStateListener;
import com.android.billingclient.api.BillingFlowParams;
import com.android.billingclient.api.BillingResult;
import com.android.billingclient.api.ConsumeParams;
import com.android.billingclient.api.PendingPurchasesParams;
import com.android.billingclient.api.ProductDetails;
import com.android.billingclient.api.ProductDetails.OneTimePurchaseOfferDetails;
import com.android.billingclient.api.ProductDetails.PricingPhase;
import com.android.billingclient.api.ProductDetails.SubscriptionOfferDetails;
import com.android.billingclient.api.Purchase;
import com.android.billingclient.api.QueryProductDetailsParams;
import com.android.billingclient.api.QueryProductDetailsParams.Product;
import com.android.billingclient.api.QueryPurchasesParams;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Purchases (Google Play Billing). Forja copies this file into the Gradle project only when forja.json has products
 * (services.store.products), together with the library (crates/forja_cli/src/native.rs); without it, ForjaNative answers "sem_sdk".
 *
 * The way of a purchase: iap.buy opens Google's window and answers with the receipt; the game (or its server) gives the product;
 * iap.finish uses it up (consumable) or confirms it (permanent, subscription). Google gives the money back for what nobody finished
 * in 3 days. A purchase can also arrive with nobody waiting: paid later, or the game closed in the middle. It goes in iap.watch.
 * Everything here is on the main thread.
 */
final class ForjaStore {
    private ForjaStore() {}

    private static BillingClient client;
    private static boolean open;
    /** The try to connect that waits for its answer (0 = none), how many there were, and how long one can take. */
    private static int connecting, attempts;
    private static final long CONNECT_MS = 30_000;
    private static final List<Then> connected = new ArrayList<>();
    /** What to do when Google Play answers; why = null when it worked. */
    private interface Then { void go(BillingResult why) throws Exception; }
    /** The same for a list. With an error it has only the part that came. */
    private interface Got<T> { void got(List<T> list, BillingResult why) throws Exception; }

    /** The iap.buy in progress (0 = none), its product and whether Google's window opened. */
    private static long buying;
    private static String wanted;
    private static boolean window;
    /** The open iap.watch (0 = none), and the purchases that wait for the next one. */
    private static long watching;
    private static final List<JSONObject> late = new ArrayList<>();
    /** Purchases that the game already has in this session, by token. */
    private static final Set<String> told = new HashSet<>();

    /** Purchases that Google Play already has as confirmed, by token: confirming again would be an error. */
    private static final Set<String> confirmed = new HashSet<>();
    private static Activity activity;
    static { ForjaNative.BACK.add(ForjaStore::back); }

    /** The player is back in the game. */
    private static void back() {
        if (activity == null) return;
        final long id = buying;
        // The window closed. If Google Play says nothing about it, the game doesn't stay waiting.
        if (id != 0 && window) ForjaNative.UI.postDelayed(() -> { if (buying == id) ForjaNative.main(0, () -> search(activity, id, ended("cancelled", null))); }, 5_000);
        if (watching != 0) ForjaNative.main(0, () -> look(activity));
    }

    static String call(Activity a, long id, String name, JSONObject in) {
        ForjaNative.main(id, () -> {
            activity = a;
            switch (name) {
                case "iap.products": products(a, id, in.optJSONArray("ids")); break;
                case "iap.buy": buy(a, id, in.getString("id")); break;
                case "iap.owned": owned(a, id, false); break;
                case "iap.restore": owned(a, id, true); break;
                case "iap.finish": finish(a, id, in.getString("id"), in.optJSONObject("receipt")); break;
                default: watching = id; send(); look(a);
            }
        });
        return null;
    }

    // Google Play

    private static void connect(Activity a, Then then) throws Exception {
        if (client == null) {
            // From the second time on, the library connects again by itself.
            client = BillingClient.newBuilder(a.getApplicationContext())
                    .setListener((r, list) -> ForjaNative.main(0, () -> updated(a, r, list)))
                    .enablePendingPurchases(PendingPurchasesParams.newBuilder().enableOneTimeProducts().build())
                    .enableAutoServiceReconnection().build();
        }
        if (open) { then.go(null); return; }
        connected.add(then);
        if (connecting != 0) return;
        final int n = connecting = ++attempts;
        // Google Play can also say nothing at all: nobody stays waiting for it.
        ForjaNative.UI.postDelayed(() -> connection(n, result(BillingResponseCode.SERVICE_UNAVAILABLE)), CONNECT_MS);
        try {
            client.startConnection(new BillingClientStateListener() {
                @Override public void onBillingSetupFinished(BillingResult r) { ForjaNative.main(0, () -> connection(n, r)); }
                @Override public void onBillingServiceDisconnected() { ForjaNative.main(0, () -> connection(n, result(BillingResponseCode.SERVICE_DISCONNECTED))); }
            });
        } catch (RuntimeException e) {
            Log.w("Forja", "store: " + e);
            connection(n, result(BillingResponseCode.SERVICE_UNAVAILABLE));
        }
    }
    private static void connection(int n, BillingResult r) {
        final boolean yes = r.getResponseCode() == BillingResponseCode.OK;
        // An answer that came late still opens it for the next ones.
        open |= yes;
        if (n != connecting) return;
        connecting = 0;
        List<Then> all = new ArrayList<>(connected);
        connected.clear();
        // Each one by itself: an error in one doesn't take the answer away from the others.
        for (Then t : all) ForjaNative.main(0, () -> t.go(yes ? null : r));
    }
    private static BillingResult result(int code) { return BillingResult.newBuilder().setResponseCode(code).build(); }

    /** Answers with an error if Google Play doesn't work now. */
    private static boolean bad(long id, BillingResult why) {
        if (why == null) return false;
        if (id != 0) ForjaNative.onResult(id, ForjaNative.err(words(why))); else Log.w("Forja", "store: " + words(why));
        return true;
    }
    /** "code: what happened and what to do". */
    private static String words(BillingResult r) {
        switch (r.getResponseCode()) {
            case BillingResponseCode.NETWORK_ERROR: case BillingResponseCode.SERVICE_UNAVAILABLE: case BillingResponseCode.SERVICE_DISCONNECTED:
                return "no_internet: Google Play didn't answer. Check the internet connection and try again";
            case BillingResponseCode.BILLING_UNAVAILABLE:
                return "no_store: Purchases don't work on this device. Check the account and the country in Google Play, and update it";
            case BillingResponseCode.ITEM_UNAVAILABLE:
                return "not_for_sale: Google Play doesn't sell this product here. Check that it is active in the Play Console";
            default: return "store_error: Google Play answered " + r.getResponseCode() + " " + r.getDebugMessage();
        }
    }

    /** Kind of each product ("consumable", "permanent" or "subscription"), as in forja.json. */
    private static Map<String, String> kinds(Context c) throws Exception {
        Map<String, String> m = new HashMap<>();
        JSONArray l = ForjaNative.services(c).getJSONObject("store").getJSONArray("products");
        for (int i = 0; i < l.length(); i++) m.put(l.getJSONObject(i).getString("id"), l.getJSONObject(i).getString("kind"));
        return m;
    }

    // Products

    /** What Google Play says of these products now. It takes one type at a time: the ones sold once and then the subscriptions. */
    private static void details(Activity a, List<String> ids, Got<ProductDetails> then) throws Exception {
        Map<String, String> kinds = kinds(a);
        List<List<Product>> asks = new ArrayList<>();
        for (String type : new String[]{ProductType.INAPP, ProductType.SUBS}) {
            List<Product> l = new ArrayList<>();
            for (String id : ids) if (type.equals("subscription".equals(kinds.get(id)) ? ProductType.SUBS : ProductType.INAPP)) l.add(Product.newBuilder().setProductId(id).setProductType(type).build());
            if (!l.isEmpty()) asks.add(l);
        }
        connect(a, why -> { if (why == null) details(asks, 0, new ArrayList<>(), then); else then.got(new ArrayList<>(), why); });
    }
    private static void details(List<List<Product>> asks, int i, List<ProductDetails> all, Got<ProductDetails> then) throws Exception {
        if (i == asks.size()) { then.got(all, null); return; }
        client.queryProductDetailsAsync(QueryProductDetailsParams.newBuilder().setProductList(asks.get(i)).build(), (r, found) -> ForjaNative.main(0, () -> {
            if (r.getResponseCode() != BillingResponseCode.OK) { then.got(all, r); return; }
            all.addAll(found.getProductDetailsList());
            details(asks, i + 1, all, then);
        }));
    }

    private static void products(Activity a, long id, JSONArray ids) throws Exception {
        List<String> want = new ArrayList<>();
        for (int i = 0; ids != null && i < ids.length(); i++) want.add(ids.getString(i));
        details(a, want, (list, why) -> {
            if (bad(id, why)) return;
            JSONArray out = new JSONArray();
            for (String w : want) for (ProductDetails d : list) if (d.getProductId().equals(w)) out.put(new JSONObject().put("id", w).put("title", d.getName()).put("price", price(d)));
            ForjaNative.onResult(id, new JSONObject().put("ok", true).put("products", out).toString());
        });
    }
    /** The offer that is shown and bought: the normal one, not a discount that the game doesn't tell about. */
    private static OneTimePurchaseOfferDetails once(ProductDetails d) {
        List<OneTimePurchaseOfferDetails> l = d.getOneTimePurchaseOfferDetailsList();
        if (l == null || l.isEmpty()) return null;
        for (OneTimePurchaseOfferDetails o : l) if (o.getOfferId() == null && o.getRentalDetails() == null) return o;
        return l.get(0);
    }
    private static SubscriptionOfferDetails plan(ProductDetails d) {
        List<SubscriptionOfferDetails> l = d.getSubscriptionOfferDetails();
        if (l == null || l.isEmpty()) return null;
        for (SubscriptionOfferDetails o : l) if (o.getOfferId() == null) return o;
        return l.get(0);
    }
    private static String price(ProductDetails d) {
        if (d.getProductType().equals(ProductType.INAPP)) { OneTimePurchaseOfferDetails o = once(d); return o == null ? "" : o.getFormattedPrice(); }
        SubscriptionOfferDetails o = plan(d);
        if (o == null) return "";
        // The last phase is the price that repeats.
        List<PricingPhase> p = o.getPricingPhases().getPricingPhaseList();
        return p.isEmpty() ? "" : p.get(p.size() - 1).getFormattedPrice();
    }

    // Buying

    private static void buy(Activity a, long id, String product) throws Exception {
        if (buying != 0) { ForjaNative.onResult(id, ended("failed", "busy: another purchase is open")); return; }
        // Taken now: two quick taps don't open two windows.
        buying = id;
        wanted = product;
        try {
            // Given before, and Google Play didn't hear about it: open, it would come back now in place of a new one.
            settle(a, product, why -> window(a, id, product));
        } catch (Exception e) {
            bought(ended("failed", e.toString()));
        }
    }
    /** Google's window, with the price of now. */
    private static void window(Activity a, long id, String product) {
        try {
            details(a, Collections.singletonList(product), (list, why) -> {
                if (buying != id) return; // It ended in the meantime: the payment of another day arrived.
                try {
                    if (why != null) { bought(ended("failed", words(why))); return; }
                    if (list.isEmpty()) { bought(ended("failed", "not_for_sale: Google Play doesn't know the product '" + product + "'. Create it and turn it on in the Play Console")); return; }
                    ProductDetails d = list.get(0);
                    OneTimePurchaseOfferDetails o = once(d);
                    SubscriptionOfferDetails s = plan(d);
                    BillingFlowParams.ProductDetailsParams.Builder p = BillingFlowParams.ProductDetailsParams.newBuilder().setProductDetails(d);
                    String offer = s != null ? s.getOfferToken() : o != null ? o.getOfferToken() : null;
                    if (offer != null) p.setOfferToken(offer);
                    BillingResult r = client.launchBillingFlow(a, BillingFlowParams.newBuilder().setProductDetailsParamsList(Collections.singletonList(p.build())).build());
                    window = r.getResponseCode() == BillingResponseCode.OK;
                    if (!window) refused(a, r);
                } catch (Exception e) {
                    bought(ended("failed", e.toString()));
                }
            });
        } catch (Exception e) {
            bought(ended("failed", e.toString()));
        }
    }
    /** The end of the purchase whose window was open. */
    private static void bought(String json) {
        long id = buying;
        buying = 0;
        wanted = null;
        window = false;
        if (id != 0) ForjaNative.onResult(id, json);
    }
    private static String ended(String result, String why) {
        try {
            JSONObject o = new JSONObject().put("ok", result.equals("pending")).put("result", result);
            return (why == null ? o : o.put("error", why)).toString();
        } catch (JSONException e) {
            return "{\"ok\":false,\"result\":\"failed\"}";
        }
    }

    /** Google Play tells how the window ended, or that a purchase was paid in another way. */
    private static void updated(Activity a, BillingResult r, List<Purchase> list) throws Exception {
        if (r.getResponseCode() != BillingResponseCode.OK) { if (buying != 0) refused(a, r); return; }
        if (list != null) for (Purchase p : list) arrived(a, p);
        send();
    }
    private static void refused(Activity a, BillingResult r) throws Exception {
        if (r.getResponseCode() == BillingResponseCode.USER_CANCELED) { bought(ended("cancelled", null)); return; }
        if (r.getResponseCode() != BillingResponseCode.ITEM_ALREADY_OWNED) { bought(ended("failed", words(r))); return; }
        // A consumable that is still there was given, and Google Play is still being told about it (settle).
        search(a, buying, ended("failed", "consumable".equals(kinds(a).get(wanted)) ? "busy: Google Play is still closing the last purchase of this product. Try again in a minute"
                : "owned: this player already has this product; restore_purchases() brings it back"));
    }
    /** The product may be paid and never given, or still waiting for the payment: the game gets that. Without one, this answer. */
    private static void search(Activity a, long id, String otherwise) throws Exception {
        purchases(a, (list, why) -> {
            if (buying != id) return; // It ended in the meantime.
            Map<String, String> kinds = kinds(a);
            for (Purchase p : list) if (buying == id && products(p).contains(wanted) && !finished(kinds, p)) arrived(a, p);
            if (buying == id) bought(otherwise); // Only if none of them ended it.
        });
    }
    /** To who asked for it, or to iap.watch when nobody did. */
    private static void arrived(Activity a, Purchase p) throws Exception {
        // The game already gave it: once more would be twice for one payment.
        if (given(a).contains(p.getPurchaseToken())) return;
        boolean first = paid(p) && told.add(p.getPurchaseToken());
        for (String product : products(p)) {
            boolean asked = buying != 0 && product.equals(wanted);
            if (asked && p.getPurchaseState() == Purchase.PurchaseState.PENDING) bought(ended("pending", null));
            if (!paid(p) || !first && !asked) continue;
            JSONObject o = new JSONObject().put("receipt", receipt(p, product));
            if (asked) bought(o.put("ok", true).put("result", "ok").toString()); else late.add(o.put("id", product));
        }
    }

    // Purchases already made

    private static boolean paid(Purchase p) { return p.getPurchaseState() == Purchase.PurchaseState.PURCHASED && !p.isSuspended(); }
    /** The game already gave it: a consumable leaves Google's list when it is used up; the others stay, confirmed. */
    private static boolean finished(Map<String, String> kinds, Purchase p) {
        for (String product : products(p)) if ("consumable".equals(kinds.get(product))) return false;
        return p.isAcknowledged();
    }
    private static List<String> products(Purchase p) {
        List<String> l = new ArrayList<>();
        for (Purchase.Product x : p.getProductsList()) l.add(x.getProductId());
        return l;
    }
    private static JSONObject receipt(Purchase p, String product) throws JSONException {
        int many = 1;
        for (Purchase.Product x : p.getProductsList()) if (x.getProductId().equals(product)) many = x.getQuantity();
        return new JSONObject().put("store", "google").put("product", product).put("token", p.getPurchaseToken())
                .put("order_id", p.getOrderId()).put("package", p.getPackageName()).put("quantity", many);
    }

    private static void purchases(Activity a, Got<Purchase> then) throws Exception {
        final boolean subscriptions = kinds(a).containsValue("subscription");
        connect(a, why -> { if (why == null) purchases(ProductType.INAPP, subscriptions, new ArrayList<>(), then); else then.got(new ArrayList<>(), why); });
    }
    private static void purchases(String type, boolean subscriptions, List<Purchase> all, Got<Purchase> then) {
        client.queryPurchasesAsync(QueryPurchasesParams.newBuilder().setProductType(type).build(), (r, list) -> ForjaNative.main(0, () -> {
            boolean once = type.equals(ProductType.INAPP), ok = r.getResponseCode() == BillingResponseCode.OK;
            // A device that doesn't have subscriptions has none. Any other error is an error: "none" would take away what the player pays for.
            if (!ok && (once || r.getResponseCode() != BillingResponseCode.FEATURE_NOT_SUPPORTED)) { then.got(all, r); return; }
            if (ok) all.addAll(list);
            if (ok) for (Purchase p : list) if (p.isAcknowledged()) confirmed.add(p.getPurchaseToken());
            if (once && subscriptions) purchases(ProductType.SUBS, true, all, then); else then.got(all, null);
        }));
    }

    /** Permanent products and active subscriptions. When restoring, with the receipts and also what the game didn't finish yet. */
    private static void owned(Activity a, long id, boolean restore) throws Exception {
        purchases(a, (list, why) -> {
            if (bad(id, why)) return;
            Map<String, String> kinds = kinds(a);
            Set<String> given = given(a);
            JSONArray owned = new JSONArray(), receipts = new JSONArray();
            for (Purchase p : list) {
                // The game gave it a moment ago, and the list can still be the one from before Google Play knew.
                boolean theirs = p.isAcknowledged() || confirmed.contains(p.getPurchaseToken()) || given.contains(p.getPurchaseToken());
                if (!paid(p) || !(restore || theirs)) continue;
                for (String product : products(p)) {
                    if ("consumable".equals(kinds.get(product))) continue;
                    owned.put(product);
                    receipts.put(receipt(p, product));
                    if (restore) told.add(p.getPurchaseToken());
                }
            }
            JSONObject o = new JSONObject().put("ok", true).put("owned", owned);
            ForjaNative.onResult(id, (restore ? o.put("receipts", receipts) : o).toString());
        });
    }

    /** Purchases that were paid and that nobody finished: the ones the game doesn't know yet go to it. */
    private static void look(Activity a) throws Exception {
        purchases(a, (list, why) -> {
            if (buying != 0) return; // Again when the player comes back.
            Map<String, String> kinds = kinds(a);
            Set<String> given = given(a);
            for (Purchase p : list) {
                if (!paid(p) || finished(kinds, p)) continue;
                // Given in another session, and Google Play didn't hear about it: finished now, without giving it again.
                if (given.contains(p.getPurchaseToken())) finish(a, 0, kinds, products(p).get(0), p.getPurchaseToken(), 0);
                else arrived(a, p);
            }
            send();
        });
    }
    private static void send() throws Exception {
        if (watching == 0 || late.isEmpty()) return;
        long id = watching;
        watching = 0;
        String json = new JSONObject().put("ok", true).put("purchases", new JSONArray(late)).toString();
        late.clear();
        ForjaNative.onResult(id, json);
    }

    // Finishing

    private static final String GIVEN = "store_given";
    /** Far more than a player has open. */
    private static final int MAX_GIVEN = 300;
    private static SharedPreferences kept(Context c) { return c.getSharedPreferences("forja", Context.MODE_PRIVATE); }
    /**
     * Tokens of what the game already gave to the player, the newest last. They stay after Google Play knows: its list can be old, and
     * still bring one that was used up, or say "not owned" of one that is still open.
     */
    private static Set<String> given(Context c) {
        Set<String> s = new LinkedHashSet<>();
        for (String t : kept(c).getString(GIVEN, "").split("\n")) if (!t.isEmpty()) s.add(t);
        return s;
    }
    private static void give(Context c, String token) {
        List<String> l = new ArrayList<>(given(c));
        if (l.contains(token)) return;
        l.add(token);
        // On the disk before anything else happens: a game that closes now can't give it again.
        kept(c).edit().putString(GIVEN, String.join("\n", l.subList(Math.max(0, l.size() - MAX_GIVEN), l.size()))).commit();
    }

    private static void finish(Activity a, long id, String product, JSONObject receipt) throws Exception {
        Map<String, String> kinds = kinds(a);
        String token = receipt == null ? "" : receipt.optString("token", "");
        if (!token.isEmpty()) { finish(a, id, kinds, product, token, 0); return; }
        // The game opened again after its server approved: the receipt is the one that is still open in Google Play.
        purchases(a, (list, why) -> {
            for (Purchase p : list) if (products(p).contains(product) && paid(p) && !finished(kinds, p)) { finish(a, id, kinds, product, p.getPurchaseToken(), 0); return; }
            if (!bad(id, why)) ForjaNative.onResult(id, ForjaNative.ok()); // Nothing open: it was finished before.
        });
    }
    private static final long[] AGAIN_MS = {2_000, 10_000, 60_000};
    private static void finish(Activity a, long id, Map<String, String> kinds, String product, String token, int tries) throws Exception {
        if (!"consumable".equals(kinds.get(product)) && confirmed.contains(token)) { if (id != 0) ForjaNative.onResult(id, ForjaNative.ok()); return; }
        give(a, token);
        tell(a, kinds, product, token, why -> {
            if (why == null) { if (id != 0) ForjaNative.onResult(id, ForjaNative.ok()); }
            else if (tries < AGAIN_MS.length) ForjaNative.UI.postDelayed(() -> ForjaNative.main(0, () -> finish(a, id, kinds, product, token, tries + 1)), AGAIN_MS[tries]);
            else bad(id, why); // Next time the game opens, look() finishes it.
        });
    }
    /** The purchase of this product that the game already gave and that is still open in Google Play, if there is one. */
    private static void settle(Activity a, String product, Then then) throws Exception {
        if (given(a).isEmpty()) { then.go(null); return; }
        purchases(a, (list, why) -> {
            Map<String, String> kinds = kinds(a);
            Set<String> given = given(a);
            for (Purchase p : list) if (products(p).contains(product) && given.contains(p.getPurchaseToken()) && !finished(kinds, p)) { tell(a, kinds, product, p.getPurchaseToken(), then); return; }
            then.go(null);
        });
    }
    /** Tells Google Play that the product was given: it is used up (consumable) or confirmed. */
    private static void tell(Activity a, Map<String, String> kinds, String product, String token, Then then) throws Exception {
        connect(a, why -> {
            if (why != null) { then.go(why); return; }
            if ("consumable".equals(kinds.get(product))) {
                client.consumeAsync(ConsumeParams.newBuilder().setPurchaseToken(token).build(), (r, t) -> ForjaNative.main(0, () -> closed(token, r, then)));
            } else {
                client.acknowledgePurchase(AcknowledgePurchaseParams.newBuilder().setPurchaseToken(token).build(), r -> ForjaNative.main(0, () -> closed(token, r, then)));
            }
        });
    }
    private static void closed(String token, BillingResult r, Then then) throws Exception {
        boolean yes = r.getResponseCode() == BillingResponseCode.OK;
        if (yes) confirmed.add(token);
        // Not owned: it was used up in another try, the money went back, or Google Play's list is old. Nothing more to do now, and look()
        // tries again when the game opens if the purchase is still there.
        then.go(yes || r.getResponseCode() == BillingResponseCode.ITEM_NOT_OWNED ? null : r);
    }
}
