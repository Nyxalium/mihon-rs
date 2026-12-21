use super::*;

pub(super) fn heading(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    query: &mut String,
    hint: &str,
) -> (egui::Response, bool) {
    let mut submit = false;
    ui.add_space(12.);
    let field = ui
        .horizontal(|ui| {
            let w = ui.available_width();
            let search_width = (w * 0.39).clamp(160., 360.);
            let font = font_bold(if w > 640. { 26. } else { 20. });
            let short =
                ui_theme::ellipsize(ui.ctx(), title, &font, (w - search_width - 38.).max(50.));
            ui.label(RichText::new(short).font(font).color(p.on_surface))
                .on_hover_text(title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Text fields use left-to-right layout, even when aligned to the right.
                ui.allocate_ui_with_layout(
                    vec2(search_width, 42.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let hint = if search_width < 310. {
                            tr("Ara", "Search")
                        } else {
                            hint
                        };
                        let response = ui_theme::search_field(ui, p, query, hint, search_width);
                        submit = (response.has_focus() || response.lost_focus())
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        response
                    },
                )
                .inner
            })
            .inner
        })
        .inner;
    ui.add_space(6.);
    (field, submit)
}
