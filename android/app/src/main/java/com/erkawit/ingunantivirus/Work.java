package com.erkawit.ingunantivirus;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONObject;

/**
 * The regular work: new definitions, apps that were installed since the last time, and new versions of this app. The
 * system starts it when it suits the battery. Between the times nothing of the app runs.
 */
public final class Work extends JobService {
    private static final int ID = 1;
    private static final long EVERY = 6 * 60 * 60 * 1000L;
    private volatile boolean stopped;

    static void plan(Context context) {
        JobScheduler jobs = context.getSystemService(JobScheduler.class);
        if (jobs.getPendingJob(ID) != null) return;
        jobs.schedule(new JobInfo.Builder(ID, new ComponentName(context, Work.class))
            .setPeriodic(EVERY)
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setRequiresBatteryNotLow(true)
            .setPersisted(true)
            .build());
    }

    @Override
    public boolean onStartJob(JobParameters params) {
        new Thread(() -> {
            run(this, () -> stopped);
            jobFinished(params, false);
        }).start();
        return true;
    }

    @Override
    public boolean onStopJob(JobParameters params) {
        stopped = true;
        return true;
    }

    static void run(Context context, java.util.function.BooleanSupplier stop) {
        SharedPreferences store = Store.of(context);
        boolean fresh = false;
        try {
            fresh = Defs.update(context);
        } catch (IOException e) {
            android.util.Log.w("IngUn", "no new definitions", e);
        }
        try {
            long started = System.currentTimeMillis();
            Scanner scanner = new Scanner(context);
            // With new definitions, an app that was fine before can turn out to be known now.
            List<Scanner.Finding> now = scanner.apps(fresh ? 0 : store.getLong("looked", 0), Store.trusted(context), stop);
            if (stop.getAsBoolean()) return;
            List<Scanner.Finding> before = Store.found(context);
            List<Scanner.Finding> all = new ArrayList<>(now);
            for (Scanner.Finding old : before) {
                if (!fresh && now.stream().noneMatch(f -> f.id.equals(old.id))) all.add(old);
            }
            Store.save(context, all, context.getPackageManager().getInstalledPackages(0).size() - 1);
            store.edit().putLong("looked", started).apply();
            for (Scanner.Finding f : now) {
                if (before.stream().noneMatch(b -> b.id.equals(f.id))) tell(context, f.id.hashCode(), context.getString(R.string.notify_found, f.title), context.getString(R.string.notify_look), "home");
            }
        } catch (IOException e) {
            android.util.Log.w("IngUn", "could not look at the apps", e);
        }
        try {
            JSONObject release = Updates.look(context);
            if (release != null && !release.optString("version").equals(store.getString("told", ""))) {
                tell(context, 1, context.getString(R.string.new_version, release.optString("version")), context.getString(Updates.isUrgent(release) ? R.string.urgent : R.string.install), "update");
                store.edit().putString("told", release.optString("version")).apply();
            }
        } catch (IOException e) {
            android.util.Log.w("IngUn", "no answer about new versions", e);
        }
    }

    private static void tell(Context context, int id, String title, String text, String page) {
        NotificationManager manager = context.getSystemService(NotificationManager.class);
        manager.createNotificationChannel(new NotificationChannel("alerts", context.getString(R.string.channel), NotificationManager.IMPORTANCE_HIGH));
        Intent open = new Intent(context, MainActivity.class).putExtra("page", page).setAction("show-" + page);
        manager.notify(id, new Notification.Builder(context, "alerts")
            .setSmallIcon(R.drawable.ic_holes)
            .setColor(context.getColor(R.color.accent))
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setContentIntent(PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT))
            .build());
    }
}
