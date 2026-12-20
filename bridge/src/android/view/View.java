package android.view;

public class View {
    private boolean enabled = true;

    public View findViewById(int id) {
        return null;
    }

    public View getRootView() {
        return this;
    }

    public void setEnabled(boolean enabled) {
        this.enabled = enabled;
    }

    public boolean isEnabled() {
        return enabled;
    }
}
