package com.ingun.antivirus;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import org.json.JSONArray;
import org.junit.Test;

public class DefsTest {
    private static byte[] read(String name) throws IOException {
        return Files.readAllBytes(Path.of("../../defs", name));
    }

    private static byte[] hash(String text) {
        return Defs.digest("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));
    }

    @Test
    public void knownThings() throws IOException {
        Defs.Known known = new Defs.Known(read("malware.bin"));
        byte[] sample = new byte[8];
        for (int i = 0; i < 8; i++) sample[i] = (byte) Integer.parseInt("275a021bbfb6489e".substring(i * 2, i * 2 + 2), 16);
        assertEquals("test/EICAR-Test-File", known.find("S256", sample));
        assertTrue(known.find("APKN", hash("com.thetruth")).startsWith("spyware/"));
        assertNull(known.find("APKN", hash("com.google.android.gm")));
        assertNull(known.find("S256", hash("harmless")));
    }

    @Test
    public void brokenFilesAreRefused() throws IOException {
        byte[] good = read("malware.bin");
        for (byte[] bad : new byte[][] {{}, Arrays.copyOf(good, 30), Arrays.copyOf(good, good.length - 1)}) assertThrows(IOException.class, () -> new Defs.Known(bad));
    }

    @Test
    public void sites() throws IOException {
        byte[] list = read("sites.bin");
        assertTrue(Defs.isBadSite(list, "threat.ingun.example"));
        assertTrue(Defs.isBadSite(list, "www.Threat.ingun.example"));
        for (String fine : new String[] {"ingun.example", "notthreat.ingun.example", "www.google.com", "www.kasikornbank.com", "localhost"}) assertFalse(fine, Defs.isBadSite(list, fine));
    }

    @Test
    public void theSiteInAText() {
        String[][] texts = {
            {"example.org", "example.org"},
            {" https://user:pass@www.Example.org:8080/a?b=c.d ", "www.Example.org"},
            {"https://bank.example@evil.example/login", "evil.example"},
            {"https://evil.example\\@bank.example/", "evil.example"},
            {"https://evil.example?x=@bank.example", "evil.example"},
            {"See v1.2 at https://example.org.", "example.org"},
            {"https://ที่นี่.example/", "xn--o3ce7fb7gc.example"},
            {"hello", ""},
            {"", ""},
            {"https://", ""},
            {"a..b", ""},
        };
        for (String[] text : texts) assertEquals(text[0], text[1], Defs.host(text[0]));
        // Quick with any text.
        assertEquals("", Defs.host("-".repeat(1_000_000)));
        assertEquals("", Defs.host("!".repeat(1_000_000)));
    }

    @Test
    public void versions() throws Exception {
        assertArrayEquals(new int[] {157, 0, 8103, 50}, Health.numbers("157.0.8103.50"));
        assertEquals(0, Health.compare(Health.numbers("7.1"), Health.numbers("7.1.0")));
        JSONArray holes = new JSONArray("[[\"CVE-2\",\"5\",\"6.2\",0],[\"CVE-1\",\"0\",\"5.1\",1]]");
        assertArrayEquals(new Object[] {2, "6.2"}, Health.holes(holes, "5.1"));
        assertArrayEquals(new Object[] {0, ""}, Health.holes(holes, "6.2"));
        assertArrayEquals(new Object[] {0, ""}, Health.holes(holes, "unknown"));
        assertTrue(Updates.older("0.9.0", "0.10.0"));
        assertFalse(Updates.older("0.1.0", "0.1.0") || Updates.older("0.1.0", "newest") || Updates.older("0.1.0", ""));
    }
}
