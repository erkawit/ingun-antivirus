package com.erkawit.ingunantivirus;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import androidx.test.core.app.ActivityScenario;
import androidx.test.core.app.ApplicationProvider;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import org.junit.Test;
import org.junit.runner.RunWith;

@RunWith(AndroidJUnit4.class)
public class AppTest {
    private final Context context = ApplicationProvider.getApplicationContext();
    /** The file that antivirus programs are tested with, in pieces. */
    private final byte[] sample = "X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR".concat("-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").getBytes(StandardCharsets.US_ASCII);

    @Test
    public void filesAreChecked() throws Exception {
        Scanner scanner = new Scanner(context);
        assertEquals("test/EICAR-Test-File", scanner.stream(new ByteArrayInputStream(sample)));
        assertNull(scanner.stream(new ByteArrayInputStream("hello".getBytes(StandardCharsets.US_ASCII))));
        ByteArrayOutputStream packed = new ByteArrayOutputStream();
        try (ZipOutputStream zip = new ZipOutputStream(packed)) {
            for (byte[] data : new byte[][] {{1, 2, 3}, sample}) {
                zip.putNextEntry(new ZipEntry("deep/file" + data.length));
                zip.write(data);
            }
        }
        assertEquals("test/EICAR-Test-File", scanner.stream(new ByteArrayInputStream(packed.toByteArray())));
        // A real app is read as one, and this one is fine.
        assertNull(scanner.file(new File(context.getApplicationInfo().sourceDir)));
    }

    @Test
    public void appsAreChecked() throws Exception {
        Scanner scanner = new Scanner(context);
        long start = System.nanoTime();
        List<Scanner.Finding> found = scanner.apps(0, Set.of(), () -> false);
        System.out.println("looked at " + scanner.count + " apps in " + (System.nanoTime() - start) / 1_000_000 + " ms");
        assertTrue(scanner.count > 20);
        for (Scanner.Finding f : found) assertFalse(f.id + " " + f.name, f.isThreat());
        assertFalse(Health.system(context).isEmpty());
        Health.apps(context);
    }

    @Test
    public void theBrowserCanAsk() throws Exception {
        ContentResolver resolver = context.getContentResolver();
        Uri guard = Uri.parse("content://com.erkawit.ingunantivirus.guard");
        try (ParcelFileDescriptor list = resolver.openFileDescriptor(Uri.withAppendedPath(guard, "sites"), "r"); FileInputStream in = new FileInputStream(list.getFileDescriptor())) {
            assertTrue(Defs.isBadSite(Defs.all(in, 64 << 20), "threat.ingun.example"));
        }
        File file = new File(context.getCacheDir(), "download");
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(sample);
        }
        Bundle question = new Bundle();
        question.putParcelable("file", ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY));
        Bundle answer = resolver.call(guard, "scan", null, question);
        assertEquals("threat", answer.getString("result"));
        assertEquals("EICAR-Test-File", answer.getString("name"));
    }

    @Test
    public void everyPageOpens() {
        for (String page : new String[] {"home", "holes", "news", "update"}) {
            Intent intent = new Intent(context, MainActivity.class).putExtra("page", page);
            try (ActivityScenario<MainActivity> window = ActivityScenario.launch(intent)) {
                window.onActivity(a -> assertFalse(a.isFinishing()));
                window.recreate();
            }
        }
    }
}
