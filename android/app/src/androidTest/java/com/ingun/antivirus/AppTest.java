package com.ingun.antivirus;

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
import androidx.test.platform.app.InstrumentationRegistry;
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
        Uri guard = Uri.parse("content://com.ingun.antivirus.guard");
        try (ParcelFileDescriptor list = resolver.openFileDescriptor(Uri.withAppendedPath(guard, "sites"), "r"); FileInputStream in = new FileInputStream(list.getFileDescriptor())) {
            assertTrue(Defs.isBadSite(Defs.all(in, 64 << 20), "threat.ingun.example"));
        }
        try (ParcelFileDescriptor rules = resolver.openFileDescriptor(Uri.withAppendedPath(guard, "web"), "r"); FileInputStream in = new FileInputStream(rules.getFileDescriptor())) {
            Lookalike web = new Lookalike(new org.json.JSONObject(new String(Defs.all(in, 1 << 20), StandardCharsets.UTF_8)));
            assertEquals("kasikornbank.com", web.name("kasikornbank-login.com").what);
            assertFalse(web.strict);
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
        for (String page : new String[] {"home", "scan", "holes", "news", "more", "deep", "history", "quarantine", "update", "settings"}) {
            Intent intent = new Intent(context, MainActivity.class).putExtra("page", page);
            try (ActivityScenario<MainActivity> window = ActivityScenario.launch(intent)) {
                window.onActivity(a -> assertFalse(a.isFinishing()));
                window.recreate();
            }
        }
    }

    /** This emulator is a test build, and the app with these tests has no icon and comes from no store. */
    @Test
    public void theDeepCheckOnlyTells() {
        int before = context.getPackageManager().getInstalledPackages(0).size();
        List<List<Health.Check>> all = Deep.look(context);
        for (List<Health.Check> group : all) for (Health.Check c : group) System.out.println("deep: " + c.state + " " + c.title + ": " + c.note);
        assertEquals(3, all.get(Deep.SYSTEM).size());
        assertTrue(all.get(Deep.SYSTEM).stream().anyMatch(c -> c.state > Health.GOOD));
        assertFalse(all.get(Deep.ADMINS).isEmpty());
        assertTrue(all.get(Deep.HIDDEN).stream().anyMatch(c -> c.fix.equals("package:" + context.getPackageName() + ".test")));
        assertEquals(before, context.getPackageManager().getInstalledPackages(0).size());
        assertEquals(all.size(), Deep.last(context).size());
        assertTrue(Deep.time(context) > 0);
    }

    private static void write(File file, byte[] data) throws Exception {
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(data);
        }
    }

    private static boolean noted(Context context, String what) {
        return Store.history(context).toString().contains("\"what\":\"" + what + "\"");
    }

    /** A dangerous download is found, goes to quarantine, comes back and is then left alone. */
    @Test
    public void filesOfThePhone() throws Exception {
        run("appops set " + context.getPackageName() + " MANAGE_EXTERNAL_STORAGE allow");
        for (int i = 0; i < 50 && !Drives.allowed(context); i++) Thread.sleep(100);
        assertTrue(Drives.allowed(context));
        assertFalse(Drives.all(context).isEmpty());
        assertFalse(Drives.all(context).get(0).visitor);
        // The work in the background must not be faster.
        Store.of(context).edit().putBoolean("downloads", false).commit();
        Work.await(context);
        File folder = new File(Drives.downloads(), "ingun-test");
        File bad = new File(folder, "bad.apk");
        File fine = new File(folder, "fine.apk");
        assertTrue(folder.isDirectory() || folder.mkdirs());
        write(bad, sample);
        write(fine, "hello".getBytes(StandardCharsets.US_ASCII));
        try {
            Scan.Result shown = Scan.run(context, folder, "test", 0, false, () -> false);
            assertEquals(2, shown.files);
            assertEquals(1, shown.left.size());
            assertFalse(shown.stopped);
            Scan.remember(context, "drive", null, shown);
            assertEquals(1, Store.foundFiles(context).size());
            assertEquals("nothing is that new", 0, Scan.run(context, folder, "test", System.currentTimeMillis() + 3_600_000, false, () -> false).files);
            assertTrue(Scan.run(context, folder, "test", 0, false, () -> true).stopped);

            int kept = Quarantine.list(context).size();
            assertEquals(1, Scan.run(context, folder, "test", 0, true, () -> false).taken);
            assertFalse(bad.exists());
            assertTrue(fine.exists());
            assertTrue(Store.foundFiles(context).isEmpty());
            List<Quarantine.Item> items = Quarantine.list(context);
            assertEquals(kept + 1, items.size());
            Quarantine.Item item = items.get(items.size() - 1);
            assertNull("masked", new Scanner(context).file(new File(context.getFilesDir(), "quarantine/" + item.id)));

            Quarantine.restore(context, item);
            assertEquals(sample.length, bad.length());
            assertEquals("the user trusts it now", 0, Scan.run(context, folder, "test", 0, true, () -> false).taken);

            write(bad, sample);
            assertTrue(bad.setLastModified(1_000_000_000_000L));
            assertEquals("a changed file is another one", 1, Scan.run(context, folder, "test", 0, true, () -> false).taken);
            items = Quarantine.list(context);
            Quarantine.erase(context, items.get(items.size() - 1));
            assertEquals(kept, Quarantine.list(context).size());

            write(bad, sample);
            assertTrue(bad.setLastModified(1_100_000_000_000L));
            Scan.Result again = Scan.run(context, folder, "test", 0, false, () -> false);
            assertEquals(1, again.left.size());
            Quarantine.delete(context, again.left.get(0));
            assertFalse(bad.exists());
            assertEquals("nothing is kept of it", kept, Quarantine.list(context).size());
            Quarantine.delete(context, again.left.get(0));
            for (String what : new String[] {"scan", "found", "quarantined", "restored", "deleted"}) assertTrue(what, noted(context, what));
        } finally {
            bad.delete();
            fine.delete();
            folder.delete();
        }
    }

    /** The window about a new version opens by itself, and follows the download. */
    @Test
    public void aNewVersionIsOffered() throws Exception {
        String notes = "[{\"title\": \"ป้องกันได้ดีขึ้น\", \"items\": [\"สแกนเร็วขึ้น\", \"แก้ช่องโหว่\"]}]";
        String release = "{\"version\": \"99.0.0\", \"safe\": \"0.0.1\", \"notes\": {\"th\": " + notes + ", \"en\": " + notes + "},"
            + "\"files\": {\"android\": {\"name\": \"a.apk\", \"size\": 3300000, \"sha256\": \"" + "0".repeat(64) + "\"}}}";
        Store.of(context).edit().putString("release", release).putString("seen", "").putLong("asked", System.currentTimeMillis()).commit();
        try (ActivityScenario<MainActivity> window = ActivityScenario.launch(new Intent(context, MainActivity.class))) {
            Thread.sleep(2500);
            window.onActivity(a -> assertTrue(a.offer != null && a.offer.isShowing()));
            shot("offer");
            window.onActivity(a -> {
                Offer.percent = 42;
                Offer.listener.accept(false);
            });
            Thread.sleep(800);
            shot("offer-loading");
            window.onActivity(a -> {
                Offer.percent = -1;
                a.offer.dismiss();
            });
        }
        try (ActivityScenario<MainActivity> window = ActivityScenario.launch(new Intent(context, MainActivity.class))) {
            Thread.sleep(1500);
            window.onActivity(a -> assertNull("once is enough", a.offer));
        } finally {
            Offer.percent = -1;
            Store.of(context).edit().remove("release").commit();
        }
    }

    private static void shot(String name) throws Exception {
        run("screencap -p /sdcard/Download/" + name + ".png");
    }

    private static void run(String command) throws Exception {
        android.app.Instrumentation device = InstrumentationRegistry.getInstrumentation();
        try (java.io.InputStream done = new android.os.ParcelFileDescriptor.AutoCloseInputStream(device.getUiAutomation().executeShellCommand(command))) {
            while (done.read() >= 0) { /* until it has ended */ }
        }
    }
}
