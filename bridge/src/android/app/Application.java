package android.app;

import android.content.ContextWrapper;

/** Real Android: Application extends ContextWrapper (which extends Context). */
public class Application extends ContextWrapper {
    private static final Application INSTANCE = new Application();

    public Application() {
        super(null);
    }

    public static Application getInstance() {
        return INSTANCE;
    }
}
