package com.ingun.antivirus;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentSender;
import android.content.pm.PackageInstaller;
import android.os.Build;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.function.LongPredicate;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * New versions of the app. The list of them only counts with the signature of a key that is kept outside GitHub, and
 * Android itself makes sure that only an app with the same signature takes the place of this one.
 */
public final class Updates extends BroadcastReceiver {
    private static final String INSTALLED = "com.ingun.antivirus.INSTALLED";
    private static final long LARGEST = 100 << 20;

    static boolean older(String a, String b) {
        int[] one = Health.numbers(a);
        int[] two = Health.numbers(b);
        return one.length == 3 && two.length == 3 && Health.compare(one, two) < 0;
    }

    /** The latest release if it is newer and has a file for Android, or null. */
    static JSONObject look(Context context) throws IOException {
        try {
            JSONObject release = new JSONObject(new String(Signed.open(Defs.fetch(Defs.RELEASES + "/latest/download/update.signed", 1 << 20), BuildConfig.RELEASE_KEYS), StandardCharsets.UTF_8));
            // An old list has a good signature too. Somebody could show it to hide that there is something newer.
            JSONObject before = known(context);
            if (before != null && older(release.optString("version"), before.optString("version"))) throw new IOException("this list is older than the one before");
            boolean isNew = older(BuildConfig.VERSION_NAME, release.optString("version")) && file(release) != null;
            Store.of(context).edit().putString("release", isNew ? release.toString() : "").apply();
            return isNew ? release : null;
        } catch (JSONException e) {
            throw new IOException(e);
        }
    }

    /** What was found the last time, or null. */
    static JSONObject known(Context context) {
        try {
            JSONObject release = new JSONObject(Store.of(context).getString("release", ""));
            return older(BuildConfig.VERSION_NAME, release.optString("version")) && file(release) != null ? release : null;
        } catch (JSONException e) {
            return null;
        }
    }

    static boolean isUrgent(JSONObject release) {
        return older(BuildConfig.VERSION_NAME, release.optString("safe"));
    }

    private static JSONObject file(JSONObject release) {
        JSONObject files = release.optJSONObject("files");
        JSONObject file = files == null ? null : files.optJSONObject("android");
        boolean fine = file != null && file.optString("name").matches("[A-Za-z0-9_-][A-Za-z0-9._-]*") && file.optLong("size") > 0 && file.optLong("size") <= LARGEST && file.optString("sha256").length() == 64;
        return fine ? file : null;
    }

    /** What changed, in the language of the phone. */
    static JSONArray notes(Context context, JSONObject release) {
        JSONObject all = release.optJSONObject("notes");
        boolean thai = context.getResources().getConfiguration().getLocales().get(0).getLanguage().equals("th");
        JSONArray notes = all == null ? null : all.optJSONArray(thai ? "th" : "en");
        return notes == null ? new JSONArray() : notes;
    }

    static long size(JSONObject release) {
        JSONObject file = file(release);
        return file == null ? 0 : file.optLong("size");
    }

    /** The file that was loaded is not the one of the release. */
    static final class Damaged extends IOException {}

    private static File kept(Context context) {
        return new File(context.getCacheDir(), "update.apk");
    }

    /** Whether this release was loaded before and waits to be installed. */
    static boolean isLoaded(Context context, JSONObject release) {
        JSONObject file = file(release);
        return file != null && file.optString("sha256").equals(Store.of(context).getString("loaded", "")) && kept(context).length() == file.optLong("size");
    }

    /** Fetches a release and makes sure that it is the right file. It ends early when the answer to the number of bytes is no. */
    static void load(Context context, JSONObject release, LongPredicate say) throws IOException {
        JSONObject file = file(release);
        if (file == null) throw new IOException("no file");
        long size = file.optLong("size");
        File apk = kept(context);
        Store.of(context).edit().remove("loaded").apply();
        boolean fine = false;
        try {
            HttpURLConnection connection = Defs.connect(Defs.RELEASES + "/download/v" + release.optString("version") + "/" + file.optString("name"));
            MessageDigest digest = Defs.digest("SHA-256");
            long got = 0;
            try (InputStream in = connection.getInputStream(); OutputStream out = new FileOutputStream(apk)) {
                byte[] block = new byte[64 << 10];
                long shown = -1;
                for (int read; (read = in.read(block)) > 0; ) {
                    got += read;
                    if (got > size) break;
                    out.write(block, 0, read);
                    digest.update(block, 0, read);
                    if (shown == got * 100 / size) continue;
                    shown = got * 100 / size;
                    if (!say.test(got)) throw new IOException("not wanted any longer");
                }
            } finally {
                connection.disconnect();
            }
            if (got != size || !Defs.hex(digest.digest()).equalsIgnoreCase(file.optString("sha256"))) throw new Damaged();
            Store.of(context).edit().putString("loaded", file.optString("sha256")).apply();
            fine = true;
        } finally {
            if (!fine) apk.delete();
        }
    }

    /** Lets the system put a loaded release in place. It asks the user when it has to. */
    static void install(Context context, JSONObject release) throws IOException {
        // Only this app can write there, and the system checks the signature of what it gets.
        if (!isLoaded(context, release)) throw new IOException("not loaded");
        hand(context, kept(context), size(release));
    }

    /** Removes what is left of an update that is in place. */
    static void tidy(Context context) {
        if (known(context) == null && kept(context).delete()) Store.of(context).edit().remove("loaded").apply();
    }

    private static void hand(Context context, File apk, long size) throws IOException {
        PackageInstaller installer = context.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(context.getPackageName());
        if (Build.VERSION.SDK_INT >= 31) params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        int id = installer.createSession(params);
        try (PackageInstaller.Session session = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("app", 0, size)) {
                byte[] block = new byte[64 << 10];
                for (int read; (read = in.read(block)) > 0; ) out.write(block, 0, read);
                session.fsync(out);
            }
            Intent intent = new Intent(INSTALLED).setClass(context, Updates.class);
            // The system adds the result, so it has to be able to change it.
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            IntentSender sender = PendingIntent.getBroadcast(context, id, intent, flags).getIntentSender();
            session.commit(sender);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onReceive(Context context, Intent intent) {
        if (!INSTALLED.equals(intent.getAction())) return;
        int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            Intent ask = intent.getParcelableExtra(Intent.EXTRA_INTENT);
            if (ask != null) context.startActivity(ask.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } else if (status != PackageInstaller.STATUS_SUCCESS && status != PackageInstaller.STATUS_FAILURE_ABORTED) {
            android.util.Log.w("IngUn", "not installed: " + intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
            android.widget.Toast.makeText(context, R.string.update_failed, android.widget.Toast.LENGTH_LONG).show();
        }
    }
}
