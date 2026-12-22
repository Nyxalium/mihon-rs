use super::*;

impl ReaderApp {
    pub(in crate::gui) fn desktop_reader_header(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        p: &Palette,
    ) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 54.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add_space(10.);
                if icon_button(ui, p, Icon::Back, tr("Bölümlere dön", "Back to chapters")).clicked()
                {
                    self.reader_open = false;
                    let title = self
                        .selected_manga
                        .map(|i| format!("{} | mihon-rs", self.mangas[i].name))
                        .unwrap_or_else(|| "mihon-rs".to_owned());
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
                }
                let Some(m) = self.selected_manga.and_then(|idx| self.mangas.get(idx)) else {
                    return;
                };
                let font = font_medium(16.);
                let chapter = self.chapter().map_or("", |c| c.name.as_str());
                let label = ui_theme::ellipsize(
                    ctx,
                    &format!("{}   /   {chapter}", m.name),
                    &font,
                    ui.available_width() - 250.,
                );
                ui.label(RichText::new(label).font(font).color(p.on_surface));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(16.);
                    for (mode, name) in [
                        (ReadingMode::Webtoon, "Webtoon"),
                        (ReadingMode::Rtl, "RTL"),
                        (ReadingMode::Ltr, "LTR"),
                    ] {
                        if tab(
                            ui,
                            p,
                            name,
                            self.reading_mode == mode,
                            self.settings.reduce_motion,
                        ) {
                            self.set_reading_mode(ctx, mode)
                        }
                    }
                });
            },
        );
    }

    pub(in crate::gui) fn desktop_reader_tools(&mut self, ui: &mut Ui, ctx: &Context, p: &Palette) {
        let Some(idx) = self.selected_chapter else {
            return;
        };
        let count = self
            .selected_manga
            .and_then(|i| self.mangas.get(i)?.chapters.as_ref())
            .map_or(0, Vec::len);
        let total = self.chapter().map_or(0, |c| c.pages.len());
        let mut jump = 0;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 50.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add_space(8.);
                if m3_button(
                    ui,
                    p,
                    ButtonKind::Text,
                    tr("Önceki", "Previous"),
                    Some(Icon::Back),
                    idx > 0,
                )
                .clicked()
                {
                    jump = -1
                }
                if self.reading_mode == ReadingMode::Webtoon {
                    for (label, delta) in [("−", -0.1), ("+", 0.1)] {
                        if m3_button(ui, p, ButtonKind::Outlined, label, None, true).clicked() {
                            self.webtoon_zoom_by(delta)
                        }
                    }
                    text(
                        ui,
                        &format!(
                            "{:.0}%   ·   {} / {}",
                            self.webtoon_zoom * 100.,
                            (self.webtoon_focus + 1).min(total),
                            total
                        ),
                        14.,
                        p.on_surface,
                    );
                } else {
                    if total > 0 {
                        let mut value = self.page + 1;
                        ui.spacing_mut().slider_width = (ui.available_width() - 370.).max(48.);
                        if ui
                            .add(egui::Slider::new(&mut value, 1..=total).show_value(false))
                            .changed()
                        {
                            self.show_page(ctx, value - 1)
                        }
                        text(ui, &format!("{} / {total}", value), 14., p.on_surface);
                    }
                    if tab(
                        ui,
                        p,
                        tr("Genişliğe sığdır", "Fit width"),
                        self.fit_width,
                        self.settings.reduce_motion,
                    ) {
                        self.fit_width = !self.fit_width;
                        self.settings.fit_width = self.fit_width;
                        self.settings.save();
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(8.);
                    if m3_button(
                        ui,
                        p,
                        ButtonKind::Text,
                        tr("Sonraki", "Next"),
                        Some(Icon::ArrowRight),
                        idx + 1 < count,
                    )
                    .clicked()
                    {
                        jump = 1
                    }
                });
            },
        );
        if jump != 0 {
            self.jump_chapter(ctx, jump)
        }
    }
}
