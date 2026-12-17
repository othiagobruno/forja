package com.forja.player;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

/**
 * Notificacao local marcada por notify.schedule (ForjaNative): o AlarmManager acorda este receptor na hora, com o
 * app aberto ou fechado. Tocar nela abre o jogo com os dados em "forja_push" (push.opened -> on_push).
 * O Forja so declara este receptor no manifesto quando algum script usa notify.
 */
public final class ForjaAlarm extends BroadcastReceiver {
    static final String CHANNEL = "forja";

    @Override
    public void onReceive(Context c, Intent in) {
        NotificationManager nm = (NotificationManager) c.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) return;
        CharSequence label = c.getApplicationInfo().loadLabel(c.getPackageManager());
        nm.createNotificationChannel(new NotificationChannel(CHANNEL, label, NotificationManager.IMPORTANCE_DEFAULT));
        Intent open = new Intent(c, MainActivity.class);
        open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        open.putExtra("forja_push", in.getStringExtra("data"));
        int id = in.getIntExtra("id", 0);
        PendingIntent tap = PendingIntent.getActivity(c, id, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Notification n = new Notification.Builder(c, CHANNEL)
                .setSmallIcon(c.getApplicationInfo().icon)
                .setContentTitle(in.getStringExtra("title"))
                .setContentText(in.getStringExtra("text"))
                .setAutoCancel(true)
                .setContentIntent(tap)
                .build();
        try { nm.notify(id, n); } catch (SecurityException e) { /* sem permissao de notificacao: nada aparece */ }
    }
}
