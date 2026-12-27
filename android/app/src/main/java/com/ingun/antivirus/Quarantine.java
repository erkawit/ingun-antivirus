package com.ingun.antivirus;

import android.content.Context;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Keeps dangerous files where no other app can reach them, until the user deletes them or takes them back. */
final class Quarantine {
    /** Turns the contents into something that no app opens and no other scanner reports. */
    private static final int MASK = 0xa5;

    static final class Item {
        final String id;
        final long time;
        final String path;
        final String name;

        Item(String id, long time, String path, String name) {
            this.id = id;
            this.time = time;
            this.path = path;
            this.name = name;
        }
    }

    private Quarantine() {}

    private static File place(Context context, String id) {
        return new File(new File(context.getFilesDir(), "quarantine"), id);
    }

    static synchronized List<Item> list(Context context) {
        List<Item> all = new ArrayList<>();
        try {
            JSONArray list = new JSONArray(Store.of(context).getString("quarantine", "[]"));
            for (int i = 0; i < list.length(); i++) {
                JSONObject item = list.getJSONObject(i);
                all.add(new Item(item.getString("id"), item.getLong("time"), item.getString("path"), item.getString("name")));
            }
        } catch (JSONException e) {
            android.util.Log.w("IngUn", "no quarantine", e);
        }
        return all;
    }

    private static void save(Context context, List<Item> all) {
        JSONArray list = new JSONArray();
        try {
            for (Item item : all) list.put(new JSONObject().put("id", item.id).put("time", item.time).put("path", item.path).put("name", item.name));
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
        Store.of(context).edit().putString("quarantine", list.toString()).commit();
    }

    private static void copy(File from, File to) throws IOException {
        try (InputStream in = new FileInputStream(from); FileOutputStream out = new FileOutputStream(to)) {
            byte[] block = new byte[128 << 10];
            for (int read; (read = in.read(block)) > 0; ) {
                for (int i = 0; i < read; i++) block[i] ^= (byte) MASK;
                out.write(block, 0, read);
            }
            out.getFD().sync();
        } catch (IOException e) {
            to.delete();
            throw e;
        }
    }

    static synchronized void take(Context context, Scanner.Finding finding) throws IOException {
        File file = new File(finding.id);
        String id = java.util.UUID.randomUUID().toString();
        File kept = place(context, id);
        File folder = kept.getParentFile();
        if (folder != null && !folder.isDirectory() && !folder.mkdirs()) throw new IOException("no place for it");
        copy(file, kept);
        if (!file.delete()) {
            kept.delete();
            throw new IOException("it cannot be deleted");
        }
        List<Item> all = list(context);
        all.add(new Item(id, System.currentTimeMillis(), finding.id, finding.name));
        save(context, all);
        Store.note(context, "quarantined", finding.shortName(), finding.id);
    }

    /** Deletes a file that was found, without keeping a copy. */
    static synchronized void delete(Context context, Scanner.Finding finding) throws IOException {
        File file = new File(finding.id);
        if (!file.delete() && file.exists()) throw new IOException("it cannot be deleted");
        Store.note(context, "deleted", finding.shortName(), finding.id);
    }

    /** Puts a file back where it was, and trusts it from now on. */
    static synchronized void restore(Context context, Item item) throws IOException {
        File wanted = new File(item.path);
        File folder = wanted.getParentFile();
        if (folder == null || !folder.isDirectory()) folder = Drives.downloads();
        File target = new File(folder, wanted.getName());
        for (int i = 1; target.exists(); i++) target = new File(folder, i + "-" + wanted.getName());
        copy(place(context, item.id), target);
        Store.trustFile(context, target);
        remove(context, item);
        Store.note(context, "restored", item.name.substring(item.name.indexOf('/') + 1), target.getPath());
    }

    static synchronized void erase(Context context, Item item) {
        remove(context, item);
        Store.note(context, "deleted", item.name.substring(item.name.indexOf('/') + 1), item.path);
    }

    private static void remove(Context context, Item item) {
        place(context, item.id).delete();
        List<Item> all = list(context);
        all.removeIf(i -> i.id.equals(item.id));
        save(context, all);
    }
}
