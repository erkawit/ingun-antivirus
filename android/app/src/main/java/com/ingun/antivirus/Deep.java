package com.ingun.antivirus;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.admin.DevicePolicyManager;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.provider.Settings;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.view.accessibility.AccessibilityManager;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.GeneralSecurityException;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.cert.Certificate;
import java.security.cert.X509Certificate;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The deep check: whether the system was changed, which apps have power over the phone, and which ones keep out of sight.
 * It only reads and tells. Nothing in here may remove an app, change a setting or touch a file.
 *
 * It sees what Android lets an app see. Something that has taken over the system can hide from it.
 */
final class Deep {
    /** The groups of the page, in this order. */
    static final int SYSTEM = 0;
    static final int ADMINS = 1;
    static final int HIDDEN = 2;

    private static final String KEPT = "deep";
    private static final String KEY = "boot-check";
    private static final String[] SU = {"/system/bin/su", "/system/xbin/su", "/sbin/su", "/su/bin/su", "/vendor/bin/su", "/product/bin/su", "/system_ext/bin/su", "/odm/bin/su", "/debug_ramdisk/su", "/system/bin/.ext/.su", "/system/app/Superuser.apk"};
    /** Apps that give other apps the rights of the system, or change the system for them. */
    private static final String[] ROOTERS = {"com.topjohnwu.magisk", "io.github.vvb2060.magisk", "io.github.huskydg.magisk", "me.weishu.kernelsu", "com.rifsxd.ksunext", "me.bmax.apatch", "eu.chainfire.supersu",
        "com.koushikdutta.superuser", "com.noshufou.android.su", "com.thirdparty.superuser", "com.kingroot.kinguser", "com.kingo.root", "org.lsposed.manager", "de.robv.android.xposed.installer"};

    private Deep() {}

    /** Looks at everything and keeps the result for the page. Blocks for a moment. */
    static List<List<Health.Check>> look(Context context) {
        List<List<Health.Check>> all = List.of(system(context), admins(context), hidden(context));
        int odd = 0;
        JSONArray groups = new JSONArray();
        for (List<Health.Check> group : all) {
            JSONArray checks = new JSONArray();
            for (Health.Check c : group) {
                if (c.state > Health.GOOD) odd++;
                checks.put(new JSONArray(List.of(c.state, c.title, c.note, c.fix)));
            }
            groups.put(checks);
        }
        try {
            Store.of(context).edit().putString(KEPT, new JSONObject().put("time", System.currentTimeMillis()).put("groups", groups).toString()).apply();
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
        Store.noteScan(context, "deep", "", context.getPackageManager().getInstalledPackages(0).size(), odd, false);
        return all;
    }

    /** When it ran last, in milliseconds. */
    static long time(Context context) {
        return kept(context).optLong("time");
    }

    static List<List<Health.Check>> last(Context context) {
        List<List<Health.Check>> all = new ArrayList<>();
        JSONArray groups = kept(context).optJSONArray("groups");
        for (int i = 0; groups != null && i < groups.length(); i++) {
            List<Health.Check> group = new ArrayList<>();
            JSONArray checks = groups.optJSONArray(i);
            for (int j = 0; j < checks.length(); j++) {
                JSONArray c = checks.optJSONArray(j);
                group.add(new Health.Check(c.optInt(0), c.optString(1), c.optString(2), c.optString(3)));
            }
            all.add(group);
        }
        return all;
    }

    private static JSONObject kept(Context context) {
        try {
            return new JSONObject(Store.of(context).getString(KEPT, "{}"));
        } catch (JSONException e) {
            return new JSONObject();
        }
    }

    // ---- The system ----

    private static List<Health.Check> system(Context context) {
        List<Health.Check> all = new ArrayList<>();
        List<String> traces = traces(context);
        all.add(new Health.Check(traces.isEmpty() ? Health.GOOD : Health.BAD, context.getString(R.string.deep_root), traces.isEmpty() ? context.getString(R.string.deep_root_none) : context.getString(R.string.deep_root_bad, String.join(", ", traces)), ""));

        Boot boot = boot();
        int state = boot == null ? Health.UNKNOWN : !boot.locked || boot.state >= Boot.UNVERIFIED ? Health.BAD : boot.state == Boot.SELF_SIGNED ? Health.WARN : Health.GOOD;
        int note = boot == null ? R.string.deep_boot_unknown : state == Health.BAD ? R.string.deep_boot_bad : state == Health.WARN ? R.string.deep_boot_other : R.string.deep_boot_good;
        all.add(new Health.Check(state, context.getString(R.string.deep_boot), context.getString(note), ""));

        boolean test = String.valueOf(Build.TAGS).contains("test-keys") || !"user".equals(Build.TYPE);
        all.add(new Health.Check(test ? Health.WARN : Health.GOOD, context.getString(R.string.deep_build), context.getString(test ? R.string.deep_build_bad : R.string.deep_build_good), ""));
        all.sort((a, b) -> b.state - a.state);
        return all;
    }

    /** What rooting leaves behind. Good hiding tools leave nothing that an app can see. */
    private static List<String> traces(Context context) {
        List<String> found = new ArrayList<>();
        for (String path : SU) if (new File(path).exists()) found.add(path);
        for (String name : ROOTERS) {
            try {
                context.getPackageManager().getPackageInfo(name, 0);
                found.add(name);
            } catch (PackageManager.NameNotFoundException e) {
                // It is not installed.
            }
        }
        try {
            found.addAll(mounts(new String(Files.readAllBytes(new File("/proc/self/mounts").toPath()), StandardCharsets.UTF_8)));
        } catch (IOException | SecurityException e) {
            android.util.Log.w("IngUn", "no mounts", e);
        }
        return found;
    }

    /** Parts of the system that something else lies over, or that can be written to. */
    static List<String> mounts(String text) {
        Set<String> found = new java.util.TreeSet<>();
        for (String line : text.split("\n")) {
            String[] parts = line.split(" ");
            if (parts.length < 4) continue;
            boolean tool = parts[0].equals("magisk") || parts[0].equals("KSU") || parts[0].equals("APatch") || parts[1].contains("/.magisk") || parts[1].startsWith("/data/adb");
            boolean open = List.of("/system", "/vendor", "/product", "/system_ext").contains(parts[1]) && List.of(parts[3].split(",")).contains("rw") && !parts[2].equals("tmpfs");
            if (tool || open) found.add(parts[1] + " (" + parts[0] + ")");
        }
        return new ArrayList<>(found);
    }

    /** What the hardware saw when the phone started. */
    static final class Boot {
        static final int SELF_SIGNED = 1;
        static final int UNVERIFIED = 2;
        final boolean locked;
        /** 0 is the system of the maker, 3 is one that is broken. */
        final int state;

        Boot(boolean locked, int state) {
            this.locked = locked;
            this.state = state;
        }
    }

    /**
     * Asks the hardware by letting it make a key. The certificate of the key says how the phone started, and it is made
     * where the system cannot reach. The key is thrown away. Null when the phone cannot say.
     */
    private static Boot boot() {
        try {
            KeyStore keys = KeyStore.getInstance("AndroidKeyStore");
            keys.load(null);
            try {
                byte[] challenge = new byte[16];
                new java.security.SecureRandom().nextBytes(challenge);
                KeyPairGenerator maker = KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, "AndroidKeyStore");
                maker.initialize(new KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_SIGN).setDigests(KeyProperties.DIGEST_SHA256).setAttestationChallenge(challenge).build());
                maker.generateKeyPair();
                Certificate[] chain = keys.getCertificateChain(KEY);
                byte[] said = chain == null || chain.length == 0 ? null : ((X509Certificate) chain[0]).getExtensionValue("1.3.6.1.4.1.11129.2.1.17");
                return said == null ? null : boot(said);
            } finally {
                keys.deleteEntry(KEY);
            }
        } catch (GeneralSecurityException | IOException | RuntimeException e) {
            // Some phones cannot do this, and some do it wrong.
            android.util.Log.w("IngUn", "the hardware says nothing", e);
            return null;
        }
    }

    /** Reads the extension, which https://source.android.com/docs/security/features/keystore/attestation describes. */
    static Boot boot(byte[] extension) {
        // A string of bytes around the sequence.
        List<int[]> description = parts(extension, parts(extension, parts(extension, new int[] {0, 0, extension.length}).get(0)).get(0));
        final int software = 0;
        if (description.size() < 8 || number(extension, description.get(1)) == software) return null;
        for (int[] part : parts(extension, description.get(7))) {
            if (part[0] != 704) continue;
            List<int[]> root = parts(extension, parts(extension, part).get(0));
            return new Boot(number(extension, root.get(1)) != 0, number(extension, root.get(2)));
        }
        return null;
    }

    private static int number(byte[] data, int[] part) {
        int value = 0;
        for (int i = part[1]; i < part[2]; i++) value = value << 8 | data[i] & 0xff;
        return value;
    }

    /** The parts of a DER value: the number of its tag, where it begins and where it ends. */
    private static List<int[]> parts(byte[] data, int[] whole) {
        List<int[]> all = new ArrayList<>();
        int at = whole[1];
        while (at < whole[2]) {
            int tag = data[at++] & 0x1f;
            if (tag == 0x1f) {
                tag = 0;
                int next;
                do {
                    next = data[at++];
                    tag = tag << 7 | next & 0x7f;
                } while ((next & 0x80) != 0);
            }
            int size = data[at++] & 0xff;
            if (size > 0x80) {
                int count = size & 0x7f;
                size = 0;
                for (int i = 0; i < count; i++) size = size << 8 | data[at++] & 0xff;
            }
            if (size < 0 || size > whole[2] - at) throw new IllegalArgumentException("not DER");
            all.add(new int[] {tag, at, at + size});
            at += size;
        }
        return all;
    }

    // ---- Apps ----

    private static boolean isOfSystem(ApplicationInfo app) {
        return (app.flags & (ApplicationInfo.FLAG_SYSTEM | ApplicationInfo.FLAG_UPDATED_SYSTEM_APP)) != 0;
    }

    private static Set<String> administrators(Context context) {
        Set<String> all = new HashSet<>();
        List<ComponentName> active = context.getSystemService(DevicePolicyManager.class).getActiveAdmins();
        if (active != null) for (ComponentName each : active) all.add(each.getPackageName());
        return all;
    }

    /** Apps that may lock or erase the phone, and that cannot be removed while they may. */
    private static List<Health.Check> admins(Context context) {
        List<Health.Check> all = new ArrayList<>();
        PackageManager packages = context.getPackageManager();
        DevicePolicyManager policy = context.getSystemService(DevicePolicyManager.class);
        for (String name : administrators(context)) {
            try {
                ApplicationInfo app = packages.getApplicationInfo(name, 0);
                if (isOfSystem(app)) continue;
                boolean owner = policy.isDeviceOwnerApp(name) || policy.isProfileOwnerApp(name);
                all.add(new Health.Check(Health.WARN, packages.getApplicationLabel(app).toString(), context.getString(owner ? R.string.deep_owner : R.string.deep_admin, name), Settings.ACTION_SECURITY_SETTINGS));
            } catch (PackageManager.NameNotFoundException e) {
                // It was removed in the meantime.
            }
        }
        if (all.isEmpty()) all.add(new Health.Check(Health.GOOD, context.getString(R.string.deep_admin_none), "", ""));
        return all;
    }

    /** Apps without an icon. Keyboards and additions to other apps have none either, so those of a store need more to be told. */
    private static List<Health.Check> hidden(Context context) {
        List<Health.Check> all = new ArrayList<>();
        PackageManager packages = context.getPackageManager();
        Set<String> admins = administrators(context);
        Set<String> readers = new HashSet<>();
        for (AccessibilityServiceInfo service : context.getSystemService(AccessibilityManager.class).getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)) {
            readers.add(service.getResolveInfo().serviceInfo.packageName);
        }
        Set<String> listeners = new HashSet<>();
        String listening = Settings.Secure.getString(context.getContentResolver(), "enabled_notification_listeners");
        for (String each : listening == null ? new String[0] : listening.split(":")) listeners.add(each.split("/")[0]);

        for (PackageInfo each : packages.getInstalledPackages(0)) {
            ApplicationInfo app = each.applicationInfo;
            if (app == null || !app.enabled || isOfSystem(app) || each.packageName.equals(context.getPackageName()) || shows(packages, each.packageName, 0)) continue;
            boolean took = shows(packages, each.packageName, PackageManager.MATCH_DISABLED_COMPONENTS);
            boolean store = Scanner.isFromStore(packages, each.packageName);
            List<String> powers = new ArrayList<>();
            if (admins.contains(each.packageName)) powers.add(context.getString(R.string.power_admin));
            if (readers.contains(each.packageName)) powers.add(context.getString(R.string.power_screen));
            if (listeners.contains(each.packageName)) powers.add(context.getString(R.string.power_messages));
            if (!took && store && powers.isEmpty()) continue;
            String note = context.getString(took ? R.string.deep_took : R.string.deep_no_icon) + (store ? "" : " " + context.getString(R.string.deep_no_store))
                + (powers.isEmpty() ? "" : " " + context.getString(R.string.deep_powers, String.join(", ", powers))) + "\n" + each.packageName;
            all.add(new Health.Check(!store && !powers.isEmpty() ? Health.BAD : Health.WARN, packages.getApplicationLabel(app).toString(), note, "package:" + each.packageName));
        }
        all.sort((a, b) -> b.state - a.state);
        if (all.isEmpty()) all.add(new Health.Check(Health.GOOD, context.getString(R.string.deep_hidden_none), "", ""));
        return all;
    }

    /** Whether an app has an icon that opens it. With the flag, also one that it turned off. */
    private static boolean shows(PackageManager packages, String name, int flags) {
        for (String category : new String[] {Intent.CATEGORY_LAUNCHER, Intent.CATEGORY_LEANBACK_LAUNCHER}) {
            if (!packages.queryIntentActivities(new Intent(Intent.ACTION_MAIN).addCategory(category).setPackage(name), flags).isEmpty()) return true;
        }
        return false;
    }
}
