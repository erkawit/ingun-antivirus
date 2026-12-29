package com.ingun.antivirus;

import android.content.Context;
import android.system.ErrnoException;
import android.system.Os;
import android.system.OsConstants;
import java.io.File;
import java.io.IOException;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;

/** A scan of files. Only one runs at a time, and it goes on when the window is closed. */
final class Scan {
    /** What can do harm, on this phone or on a computer that the file goes to. Pictures, films and music are passed over. */
    private static final Set<String> RISKY = Set.of("", "apk", "apks", "apkm", "xapk", "aab", "dex", "jar", "so", "zip", "rar", "7z", "gz", "tar", "iso", "img", "dmg", "pkg", "exe", "dll", "sys", "scr", "com", "cpl",
        "msi", "msix", "pif", "bat", "cmd", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta", "reg", "inf", "sh", "bash", "py", "pl", "php", "asp", "aspx", "jsp", "html", "htm", "svg", "lnk", "url", "doc", "docm", "docx",
        "xls", "xlsm", "xlsx", "xlsb", "ppt", "pptm", "pptx", "rtf", "one", "pdf", "txt", "elf", "bin", "deb", "rpm", "crx", "xpi");

    private static final AtomicBoolean BUSY = new AtomicBoolean();
    static volatile boolean stop;
    static volatile int files;
    static volatile int found;
    static volatile String current = "";
    static volatile String place = "";

    private Scan() {}

    static boolean isRunning() {
        return BUSY.get();
    }

    static boolean isRisky(String name) {
        int dot = name.lastIndexOf('.');
        return RISKY.contains(dot < 0 ? "" : name.substring(dot + 1).toLowerCase(Locale.ROOT));
    }

    /** What became of a scan. */
    static final class Result {
        final List<Scanner.Finding> left = new ArrayList<>();
        int taken;
        int files;
        boolean stopped;
    }

    /**
     * Looks at all risky files below a folder. Blocks. Null when another scan runs.
     *
     * @param since only files that arrived after this time in milliseconds
     * @param take  put threats in quarantine at once
     */
    static Result run(Context context, File folder, String name, long since, boolean take, BooleanSupplier over) throws IOException {
        if (!BUSY.compareAndSet(false, true)) return null;
        Result result = new Result();
        try {
            stop = false;
            files = found = 0;
            place = name;
            Scanner scanner = new Scanner(context);
            Set<String> trusted = Store.trustedFiles(context);
            ArrayDeque<File> folders = new ArrayDeque<>();
            folders.add(folder);
            while (!folders.isEmpty()) {
                File[] entries = folders.removeLast().listFiles();
                if (entries == null) continue;
                for (File file : entries) {
                    if (stop || over.getAsBoolean()) {
                        result.stopped = true;
                        return result;
                    }
                    if (isLink(file)) continue;
                    if (file.isDirectory()) {
                        // Android keeps the folders of other apps closed.
                        if (!file.getPath().endsWith("/Android/data") && !file.getPath().endsWith("/Android/obb")) folders.add(file);
                        continue;
                    }
                    if (!isRisky(file.getName()) || since > 0 && arrived(file) < since) continue;
                    current = file.getPath();
                    files = ++result.files;
                    look(context, scanner, file, trusted, take, result);
                }
            }
            // Only the top of the whole drive tells that a worm was there.
            Drives.Drive drive = Drives.at(context, folder);
            if (drive != null && drive.visitor) worms(context, folder, trusted, result);
            // A drive that was pulled out looks like an empty one.
            result.stopped = !folder.isDirectory();
            return result;
        } finally {
            current = "";
            BUSY.set(false);
        }
    }

    private static void look(Context context, Scanner scanner, File file, Set<String> trusted, boolean take, Result result) {
        String name;
        try {
            name = scanner.file(file);
        } catch (IOException | RuntimeException e) {
            // It is gone, locked or too large. A broken file must not end the scan.
            return;
        }
        if (name == null || trusted.contains(Store.mark(file))) return;
        found++;
        Scanner.Finding finding = new Scanner.Finding(file.getPath(), file.getName(), name);
        if (take && finding.isThreat()) {
            try {
                Quarantine.take(context, finding);
                result.taken++;
                return;
            } catch (IOException e) {
                android.util.Log.w("IngUn", "it stays where it is", e);
            }
        }
        Store.note(context, "found", finding.shortName(), finding.id);
        result.left.add(finding);
    }

    private static void worms(Context context, File folder, Set<String> trusted, Result result) {
        for (Scanner.Finding finding : Worms.look(folder)) {
            if (trusted.contains(Store.mark(new File(finding.id))) || result.left.stream().anyMatch(f -> f.id.equals(finding.id))) continue;
            found++;
            Store.note(context, "found", finding.shortName(), finding.id);
            result.left.add(finding);
        }
    }

    private static boolean isLink(File file) {
        try {
            return OsConstants.S_ISLNK(Os.lstat(file.getPath()).st_mode);
        } catch (ErrnoException e) {
            return true;
        }
    }

    /** When the file came here. The time of the last change can be that of another device. */
    private static long arrived(File file) {
        try {
            return Os.stat(file.getPath()).st_ctime * 1000;
        } catch (ErrnoException e) {
            return 0;
        }
    }

    /** Writes the result down for the pages. */
    static void remember(Context context, String kind, Drives.Drive drive, Result result) {
        List<Scanner.Finding> all = new ArrayList<>(Store.foundFiles(context));
        for (Scanner.Finding f : result.left) {
            all.removeIf(old -> old.id.equals(f.id));
            all.add(f);
        }
        Store.saveFiles(context, all);
        int count = result.left.size() + result.taken;
        if (drive != null && !result.stopped) Drives.remember(context, drive, result.files, count);
        // New downloads are only worth a line when something was wrong with them.
        if (!kind.equals("downloads") || count > 0) Store.noteScan(context, kind, drive == null ? "" : drive.name, result.files, count, result.stopped);
    }
}
