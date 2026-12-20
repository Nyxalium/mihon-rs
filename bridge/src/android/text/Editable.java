package android.text;

public interface Editable extends CharSequence {
    Editable replace(int st, int en, CharSequence source);
}
