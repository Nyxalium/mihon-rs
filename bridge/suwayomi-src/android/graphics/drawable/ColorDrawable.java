package android.graphics.drawable;

/** Minimal working stand-in for android.graphics.drawable.ColorDrawable (stub throws "Stub!"). */
public class ColorDrawable extends Drawable {
    private final int color;

    public ColorDrawable(int color) {
        this.color = color;
    }

    public ColorDrawable() {
        this(0);
    }

    public int getColor() {
        return color;
    }
}
