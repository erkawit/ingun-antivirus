package com.ingun.antivirus;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.KeyFactory;
import java.security.PublicKey;
import java.security.Signature;
import java.security.spec.X509EncodedKeySpec;
import java.util.Arrays;
import java.util.Base64;

/**
 * Lists that only count with the project's signature: the one of the latest release and the one of the definitions.
 * desktop/src/signed.rs explains the format. The public keys are in the folder keys.
 */
final class Signed {
    private static final byte[] MARK = "\nsignature: ".getBytes(StandardCharsets.US_ASCII);

    private Signed() {}

    /** The text without its signature. Fails if that is not by one of the keys. */
    static byte[] open(byte[] data, String keys) throws IOException {
        int at = data.length - MARK.length;
        while (at >= 0 && !Arrays.equals(Arrays.copyOfRange(data, at, at + MARK.length), MARK)) at--;
        if (at < 0) throw new IOException("no signature");
        byte[] signature;
        try {
            signature = Base64.getDecoder().decode(new String(data, at + MARK.length, data.length - at - MARK.length, StandardCharsets.US_ASCII).trim());
        } catch (IllegalArgumentException e) {
            throw new IOException("no signature", e);
        }
        byte[] text = Arrays.copyOf(data, at);
        for (String line : keys.split("\n")) {
            String key = line.replaceFirst("#.*", "").trim();
            if (!key.isEmpty() && isBy(key, text, signature)) return text;
        }
        throw new IOException("the signature is not the project's");
    }

    private static boolean isBy(String key, byte[] text, byte[] signature) {
        try {
            PublicKey known = KeyFactory.getInstance("EC").generatePublic(new X509EncodedKeySpec(Base64.getDecoder().decode(key)));
            Signature check = Signature.getInstance("SHA256withECDSA");
            check.initVerify(known);
            check.update(text);
            return check.verify(signature);
        } catch (GeneralSecurityException | IllegalArgumentException e) {
            return false;
        }
    }
}
