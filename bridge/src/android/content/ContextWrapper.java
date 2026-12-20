package android.content;

import android.os.Bundle;

/** Minimal stand-in for Android's ContextWrapper (delegates everything to its base context). */
public class ContextWrapper extends Context {
    private Context base;

    public ContextWrapper(Context base) {
        this.base = base;
    }

    public Context getBaseContext() {
        return base;
    }

    protected void attachBaseContext(Context base) {
        this.base = base;
    }

    @Override
    public String getPackageName() {
        return base != null ? base.getPackageName() : super.getPackageName();
    }

    @Override
    public SharedPreferences getSharedPreferences(String name, int mode) {
        return base != null ? base.getSharedPreferences(name, mode) : super.getSharedPreferences(name, mode);
    }

    @Override
    public Context getApplicationContext() {
        return base != null ? base.getApplicationContext() : this;
    }

    @Override
    public void startActivity(Intent intent) {
        if (base != null) {
            base.startActivity(intent);
        }
    }

    @Override
    public void startActivity(Intent intent, Bundle options) {
        if (base != null) {
            base.startActivity(intent, options);
        }
    }
}
