package com.ingun.antivirus;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class ScanTest {
    @Test
    public void whatIsLookedAt() {
        for (String name : new String[] {"bank.APK", "bill.pdf.exe", "macro.xlsm", "noending", "autorun.inf"}) assertTrue(name, Scan.isRisky(name));
        for (String name : new String[] {"beach.jpg", "song.mp3", "film.MP4"}) assertFalse(name, Scan.isRisky(name));
    }
}
