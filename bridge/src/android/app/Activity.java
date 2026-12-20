package android.app;

import android.content.ContextWrapper;
import android.content.Intent;
import android.os.Bundle;

/** Real Android: Activity extends ContextThemeWrapper extends ContextWrapper extends Context. */
public class Activity extends ContextWrapper {
    private Intent intent = new Intent();

    public Activity() {
        super(Application.getInstance());
    }

    public void onCreate(Bundle savedInstanceState) {
    }

    public Intent getIntent() {
        return intent;
    }

    public void finish() {
    }

    public void runOnUiThread(Runnable action) {
        if (action != null) {
            action.run();
        }
    }
}
