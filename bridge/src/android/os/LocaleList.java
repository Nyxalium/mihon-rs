package android.os;

import java.util.Locale;

public final class LocaleList {
    private static final LocaleList DEFAULT = new LocaleList(new Locale[] {Locale.getDefault()});
    private final Locale[] locales;

    private LocaleList(Locale[] locales) {
        this.locales = locales.length == 0 ? new Locale[] {Locale.getDefault()} : locales;
    }

    public static LocaleList getDefault() {
        return DEFAULT;
    }

    public Locale get(int index) {
        return locales[index];
    }

    public int size() {
        return locales.length;
    }

    public boolean isEmpty() {
        return locales.length == 0;
    }

    @Override
    public String toString() {
        StringBuilder builder = new StringBuilder();
        for (int i = 0; i < locales.length; i++) {
            if (i > 0) {
                builder.append(',');
            }
            builder.append(locales[i].toLanguageTag());
        }
        return builder.toString();
    }
}
