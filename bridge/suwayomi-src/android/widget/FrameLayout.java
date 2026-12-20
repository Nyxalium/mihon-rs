package android.widget;

import android.content.Context;
import android.view.ViewGroup;

/** Minimal working stand-in for android.widget.FrameLayout (stub constructors throw "Stub!"). */
public class FrameLayout extends ViewGroup {
    public FrameLayout(Context context) {
        super(context);
    }

    @Override
    public void onLayout(boolean changed, int left, int top, int right, int bottom) {
    }

    public static class LayoutParams extends ViewGroup.LayoutParams {
        public int gravity;

        public LayoutParams(int width, int height) {
            super(width, height);
        }

        public LayoutParams(int width, int height, int gravity) {
            super(width, height);
            this.gravity = gravity;
        }
    }
}

