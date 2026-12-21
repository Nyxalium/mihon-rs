use super::*;

impl Desktop {
    pub(in crate::gui) fn packages(&self) -> &PackageFilter {
        if self.extensions_page == Some(ExtensionsPage::Installed) {
            &self.installed_filter
        } else {
            &self.catalog_filter
        }
    }
}

use super::super::options::{choices, panel, remove_filter, sorting};

impl ReaderApp {
    pub(in crate::gui) fn extension_filters(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        selected: &mut Vec<String>,
    ) {
        let installed = self.desktop.extensions_page == Some(ExtensionsPage::Installed);
        let defaults = if installed {
            Vec::new()
        } else {
            self.settings.reading_languages()
        };
        let allow_explicit = installed || self.show_nsfw;
        let f = if installed {
            &mut self.desktop.installed_filter
        } else {
            &mut self.desktop.catalog_filter
        };
        let before = f.clone();
        if f.repository
            .as_ref()
            .is_some_and(|url| !self.repos.iter().any(|r| &r.index_url == url))
        {
            f.repository = None;
        }
        *selected = f.languages.clone().unwrap_or_else(|| defaults.clone());
        let width = ui.available_width();
        let compact = width < 760.;
        let filter_width = if compact { 42. } else { 143. };
        let sort_width = if compact {
            145.
        } else {
            (width * 0.205).clamp(162., 214.)
        };
        let active = [
            f.content.is_some(),
            f.repository.is_some(),
            f.state != InstallState::Any,
            f.coverage != Coverage::Any,
        ]
        .into_iter()
        .filter(|v| *v)
        .count();
        let filter_label = tr("Filtreler", "Filters");
        let title = if active == 0 {
            filter_label.to_owned()
        } else {
            format!("{filter_label}  {active}")
        };
        let mut kinds = vec![
            (Content::All, tr("Tümü (NSFW dahil)", "All incl. NSFW")),
            (
                Content::NonExplicit,
                tr("Güvenli + karışık", "Safe + mixed"),
            ),
            (Content::Safe, tr("Sadece güvenli", "Safe only")),
            (Content::Mixed, tr("Sadece karışık", "Mixed only")),
            (Content::Nsfw, tr("Sadece NSFW", "NSFW only")),
        ];
        if installed {
            kinds.push((Content::Unknown, tr("Bilinmiyor", "Unknown")));
        }
        use InstallState::*;
        let mut states = vec![
            (Any, tr("Tüm durumlar", "Any status")),
            (Update, tr("Güncelleme var", "Update available")),
            (Current, tr("Güncel", "Up to date")),
        ];
        if installed {
            states.push((Local, tr("Yalnızca yerel", "Local only")));
        } else {
            states.extend([
                (Installed, tr("Yüklü", "Installed")),
                (Available, tr("Yüklü değil", "Not installed")),
            ]);
        }
        let coverage = [
            (Coverage::Any, tr("Tüm kaynaklar", "All sources")),
            (Coverage::Single, tr("Tek kaynak", "Single source")),
            (Coverage::Multiple, tr("Çok kaynaklı", "Multi-source")),
            (Coverage::Multilingual, tr("Çok dilli", "Multilingual")),
        ];
        ui.add_space(6.);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.;
            let search_w = width - sort_width - filter_width - 271.;
            ui_theme::search_field(
                ui,
                p,
                &mut f.search,
                if search_w < 290. {
                    tr("Ara", "Search")
                } else {
                    tr("Uzantı veya kaynak ara", "Search extensions or sources")
                },
                search_w,
            );
            if language_select(
                ui,
                p,
                "package-language",
                selected,
                &mut self.ext_lang_open,
                || {
                    let mut counts = HashMap::new();
                    let mut packages = HashSet::new();
                    let mut seen = HashSet::new();
                    for repo in &self.repos {
                        for ext in self.catalogs.get(&repo.index_url).into_iter().flatten() {
                            if !f.matches(repo, ext, f.content(allow_explicit))
                                || (installed
                                    && !self.installed.iter().any(|i| i.pkg_name == ext.pkg_name))
                            {
                                continue;
                            }
                            packages.insert(&ext.pkg_name);
                            for lang in ext.languages() {
                                let code = lang.to_ascii_lowercase();
                                if seen.insert((&ext.pkg_name, code.clone())) {
                                    *counts.entry(code).or_default() += 1;
                                }
                            }
                        }
                    }
                    (packages.len(), counts)
                },
            ) {
                f.languages = Some(selected.clone());
            }

            panel(
                ui,
                p,
                Icon::Filter,
                &title,
                active > 0,
                filter_width,
                400.,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(filter_label)
                                .font(font_bold(18.))
                                .color(p.on_surface),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .link(RichText::new(tr("Sıfırla", "Reset")).font(font_medium(13.)))
                                .clicked()
                            {
                                *f = PackageFilter::default();
                                *selected = defaults.clone();
                            }
                        });
                    });
                    ui.add_space(5.);
                    divider(ui, p);
                    let mut content = f.content(allow_explicit);
                    choices(ui, p, tr("İçerik", "Content"), &mut content, &kinds, 2);
                    f.content = (content != PackageFilter::default().content(allow_explicit))
                        .then_some(content);
                    divider(ui, p);
                    let mut repos = vec![(None, tr("Tüm depolar", "All repositories"))];
                    repos.extend(
                        self.repos
                            .iter()
                            .map(|repo| (Some(repo.index_url.clone()), repo.name.as_str())),
                    );
                    choices(
                        ui,
                        p,
                        tr("Depo", "Repository"),
                        &mut f.repository,
                        &repos,
                        2,
                    );
                    divider(ui, p);
                    choices(
                        ui,
                        p,
                        tr("Kurulum", "Installation"),
                        &mut f.state,
                        &states,
                        2,
                    );
                    divider(ui, p);
                    choices(
                        ui,
                        p,
                        tr("Kaynaklar", "Sources"),
                        &mut f.coverage,
                        &coverage,
                        2,
                    );
                },
            );
            use PackageOrder::*;
            let mut sorts = vec![
                (Name, tr("Ad", "Name")),
                (Repository, tr("Depo", "Repository")),
                (Language, tr("Dil", "Language")),
                (Content, tr("İçerik", "Content")),
                (Status, tr("Durum", "Status")),
                (Version, tr("Sürüm kodu", "Version code")),
                (Sources, tr("Kaynak sayısı", "Source count")),
                (Package, tr("Paket adı", "Package name")),
            ];
            if installed {
                sorts.push((InstalledAt, tr("Yüklenme tarihi", "Install date")));
            }

            sorting(ui, p, sort_width, &mut f.order, &mut f.descending, &sorts);
        });
        if active > 0 {
            ui.add_space(4.);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 12.;
                if let Some((_, name)) = kinds.iter().find(|(key, _)| Some(*key) == f.content) {
                    if remove_filter(ui, p, name) {
                        f.content = None;
                    }
                }
                if let Some(repo) = self
                    .repos
                    .iter()
                    .find(|repo| Some(&repo.index_url) == f.repository.as_ref())
                {
                    if remove_filter(ui, p, &repo.name) {
                        f.repository = None;
                    }
                }
                if let Some((_, name)) = states
                    .iter()
                    .find(|(key, _)| *key != Any && *key == f.state)
                {
                    if remove_filter(ui, p, name) {
                        f.state = Any;
                    }
                }
                if let Some((_, name)) = coverage
                    .iter()
                    .find(|(key, _)| *key != Coverage::Any && *key == f.coverage)
                {
                    if remove_filter(ui, p, name) {
                        f.coverage = Coverage::Any;
                    }
                }
                if active > 1 && ui.link(tr("Temizle", "Clear filters")).clicked() {
                    f.content = None;
                    f.repository = None;
                    f.state = Any;
                    f.coverage = Coverage::Any;
                }
            });
        }
        self.desktop.reset_packages = before != *f;
        ui.add_space(8.);
    }
}

#[derive(Default, PartialEq, Clone, Copy, Eq, Ord, PartialOrd)]
enum RepoState {
    #[default]
    Any,
    Ready,
    Loading,
    Error,
    Unloaded,
}
#[derive(Default, PartialEq, Clone, Copy)]
enum RepoOrder {
    #[default]
    Name,
    Count,
    Status,
    Url,
}
#[derive(Default)]
pub(in crate::gui::desktop) struct RepoFilter {
    query: String,
    state: RepoState,
    order: RepoOrder,
    descending: bool,
}

impl ReaderApp {
    pub(super) fn filtered_repos(&mut self, ui: &mut Ui, p: &Palette) -> Vec<usize> {
        let f = &mut self.desktop.repo_filter;
        let compact = ui.available_width() < 820.;
        ui.horizontal(|ui| {
            let w = ui.available_width();
            ui.spacing_mut().item_spacing.x = 10.;
            let status = [
                (RepoState::Any, tr("Tüm durumlar", "Any status")),
                (RepoState::Ready, tr("Hazır", "Loaded")),
                (RepoState::Loading, tr("Yükleniyor", "Loading")),
                (RepoState::Error, tr("Hata", "Error")),
                (RepoState::Unloaded, tr("Yüklenmedi", "Not loaded")),
            ];
            ui_theme::search_field(
                ui,
                p,
                &mut f.query,
                tr("Depo ara", "Search repositories"),
                w - if compact { 401. } else { 589. },
            );
            let label = status.iter().find(|(k, _)| *k == f.state).unwrap().1;
            panel(
                ui,
                p,
                Icon::Filter,
                label,
                f.state != RepoState::Any,
                164.,
                235.,
                |ui| choices(ui, p, tr("Durum", "Status"), &mut f.state, &status, 1),
            );
            sorting(
                ui,
                p,
                if compact { 145. } else { 198. },
                &mut f.order,
                &mut f.descending,
                &[
                    (RepoOrder::Name, tr("Ad", "Name")),
                    (RepoOrder::Count, tr("Uzantı sayısı", "Extension count")),
                    (RepoOrder::Status, tr("Durum", "Status")),
                    (RepoOrder::Url, "URL"),
                ],
            );
            let label = if self.desktop.adding_repo {
                tr("İptal", "Cancel")
            } else {
                crate::i18n::t("Depo ekle")
            };
            let icon = if self.desktop.adding_repo {
                Icon::Close
            } else {
                Icon::Plus
            };
            let clicked = if compact {
                icon_button(ui, p, icon, label).clicked()
            } else {
                m3_button(ui, p, ButtonKind::Tonal, label, Some(icon), true).clicked()
            };
            if clicked {
                self.desktop.adding_repo = !self.desktop.adding_repo;
            }
        });
        let query = f.query.trim().to_lowercase();
        let status = |i: usize| {
            let url = &self.repos[i].index_url;
            if self.repo_errors.contains_key(url) {
                RepoState::Error
            } else if self.repo_loading.contains(url) {
                RepoState::Loading
            } else if self.catalogs.contains_key(url) {
                RepoState::Ready
            } else {
                RepoState::Unloaded
            }
        };
        let mut ids: Vec<_> = (0..self.repos.len())
            .filter(|&i| {
                let r = &self.repos[i];
                (f.state == RepoState::Any || status(i) == f.state)
                    && (query.is_empty()
                        || r.name.to_lowercase().contains(&query)
                        || r.index_url.to_lowercase().contains(&query))
            })
            .collect();
        ids.sort_by_cached_key(|&i| self.repos[i].name.to_lowercase());
        match f.order {
            RepoOrder::Name => (),
            RepoOrder::Count => {
                ids.sort_by_key(|&i| self.catalogs.get(&self.repos[i].index_url).map(Vec::len))
            }
            RepoOrder::Status => ids.sort_by_key(|&i| status(i)),
            RepoOrder::Url => ids.sort_by_key(|&i| &self.repos[i].index_url),
        }
        if f.descending {
            ids.reverse();
        }
        ids
    }
}
