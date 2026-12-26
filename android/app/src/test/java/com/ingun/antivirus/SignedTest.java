package com.ingun.antivirus;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import org.junit.Test;

public class SignedTest {
    // Made with openssl. The desktop app has the same test.
    private static final String KEY = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE+Ruzsc0ZocUigS1EdMtFDkRX4w8xIRl7cEiBHrUtFcBd7CoDX2I4Fpr+MTJ3IjLifjSlEKj759h4SltVn7Hluw==";
    private static final String OTHER = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEvFZUx1nab+kAipJaOIgxSt/Cc/uCou1+d/a9vv6xGWkMEBF/fRWCBildU3vRf6j9LlQ7WS7q5vEVftB13QU9SQ==";
    private static final String TEXT = "{\"version\": \"1.2.3\"}";
    private static final String SIGNED = TEXT + "\nsignature: MEUCIQDk9BPc87Yc4LFwJMTx+5MmF4GJTVTeFuEt1AJDVZFkywIgf8BQSr2xhNJ+zyoQnPh7ahFT97dLDrdS50JlGrFjlBI=\n";

    private static String open(byte[] data, String keys) throws IOException {
        return new String(Signed.open(data, keys), StandardCharsets.UTF_8);
    }

    private static byte[] bytes(String text) {
        return text.getBytes(StandardCharsets.UTF_8);
    }

    @Test
    public void onlyTheRightKeyOpensAList() throws IOException {
        assertEquals(TEXT, open(bytes(SIGNED), KEY));
        assertEquals(TEXT, open(bytes(SIGNED), "# old and new\n" + OTHER + " # old\n" + KEY + " # new\n"));
        for (String keys : new String[] {"", "# none yet", OTHER, "AAAA", KEY.substring(0, 40)}) assertThrows(keys, IOException.class, () -> open(bytes(SIGNED), keys));
    }

    @Test
    public void aChangedListStaysClosed() {
        for (int at = 0; at < TEXT.length(); at++) {
            byte[] wrong = bytes(SIGNED);
            wrong[at] ^= 1;
            assertThrows(IOException.class, () -> open(wrong, KEY));
        }
        for (String wrong : new String[] {"", "\nsignature: ", TEXT, SIGNED.substring(0, SIGNED.length() - 20), "{}" + SIGNED, SIGNED + "{}"}) {
            assertThrows(wrong, IOException.class, () -> open(bytes(wrong), KEY));
        }
    }
}
