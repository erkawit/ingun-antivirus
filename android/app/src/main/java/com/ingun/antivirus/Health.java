package com.ingun.antivirus;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.KeyguardManager;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.provider.Settings;
import android.view.accessibility.AccessibilityManager;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.time.LocalDate;
import java.time.format.DateTimeParseException;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Holes in the system and its apps that attackers are known to use, and protection that is turned off. */
final class Health {
    /** The phone does not say. */
    static final int UNKNOWN = -1;
    static final int GOOD = 0;
    static final int WARN = 1;
    static final int BAD = 2;

    /** One line of the result. */
    static final class Check {
        final int state;
        final String title;
        final String note;
        /** What opens the place where it can be changed: an action of the settings, an address, or an app as "package:". */
        final String fix;

        Check(int state, String title, String note, String fix) {
            this.state = state;
            this.title = title;
            this.note = note;
            this.fix = fix;
        }
    }

    private Health() {}

    static int[] numbers(String version) {
        java.util.regex.Matcher match = java.util.regex.Pattern.compile("\\d+(\\.\\d+)*").matcher(version == null ? "" : version);
        if (!match.find()) return new int[0];
        String[] parts = match.group().split("\\.");
        int[] numbers = new int[parts.length];
        for (int i = 0; i < parts.length; i++) numbers[i] = (int) Math.min(Integer.MAX_VALUE, Double.parseDouble(parts[i]));
        return numbers;
    }

    static int compare(int[] a, int[] b) {
        for (int i = 0; i < Math.max(a.length, b.length); i++) {
            int order = Integer.compare(i < a.length ? a[i] : 0, i < b.length ? b[i] : 0);
            if (order != 0) return order;
        }
        return 0;
    }

    /** How many holes of the catalog a version has, and the first version without them. */
    static Object[] holes(JSONArray holes, String version) {
        int[] here = numbers(version);
        int count = 0;
        String fixed = "";
        for (int i = 0; holes != null && here.length > 0 && i < holes.length(); i++) {
            JSONArray hole = holes.optJSONArray(i);
            int order = compare(here, numbers(hole.optString(2)));
            if (compare(here, numbers(hole.optString(1))) < 0 || order > 0 || order == 0 && hole.optInt(3) == 0) continue;
            if (count++ == 0) fixed = hole.optString(2);
        }
        return new Object[] {count, fixed};
    }

    static List<Check> apps(Context context) {
        List<Check> found = new ArrayList<>();
        try {
            JSONArray programs = new JSONObject(new String(Defs.read(context, "catalog.json"), StandardCharsets.UTF_8)).getJSONArray("programs");
            for (int i = 0; i < programs.length(); i++) {
                JSONObject program = programs.getJSONObject(i);
                if (!program.has("android")) continue;
                try {
                    PackageInfo app = context.getPackageManager().getPackageInfo(program.getString("android"), 0);
                    if (app.applicationInfo == null || !app.applicationInfo.enabled) continue;
                    Object[] holes = holes(program.getJSONArray("holes"), app.versionName);
                    if ((int) holes[0] == 0) continue;
                    found.add(new Check(BAD, program.getString("name"), context.getString(R.string.update_to, app.versionName, (int) holes[0], (String) holes[1]), "https://play.google.com/store/apps/details?id=" + app.packageName));
                } catch (PackageManager.NameNotFoundException e) {
                    // It is not installed.
                }
            }
        } catch (IOException | JSONException e) {
            android.util.Log.w("IngUn", "no catalog", e);
        }
        return found;
    }

    static List<Check> system(Context context) {
        List<Check> all = new ArrayList<>();
        String patch = Build.VERSION.SECURITY_PATCH;
        long months = 0;
        try {
            months = ChronoUnit.MONTHS.between(LocalDate.parse(patch), LocalDate.now());
        } catch (DateTimeParseException e) {
            android.util.Log.w("IngUn", "unknown patch level " + patch);
        }
        all.add(new Check(months > 6 ? BAD : months > 3 ? WARN : GOOD, context.getString(R.string.c_patch, patch), months > 3 ? context.getString(R.string.c_patch_bad, (int) months) : "", "android.settings.SYSTEM_UPDATE_SETTINGS"));
        boolean locked = context.getSystemService(KeyguardManager.class).isDeviceSecure();
        all.add(new Check(locked ? GOOD : BAD, context.getString(R.string.c_lock), locked ? "" : context.getString(R.string.c_lock_bad), Settings.ACTION_SECURITY_SETTINGS));
        boolean debug = Settings.Global.getInt(context.getContentResolver(), Settings.Global.ADB_ENABLED, 0) == 1;
        all.add(new Check(debug ? WARN : GOOD, context.getString(R.string.c_adb), debug ? context.getString(R.string.c_adb_bad) : "", Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS));
        String readers = readers(context);
        all.add(new Check(readers.isEmpty() ? GOOD : WARN, context.getString(R.string.c_access), readers.isEmpty() ? "" : context.getString(R.string.c_access_bad, readers), Settings.ACTION_ACCESSIBILITY_SETTINGS));
        all.sort((a, b) -> b.state - a.state);
        return all;
    }

    /** Apps that did not come with the phone and may read and use the screen now. */
    private static String readers(Context context) {
        List<String> names = new ArrayList<>();
        for (AccessibilityServiceInfo service : context.getSystemService(AccessibilityManager.class).getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)) {
            ApplicationInfo app = service.getResolveInfo().serviceInfo.applicationInfo;
            if ((app.flags & ApplicationInfo.FLAG_SYSTEM) == 0) names.add(context.getPackageManager().getApplicationLabel(app).toString());
        }
        return String.join(", ", names);
    }
}
