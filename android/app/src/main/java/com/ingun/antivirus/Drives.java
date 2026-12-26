package com.ingun.antivirus;

import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.storage.StorageManager;
import android.os.storage.StorageVolume;
import android.provider.Settings;
import java.io.File;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONException;
import org.json.JSONObject;

/** The storage of the phone, memory cards and drives on the USB port. */
final class Drives {
    static final class Drive {
        final File folder;
        final String name;
        /** It can be taken out, and so it may bring files from elsewhere. */
        final boolean visitor;

        Drive(File folder, String name, boolean visitor) {
            this.folder = folder;
            this.name = name;
            this.visitor = visitor;
        }
    }

    private Drives() {}

    /** Whether the user lets this app read the files. */
    static boolean allowed(Context context) {
        if (Build.VERSION.SDK_INT >= 30) return Environment.isExternalStorageManager();
        return context.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }

    /** The page of the settings where the user can allow it. Since Android 11 no question can be shown instead. */
    static Intent ask(Context context) {
        return new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:" + context.getPackageName()));
    }

    static List<Drive> all(Context context) {
        List<Drive> all = new ArrayList<>();
        StorageManager storage = context.getSystemService(StorageManager.class);
        if (Build.VERSION.SDK_INT >= 30) {
            for (StorageVolume volume : storage.getStorageVolumes()) {
                if (volume.getDirectory() != null) add(all, context, volume, volume.getDirectory());
            }
            return all;
        }
        // Older versions only tell where the folder of this app is on each of them.
        for (File own : context.getExternalFilesDirs(null)) {
            int end = own == null ? -1 : own.getPath().indexOf("/Android/");
            if (end < 0) continue;
            File folder = new File(own.getPath().substring(0, end));
            StorageVolume volume = storage.getStorageVolume(folder);
            if (volume != null) add(all, context, volume, folder);
        }
        return all;
    }

    private static void add(List<Drive> all, Context context, StorageVolume volume, File folder) {
        String name = volume.isPrimary() ? context.getString(R.string.this_phone) : volume.getDescription(context);
        all.add(new Drive(folder, name, volume.isRemovable()));
    }

    static Drive at(Context context, File folder) {
        for (Drive drive : all(context)) if (drive.folder.equals(folder)) return drive;
        return null;
    }

    static File downloads() {
        return Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS);
    }

    // ---- The last scan of each ----

    /** With "time", "files" and "found", or null. */
    static JSONObject visit(Context context, Drive drive) {
        try {
            return new JSONObject(Store.of(context).getString("visits", "{}")).optJSONObject(drive.folder.getPath());
        } catch (JSONException e) {
            return null;
        }
    }

    static synchronized void remember(Context context, Drive drive, int files, int found) {
        try {
            JSONObject all = new JSONObject(Store.of(context).getString("visits", "{}"));
            all.put(drive.folder.getPath(), new JSONObject().put("time", System.currentTimeMillis()).put("files", files).put("found", found));
            Store.of(context).edit().putString("visits", all.toString()).apply();
        } catch (JSONException e) {
            android.util.Log.w("IngUn", "not remembered", e);
        }
    }
}
