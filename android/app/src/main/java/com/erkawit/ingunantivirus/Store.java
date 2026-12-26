package com.erkawit.ingunantivirus;

import android.content.Context;
import android.content.SharedPreferences;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;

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
}
