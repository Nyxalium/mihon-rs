package eu.kanade.tachiyomi.source;

import android.app.Application;
import android.content.SharedPreferences;
import androidx.preference.PreferenceScreen;

public interface ConfigurableSource {
    default SharedPreferences getSourcePreferences() {
        return Application.getInstance().getSharedPreferences("source_" + System.identityHashCode(this), 0);
    }

    void setupPreferenceScreen(PreferenceScreen screen);
}
