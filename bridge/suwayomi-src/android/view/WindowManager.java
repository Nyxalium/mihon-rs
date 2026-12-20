package android.view;

/** Minimal stand-in for android.view.WindowManager with a usable LayoutParams (stub throws). */
public class WindowManager {
    public static class LayoutParams extends ViewGroup.LayoutParams {
        public static final int FLAG_FULLSCREEN = 1024;
        public static final int FLAG_DIM_BEHIND = 2;
        public static final int FLAG_NOT_FOCUSABLE = 8;
        public static final int FLAG_LAYOUT_NO_LIMITS = 512;

        public float alpha = 1.0f;
        public int flags;
        public int gravity;

        public LayoutParams() {
            super(-1, -1);
        }

        void copyFrom(LayoutParams other) {
            width = other.width;
            height = other.height;
            alpha = other.alpha;
            flags = other.flags;
            gravity = other.gravity;
        }
    }
}
