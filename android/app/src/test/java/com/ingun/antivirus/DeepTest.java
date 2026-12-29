package com.ingun.antivirus;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import java.io.ByteArrayOutputStream;
import java.util.List;
import org.junit.Test;

public class DeepTest {
    private static byte[] der(int[] tag, byte[]... parts) {
        ByteArrayOutputStream inner = new ByteArrayOutputStream();
        for (byte[] part : parts) inner.write(part, 0, part.length);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        for (int b : tag) out.write(b);
        if (inner.size() > 127) out.write(0x81);
        out.write(inner.size());
        out.write(inner.toByteArray(), 0, inner.size());
        return out.toByteArray();
    }

    private static byte[] value(int tag, int... bytes) {
        byte[] data = new byte[bytes.length];
        for (int i = 0; i < bytes.length; i++) data[i] = (byte) bytes[i];
        return der(new int[] {tag}, data);
    }

    /** The extension as the hardware writes it. */
    private static byte[] extension(int level, boolean locked, int state) {
        byte[] root = der(new int[] {0x30}, value(4, new int[32]), value(1, locked ? 0xff : 0), value(10, state), value(4, new int[32]));
        byte[] hardware = der(new int[] {0x30}, der(new int[] {0xa1}, value(0x31, 2, 1, 2)), der(new int[] {0xbf, 0x85, 0x40}, root), der(new int[] {0xbf, 0x85, 0x41}, value(2, 1, 2)));
        return der(new int[] {4}, der(new int[] {0x30}, value(2, 4), value(10, level), value(2, 41), value(10, level), value(4, 1, 2, 3), value(4), value(0x30), hardware));
    }

    @Test
    public void theHardwareIsUnderstood() {
        Deep.Boot fine = Deep.boot(extension(1, true, 0));
        assertTrue(fine.locked);
        assertEquals(0, fine.state);
        Deep.Boot open = Deep.boot(extension(2, false, 2));
        assertFalse(open.locked);
        assertEquals(Deep.Boot.UNVERIFIED, open.state);
        assertNull("software can say anything", Deep.boot(extension(0, true, 0)));
    }

    @Test
    public void mountsOfRootingTools() {
        String usual = "/dev/block/dm-0 / ext4 ro,seclabel 0 0\n/dev/block/dm-1 /vendor ext4 ro,seclabel 0 0\ntmpfs /mnt tmpfs rw 0 0\n/dev/block/dm-9 /data f2fs rw 0 0\n";
        assertEquals(List.of(), Deep.mounts(usual));
        assertEquals(List.of("/system (/dev/block/sda1)", "/system/bin (magisk)"), Deep.mounts(usual + "magisk /system/bin tmpfs ro 0 0\n/dev/block/sda1 /system ext4 rw,seclabel 0 0"));
    }
}
