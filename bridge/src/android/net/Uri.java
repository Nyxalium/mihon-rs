package android.net;

import java.io.File;

public final class Uri {
    private final String value;

    private Uri(String value) {
        this.value = value;
    }

    public static Uri parse(String uriString) {
        return new Uri(uriString);
    }

    public static Uri fromFile(File file) {
        return new Uri(file.toURI().toString());
    }

    public static Uri fromParts(String scheme, String ssp, String fragment) {
        StringBuilder builder = new StringBuilder();
        if (scheme != null) {
            builder.append(scheme).append(':');
        }
        if (ssp != null) {
            builder.append(ssp);
        }
        if (fragment != null) {
            builder.append('#').append(fragment);
        }
        return new Uri(builder.toString());
    }

    @Override
    public String toString() {
        return value;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Uri && String.valueOf(value).equals(String.valueOf(((Uri) other).value));
    }

    @Override
    public int hashCode() {
        return String.valueOf(value).hashCode();
    }
}
