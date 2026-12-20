package androidx.preference;

import android.content.Context;
import java.util.ArrayList;
import java.util.List;

public class PreferenceScreen extends Preference {
    private final List<Preference> preferences = new ArrayList<>();

    public PreferenceScreen(Context context) {
        super(context);
    }

    public boolean addPreference(Preference preference) {
        return preferences.add(preference);
    }

    public List<Preference> getPreferences() {
        return preferences;
    }
}
