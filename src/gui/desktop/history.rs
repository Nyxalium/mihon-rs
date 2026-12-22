use super::*;

pub(super) fn progress_line(ui: &Ui, p: &Palette, r: Rect, shown: usize, total: usize) {
    let fraction = shown as f32 / total.max(1) as f32;
    ui.painter().rect_filled(r, 2., p.outline_variant);
    let mut fill = r;
    fill.set_width((r.width() * fraction.min(1.)).max(2.));
    ui.painter().rect_filled(fill, 2., p.primary);
}
