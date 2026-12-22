package com.forja.player;

import android.app.Activity;

import com.google.android.play.core.review.ReviewInfo;
import com.google.android.play.core.review.ReviewManager;
import com.google.android.play.core.review.ReviewManagerFactory;

import org.json.JSONObject;

/**
 * Google Play's rating window over the game. Forja copies this file into the Gradle project only when a script calls ask_review(),
 * together with the library (crates/forja_cli/src/native.rs). Google decides whether the window shows up and never says what the
 * player did, so the answer is always the same.
 */
final class ForjaReview {
    private ForjaReview() {}

    static String call(Activity a, long id, String name, JSONObject in) {
        ReviewManager m = ReviewManagerFactory.create(a);
        m.requestReviewFlow().addOnCompleteListener(t -> ForjaNative.main(id, () -> {
            if (!t.isSuccessful()) { ForjaNative.onResult(id, ForjaNative.err("no_store: Google Play didn't open the rating window")); return; }
            ReviewInfo info = t.getResult();
            m.launchReviewFlow(a, info).addOnCompleteListener(x -> ForjaNative.onResult(id, ForjaNative.ok()));
        }));
        return null;
    }
}
