package eu.kanade.tachiyomi;

public class AppInfo {
    public static final AppInfo INSTANCE = new AppInfo();

    protected AppInfo() {
    }

    public String getVersionName() {
        return "0.1.0";
    }

    public long getVersionCode() {
        return 1L;
    }
}
