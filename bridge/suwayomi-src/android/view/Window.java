package android.view;

import android.content.Context;
import android.graphics.drawable.Drawable;

/** Minimal working stand-in for android.view.Window (the android-jar stub is abstract/throwing). */
public class Window {
    private final WindowManager.LayoutParams attrs = new WindowManager.LayoutParams();

    public Window(Context context) {
    }

    public void setLayout(int width, int height) {
        attrs.width = width;
        attrs.height = height;
    }

    public void setBackgroundDrawable(Drawable drawable) {
    }

    public void addFlags(int flags) {
        attrs.flags |= flags;
    }

    public void clearFlags(int flags) {
        attrs.flags &= ~flags;
    }

    public void setDimAmount(float amount) {
    }

    public void setAttributes(WindowManager.LayoutParams params) {
        if (params != null) {
            attrs.copyFrom(params);
        }
    }

    public WindowManager.LayoutParams getAttributes() {
        return attrs;
    }

    public void setContentView(View view) {
    }

    public WindowManager getWindowManager() {
        return null;
    }
}
