package com.ingun.antivirus;

import android.content.Context;
import android.content.SharedPreferences;
import java.io.File;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** What the user chose and what the last check found. */
final class Store {
    private Store() {}

    static SharedPreferences of(Context context) {
        return context.getSharedPreferences("state", Context.MODE_PRIVATE);
    }

    static Set<String> trusted(Context context) {
        return new HashSet<>(of(context).getStringSet("trusted", Set.of()));
    }

    static void trust(Context context, String app) {
        try {
            Set<String> all = trusted(context);
            // Only this version of it. A new one is looked at again.
            all.add(app + " " + context.getPackageManager().getPackageInfo(app, 0).lastUpdateTime);
            of(context).edit().putStringSet("trusted", all).apply();
        } catch (android.content.pm.PackageManager.NameNotFoundException e) {
            android.util.Log.w("IngUn", "it is gone", e);
        }
    }

    static void save(Context context, List<Scanner.Finding> findings, int count) {
        JSONArray all = new JSONArray();
        for (Scanner.Finding f : findings) all.put(new JSONArray(List.of(f.id, f.title, f.name)));
        of(context).edit().putString("found", all.toString()).putInt("count", count).putLong("scanned", System.currentTimeMillis()).apply();
    }

    /** The findings that still matter: the app is there and the user did not say that it is fine. */
    static List<Scanner.Finding> found(Context context) {
        List<Scanner.Finding> found = new ArrayList<>();
        Set<String> trusted = trusted(context);
        try {
            JSONArray all = new JSONArray(of(context).getString("found", "[]"));
            for (int i = 0; i < all.length(); i++) {
                JSONArray f = all.getJSONArray(i);
                try {
                    long time = context.getPackageManager().getPackageInfo(f.getString(0), 0).lastUpdateTime;
                    if (!trusted.contains(f.getString(0) + " " + time)) found.add(new Scanner.Finding(f.getString(0), f.getString(1), f.getString(2)));
                } catch (android.content.pm.PackageManager.NameNotFoundException e) {
                    // The user removed it.
                }
            }
        } catch (JSONException e) {
            android.util.Log.w("IngUn", "no findings", e);
        }
        return found;
    }

    // ---- Files ----

    /** A file as it is now. When it changes, it is another one. */
    static String mark(File file) {
        return file.getPath() + " " + file.length() + " " + file.lastModified();
    }

    static Set<String> trustedFiles(Context context) {
        return new HashSet<>(of(context).getStringSet("trustedFiles", Set.of()));
    }

    static synchronized void trustFile(Context context, File file) {
        Set<String> all = trustedFiles(context);
        all.add(mark(file));
        of(context).edit().putStringSet("trustedFiles", all).commit();
    }

    static void saveFiles(Context context, List<Scanner.Finding> findings) {
        JSONArray all = new JSONArray();
        for (Scanner.Finding f : findings.subList(Math.max(0, findings.size() - 200), findings.size())) all.put(new JSONArray(List.of(f.id, f.title, f.name)));
        of(context).edit().putString("foundFiles", all.toString()).apply();
    }

    /** The files that still wait for the user. */
    static List<Scanner.Finding> foundFiles(Context context) {
        List<Scanner.Finding> found = new ArrayList<>();
        Set<String> trusted = trustedFiles(context);
        try {
            JSONArray all = new JSONArray(of(context).getString("foundFiles", "[]"));
            for (int i = 0; i < all.length(); i++) {
                JSONArray f = all.getJSONArray(i);
                File file = new File(f.getString(0));
                if (file.exists() && !trusted.contains(mark(file))) found.add(new Scanner.Finding(f.getString(0), f.getString(1), f.getString(2)));
            }
        } catch (JSONException e) {
            android.util.Log.w("IngUn", "no files", e);
        }
        return found;
    }

    // ---- History ----

    /** What was done, the newest last. "what" is scan, found, quarantined, restored, deleted, definitions or app. */
    static JSONArray history(Context context) {
        try {
            return new JSONArray(of(context).getString("history", "[]"));
        } catch (JSONException e) {
            return new JSONArray();
        }
    }

    static void note(Context context, String what, String text, String path) {
        try {
            add(context, new JSONObject().put("what", what).put("text", text).put("path", path));
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
    }

    /** The kind is apps, drive, downloads, plan or deep. */
    static void noteScan(Context context, String kind, String place, int files, int found, boolean stopped) {
        try {
            add(context, new JSONObject().put("what", "scan").put("text", kind).put("path", place).put("files", files).put("found", found).put("stopped", stopped));
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
    }

    private static synchronized void add(Context context, JSONObject event) throws JSONException {
        JSONArray all = history(context);
        all.put(event.put("time", System.currentTimeMillis()));
        while (all.length() > 300) all.remove(0);
        of(context).edit().putString("history", all.toString()).commit();
    }
}
