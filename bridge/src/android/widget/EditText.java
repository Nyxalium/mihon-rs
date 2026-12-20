package android.widget;

import android.text.Editable;
import android.text.TextWatcher;
import android.view.View;
import java.util.ArrayList;
import java.util.List;

public class EditText extends View {
    private CharSequence text = "";
    private CharSequence error;
    private final List<TextWatcher> watchers = new ArrayList<>();

    public void addTextChangedListener(TextWatcher watcher) {
        watchers.add(watcher);
    }

    public void removeTextChangedListener(TextWatcher watcher) {
        watchers.remove(watcher);
    }

    public CharSequence getError() {
        return error;
    }

    public void setError(CharSequence error) {
        this.error = error;
    }

    public Editable getText() {
        return null;
    }

    public void setText(CharSequence text) {
        this.text = text;
    }

    @Override
    public View getRootView() {
        return this;
    }
}
