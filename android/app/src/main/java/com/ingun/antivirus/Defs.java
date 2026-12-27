package com.ingun.antivirus;

import android.content.Context;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * What the app knows about threats: the files that intel/build.py makes, and getting newer ones. A first set is part
 * of the app. desktop/src/defs.rs reads the same files.
 */
final class Defs {
    static final String RELEASES = "https://github.com/erkawit/ingun-antivirus/releases";
    static final String LIST = "definitions.json";
    private static final List<String> FILES = List.of("malware.bin", "sites.bin", "catalog.json", "holes.json", "news.json");
    private static final int FORMAT = 1;
    private static final int LARGEST = 64 << 20;
    /** Definitions from later than this are a mistake or a trick: nothing could ever replace them. */
    private static final long AHEAD = 2 * 24 * 3600;

    private Defs() {}

    static File folder(Context context) {
        return new File(context.getNoBackupFilesDir(), "defs");
    }

    /** Puts the files of the app in the folder, unless newer ones are there already. */
    static synchronized void unpack(Context context) throws IOException {
        long mine = about(asset(context, LIST)).optLong("time");
        JSONObject there = about(context);
        boolean whole = there.optInt("format") == FORMAT;
        for (String name : FILES) whole &= new File(folder(context), name).length() > 0;
        if (whole && there.optLong("time") >= mine) return;
        File folder = folder(context);
        if (!folder.isDirectory() && !folder.mkdirs()) throw new IOException("no folder");
        for (String name : FILES) write(new File(folder, name), asset(context, name));
        // The last one, so it never speaks of files that are not there yet.
        write(new File(folder, LIST), asset(context, LIST));
    }

    private static byte[] asset(Context context, String name) throws IOException {
        try (InputStream in = context.getAssets().open(name)) {
            return all(in, LARGEST);
        }
    }

    static byte[] read(Context context, String name) throws IOException {
        try (InputStream in = new FileInputStream(new File(folder(context), name))) {
            return all(in, LARGEST);
        }
    }

    static JSONObject about(Context context) {
        try {
            return about(read(context, LIST));
        } catch (IOException e) {
            return new JSONObject();
        }
    }

    private static JSONObject about(byte[] text) {
        try {
            return new JSONObject(new String(text, StandardCharsets.UTF_8));
        } catch (JSONException e) {
            return new JSONObject();
        }
    }

    /** The rules for sites that pretend to be others, with how strict the user wants them. */
    static JSONObject web(Context context) throws IOException {
        JSONObject rules = about(read(context, "catalog.json")).optJSONObject("web");
        // Definitions from before there were such rules have none.
        if (rules == null) rules = about(asset(context, "catalog.json")).optJSONObject("web");
        if (rules == null) throw new IOException("no rules for sites");
        try {
            return rules.put("strict", Store.of(context).getBoolean("strict", false));
        } catch (JSONException e) {
            throw new IOException(e);
        }
    }

    /** Fetches what changed since the last time. Returns whether anything was new. */
    static synchronized boolean update(Context context) throws IOException {
        // The first work after the installation can come before anything was looked at.
        unpack(context);
        String base = RELEASES + "/download/definitions/";
        byte[] text = Signed.open(fetch(base + "definitions.signed", 1 << 20), BuildConfig.DEFINITIONS_KEYS);
        JSONObject fresh = about(text);
        JSONObject old = about(context);
        if (fresh.optInt("format") != FORMAT) throw new IOException("made for another version of the app");
        if (fresh.optLong("time") <= old.optLong("time")) return false;
        if (fresh.optLong("time") > System.currentTimeMillis() / 1000 + AHEAD) throw new IOException("the definitions are from the future");
        JSONArray files = fresh.optJSONArray("files");
        if (files == null) throw new IOException("no files");
        File folder = folder(context);
        java.util.Map<String, byte[]> changed = new java.util.HashMap<>();
        for (int i = 0; i < files.length(); i++) {
            JSONObject file = files.optJSONObject(i);
            String name = file == null ? "" : file.optString("name");
            String hash = file == null ? "" : file.optString("sha256");
            if (!FILES.contains(name) || file.optLong("size") > LARGEST) throw new IOException("a file that is not known");
            if (hash.equals(hashOf(old, name)) && new File(folder, name).length() > 0) continue;
            byte[] data = fetch(base + name, file.optInt("size"));
            if (!hash.equals(hex(digest("SHA-256").digest(data)))) throw new IOException(name + " is not the one in the list");
            if (name.equals("malware.bin")) new Known(data);
            changed.put(name, data);
        }
        for (java.util.Map.Entry<String, byte[]> file : changed.entrySet()) write(new File(folder, file.getKey()), file.getValue());
        write(new File(folder, LIST), text);
        return true;
    }

    private static String hashOf(JSONObject about, String name) {
        JSONArray files = about.optJSONArray("files");
        for (int i = 0; files != null && i < files.length(); i++) {
            JSONObject file = files.optJSONObject(i);
            if (file != null && file.optString("name").equals(name)) return file.optString("sha256");
        }
        return "";
    }

    /** The site that a text speaks of, such as a link in a message, or nothing. A link counts before a bare name. */
    static String host(String text) {
        String[] words = text.trim().split("\\s+");
        for (boolean link : new boolean[] {true, false}) {
            for (String word : words) {
                int start = word.indexOf("://");
                if (link && start < 0) continue;
                String rest = start < 0 ? word : word.substring(start + 3);
                int end = 0;
                // Browsers read a backslash as a slash.
                while (end < rest.length() && "/\\?#".indexOf(rest.charAt(end)) < 0) end++;
                rest = rest.substring(rest.lastIndexOf('@', end - 1) + 1, end);
                int size = 0;
                while (size < rest.length() && isPartOfName(rest.charAt(size))) size++;
                while (size > 0 && rest.charAt(size - 1) == '.') size--;
                rest = rest.substring(0, size);
                if (rest.indexOf('.') < 1) continue;
                try {
                    return java.net.IDN.toASCII(rest);
                } catch (IllegalArgumentException e) {
                    // Not a name that can exist.
                }
            }
        }
        return "";
    }

    private static boolean isPartOfName(char c) {
        // Thai vowels and tone marks are marks, not letters.
        return Character.isLetterOrDigit(c) || Character.getType(c) == Character.NON_SPACING_MARK || c == '-' || c == '_' || c == '.';
    }

    /** Whether a site is on the list of dangerous ones, or belongs to one that is. */
    static boolean isBadSite(byte[] list, String host) {
        for (String rest = host.toLowerCase(java.util.Locale.ROOT); rest.indexOf('.') > 0; rest = rest.substring(rest.indexOf('.') + 1)) {
            long hash = 0xcbf29ce484222325L;
            for (byte b : rest.getBytes(StandardCharsets.UTF_8)) hash = (hash ^ (b & 0xff)) * 0x100000001b3L;
            byte[] mark = new byte[5];
            for (int i = 0; i < 5; i++) mark[i] = (byte) (hash >>> (56 - 8 * i));
            if (search(list, 0, list.length / 5, 5, mark) >= 0) return true;
        }
        return false;
    }

    /** Finds a row by how it begins. The rows are sorted. */
    static int search(byte[] data, int start, int count, int width, byte[] mark) {
        int low = 0;
        int high = count - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            int order = 0;
            for (int i = 0; i < mark.length && order == 0; i++) order = (data[start + middle * width + i] & 0xff) - (mark[i] & 0xff);
            if (order == 0) return middle;
            if (order < 0) low = middle + 1;
            else high = middle - 1;
        }
        return -1;
    }

    /** Hashes of malicious files and marks of spying apps. */
    static final class Known {
        private final byte[] data;
        private final String[] names;

        Known(byte[] data) throws IOException {
            this.data = data;
            if (data.length < 8 || number(0, 4) != 0x49474156 || number(4, 2) != FORMAT) throw new IOException("not a list");
            int[] list = part("NAME");
            names = new String(data, list[0], list[1], StandardCharsets.UTF_8).split("\n");
            for (String tag : new String[] {"S256", "SHA1", "MD5 ", "APKN", "CERT"}) part(tag);
        }

        private int number(int at, int size) {
            int value = 0;
            for (int i = 0; i < size; i++) value = value << 8 | (data[at + i] & 0xff);
            return value;
        }

        /** Where a part begins, how many rows it has and how wide they are. */
        private int[] part(String tag) throws IOException {
            for (int i = 0, at = 8; i < number(6, 2) && at + 16 <= data.length; i++, at += 16) {
                if (!new String(data, at, 4, StandardCharsets.US_ASCII).equals(tag)) continue;
                int[] part = {number(at + 4, 4), number(at + 8, 4), number(at + 12, 4)};
                // A mark of 8 bytes and the number of the name. Names are plain text.
                if (part[0] < 0 || part[1] < 0 || part[2] < (tag.equals("NAME") ? 1 : 10) || part[0] + (long) part[1] * part[2] > data.length) break;
                return part;
            }
            throw new IOException("no part " + tag);
        }

        /** Such as "malware/Emotet", or null. */
        String find(String tag, byte[] hash) {
            try {
                int[] part = part(tag);
                int row = search(data, part[0], part[1], part[2], java.util.Arrays.copyOf(hash, 8));
                if (row < 0) return null;
                int name = number(part[0] + row * part[2] + 8, 2);
                return name < names.length ? names[name] : null;
            } catch (IOException e) {
                return null;
            }
        }
    }

    // ---- Small things ----

    static MessageDigest digest(String name) {
        try {
            return MessageDigest.getInstance(name);
        } catch (NoSuchAlgorithmException e) {
            throw new AssertionError(e);
        }
    }

    static String hex(byte[] bytes) {
        StringBuilder text = new StringBuilder();
        for (byte b : bytes) text.append(Character.forDigit(b >> 4 & 15, 16)).append(Character.forDigit(b & 15, 16));
        return text.toString();
    }

    static byte[] all(InputStream in, int most) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream(Math.max(1024, in.available()));
        byte[] block = new byte[64 << 10];
        for (int read; (read = in.read(block)) > 0; ) {
            if (out.size() + read > most) throw new IOException("too large");
            out.write(block, 0, read);
        }
        return out.toByteArray();
    }

    /** Replaces a file in one step. */
    static void write(File file, byte[] data) throws IOException {
        File part = new File(file.getPath() + ".part");
        try (FileOutputStream out = new FileOutputStream(part)) {
            out.write(data);
        }
        if (!part.renameTo(file)) throw new IOException("cannot replace " + file);
    }

    static HttpURLConnection connect(String url) throws IOException {
        if (!url.startsWith("https://")) throw new IOException("not HTTPS");
        // Android follows redirects from HTTPS to HTTPS only.
        HttpURLConnection connection = (HttpURLConnection) new URL(url).openConnection();
        connection.setConnectTimeout(20_000);
        connection.setReadTimeout(30_000);
        connection.setRequestProperty("User-Agent", "IngUn-Antivirus");
        if (connection.getResponseCode() != 200) {
            connection.disconnect();
            throw new IOException("answer " + connection.getResponseCode() + " for " + url);
        }
        return connection;
    }

    static byte[] fetch(String url, int most) throws IOException {
        HttpURLConnection connection = connect(url);
        try (InputStream in = connection.getInputStream()) {
            return all(in, most);
        } finally {
            connection.disconnect();
        }
    }
}
