package android.util;

import java.nio.charset.StandardCharsets;

/**
 * Minimal JVM stand-in for Android's android.util.Base64 used by extensions (old-style jars
 * decode/encode tokens, keys or HTML payloads with it).
 */
public final class Base64 {
    public static final int DEFAULT = 0;
    public static final int NO_PADDING = 1;
    public static final int NO_WRAP = 2;
    public static final int CRLF = 4;
    public static final int URL_SAFE = 8;
    public static final int NO_CLOSE = 16;

    private static final int LINE_LENGTH = 76;

    private Base64() {
    }

    public static byte[] decode(String str, int flags) {
        return decode(str.getBytes(StandardCharsets.UTF_8), flags);
    }

    public static byte[] decode(byte[] input, int flags) {
        return decode(input, 0, input.length, flags);
    }

    public static byte[] decode(byte[] input, int offset, int len, int flags) {
        String raw = new String(input, offset, len, StandardCharsets.US_ASCII);
        StringBuilder cleaned = new StringBuilder(raw.length());
        for (int i = 0; i < raw.length(); i++) {
            char c = raw.charAt(i);
            if (c == ' ' || c == '\n' || c == '\r' || c == '\t') {
                continue;
            }
            cleaned.append(c);
        }
        String data = cleaned.toString();
        boolean urlSafe = (flags & URL_SAFE) != 0;
        try {
            return (urlSafe ? java.util.Base64.getUrlDecoder() : java.util.Base64.getDecoder()).decode(pad(data));
        } catch (IllegalArgumentException error) {
            // Be lenient like Android: accept the other alphabet and extra garbage characters.
            if (urlSafe) {
                return java.util.Base64.getMimeDecoder().decode(data.replace('-', '+').replace('_', '/'));
            }
            return java.util.Base64.getUrlDecoder().decode(pad(data.replace('+', '-').replace('/', '_')));
        }
    }

    public static byte[] encode(byte[] input, int flags) {
        return encode(input, 0, input.length, flags);
    }

    public static byte[] encode(byte[] input, int offset, int len, int flags) {
        byte[] chunk = new byte[len];
        System.arraycopy(input, offset, chunk, 0, len);
        java.util.Base64.Encoder encoder = (flags & URL_SAFE) != 0
                ? java.util.Base64.getUrlEncoder()
                : java.util.Base64.getEncoder();
        if ((flags & NO_PADDING) != 0) {
            encoder = encoder.withoutPadding();
        }
        String encoded = encoder.encodeToString(chunk);
        if ((flags & NO_WRAP) != 0) {
            return encoded.getBytes(StandardCharsets.US_ASCII);
        }
        // Android wraps lines at 76 characters (and terminates the last line) unless NO_WRAP is set.
        String separator = (flags & CRLF) != 0 ? "\r\n" : "\n";
        StringBuilder wrapped = new StringBuilder(encoded.length() + encoded.length() / LINE_LENGTH * 2 + 2);
        for (int i = 0; i < encoded.length(); i += LINE_LENGTH) {
            wrapped.append(encoded, i, Math.min(encoded.length(), i + LINE_LENGTH));
            wrapped.append(separator);
        }
        return wrapped.toString().getBytes(StandardCharsets.US_ASCII);
    }

    public static String encodeToString(byte[] input, int flags) {
        return new String(encode(input, flags), StandardCharsets.US_ASCII);
    }

    public static String encodeToString(byte[] input, int offset, int len, int flags) {
        return new String(encode(input, offset, len, flags), StandardCharsets.US_ASCII);
    }

    private static String pad(String data) {
        int remainder = data.length() % 4;
        if (remainder == 0) {
            return data;
        }
        StringBuilder padded = new StringBuilder(data);
        while (padded.length() % 4 != 0) {
            padded.append('=');
        }
        return padded.toString();
    }
}
