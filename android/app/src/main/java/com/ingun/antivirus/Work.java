package com.ingun.antivirus;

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
import android.os.PersistableBundle;
import android.provider.MediaStore;
import android.text.format.DateUtils;
import java.io.File;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONObject;

/**
 * The regular work: new definitions, apps that were installed since the last time, and new versions of this app. The
 * system starts it when it suits the battery. It also starts it when files arrive or a drive is plugged in. Between the
 * times nothing of the app runs.
 */
public final class Work extends JobService {
    private static final int ID = 1;
    private static final long EVERY = 6 * 60 * 60 * 1000L;
    /** New files in the downloads. */
    private static final int ARRIVED = 2;
    /** A drive that was plugged in. */
    private static final int VISIT = 3;
    /** The jobs that the system wants to end. Several can run in here at the same time. */
    private final java.util.Set<Integer> stopped = java.util.concurrent.ConcurrentHashMap.newKeySet();

    static void plan(Context context) {
        await(context);
        JobScheduler jobs = context.getSystemService(JobScheduler.class);
        if (jobs.getPendingJob(ID) != null) return;
        jobs.schedule(new JobInfo.Builder(ID, new ComponentName(context, Work.class))
            .setPeriodic(EVERY)
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setRequiresBatteryNotLow(true)
            .setPersisted(true)
            .build());
    }

    /** Asks the system to say when files have changed. It says so once, so this is asked again each time. */
    static void await(Context context) {
        JobScheduler jobs = context.getSystemService(JobScheduler.class);
        if (!Store.of(context).getBoolean("downloads", true) || !Drives.allowed(context)) {
            jobs.cancel(ARRIVED);
            return;
        }
        if (jobs.getPendingJob(ARRIVED) != null) return;
        jobs.schedule(new JobInfo.Builder(ARRIVED, new ComponentName(context, Work.class))
            .addTriggerContentUri(new JobInfo.TriggerContentUri(MediaStore.Files.getContentUri("external"), JobInfo.TriggerContentUri.FLAG_NOTIFY_FOR_DESCENDANTS))
            .setTriggerContentUpdateDelay(2000)
            .setTriggerContentMaxDelay(15000)
            .build());
    }

    /** Scans a drive that was plugged in. */
    static void visit(Context context, Drives.Drive drive) {
        PersistableBundle extras = new PersistableBundle();
        extras.putString("folder", drive.folder.getPath());
        context.getSystemService(JobScheduler.class).schedule(new JobInfo.Builder(VISIT, new ComponentName(context, Work.class)).setOverrideDeadline(0).setExtras(extras).build());
    }

    @Override
    public boolean onStartJob(JobParameters params) {
        int id = params.getJobId();
        stopped.remove(id);
        new Thread(() -> {
            java.util.function.BooleanSupplier stop = () -> stopped.contains(id);
            if (id == ARRIVED) arrived(this, stop);
            else if (id == VISIT) look(this, Drives.at(this, new File(String.valueOf(params.getExtras().getString("folder")))), "drive", stop);
            else run(this, stop);
            jobFinished(params, false);
            if (id == ARRIVED) await(this);
        }).start();
        return true;
    }

    @Override
    public boolean onStopJob(JobParameters params) {
        stopped.add(params.getJobId());
        // It would begin again from the start, and come to the same end.
        return params.getJobId() == ID;
    }

    static void arrived(Context context, java.util.function.BooleanSupplier stop) {
        SharedPreferences store = Store.of(context);
        long now = System.currentTimeMillis();
        long since = store.getLong("arrived", now - 10 * DateUtils.MINUTE_IN_MILLIS);
        try {
            // A file counts once it was not written to for a moment, so the last seconds are looked at again.
            Scan.Result result = Scan.run(context, Drives.downloads(), context.getString(R.string.downloads), since - 30_000, store.getBoolean("auto", true), stop);
            if (result == null || result.stopped) return;
            store.edit().putLong("arrived", now).apply();
            List<String> before = new ArrayList<>();
            for (Scanner.Finding f : Store.foundFiles(context)) before.add(f.id);
            result.left.removeIf(f -> before.contains(f.id));
            Scan.remember(context, "downloads", null, result);
            if (result.taken + result.left.size() > 0) tellResult(context, context.getString(R.string.downloads), result);
        } catch (IOException e) {
            android.util.Log.w("IngUn", "could not look at the downloads", e);
        }
    }

    private static void look(Context context, Drives.Drive drive, String kind, java.util.function.BooleanSupplier stop) {
        if (drive == null) return;
        SharedPreferences store = Store.of(context);
        boolean quiet = store.getBoolean("quiet", false) || kind.equals("plan");
        try {
            if (!quiet) tell(context, drive.folder.hashCode(), context.getString(R.string.scanning_place, drive.name), context.getString(R.string.scanning_note), "scan", quietChannel(context));
            Scan.Result result = Scan.run(context, drive.folder, drive.name, 0, store.getBoolean("auto", true), stop);
            context.getSystemService(NotificationManager.class).cancel(drive.folder.hashCode());
            if (result == null) return;
            Scan.remember(context, kind, drive, result);
            if (result.taken + result.left.size() > 0 || !quiet && !result.stopped) tellResult(context, drive.name, result);
            // The system only gives it some minutes. A drive that was pulled out needs no word.
            else if (!quiet && !Scan.stop && drive.folder.isDirectory()) tell(context, drive.name.hashCode(), context.getString(R.string.place_cut, drive.name), context.getString(R.string.place_cut_note), "scan", quietChannel(context));
        } catch (IOException e) {
            android.util.Log.w("IngUn", "could not scan the drive", e);
        }
    }

    static void tellResult(Context context, String place, Scan.Result result) {
        int found = result.taken + result.left.size();
        String title = found == 0 ? context.getString(R.string.place_clean, place) : context.getString(R.string.place_found, place, found);
        String text = result.taken > 0 ? context.getString(R.string.taken_count, result.taken) : context.getString(R.string.files_count, result.files);
        tell(context, place.hashCode(), title, text, found == 0 ? "scan" : result.left.isEmpty() ? "quarantine" : "scan", found == 0 ? quietChannel(context) : null);
    }

    static void run(Context context, java.util.function.BooleanSupplier stop) {
        SharedPreferences store = Store.of(context);
        // The system forgets about this one when the phone starts.
        await(context);
        boolean fresh = false;
        try {
            fresh = Defs.update(context);
            if (fresh) Store.note(context, "definitions", Defs.about(context).optString("version"), "");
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
                if (before.stream().anyMatch(b -> b.id.equals(f.id))) continue;
                Store.note(context, "found", f.shortName(), f.title);
                tell(context, f.id.hashCode(), context.getString(R.string.notify_found, f.title), context.getString(R.string.notify_look), "home");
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
        planned(context, stop);
    }

    /** The scan of the files every day or week. */
    private static void planned(Context context, java.util.function.BooleanSupplier stop) {
        SharedPreferences store = Store.of(context);
        String plan = store.getString("plan", "week");
        long every = plan.equals("day") ? DateUtils.DAY_IN_MILLIS : plan.equals("week") ? DateUtils.WEEK_IN_MILLIS : 0;
        long now = System.currentTimeMillis();
        long last = store.getLong("planned", 0);
        if (last > 0 && (every == 0 || now - last < every)) return;
        store.edit().putLong("planned", now).apply();
        // The first one comes when its time has come, not right after the installation.
        if (last == 0 || !Drives.allowed(context)) return;
        for (Drives.Drive drive : Drives.all(context)) if (!drive.visitor && !stop.getAsBoolean()) look(context, drive, "plan", stop);
    }

    /** For news that nobody has to act on. */
    static String quietChannel(Context context) {
        NotificationChannel channel = new NotificationChannel("scans", context.getString(R.string.channel_scans), NotificationManager.IMPORTANCE_LOW);
        context.getSystemService(NotificationManager.class).createNotificationChannel(channel);
        return "scans";
    }

    static void tell(Context context, int id, String title, String text, String page) {
        tell(context, id, title, text, page, null);
    }

    private static void tell(Context context, int id, String title, String text, String page, String channel) {
        NotificationManager manager = context.getSystemService(NotificationManager.class);
        manager.createNotificationChannel(new NotificationChannel("alerts", context.getString(R.string.channel), NotificationManager.IMPORTANCE_HIGH));
        Intent open = new Intent(context, MainActivity.class).putExtra("page", page).setAction("show-" + page);
        manager.notify(id, new Notification.Builder(context, channel == null ? "alerts" : channel)
            .setSmallIcon(R.drawable.ic_holes)
            .setColor(context.getColor(R.color.accent))
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setContentIntent(PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT))
            .build());
    }
}
