//! Desktop extension browser. One selection, one set of actions and two presentations.
use super::*;
use crate::extensions::ContentWarning;
use egui::{pos2, Pos2, Stroke, UiBuilder};

pub(super) mod filters;
mod flags;

const GAP: f32 = 14.;

fn columns(width: f32, grid: bool) -> usize {
    if grid {
        ((width + GAP) / (282. + GAP)).floor().max(1.) as usize
    } else {
        1
    }
}

fn surface(ui: &Ui, p: &Palette, r: Rect, grid: bool) {
    let hover = ui.rect_contains_pointer(r);
    let pen = ui.painter();
    if grid {
        pen.rect_filled(
            r,
            10.,
            if hover {
                p.surface_high
            } else {
                p.surface_container
            },
        );
        pen.rect_stroke(
            r,
            10.,
            Stroke::new(1., if hover { p.outline } else { p.outline_variant }),
        );
    } else {
        if hover {
            pen.rect_filled(r.shrink2(vec2(0., 3.)), 7., p.surface_high);
        }
        pen.line_segment(
            [r.left_bottom(), r.right_bottom()],
            Stroke::new(1., Palette::alpha(p.outline_variant, 160)),
        );
    }
}

fn rating(ui: &Ui, p: &Palette, at: Pos2, warning: Option<ContentWarning>) {
    let pen = ui.painter();
    let (color, label) = match warning {
        Some(ContentWarning::Nsfw) => (
            if p.is_dark {
                Color32::from_rgb(255, 138, 151)
            } else {
                Color32::from_rgb(178, 29, 59)
            },
            "NSFW",
        ),
        Some(ContentWarning::Mixed) => (
            if p.is_dark {
                Color32::from_rgb(232, 187, 123)
            } else {
                Color32::from_rgb(142, 83, 15)
            },
            tr("Karışık", "Mixed"),
        ),
        Some(ContentWarning::Safe) => (p.on_surface_variant, tr("Güvenli", "Safe")),
        None => (p.on_surface_variant, tr("Bilinmiyor", "Unknown")),
    };
    let center = at + vec2(10., 0.);
    match warning {
        Some(ContentWarning::Nsfw) => {
            let r = Rect::from_center_size(at + vec2(38., 0.), vec2(84., 26.));
            pen.rect_filled(r, 5., Palette::mix(p.surface, color, 0.14));
            pen.add(egui::Shape::convex_polygon(
                vec![
                    center + vec2(0., -8.),
                    center + vec2(8., 7.),
                    center + vec2(-8., 7.),
                ],
                color,
                Stroke::NONE,
            ));
            pen.text(
                center + vec2(0., 1.5),
                Align2::CENTER_CENTER,
                "!",
                font_bold(11.),
                p.surface,
            );
        }
        Some(ContentWarning::Mixed) => {
            pen.circle_stroke(center, 6.6, Stroke::new(1.6, color));
            pen.with_clip_rect(Rect::from_min_max(
                center - vec2(7., 7.),
                center + vec2(0., 7.),
            ))
            .circle_filled(center, 6.5, color);
        }
        Some(ContentWarning::Safe) => paint_icon(
            pen,
            Rect::from_center_size(center, vec2(17., 17.)),
            Icon::Check,
            color,
            1.9,
        ),
        None => paint_icon(
            pen,
            Rect::from_center_size(center, vec2(16., 16.)),
            Icon::Info,
            color,
            1.6,
        ),
    }

    pen.text(
        at + vec2(24., 0.),
        Align2::LEFT_CENTER,
        label,
        if warning == Some(ContentWarning::Nsfw) {
            font_medium(12.)
        } else {
            font_regular(13.)
        },
        color,
    );
}

impl ReaderApp {
    pub(in crate::gui) fn extension_view_switch(&mut self, ui: &mut Ui, p: &Palette) {
        let labels = ui.available_width() > 600.;
        let w = if labels { 87. } else { 39. };
        let (bar, resp) = ui.allocate_exact_size(vec2(w * 2. + 6., 38.), Sense::hover());
        let pen = ui.painter();
        pen.rect_filled(bar, 8., p.surface_high);
        for (grid, label) in [(false, tr("Liste", "List")), (true, tr("Izgara", "Grid"))] {
            let r = Rect::from_min_size(
                bar.min + vec2(if grid { w + 3. } else { 3. }, 3.),
                vec2(w, 32.),
            );
            let button = ui
                .interact(r, resp.id.with(grid), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(label);
            if button.clicked() && self.settings.extension_grid != grid {
                self.settings.extension_grid = grid;
                self.settings.save();
                self.desktop.pane_changed_at = ui.input(|i| i.time);
            }
            let active = grid == self.settings.extension_grid;
            let ink = if active {
                p.primary
            } else {
                p.on_surface_variant
            };
            if active || button.hovered() {
                pen.rect_filled(
                    r,
                    5.,
                    if active {
                        p.primary_container
                    } else {
                        p.surface_highest
                    },
                );
            }
            let c = r.left_center() + vec2(20., 0.);
            if grid {
                for x in [-4.5, 4.5] {
                    for y in [-4.5, 4.5] {
                        pen.rect_filled(
                            Rect::from_center_size(c + vec2(x, y), vec2(7., 7.)),
                            1.3,
                            ink,
                        );
                    }
                }
            } else {
                for y in [-5., 0., 5.] {
                    pen.circle_filled(c + vec2(-7., y), 1.35, ink);
                    pen.line_segment([c + vec2(-3., y), c + vec2(8., y)], Stroke::new(1.65, ink));
                }
            }
            if labels {
                pen.text(
                    c + vec2(15., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    font_medium(13.),
                    ink,
                );
            }
        }
    }

    pub(in crate::gui) fn desktop_packages(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        p: &Palette,
        entries: &[CatalogRow],
        selected: &[String],
        installed: bool,
    ) -> (Option<AvailableExtension>, Option<String>) {
        let grid = self.settings.extension_grid;
        let width = ui.available_width() - 10.;
        let cols = columns(width, grid);
        let cell_width = (width - GAP * (cols - 1) as f32) / cols as f32;
        let count = entries.len();
        let mut summary = if installed {
            crate::trf!("{count} yüklü", "{count} installed")
        } else {
            crate::trf!("{count} uzantı", "{count} extensions")
        };
        if !self.repo_loading.is_empty() {
            summary.push_str(tr("  ·  Yenileniyor…", "  ·  Refreshing…"));
        }
        let (header, _) = ui.allocate_exact_size(vec2(width, 29.), Sense::hover());
        let pen = ui.painter();
        pen.text(
            header.left_center() + vec2(if grid { 0. } else { 13. }, 0.),
            Align2::LEFT_CENTER,
            summary,
            font_regular(13.),
            p.on_surface_variant,
        );
        if !grid && count > 0 {
            if width >= 825. {
                pen.text(
                    header.right_center() - vec2(493., 0.),
                    Align2::LEFT_CENTER,
                    tr("Depo", "Repository"),
                    font_regular(13.),
                    p.on_surface_variant,
                );
            }
            pen.text(
                header.right_center() - vec2(if width < 590. { 182. } else { 330. }, 0.),
                Align2::CENTER_CENTER,
                crate::i18n::t("Dil"),
                font_regular(13.),
                p.on_surface_variant,
            );
            if width >= 590. {
                pen.text(
                    header.right_center() - vec2(257., 0.),
                    Align2::LEFT_CENTER,
                    crate::i18n::t("İçerik"),
                    font_regular(13.),
                    p.on_surface_variant,
                );
            }
            pen.line_segment(
                [header.left_bottom(), header.right_bottom()],
                Stroke::new(1., p.outline_variant),
            );
        }
        if count == 0 {
            let (title, hint) = if !self.repo_loading.is_empty() {
                (tr("Yükleniyor…", "Loading extensions…"), "")
            } else if installed && self.installed.is_empty() {
                (
                    tr("Yüklü uzantı yok", "No extensions installed"),
                    tr(
                        "Katalogdan bir uzantı yükleyin.",
                        "Choose an extension from Catalog.",
                    ),
                )
            } else if self.repos.is_empty() && !installed {
                (
                    tr("Depo yok", "No repositories"),
                    tr(
                        "Depolar sekmesinden bir depo ekleyin.",
                        "Add a repository in Repositories.",
                    ),
                )
            } else {
                (
                    crate::i18n::t("Sonuç bulunamadı"),
                    tr(
                        "Aramayı veya filtreleri değiştirin.",
                        "Try a different search or filter.",
                    ),
                )
            };
            self.empty_state(ui, p, Icon::Extension, title, hint);
            return (None, None);
        }
        if grid {
            ui.add_space(6.);
        }
        let atlas = self
            .desktop
            .flags
            .get_or_insert_with(|| flags::atlas(ctx))
            .clone();
        let height = if grid {
            168.
        } else if width < 590. {
            98.
        } else {
            84.
        };
        ui.spacing_mut().item_spacing.y = if grid { GAP } else { 0. };
        let mut scroll = ScrollArea::vertical().id_salt(("desktop_packages", installed, grid));
        if self.desktop.reset_packages {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll
            .auto_shrink([false, false])
            .show_rows(ui, height, count.div_ceil(cols), |ui, range| {
                let mut install = None;
                let mut uninstall = None;
                for row in range {
                    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                    for (col, item) in entries[row * cols..((row + 1) * cols).min(count)]
                        .iter()
                        .enumerate()
                    {
                        let r = Rect::from_min_size(
                            area.min + vec2(col as f32 * (cell_width + GAP), 0.),
                            vec2(cell_width, height),
                        );
                        let (add, remove) = self.package_cell(ui, p, r, item, selected, &atlas);
                        install = install.or(add);
                        uninstall = uninstall.or(remove);
                    }
                }
                (install, uninstall)
            })
            .inner
    }

    fn package_cell(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        r: Rect,
        item: &CatalogRow,
        selected: &[String],
        atlas: &egui::TextureHandle,
    ) -> (Option<AvailableExtension>, Option<String>) {
        let grid = self.settings.extension_grid;
        surface(ui, p, r, grid);
        let texture =
            self.extension_icon_texture(ui.ctx(), &item.pkg_name, item.icon_url.as_deref());
        let ext = item.package(&self.repos, &self.catalogs);
        let repo = item
            .source
            .map(|(i, _)| self.repos[i].name.as_str())
            .unwrap_or(tr("Yerel", "Local"));
        let compact = !grid && r.width() < 590.;
        let top = if grid { r.top() + 42. } else { r.center().y };
        let logo = Rect::from_center_size(pos2(r.left() + 41., top), vec2(49., 49.));
        if let Some(tex) = texture {
            egui::Image::new(&tex).rounding(9.).paint_at(ui, logo);
        } else {
            ui_theme::paint_extension_icon(ui, p, logo, None, 9.);
        }
        let name_x = r.left() + 79.;
        let lang_x = r.right()
            - if grid {
                38.
            } else if compact {
                182.
            } else {
                330.
            };
        let name_width = if !grid && r.width() >= 825. {
            r.right() - 510. - name_x
        } else {
            lang_x - name_x - 40.
        };
        let installed = self.desktop.extensions_page == Some(ExtensionsPage::Installed);
        let (version, code) = match &item.installed {
            Some((code, version)) if installed => (version, *code),
            _ => (&item.version_name, item.version_code),
        };
        let mut meta = match self.desktop.packages().order {
            PackageOrder::Sources => ext
                .map(|e| crate::trf!("Toplam {} kaynak", "{} sources total", e.sources.len()))
                .unwrap_or_else(|| "—".into()),
            PackageOrder::InstalledAt => self
                .installed
                .iter()
                .find(|i| i.pkg_name == item.pkg_name && i.installed_at != 0)
                .map(|i| format_ago(now_ms(), i.installed_at))
                .unwrap_or_else(|| "—".into()),
            PackageOrder::Package => item.pkg_name.clone(),
            PackageOrder::Version => format!("{code}   ·   v{version}"),
            _ => format!("v{version}"),
        };
        if !grid && r.width() < 825. {
            meta.push_str("   ·   ");
            meta.push_str(repo);
        }
        let baseline = if compact { top - 13. } else { top };
        clipped(
            ui,
            pos2(name_x, baseline - 11.),
            name_width,
            &item.name,
            font_medium(15.),
            p.on_surface,
        );
        clipped(
            ui,
            pos2(name_x, baseline + 12.),
            name_width,
            &meta,
            font_regular(13.),
            p.on_surface_variant,
        );
        flags::language(
            ui,
            p,
            atlas,
            pos2(lang_x, top),
            ext,
            selected,
            &item.pkg_name,
        );
        if grid {
            clipped(
                ui,
                r.min + vec2(17., 85.),
                r.width() - 34.,
                repo,
                font_regular(13.),
                p.on_surface_variant,
            );
            ui.painter().line_segment(
                [r.min + vec2(15., 105.), r.right_top() + vec2(-15., 105.)],
                Stroke::new(1., p.outline_variant),
            );
        } else if r.width() >= 825. {
            clipped(
                ui,
                r.right_center() - vec2(493., 0.),
                121.,
                repo,
                font_regular(14.),
                p.on_surface_variant,
            );
        }
        let action_y = if grid { r.bottom() - 31. } else { top };
        let content = if grid {
            pos2(r.left() + 16., action_y)
        } else if compact {
            pos2(name_x, top + 26.)
        } else {
            pos2(r.right() - 263., top)
        };
        rating(ui, p, content, ext.map(|e| e.content_warning));
        let mut actions = ui.new_child(
            UiBuilder::new()
                .id_salt(&item.pkg_name)
                .max_rect(Rect::from_center_size(
                    pos2(r.right() - 90., action_y),
                    vec2(152., 42.),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        let busy = self.installing.contains(&item.pkg_name);
        let updated = matches!(item.state(), InstallState::Local | InstallState::Current);
        if item.installed.is_some()
            && icon_button(&mut actions, p, Icon::Trash, crate::i18n::t("Kaldır")).clicked()
        {
            return (None, Some(item.pkg_name.clone()));
        }
        if updated {
            let label = crate::i18n::t("Yüklü");
            let right = actions.available_rect_before_wrap().right_center() - vec2(2., 0.);
            let bounds = actions.painter().text(
                right,
                Align2::RIGHT_CENTER,
                label,
                font_medium(13.),
                p.primary,
            );
            paint_icon(
                actions.painter(),
                Rect::from_center_size(bounds.left_center() - vec2(13., 0.), vec2(16., 16.)),
                Icon::Check,
                p.primary,
                1.8,
            );
        } else {
            let label = if busy {
                "…"
            } else if item.installed.is_some() {
                crate::i18n::t("Güncelle")
            } else {
                crate::i18n::t("Yükle")
            };
            let btn = m3_button(
                &mut actions,
                p,
                ButtonKind::Tonal,
                label,
                if item.installed.is_none() && !busy {
                    Some(Icon::Plus)
                } else {
                    None
                },
                !busy,
            );
            if btn
                .on_hover_text(format!("{} v{}", item.name, item.version_name))
                .clicked()
            {
                return (ext.cloned(), None);
            }
        }
        (None, None)
    }

    pub(in crate::gui) fn desktop_repositories(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        url: &mut String,
    ) -> (Option<String>, Option<String>) {
        let mut add = None;
        let mut remove = None;
        let grid = self.settings.extension_grid;
        ui.add_space(6.);
        let repos = if self.repos.is_empty() {
            Vec::new()
        } else {
            self.filtered_repos(ui, p)
        };
        if self.repos.is_empty() || self.desktop.adding_repo {
            ui.add_space(6.);
            ui.horizontal(|ui| {
                let w = ui.available_width() - 193.;
                rounded_input(
                    ui,
                    p,
                    url,
                    crate::i18n::t("Depo URL'si (index.json / index.pb)"),
                    w,
                );
                if m3_button(
                    ui,
                    p,
                    ButtonKind::Tonal,
                    crate::i18n::t("Depo ekle"),
                    Some(Icon::Plus),
                    !url.trim().is_empty(),
                )
                .clicked()
                {
                    add = Some(url.trim().to_owned());
                }
            });
            ui.add_space(16.);
        }
        if self.repos.is_empty() {
            self.empty_state(
                ui,
                p,
                Icon::Cloud,
                tr("Depo yok", "No repositories"),
                tr(
                    "Yukarıya bir depo URL’si girin.",
                    "Enter a repository URL above to load its extensions.",
                ),
            );
        } else {
            if repos.is_empty() {
                self.empty_state(
                    ui,
                    p,
                    Icon::Cloud,
                    crate::i18n::t("Sonuç bulunamadı"),
                    tr(
                        "Aramayı veya filtreleri değiştirin.",
                        "Try a different search or filter.",
                    ),
                );
                return (add, remove);
            }
            ui.add_space(8.);
            let w = ui.available_width() - 10.;
            let cols = columns(w, grid);
            let cell = (w - GAP * (cols - 1) as f32) / cols as f32;
            let h = if grid { 156. } else { 99. };
            ui.spacing_mut().item_spacing.y = if grid { GAP } else { 0. };
            ScrollArea::vertical()
                .id_salt(("stores", grid))
                .show(ui, |ui| {
                    for chunk in repos.chunks(cols) {
                        let (area, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
                        for (col, &i) in chunk.iter().enumerate() {
                            let repo = &self.repos[i];
                            let r = Rect::from_min_size(
                                area.min + vec2(col as f32 * (cell + GAP), 0.),
                                vec2(cell, h),
                            );
                            surface(ui, p, r, grid);
                            let icon = Rect::from_center_size(
                                r.min + vec2(39., if grid { 38. } else { 49. }),
                                vec2(46., 46.),
                            );
                            ui.painter().rect_filled(icon, 9., p.primary_container);
                            paint_icon(ui.painter(), icon.shrink(10.), Icon::Cloud, p.primary, 1.8);
                            let title = r.min + vec2(77., if grid { 38. } else { 26. });
                            let line = if grid {
                                r.min + vec2(17., 83.)
                            } else {
                                title + vec2(0., 24.)
                            };
                            clipped(
                                ui,
                                title,
                                cell - 142.,
                                &repo.name,
                                font_medium(16.),
                                p.on_surface,
                            );
                            clipped(
                                ui,
                                line,
                                cell - if grid { 34. } else { 150. },
                                &repo.index_url,
                                font_regular(13.),
                                p.on_surface_variant,
                            );
                            let error = self.repo_errors.get(&repo.index_url);
                            let status = if let Some(msg) = error {
                                msg.clone()
                            } else if self.repo_loading.contains(&repo.index_url) {
                                tr("Yenileniyor…", "Refreshing…").into()
                            } else if let Some(items) = self.catalogs.get(&repo.index_url) {
                                crate::trf!("{} uzantı", "{} extensions", items.len())
                            } else {
                                tr("Yüklenmedi", "Not loaded").into()
                            };
                            clipped(
                                ui,
                                line + vec2(0., if grid { 42. } else { 23. }),
                                cell - if grid { 34. } else { 150. },
                                &status,
                                font_regular(13.),
                                if error.is_some() { p.error } else { p.primary },
                            );
                            let right = r.right_top() + vec2(-35., if grid { 38. } else { 49. });
                            let mut actions = ui.new_child(
                                UiBuilder::new()
                                    .id_salt(&repo.index_url)
                                    .max_rect(Rect::from_center_size(right, vec2(40., 40.)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            if icon_button(
                                &mut actions,
                                p,
                                Icon::Trash,
                                crate::i18n::t("Depoyu kaldır"),
                            )
                            .clicked()
                            {
                                remove = Some(repo.index_url.clone())
                            }
                        }
                    }
                });
        }
        (add, remove)
    }
}
