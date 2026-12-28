package com.forja.player;

import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("forja_player");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        ForjaNative.openedBy(getIntent());
        ForjaNative.language(this);
        ForjaNative.screen(this);
        // forja.json android.keep_screen_on (res/values/bools.xml gerado pelo Forja)
        if (getResources().getBoolean(R.bool.forja_keep_screen_on)) {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
    }

    /** Ponte do Forja: chamado pelo Rust (forja_player/src/android.rs) numa linha de fundo. */
    public String forjaCall(long id, String name, String json) {
        return ForjaNative.call(this, id, name, json);
    }

    /** A pessoa trocou o idioma do aparelho com o jogo aberto (a Activity nao reinicia: configChanges locale). */
    @Override
    public void onConfigurationChanged(android.content.res.Configuration c) {
        super.onConfigurationChanged(c);
        ForjaNative.language(this);
    }

    @Override
    protected void onNewIntent(android.content.Intent intent) {
        super.onNewIntent(intent);
        ForjaNative.openedBy(intent);
    }

    @Override
    public void onRequestPermissionsResult(int code, String[] perms, int[] results) {
        super.onRequestPermissionsResult(code, perms, results);
        ForjaNative.permissionResult(code, results);
    }

    @Override
    protected void onPause() {
        ForjaNative.pause(this);
        super.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        ForjaNative.resume(this);
    }

    /**
     * The engine starts once in each process, and doesn't end with this screen: closing it would wait for ever, and so would the next one.
     * Android makes the screen again when something changes that configChanges doesn't have; then the game opens in a new process.
     */
    @Override
    protected void onDestroy() {
        android.os.Process.killProcess(android.os.Process.myPid());
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        ForjaNative.focus(hasFocus);

        if (hasFocus) {
            hideSystemUi();
        }
    }

    private void hideSystemUi() {
        View decorView = getWindow().getDecorView();
        decorView.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN
        );
    }
}