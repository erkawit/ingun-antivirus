package com.ingun.antivirus;

import android.Manifest;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.ServiceInfo;
import android.content.pm.Signature;
import android.os.Build;
import java.io.BufferedInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.function.BooleanSupplier;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** Looks at the installed apps and at single files. */
final class Scanner {
    private static final Set<String> STORES = Set.of("com.android.vending", "com.google.android.feedback", "com.sec.android.app.samsungapps", "com.huawei.appmarket", "com.xiaomi.mipicks",
        "com.xiaomi.market", "com.heytap.market", "com.oppo.market", "com.vivo.appstore", "com.bbk.appstore", "com.amazon.venezia", "org.fdroid.fdroid");
    private static final long LARGEST = 300 << 20;
    private static final int MEMBERS = 3000;

    /** One app or file that is not fine. */
    static final class Finding {
        final String id;
        final String title;
        /** Such as "malware/Emotet" or "risk/ControlsDevice". Only one source names what is "unsure/", so the user decides. */
        final String name;

        Finding(String id, String title, String name) {
            this.id = id;
            this.title = title;
            this.name = name;
        }

        boolean isThreat() {
            return !name.startsWith("risk/") && !name.startsWith("driver/") && !name.startsWith("unsure/");
        }

        String shortName() {
            return name.substring(name.indexOf('/') + 1);
        }
    }

    private final Context context;
    private final PackageManager packages;
    private final Defs.Known known;
    int count;

    Scanner(Context context) throws IOException {
        this.context = context;
        packages = context.getPackageManager();
        Defs.unpack(context);
        known = new Defs.Known(Defs.read(context, "malware.bin"));
    }

    /** Looks at the apps that were installed or changed after a time. */
    @SuppressWarnings("deprecation")
    List<Finding> apps(long since, Set<String> trusted, BooleanSupplier stop) {
        List<Finding> found = new ArrayList<>();
        int flags = PackageManager.GET_PERMISSIONS | PackageManager.GET_SERVICES | (Build.VERSION.SDK_INT >= 28 ? PackageManager.GET_SIGNING_CERTIFICATES : PackageManager.GET_SIGNATURES);
        // Asked for one by one, because all of it at once can be too much for one answer of the system.
        for (PackageInfo each : packages.getInstalledPackages(0)) {
            if (stop.getAsBoolean()) break;
            if (each.packageName.equals(context.getPackageName()) || each.lastUpdateTime < since) continue;
            count++;
            if (trusted.contains(each.packageName + " " + each.lastUpdateTime)) continue;
            try {
                PackageInfo app = packages.getPackageInfo(each.packageName, flags);
                String name = app(app);
                if (name != null) found.add(new Finding(app.packageName, title(app), name));
            } catch (PackageManager.NameNotFoundException | IOException e) {
                // It was removed in the meantime, or its file cannot be read.
            }
        }
        return found;
    }

    private String title(PackageInfo app) {
        return app.applicationInfo == null ? app.packageName : packages.getApplicationLabel(app.applicationInfo).toString();
    }

    private String app(PackageInfo app) throws IOException {
        String name = identity(app);
        if (name != null) return name;
        ApplicationInfo info = app.applicationInfo;
        boolean isSystem = info != null && (info.flags & (ApplicationInfo.FLAG_SYSTEM | ApplicationInfo.FLAG_UPDATED_SYSTEM_APP)) != 0;
        if (info == null || isSystem || isFromStore(packages, app.packageName)) return null;
        // Reading whole apps is slow, so only those that no store has looked at.
        File file = new File(info.sourceDir);
        if (file.length() <= LARGEST) {
            try (InputStream in = new FileInputStream(file)) {
                name = hash(in, LARGEST);
            }
        }
        return name == null && controls(app) ? "risk/ControlsDevice" : name;
    }

    /** By the name of the app and by who signed it. */
    private String identity(PackageInfo app) {
        String name = known.find("APKN", Defs.digest("SHA-256").digest(app.packageName.getBytes(StandardCharsets.UTF_8)));
        for (Signature signature : signatures(app)) {
            if (name == null) name = known.find("CERT", Defs.digest("SHA-1").digest(signature.toByteArray()));
        }
        return name;
    }

    @SuppressWarnings("deprecation")
    private static Signature[] signatures(PackageInfo app) {
        Signature[] all = null;
        if (Build.VERSION.SDK_INT >= 28) {
            if (app.signingInfo != null) all = app.signingInfo.getApkContentsSigners();
        } else {
            all = app.signatures;
        }
        return all == null ? new Signature[0] : all;
    }

    /** Apps that take money read the screen through an accessibility service, and read messages or draw over others. */
    private static boolean controls(PackageInfo app) {
        boolean reads = false;
        for (ServiceInfo service : app.services == null ? new ServiceInfo[0] : app.services) reads |= Manifest.permission.BIND_ACCESSIBILITY_SERVICE.equals(service.permission);
        Set<String> asks = new HashSet<>(Arrays.asList(app.requestedPermissions == null ? new String[0] : app.requestedPermissions));
        boolean messages = asks.contains(Manifest.permission.READ_SMS) || asks.contains(Manifest.permission.RECEIVE_SMS);
        boolean covers = asks.contains(Manifest.permission.SYSTEM_ALERT_WINDOW) && asks.contains(Manifest.permission.REQUEST_INSTALL_PACKAGES);
        return reads && (messages || covers);
    }

    static boolean isFromStore(PackageManager packages, String name) {
        return STORES.contains(installer(packages, name));
    }

    @SuppressWarnings("deprecation")
    private static String installer(PackageManager packages, String name) {
        try {
            String from = Build.VERSION.SDK_INT >= 30 ? packages.getInstallSourceInfo(name).getInstallingPackageName() : packages.getInstallerPackageName(name);
            return from == null ? "" : from;
        } catch (PackageManager.NameNotFoundException | IllegalArgumentException e) {
            return "";
        }
    }

    /** Reads all of it once and looks the hashes up. */
    private String hash(InputStream in, long most) throws IOException {
        MessageDigest[] all = {Defs.digest("SHA-256"), Defs.digest("SHA-1"), Defs.digest("MD5")};
        String[] tags = {"S256", "SHA1", "MD5 ", "U256", "USH1", "UMD5"};
        byte[] block = new byte[128 << 10];
        byte[] head = null;
        long size = 0;
        for (int read; (read = in.read(block)) > 0; ) {
            if (head == null) head = Arrays.copyOf(block, Math.min(read, 68));
            size += read;
            if (size > most) throw new IOException("too large");
            for (MessageDigest digest : all) digest.update(block, 0, read);
        }
        if (head == null) return null;
        byte[][] hashes = {all[0].digest(), all[1].digest(), all[2].digest()};
        for (int i = 0; i < tags.length; i++) {
            String name = known.find(tags[i], hashes[i % hashes.length]);
            if (name != null) return name;
        }
        // The harmless file that every antivirus program reports. In pieces, so that this app is not taken for it.
        String sign = "X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR".concat("-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*");
        return new String(head, StandardCharsets.ISO_8859_1).startsWith(sign) ? "test/EICAR-Test-File" : null;
    }

    /** Looks at a file, what is in it if it is a ZIP file, and whom it belongs to if it is an app. Null when it is fine. */
    String file(File file) throws IOException {
        try (InputStream in = new FileInputStream(file)) {
            String name = hash(in, LARGEST);
            if (name != null) return name;
        }
        try (ZipInputStream zip = new ZipInputStream(new BufferedInputStream(new FileInputStream(file)))) {
            long left = LARGEST;
            for (int i = 0; i < MEMBERS; i++) {
                ZipEntry entry = zip.getNextEntry();
                if (entry == null) break;
                if (entry.isDirectory()) continue;
                Counted counted = new Counted(zip);
                String name = hash(counted, left);
                if (name != null) return name;
                left -= counted.size;
            }
        } catch (IOException | IllegalArgumentException e) {
            // Broken or locked. The file itself is not known, and no more can be said.
        }
        int flags = PackageManager.GET_PERMISSIONS | PackageManager.GET_SERVICES | (Build.VERSION.SDK_INT >= 28 ? PackageManager.GET_SIGNING_CERTIFICATES : PackageManager.GET_SIGNATURES);
        PackageInfo app = packages.getPackageArchiveInfo(file.getPath(), flags);
        if (app == null) return null;
        String name = identity(app);
        return name == null && controls(app) ? "risk/ControlsDevice" : name;
    }

    private static final class Counted extends java.io.FilterInputStream {
        long size;

        Counted(InputStream in) {
            super(in);
        }

        @Override
        public int read(byte[] block, int from, int most) throws IOException {
            int read = super.read(block, from, most);
            size += Math.max(0, read);
            return read;
        }
    }

    /** Copies what another app gives, because a ZIP file and an app can only be read from a file. */
    String stream(InputStream in) throws IOException {
        File copy = File.createTempFile("check", ".apk", context.getCacheDir());
        try {
            try (java.io.FileOutputStream out = new java.io.FileOutputStream(copy)) {
                byte[] block = new byte[128 << 10];
                long size = 0;
                for (int read; (read = in.read(block)) > 0; size += read) {
                    if (size > LARGEST) throw new IOException("too large");
                    out.write(block, 0, read);
                }
            }
            return file(copy);
        } finally {
            copy.delete();
        }
    }
}
