package com.ingun.antivirus;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;
import java.util.TreeSet;
import org.junit.Rule;
import org.junit.Test;
import org.junit.rules.TemporaryFolder;

public class WormsTest {
    @Rule
    public final TemporaryFolder drive = new TemporaryFolder();

    private static byte[] link(String target) {
        byte[] text = target.getBytes(StandardCharsets.UTF_16LE);
        byte[] all = new byte[76 + text.length];
        System.arraycopy(new byte[] {0x4c, 0, 0, 0, 1, 0x14, 2, 0}, 0, all, 0, 8);
        System.arraycopy(text, 0, all, 76, text.length);
        return all;
    }

    private void put(String name, byte[] data) throws IOException {
        Files.write(new File(drive.getRoot(), name).toPath(), data);
    }

    private TreeSet<String> found() {
        TreeSet<String> all = new TreeSet<>();
        for (Scanner.Finding f : Worms.look(drive.getRoot())) {
            assertFalse("the user decides", f.isThreat());
            all.add(f.title + " " + f.shortName());
        }
        return all;
    }

    @Test
    public void wormsAreSeen() throws IOException {
        for (String name : new String[] {"Photos", "Work", "Music"}) drive.newFolder(name);
        put("Photos.lnk", link("folder"));
        put("STICK.lnk", link("C:\\Windows\\System32\\CMD.exe /c start x.vbs"));
        put("Work.exe", new byte[] {'M', 'Z'});
        put("Music.scr", new byte[] {'M', 'Z'});
        put("autorun.inf", "[autorun]\r\nopen=me.exe".getBytes(StandardCharsets.US_ASCII));
        assertEquals(new TreeSet<>(List.of("Photos.lnk UsbShortcutWorm", "STICK.lnk UsbShortcutWorm", "Work.exe UsbFolderImpostor", "Music.scr UsbFolderImpostor", "autorun.inf UsbAutorun")), found());
    }

    @Test
    public void usualDrivesAreFine() throws IOException {
        drive.newFolder("setup");
        put("setup.exe", new byte[] {'M', 'Z'});
        put("notes.lnk", link("D:\\notes.txt"));
        put("autorun.inf", "[autorun]\nlabel=Mine\nicon=a.ico".getBytes(StandardCharsets.US_ASCII));
        assertTrue(found().toString(), found().isEmpty());
    }
}
