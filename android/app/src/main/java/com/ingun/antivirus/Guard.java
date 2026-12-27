package com.ingun.antivirus;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.IOException;

/**
 * What IngUn Browser asks. It reads the list of dangerous sites and the rules for fake ones through files, so the addresses that people visit
 * never leave the browser. For a download it hands over the open file and gets the verdict.
 */
public final class Guard extends ContentProvider {
    @Override
    public boolean onCreate() {
        return true;
    }

    private Context allowed() {
        Context context = getContext();
        String caller = getCallingPackage();
        boolean known = caller != null && (caller.equals("com.erkawit.ingunbrowser") || context != null && caller.equals(context.getPackageName()));
        return context != null && known && Store.of(context).getBoolean("browser", true) ? context : null;
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        Context context = allowed();
        if (context == null || !"r".equals(mode)) throw new FileNotFoundException();
        if ("/web".equals(uri.getPath())) return web(context);
        if (!"/sites".equals(uri.getPath())) throw new FileNotFoundException();
        try {
            Defs.unpack(context);
        } catch (IOException e) {
            android.util.Log.w("IngUn", "no list", e);
        }
        return ParcelFileDescriptor.open(new File(Defs.folder(context), "sites.bin"), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    /** The rules for sites that pretend to be others. */
    private static synchronized ParcelFileDescriptor web(Context context) throws FileNotFoundException {
        // Each answer is a file of its own, because the browser may still read the last one.
        File file = new File(context.getCacheDir(), "web.json");
        try {
            Defs.unpack(context);
            byte[] rules = Defs.web(context).toString().getBytes(java.nio.charset.StandardCharsets.UTF_8);
            file.delete();
            Defs.write(file, rules);
        } catch (IOException e) {
            android.util.Log.w("IngUn", "no rules", e);
            throw new FileNotFoundException();
        }
        return ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY);
    }

    /** "scan" with the open file under "file". The answer has "result" (clean, threat or suspicious) and "name". */
    @Override
    @SuppressWarnings("deprecation")
    public Bundle call(String method, String argument, Bundle extras) {
        Context context = allowed();
        Bundle answer = new Bundle();
        if (context == null || !"scan".equals(method) || extras == null) return answer;
        extras.setClassLoader(ParcelFileDescriptor.class.getClassLoader());
        try (ParcelFileDescriptor file = extras.getParcelable("file"); FileInputStream in = file == null ? null : new FileInputStream(file.getFileDescriptor())) {
            if (in == null) return answer;
            String name = new Scanner(context).stream(in);
            answer.putString("result", name == null ? "clean" : new Scanner.Finding("", "", name).isThreat() ? "threat" : "suspicious");
            answer.putString("name", name == null ? "" : name.substring(name.indexOf('/') + 1));
        } catch (IOException | RuntimeException e) {
            android.util.Log.w("IngUn", "could not look at the file", e);
        }
        return answer;
    }

    @Override
    public String getType(Uri uri) {
        return "application/octet-stream";
    }

    @Override
    public Cursor query(Uri uri, String[] projection, String selection, String[] arguments, String order) {
        return null;
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        return null;
    }

    @Override
    public int delete(Uri uri, String selection, String[] arguments) {
        return 0;
    }

    @Override
    public int update(Uri uri, ContentValues values, String selection, String[] arguments) {
        return 0;
    }
}
