package com.ingun.antivirus;

import android.app.Notification;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.IBinder;
import java.io.File;
import java.io.IOException;

/** A scan that the user started. With its notification it can take as long as it needs, also without the window. */
public final class ScanService extends Service {
    private static final int ID = 2;

    static void start(Context context, File folder) {
        context.startForegroundService(new Intent(context, ScanService.class).putExtra("folder", folder.getPath()));
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int id) {
        String path = intent == null ? null : intent.getStringExtra("folder");
        Drives.Drive drive = path == null ? null : Drives.at(this, new File(path));
        Intent open = new Intent(this, MainActivity.class).putExtra("page", "scan").setAction("show-scan");
        Notification.Builder note = new Notification.Builder(this, Work.quietChannel(this))
            .setSmallIcon(R.drawable.ic_holes)
            .setColor(getColor(R.color.accent))
            .setContentTitle(getString(R.string.scanning_place, drive == null ? "" : drive.name))
            .setProgress(0, 0, true)
            .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT));
        if (Build.VERSION.SDK_INT >= 34) startForeground(ID, note.build(), ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
        else startForeground(ID, note.build());
        if (drive == null || Scan.isRunning()) {
            stopSelf(id);
            return START_NOT_STICKY;
        }
        new Thread(() -> {
            try {
                // The user is here, so threats are shown and not taken away.
                Scan.Result result = Scan.run(this, drive.folder, drive.name, 0, false, () -> false);
                if (result != null) {
                    Scan.remember(this, "drive", drive, result);
                    if (!result.stopped) Work.tellResult(this, drive.name, result);
                }
            } catch (IOException e) {
                android.util.Log.w("IngUn", "could not scan", e);
            }
            stopForeground(STOP_FOREGROUND_REMOVE);
            stopSelf(id);
        }).start();
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
