package com.forja.player;

import android.Manifest;
import android.app.Activity;
import android.app.AlarmManager;
import android.app.PendingIntent;
import android.os.SystemClock;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.media.MediaScannerConnection;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.os.VibratorManager;
import android.provider.MediaStore;
import android.text.Editable;
import android.text.InputFilter;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.KeyEvent;
import android.view.Surface;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;

import androidx.core.content.FileProvider;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;

/**
 * Lado Java da ponte do Forja (forja_runtime/src/device.rs e forja_player/src/android.rs).
 * Cada pedido chega com um numero, um nome e dados em JSON, numa linha de fundo (nunca no quadro do jogo),
 * e devolve JSON {"ok": true|false, ...}. Devolver null = a resposta vem depois por onResult(numero, json).
 * Pecas novas (servicos do celular) entram como mais um nome no switch.
 */
public final class ForjaNative {
    private ForjaNative() {}

    /** Gravidade nos eixos da tela (x direita, y cima, z para fora), em m/s2. */
    static native void onTilt(float x, float y, float z);
    /** Resposta de um pedido que devolveu null. */
    static native void onResult(long id, String json);
    /** Outra tela cobriu o jogo (anuncio, compra, compartilhar) ou ele voltou: o som pausa enquanto isso. */
    static native void onAway(boolean away);
    /** Texto inteiro do campo aberto; como: 0 digitando, 1 confirmou, 2 fechou o teclado. */
    static native void onText(String text, int how);
    /** Idioma do aparelho, como "pt-BR" (ao abrir e quando a pessoa troca nas configuracoes). */
    static native void onLanguage(String tag);
    /** Altura do teclado aberto, em fracao da altura da tela (0 = fechado): o jogo sobe a tela se cobrir o campo. */
    static native void onKeyboard(float frac);
    /** Andamento de um pacote extra (forja_runtime/src/packs.rs): estado, bytes, pasta dos arquivos e erro. */
    static native void onPack(String name, String state, long done, long total, String path, String error);

    private static SensorEventListener tilt;
    private static boolean tiltWanted;
    private static final int ASK_STORAGE = 7316;

    static String call(Activity a, long id, String name, String json) {
        try {
            JSONObject in = new JSONObject(json);
            switch (name) {
                case "vibrate": return vibrate(a, in);
                case "save_image": return saveImage(a, in);
                case "share": return share(a, in);
                case "open_url": return openUrl(a, id, in);
                case "copy_text": return copyText(a, id, in);
                case "open_settings": return open(a, id, new Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", a.getPackageName(), null)), "this device didn't open the settings");
                case "tilt_start": tiltWanted = true; return tiltOn(a);
                case "tilt_stop": tiltWanted = false; tiltOff(a); return ok();
                case "pack.states": case "pack.fetch": case "pack.remove": return packs(a, name, in);
                case "keyboard.show": return keyboardShow(a, in);
                case "keyboard.hide": a.runOnUiThread(() -> keyboardHide(a)); return ok();
                case "notify.schedule": return notifySchedule(a, in);
                case "notify.cancel": return notifyCancel(a);
                case "push.ask": return pushAsk(a, id);
                case "push.opened": return pushOpened(a);
                // Precisam do SDK e da conta do servico (docs/MOBILE_SERVICES.md): ainda nao estao no app.
                case "ad.load": case "ad.show": case "ad.hide": return err("sem_sdk: Ads need AdMob turned on in forja.json (services.admob)");
                case "iap.products": case "iap.buy": case "iap.restore": case "iap.owned": return err("sem_sdk: Purchases need Google Play Billing and the app on Google Play");
                case "analytics.event": case "crash.log": case "crash.key": case "remote.fetch": return err("sem_sdk: Needs Firebase turned on in forja.json (services.firebase)");
                case "login.start": case "login.out": return err("sem_sdk: Sign-in needs Firebase Auth");
                case "consent.ask": return err("sem_sdk: Consent needs the AdMob UMP library");
                case "review.ask": return err("sem_sdk: Asking for a rating needs the Play Review library");
                default: return err("This app does not have the '" + name + "' service");
            }
        } catch (Throwable e) {
            return err(e.toString());
        }
    }

    /** App em segundo plano: sensor desligado (bateria); volta sozinho. */
    /**
     * Pacotes fast_follow e on_demand: ForjaPacks (biblioteca da Play) so existe no AAB de um jogo que tem um desses.
     * Sem ele (APK de teste, Modo de teste), os arquivos ja vieram dentro do app: tudo pronto na hora.
     */
    private static String packs(Activity a, String name, JSONObject in) throws Exception {
        try {
            Class<?> c = Class.forName("com.forja.player.ForjaPacks");
            return (String) c.getDeclaredMethod("call", Activity.class, String.class, JSONObject.class).invoke(null, a, name, in);
        } catch (ClassNotFoundException e) {
            org.json.JSONArray names = in.optJSONArray("names");
            if (names == null) names = new org.json.JSONArray().put(in.optString("name", ""));
            String st = name.equals("pack.remove") ? "not_installed" : "ready";
            for (int i = 0; i < names.length(); i++) onPack(names.optString(i), st, 0, 0, "", "");
            return ok();
        }
    }

    static void language(Activity a) {
        android.content.res.Configuration c = a.getResources().getConfiguration();
        Locale l = Build.VERSION.SDK_INT >= 24 ? c.getLocales().get(0) : c.locale;
        if (l != null) onLanguage(l.toLanguageTag());
    }

    // Teclado do aparelho para o text_field do jogo: um campo de texto invisivel de 1x1 recebe as letras
    // (com acento, correcao e colar) e manda o texto inteiro ao Rust a cada mudanca.
    private static EditText field;
    private static boolean quiet;
    private static float keysShown = -1f;

    /** Quanto da tela o teclado cobre agora; manda ao Rust so quando muda. */
    private static void measureKeys(Activity a) {
        View root = a.getWindow().getDecorView();
        int h = root.getHeight();
        if (h <= 0) return;
        int ime = 0;
        if (field != null && field.getVisibility() == View.VISIBLE) {
            if (Build.VERSION.SDK_INT >= 30) {
                android.view.WindowInsets in = root.getRootWindowInsets();
                if (in != null) ime = in.getInsets(android.view.WindowInsets.Type.ime()).bottom;
            } else {
                android.graphics.Rect r = new android.graphics.Rect();
                root.getWindowVisibleDisplayFrame(r);
                ime = h - r.bottom;
                if (ime < h * 0.15f) ime = 0; // barra de navegacao, nao teclado
            }
        }
        float f = Math.max(0, ime) / (float) h;
        // O teclado sumiu com o campo aberto (Voltar no Android 13+, que o proprio teclado trata, ou o botao de
        // esconder): fecha o campo sem confirmar, mantendo o texto.
        boolean dropped = keysShown > 0 && f == 0 && field != null && field.getVisibility() == View.VISIBLE;
        if (f != keysShown) { keysShown = f; onKeyboard(f); }
        if (dropped) closeField(a, 2);
    }

    private static String keyboardShow(final Activity a, JSONObject in) {
        final String text = in.optString("text", "");
        final int max = Math.max(1, in.optInt("max", 64));
        a.runOnUiThread(() -> {
            if (field == null) {
                field = new EditText(a) {
                    @Override public boolean onKeyPreIme(int code, KeyEvent e) {
                        // Voltar com o teclado aberto: fecha o campo sem confirmar.
                        if (code == KeyEvent.KEYCODE_BACK && e.getAction() == KeyEvent.ACTION_UP) { closeField(a, 2); return true; }
                        return super.onKeyPreIme(code, e);
                    }
                };
                field.setSingleLine(true);
                field.setInputType(InputType.TYPE_CLASS_TEXT);
                field.setImeOptions(EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN);
                field.setBackground(null);
                field.setTextColor(0);
                field.setCursorVisible(false);
                field.addTextChangedListener(new TextWatcher() {
                    @Override public void beforeTextChanged(CharSequence s, int st, int c, int af) {}
                    @Override public void onTextChanged(CharSequence s, int st, int b, int c) {}
                    @Override public void afterTextChanged(Editable s) { if (!quiet) onText(s.toString(), 0); }
                });
                field.setOnEditorActionListener((v, action, ev) -> {
                    boolean enter = ev != null && ev.getKeyCode() == KeyEvent.KEYCODE_ENTER && ev.getAction() == KeyEvent.ACTION_DOWN;
                    if (action == EditorInfo.IME_ACTION_DONE || enter) { closeField(a, 1); return true; }
                    return false;
                });
                a.addContentView(field, new ViewGroup.LayoutParams(1, 1));
                a.getWindow().getDecorView().getViewTreeObserver().addOnGlobalLayoutListener(() -> measureKeys(a));
            }
            boolean number = in.optBoolean("number", false), password = in.optBoolean("password", false);
            // Password: the keyboard neither suggests nor learns what is typed.
            field.setInputType(number ? InputType.TYPE_CLASS_NUMBER | (password ? InputType.TYPE_NUMBER_VARIATION_PASSWORD : 0)
                    : InputType.TYPE_CLASS_TEXT | (password ? InputType.TYPE_TEXT_VARIATION_PASSWORD : 0));
            quiet = true;
            field.setFilters(new InputFilter[] { new InputFilter.LengthFilter(max) });
            field.setText(text);
            field.setSelection(field.length());
            quiet = false;
            field.setVisibility(View.VISIBLE);
            field.requestFocus();
            // Depois do foco assentar; antes disso o sistema ignora o pedido.
            field.post(() -> {
                InputMethodManager im = (InputMethodManager) a.getSystemService(Context.INPUT_METHOD_SERVICE);
                if (im != null) im.showSoftInput(field, InputMethodManager.SHOW_IMPLICIT);
            });
        });
        return ok();
    }

    private static void closeField(Activity a, int how) {
        if (field == null || field.getVisibility() != View.VISIBLE) return;
        onText(field.getText().toString(), how);
        keyboardHide(a);
    }

    private static void keyboardHide(Activity a) {
        if (field == null || field.getVisibility() != View.VISIBLE) return;
        InputMethodManager im = (InputMethodManager) a.getSystemService(Context.INPUT_METHOD_SERVICE);
        if (im != null) im.hideSoftInputFromWindow(field.getWindowToken(), 0);
        field.clearFocus();
        field.setVisibility(View.GONE);
        measureKeys(a);
    }

    static void pause(Activity a) { tiltOff(a); onAway(true); }
    static void resume(Activity a) { onAway(false); if (tiltWanted) tiltOn(a); }

    /** Pedido de permissao em andamento (push.ask): a resposta vai por onResult quando a pessoa escolher. */
    private static long asking;
    private static final int ASK_PUSH = 7317;
    /** Dados da notificacao que abriu o jogo, lidos uma vez por push.opened. */
    private static String opened;
    static void openedBy(android.content.Intent i) {
        if (i != null && i.hasExtra("forja_push")) { opened = i.getStringExtra("forja_push"); i.removeExtra("forja_push"); }
    }
    static void permissionResult(int code, int[] results) {
        if (code != ASK_PUSH || asking == 0) return;
        boolean ok = results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED;
        onResult(asking, "{\"ok\":true,\"granted\":" + ok + "}");
        asking = 0;
    }

    private static String notifySchedule(Activity a, JSONObject in) throws Exception {
        AlarmManager am = (AlarmManager) a.getSystemService(Context.ALARM_SERVICE);
        if (am == null) return err("This device has no AlarmManager, so notifications cannot be scheduled");
        int id = in.optInt("id", (int) (System.currentTimeMillis() & 0x7fffffff));
        Intent i = new Intent(a, ForjaAlarm.class);
        i.putExtra("id", id);
        i.putExtra("title", in.optString("title", ""));
        i.putExtra("text", in.optString("text", ""));
        Object data = in.opt("data");
        i.putExtra("data", data == null ? "{}" : data.toString());
        PendingIntent p = PendingIntent.getBroadcast(a, id, i, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        long ms = Math.max(1000, (long) (in.optDouble("seconds", 60) * 1000));
        // Sem hora exata (nao pede permissao de alarme exato): o sistema pode atrasar alguns minutos para poupar bateria.
        am.set(AlarmManager.ELAPSED_REALTIME_WAKEUP, SystemClock.elapsedRealtime() + ms, p);
        a.getSharedPreferences("forja", Context.MODE_PRIVATE).edit().putString("alarms",
                a.getSharedPreferences("forja", Context.MODE_PRIVATE).getString("alarms", "") + id + ",").apply();
        return new JSONObject().put("ok", true).put("id", id).toString();
    }

    private static String notifyCancel(Activity a) {
        AlarmManager am = (AlarmManager) a.getSystemService(Context.ALARM_SERVICE);
        android.content.SharedPreferences sp = a.getSharedPreferences("forja", Context.MODE_PRIVATE);
        for (String s : sp.getString("alarms", "").split(",")) {
            if (s.isEmpty() || am == null) continue;
            int id = Integer.parseInt(s);
            PendingIntent p = PendingIntent.getBroadcast(a, id, new Intent(a, ForjaAlarm.class), PendingIntent.FLAG_NO_CREATE | PendingIntent.FLAG_IMMUTABLE);
            if (p != null) am.cancel(p);
        }
        sp.edit().remove("alarms").apply();
        android.app.NotificationManager nm = (android.app.NotificationManager) a.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm != null) nm.cancelAll();
        return ok();
    }

    private static String pushAsk(Activity a, long id) {
        android.app.NotificationManager nm = (android.app.NotificationManager) a.getSystemService(Context.NOTIFICATION_SERVICE);
        boolean on = nm != null && nm.areNotificationsEnabled();
        // Android 12 or older never asks: they are on until the player turns them off in the settings.
        if (on || Build.VERSION.SDK_INT < 33) return "{\"ok\":true,\"granted\":" + on + "}";
        asking = id;
        a.runOnUiThread(() -> a.requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS}, ASK_PUSH));
        return null;
    }

    private static String pushOpened(Activity a) throws Exception {
        String d = opened;
        opened = null;
        JSONObject r = new JSONObject().put("ok", true);
        r.put("data", d == null ? JSONObject.NULL : new JSONObject(d));
        return r.toString();
    }

    private static String ok() { return "{\"ok\":true}"; }
    private static String err(String why) {
        try { return new JSONObject().put("ok", false).put("error", why).toString(); } catch (Exception e) { return "{\"ok\":false}"; }
    }

    private static String vibrate(Activity a, JSONObject in) {
        Vibrator v;
        if (Build.VERSION.SDK_INT >= 31) {
            VibratorManager m = (VibratorManager) a.getSystemService(Context.VIBRATOR_MANAGER_SERVICE);
            v = m == null ? null : m.getDefaultVibrator();
        } else {
            v = (Vibrator) a.getSystemService(Context.VIBRATOR_SERVICE);
        }
        if (v == null || !v.hasVibrator()) return err("This device cannot vibrate");
        long ms = Math.max(5, Math.min(1000, in.optLong("ms", 35)));
        double s = Math.max(0, Math.min(1, in.optDouble("strength", 0.6)));
        int amp = v.hasAmplitudeControl() ? (int) Math.max(1, Math.round(s * 255)) : VibrationEffect.DEFAULT_AMPLITUDE;
        v.vibrate(VibrationEffect.createOneShot(ms, amp));
        return ok();
    }

    /** Imagem do pedido: arquivo (foto da tela) ou arquivo do projeto dentro do app (assets). */
    private static byte[] image(Activity a, JSONObject in) throws Exception {
        String path = in.getString("path");
        try (InputStream s = in.optBoolean("asset") ? a.getAssets().open(path) : new FileInputStream(path)) {
            ByteArrayOutputStream o = new ByteArrayOutputStream();
            byte[] b = new byte[64 * 1024];
            for (int n; (n = s.read(b)) > 0; ) o.write(b, 0, n);
            return o.toByteArray();
        }
    }
    private static String mime(String path) {
        String p = path.toLowerCase();
        return p.endsWith(".jpg") || p.endsWith(".jpeg") ? "image/jpeg" : p.endsWith(".webp") ? "image/webp" : "image/png";
    }
    private static String ext(String path) {
        int i = path.lastIndexOf('.');
        return i < 0 ? ".png" : path.substring(i);
    }
    private static String album(Activity a) {
        CharSequence l = a.getApplicationInfo().loadLabel(a.getPackageManager());
        return l.toString().replaceAll("[\\\\/:*?\"<>|]", "_");
    }

    private static String saveImage(Activity a, JSONObject in) throws Exception {
        byte[] bytes = image(a, in);
        String path = in.getString("path");
        String file = in.optString("name", "imagem") + "_" + System.currentTimeMillis() + ext(path);
        if (Build.VERSION.SDK_INT >= 29) {
            // Android 10 ou mais novo: MediaStore, sem pedir permissao.
            ContentResolver r = a.getContentResolver();
            ContentValues cv = new ContentValues();
            cv.put(MediaStore.Images.Media.DISPLAY_NAME, file);
            cv.put(MediaStore.Images.Media.MIME_TYPE, mime(path));
            cv.put(MediaStore.Images.Media.RELATIVE_PATH, Environment.DIRECTORY_PICTURES + "/" + album(a));
            cv.put(MediaStore.Images.Media.IS_PENDING, 1);
            Uri uri = r.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, cv);
            if (uri == null) return err("The gallery did not accept the image. Check the storage permission and try again");
            try (OutputStream o = r.openOutputStream(uri)) { o.write(bytes); }
            cv.clear();
            cv.put(MediaStore.Images.Media.IS_PENDING, 0);
            r.update(uri, cv, null, null);
            return ok();
        }
        // Android 8 e 9: precisa da permissao de gravar (o Forja poe no manifesto so ate o 9).
        if (a.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
            a.requestPermissions(new String[]{Manifest.permission.WRITE_EXTERNAL_STORAGE}, ASK_STORAGE);
            return err("permission");
        }
        File dir = new File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_PICTURES), album(a));
        if (!dir.isDirectory() && !dir.mkdirs()) return err("Could not create the gallery folder. Check the free space and try again");
        File out = new File(dir, file);
        try (OutputStream o = new FileOutputStream(out)) { o.write(bytes); }
        MediaScannerConnection.scanFile(a, new String[]{out.getAbsolutePath()}, new String[]{mime(path)}, null);
        return ok();
    }

    private static String share(Activity a, JSONObject in) throws Exception {
        Intent i = new Intent(Intent.ACTION_SEND);
        String text = in.optString("text", "");
        if (!text.isEmpty()) i.putExtra(Intent.EXTRA_TEXT, text);
        if (in.has("path")) {
            // A imagem vai por uma copia no cache, entregue pelo FileProvider do manifesto (sem permissao).
            File dir = new File(a.getCacheDir(), "forja_share");
            if (!dir.isDirectory() && !dir.mkdirs()) return err("Could not prepare the image. Check the free space and try again");
            File f = new File(dir, in.optString("name", "imagem") + ext(in.getString("path")));
            try (OutputStream o = new FileOutputStream(f)) { o.write(image(a, in)); }
            Uri u = FileProvider.getUriForFile(a, a.getPackageName() + ".forja.files", f);
            i.setType(mime(f.getName()));
            i.putExtra(Intent.EXTRA_STREAM, u);
            i.setClipData(ClipData.newRawUri("", u));
            i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } else {
            i.setType("text/plain");
        }
        Intent chooser = Intent.createChooser(i, null);
        a.runOnUiThread(() -> a.startActivity(chooser));
        return ok();
    }

    /** Opens a web page or an e-mail in the app that the person uses for it. The engine only lets http, https and mailto through. */
    private static String openUrl(final Activity a, final long id, JSONObject in) throws Exception {
        Uri u = Uri.parse(in.getString("url"));
        return open(a, id, new Intent("mailto".equalsIgnoreCase(u.getScheme()) ? Intent.ACTION_SENDTO : Intent.ACTION_VIEW, u.normalizeScheme()), "no app on this device opens this address");
    }

    /** A screen of another app on top of the game. none = what to answer when there is no such app. */
    private static String open(final Activity a, final long id, final Intent i, final String none) {
        a.runOnUiThread(() -> {
            String r = ok();
            try {
                a.startActivity(i);
            } catch (Exception e) {
                r = err(none);
            }
            onResult(id, r);
        });
        return null;
    }

    private static String copyText(final Activity a, final long id, JSONObject in) {
        final String text = in.optString("text", "");
        a.runOnUiThread(() -> {
            String r = ok();
            try {
                ((android.content.ClipboardManager) a.getSystemService(Context.CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("", text));
            } catch (Exception e) {
                r = err("this device didn't copy the text");
            }
            onResult(id, r);
        });
        return null;
    }

    private static synchronized String tiltOn(Activity a) {
        if (tilt != null) return ok();
        SensorManager sm = (SensorManager) a.getSystemService(Context.SENSOR_SERVICE);
        if (sm == null) return err("This device has no sensors");
        Sensor s = sm.getDefaultSensor(Sensor.TYPE_GRAVITY);
        if (s == null) s = sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
        if (s == null) return err("This device has no tilt sensor");
        final int rot = a.getWindowManager().getDefaultDisplay().getRotation();
        tilt = new SensorEventListener() {
            @Override public void onSensorChanged(SensorEvent e) {
                float x = e.values[0], y = e.values[1];
                // Eixos do aparelho -> eixos da tela, como no exemplo AccelerometerPlay do Android.
                switch (rot) {
                    case Surface.ROTATION_90: { float t = x; x = -y; y = t; break; }
                    case Surface.ROTATION_180: x = -x; y = -y; break;
                    case Surface.ROTATION_270: { float t = x; x = y; y = -t; break; }
                    default: break;
                }
                onTilt(x, y, e.values[2]);
            }
            @Override public void onAccuracyChanged(Sensor s, int accuracy) {}
        };
        sm.registerListener(tilt, s, SensorManager.SENSOR_DELAY_GAME);
        return ok();
    }

    private static synchronized void tiltOff(Activity a) {
        if (tilt == null) return;
        SensorManager sm = (SensorManager) a.getSystemService(Context.SENSOR_SERVICE);
        if (sm != null) sm.unregisterListener(tilt);
        tilt = null;
    }
}
