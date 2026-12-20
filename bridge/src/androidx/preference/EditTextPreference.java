package androidx.preference;

import android.content.Context;
import android.widget.EditText;

public class EditTextPreference extends Preference {
    private OnBindEditTextListener onBindEditTextListener;

    public EditTextPreference(Context context) {
        super(context);
    }

    public void setOnBindEditTextListener(OnBindEditTextListener listener) {
        this.onBindEditTextListener = listener;
    }

    public interface OnBindEditTextListener {
        void onBindEditText(EditText editText);
    }
}
