package com.ingun.antivirus;

import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Worms for Windows that travel on thumb drives. They hide what is on the drive and put a shortcut or a program with the
 * same name in its place. They do nothing on a phone, but the drive carries them to the next computer. Android does not
 * tell which files are hidden, so this goes by the names, and everything it finds is left to the user.
 */
final class Worms {
    /** The names of all that is found here begin with it. */
    static final String NAME = "risk/Usb";
    private static final Set<String> PROGRAMS = Set.of("exe", "scr", "pif", "com");
    private static final String[] LAUNCHERS = {"cmd.exe", "%comspec%", "wscript", "cscript", "powershell", "pwsh", "mshta", "rundll32", "regsvr32", "msiexec", "conhost"};
    private static final byte[] LINK = {0x4c, 0, 0, 0, 1, 0x14, 2, 0};
    private static final int MOST = 256 << 10;

    private Worms() {}

    /** What looks like a worm at the top of a drive. */
    static List<Scanner.Finding> look(File root) {
        List<Scanner.Finding> found = new ArrayList<>();
        File[] files = root.listFiles();
        if (files == null) return found;
        Map<String, File> names = new HashMap<>();
        for (File file : files) names.put(file.getName().toLowerCase(Locale.ROOT), file);
        List<File> impostors = new ArrayList<>();
        for (File file : files) {
            String name = file.getName().toLowerCase(Locale.ROOT);
            int dot = name.lastIndexOf('.');
            if (dot <= 0 || !file.isFile()) continue;
            String end = name.substring(dot + 1);
            File twin = names.get(name.substring(0, dot));
            if (end.equals("lnk")) {
                if (twin != null || isLauncher(head(file))) found.add(finding(file, "ShortcutWorm"));
            } else if (name.equals("autorun.inf")) {
                List<String> programs = autorun(new String(head(file), StandardCharsets.ISO_8859_1).replace("\0", ""));
                if (!programs.isEmpty()) found.add(finding(file, "Autorun"));
            } else if (PROGRAMS.contains(end) && twin != null && twin.isDirectory()) {
                impostors.add(file);
            }
        }
        // One "setup.exe" next to "setup" is usual. A worm does it to every folder.
        if (impostors.size() > 1) for (File file : impostors) found.add(finding(file, "FolderImpostor"));
        return found;
    }

    private static Scanner.Finding finding(File file, String what) {
        return new Scanner.Finding(file.getPath(), file.getName(), NAME + what);
    }

    private static byte[] head(File file) {
        byte[] data = new byte[(int) Math.min(file.length(), MOST)];
        int size = 0;
        try (InputStream in = new FileInputStream(file)) {
            for (int read; size < data.length && (read = in.read(data, size, data.length - size)) > 0; ) size += read;
        } catch (IOException e) {
            // What could be read has to be enough.
        }
        return java.util.Arrays.copyOf(data, size);
    }

    /** A shortcut that starts a program of Windows that runs commands. */
    static boolean isLauncher(byte[] data) {
        for (int i = 0; i < LINK.length; i++) if (data.length < LINK.length || data[i] != LINK[i]) return false;
        // Names are in it in one or two bytes for each letter. Without the zeros both look the same.
        String text = new String(data, StandardCharsets.ISO_8859_1).replace("\0", "").toLowerCase(Locale.ROOT);
        for (String each : LAUNCHERS) if (text.contains(each)) return true;
        return false;
    }

    /** The programs that an autorun.inf starts. Many only give the drive a name or an icon. */
    static List<String> autorun(String text) {
        List<String> all = new ArrayList<>();
        for (String line : text.split("[\\r\\n]+")) {
            int at = line.indexOf('=');
            if (at < 0) continue;
            String key = line.substring(0, at).trim().toLowerCase(Locale.ROOT);
            String value = line.substring(at + 1).trim();
            if ((key.equals("open") || key.equals("shellexecute") || key.startsWith("shell\\") && key.endsWith("command")) && !value.isEmpty()) all.add(value);
        }
        return all;
    }
}
