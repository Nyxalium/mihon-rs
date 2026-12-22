//! The desktop and classic browsers share package selection and installation identity.
use super::*;
use crate::extensions::ContentWarning;

#[derive(Clone, Copy, Eq, PartialEq, Default, Debug)]
pub(super) enum Content {
    #[default]
    All,
    NonExplicit,
    Safe,
    Mixed,
    Nsfw,
    Unknown,
}

impl Content {
    pub fn accepts(self, warning: Option<ContentWarning>) -> bool {
        match self {
            Self::All => true,
            Self::NonExplicit => {
                matches!(warning, Some(ContentWarning::Safe | ContentWarning::Mixed))
            }
            Self::Safe => warning == Some(ContentWarning::Safe),
            Self::Mixed => warning == Some(ContentWarning::Mixed),
            Self::Nsfw => warning == Some(ContentWarning::Nsfw),
            Self::Unknown => warning.is_none(),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Default)]
pub(super) enum InstallState {
    #[default]
    Any,
    Installed,
    Available,
    Update,
    Current,
    Local,
}

#[derive(Clone, Copy, Eq, PartialEq, Default)]
pub(super) enum Coverage {
    #[default]
    Any,
    Single,
    Multiple,
    Multilingual,
}

#[derive(Clone, Copy, Eq, PartialEq, Default)]
pub(super) enum PackageOrder {
    #[default]
    Name,
    Repository,
    Language,
    Content,
    Status,
    Version,
    Sources,
    InstalledAt,
    Package,
}

#[derive(Default, Clone, PartialEq)]
pub(super) struct PackageFilter {
    pub search: String,
    pub languages: Option<Vec<String>>,
    pub content: Option<Content>,
    pub repository: Option<String>,
    pub state: InstallState,
    pub coverage: Coverage,
    pub order: PackageOrder,
    pub descending: bool,
}

impl PackageFilter {
    pub fn content(&self, allow_explicit: bool) -> Content {
        self.content.unwrap_or(if allow_explicit {
            Content::All
        } else {
            Content::NonExplicit
        })
    }

    pub fn matches(
        &self,
        repo: &ExtensionStore,
        ext: &AvailableExtension,
        content: Content,
    ) -> bool {
        if !content.accepts(Some(ext.content_warning))
            || self
                .repository
                .as_ref()
                .is_some_and(|url| url != &repo.index_url)
        {
            return false;
        }
        match self.coverage {
            Coverage::Any => true,
            Coverage::Single => ext.sources.len() == 1,
            Coverage::Multiple => ext.sources.len() > 1,
            Coverage::Multilingual => {
                let mut languages = ext.languages();
                languages
                    .next()
                    .is_some_and(|first| languages.any(|code| !code.eq_ignore_ascii_case(first)))
            }
        }
    }
}

pub(super) struct CatalogRow {
    pub source: Option<(usize, usize)>,
    pub pkg_name: String,
    pub name: String,
    pub version_name: String,
    pub version_code: i64,
    pub summary: String,
    pub icon_url: Option<String>,
    pub installed: Option<(i64, String)>,
}

impl CatalogRow {
    pub fn state(&self) -> InstallState {
        match &self.installed {
            None => InstallState::Available,
            Some(_) if self.source.is_none() => InstallState::Local,
            Some((code, _)) if *code < self.version_code => InstallState::Update,
            Some(_) => InstallState::Current,
        }
    }

    // Rows and their repository indexes are only valid for the current frame.
    pub fn package<'a>(
        &self,
        repos: &[ExtensionStore],
        catalogs: &'a HashMap<String, Vec<AvailableExtension>>,
    ) -> Option<&'a AvailableExtension> {
        let (repo, index) = self.source?;
        catalogs.get(&repos[repo].index_url)?.get(index)
    }

    pub fn collect(
        repos: &[ExtensionStore],
        catalogs: &HashMap<String, Vec<AvailableExtension>>,
        installed: &[InstalledExtension],
        selected: &[String],
        filters: &PackageFilter,
        show_nsfw: bool,
        page: Option<desktop::ExtensionsPage>,
    ) -> Vec<Self> {
        let installed_only = page == Some(desktop::ExtensionsPage::Installed);
        let content = filters.content(installed_only || show_nsfw);
        let filter = filters.search.trim().to_lowercase();
        let installed_map: HashMap<&str, &InstalledExtension> = installed
            .iter()
            .map(|entry| (entry.pkg_name.as_str(), entry))
            .collect();
        let mut known = HashSet::new();
        let mut by_pkg: HashMap<&str, (&AvailableExtension, usize, usize)> = HashMap::new();
        for (repo_index, repo) in repos.iter().enumerate() {
            let Some(list) = catalogs.get(&repo.index_url) else {
                continue;
            };
            for (extension_index, extension) in list.iter().enumerate() {
                if installed_only {
                    if !installed_map.contains_key(extension.pkg_name.as_str()) {
                        continue;
                    }
                    // A filtered package is not an orphan, even if no matching repo remains.
                    known.insert(extension.pkg_name.as_str());
                }
                if !filters.matches(repo, extension, content)
                    || (!selected.is_empty()
                        && !selected
                            .iter()
                            .any(|lang| extension.supports_language(lang)))
                {
                    continue;
                }
                if !filter.is_empty()
                    && !extension.name.to_lowercase().contains(&filter)
                    && !extension.pkg_name.to_lowercase().contains(&filter)
                    && !extension.version_name.to_lowercase().contains(&filter)
                    && !repo.name.to_lowercase().contains(&filter)
                    && !extension.sources.iter().any(|source| {
                        source.name.to_lowercase().contains(&filter)
                            || source.base_url.to_lowercase().contains(&filter)
                    })
                {
                    continue;
                }
                match by_pkg.get(extension.pkg_name.as_str()) {
                    Some((current, ..)) if current.version_code >= extension.version_code => {}
                    _ => {
                        by_pkg.insert(
                            extension.pkg_name.as_str(),
                            (extension, repo_index, extension_index),
                        );
                    }
                }
            }
        }
        let mut entries: Vec<CatalogRow> = by_pkg
            .into_values()
            .map(|(extension, repo_index, extension_index)| CatalogRow {
                source: Some((repo_index, extension_index)),
                pkg_name: extension.pkg_name.clone(),
                name: extension.name.clone(),
                version_name: extension.version_name.clone(),
                version_code: extension.version_code,
                summary: if page.is_some() {
                    String::new()
                } else {
                    let languages = if selected.is_empty() {
                        language_display_name(&extension.lang)
                    } else {
                        selected
                            .iter()
                            .filter(|lang| extension.supports_language(lang))
                            .map(|lang| language_badge(lang))
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    format!(
                        "{languages}  •  {}  •  {}",
                        extension.store_name,
                        extension.content_warning.label()
                    )
                },
                icon_url: extension
                    .icon_url
                    .as_deref()
                    .map(apk_bridge::normalize_cover_url)
                    .filter(|url| !url.is_empty()),
                installed: installed_map
                    .get(extension.pkg_name.as_str())
                    .map(|entry| (entry.version_code, entry.version_name.clone())),
            })
            .collect();
        if installed_only
            && content.accepts(None)
            && filters.repository.is_none()
            && filters.coverage == Coverage::Any
            && selected.is_empty()
        {
            // Keep installed packages manageable if a repository is offline or filtered out.
            for ext in installed {
                if known.contains(ext.pkg_name.as_str())
                    || !(ext.name.to_lowercase().contains(&filter)
                        || ext.pkg_name.to_lowercase().contains(&filter)
                        || ext.version_name.to_lowercase().contains(&filter))
                {
                    continue;
                }
                entries.push(CatalogRow {
                    source: None,
                    pkg_name: ext.pkg_name.clone(),
                    name: ext.name.clone(),
                    version_name: ext.version_name.clone(),
                    version_code: ext.version_code,
                    summary: String::new(),
                    icon_url: None,
                    installed: Some((ext.version_code, ext.version_name.clone())),
                });
            }
        }
        // Status is evaluated against the newest matching version, never an older duplicate.
        entries.retain(|row| match filters.state {
            InstallState::Any => true,
            InstallState::Installed => row.installed.is_some(),
            state => state == row.state(),
        });
        entries.sort_by_cached_key(|row| (row.name.to_lowercase(), row.pkg_name.clone()));
        use PackageOrder::*;
        match filters.order {
            Name => (),
            Repository => {
                entries.sort_by_cached_key(|r| r.source.map(|(i, _)| repos[i].name.to_lowercase()))
            }
            Language => entries.sort_by_cached_key(|r| {
                r.package(repos, catalogs)
                    .and_then(|e| e.languages().find(|code| language_matches(selected, code)))
                    .map(language_display_name)
            }),
            Content => {
                entries.sort_by_key(|r| r.package(repos, catalogs).map(|e| e.content_warning as u8))
            }
            Status => entries.sort_by_key(|r| r.state() as u8),
            Version => entries.sort_by_key(|r| {
                if installed_only {
                    r.installed.as_ref().map(|i| i.0).unwrap_or(r.version_code)
                } else {
                    r.version_code
                }
            }),
            Sources => entries.sort_by_key(|r| r.package(repos, catalogs).map(|e| e.sources.len())),
            InstalledAt => entries.sort_by_key(|r| {
                installed_map
                    .get(r.pkg_name.as_str())
                    .map(|i| i.installed_at)
            }),
            Package => entries.sort_by_cached_key(|r| r.pkg_name.to_lowercase()),
        }
        if filters.descending {
            entries.reverse();
        }

        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desktop::ExtensionsPage::{Catalog, Installed};

    fn catalogs() -> (
        [ExtensionStore; 2],
        HashMap<String, Vec<AvailableExtension>>,
    ) {
        let store = |url: &str| ExtensionStore {
            index_url: url.into(),
            name: url.into(),
            badge_label: String::new(),
            signing_key: String::new(),
            contact_website: String::new(),
            contact_discord: None,
            is_legacy: false,
            extension_list_url: None,
            icon_url: None,
        };
        let repos = [store("a"), store("b")];
        let package = |version: i64, lang: &str| AvailableExtension {
            name: "Reader".into(),
            pkg_name: "pkg.reader".into(),
            apk_url: format!("https://example.org/{version}.apk"),
            version_code: version,
            version_name: version.to_string(),
            lang: lang.into(),
            content_warning: crate::extensions::ContentWarning::Safe,
            sources: Vec::new(),
            store_name: String::new(),
            lib_version: 1.,
            jar_url: None,
            icon_url: None,
        };
        let catalogs = HashMap::from([
            ("a".into(), vec![package(1, "en")]),
            ("b".into(), vec![package(3, "fr"), package(2, "en")]),
        ]);
        (repos, catalogs)
    }

    #[test]
    fn install_uses_the_displayed_repository_after_filtering_and_deduplication() {
        let (repos, catalogs) = catalogs();
        let rows = CatalogRow::collect(
            &repos,
            &catalogs,
            &[],
            &["en".into()],
            &PackageFilter::default(),
            false,
            Some(desktop::ExtensionsPage::Catalog),
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].version_code, 2);
        assert_eq!(
            rows[0].package(&repos, &catalogs).unwrap().apk_url,
            "https://example.org/2.apk"
        );
    }

    #[test]
    fn repository_and_content_select_the_actual_artifact_even_when_a_newer_duplicate_exists() {
        let (repos, mut catalogs) = catalogs();
        let ext = &mut catalogs.get_mut("a").unwrap()[0];
        ext.content_warning = ContentWarning::Nsfw;
        ext.sources = ["en", "fr"]
            .iter()
            .map(|lang| crate::extensions::AvailableSource {
                id: 1,
                name: "Mirror".into(),
                base_url: "https://mirror.example.org".into(),
                lang: lang.to_string(),
            })
            .collect();
        let mut f = PackageFilter {
            repository: Some("a".into()),
            coverage: Coverage::Multilingual,
            search: "MIRROR".into(),
            ..Default::default()
        };
        let rows = |f: &PackageFilter| {
            CatalogRow::collect(
                &repos,
                &catalogs,
                &[],
                &["en".into()],
                f,
                false,
                Some(Catalog),
            )
        };
        assert!(rows(&f).is_empty());
        f.content = Some(Content::Nsfw);
        let displayed = rows(&f);
        assert_eq!(displayed.len(), 1);
        assert_eq!(
            displayed[0].package(&repos, &catalogs).unwrap().apk_url,
            "https://example.org/1.apk"
        );
        f.repository = Some("b".into());
        assert!(rows(&f).is_empty());
    }

    #[test]
    fn local_fallback_cannot_bypass_filters_and_updates_use_the_highest_matching_version() {
        let (repos, mut catalogs) = catalogs();
        catalogs.get_mut("b").unwrap()[1].content_warning = ContentWarning::Mixed;
        let installed = ["pkg.reader", "pkg.orphan"].map(|pkg| InstalledExtension {
            pkg_name: pkg.into(),
            version_code: 1,
            version_name: "1".into(),
            name: pkg.into(),
            apk_path: PathBuf::new(),
            installed_at: 1,
        });
        let names = |f: &PackageFilter| {
            CatalogRow::collect(
                &repos,
                &catalogs,
                &installed,
                &[],
                f,
                false,
                Some(Installed),
            )
            .into_iter()
            .map(|r| r.pkg_name)
            .collect::<Vec<_>>()
        };
        let mut f = PackageFilter {
            state: InstallState::Update,
            content: Some(Content::Mixed),
            ..Default::default()
        };
        assert_eq!(names(&f), vec!["pkg.reader"]);
        f.repository = Some("a".into());
        assert!(names(&f).is_empty());
        f.state = InstallState::Any;
        f.content = Some(Content::Safe);
        assert_eq!(names(&f), vec!["pkg.reader"]);
        f.repository = None;
        f.content = Some(Content::Unknown);
        assert_eq!(names(&f), vec!["pkg.orphan"]);
    }

    #[test]
    fn order_is_case_insensitive_reversible_and_numeric_for_versions() {
        let (repos, mut catalogs) = catalogs();
        let b = catalogs.get_mut("b").unwrap();
        b[0].pkg_name = "pkg.a".into();
        b[0].name = "alpha".into();
        b[0].version_code = 10;
        b[1].pkg_name = "pkg.z".into();
        b[1].name = "Zulu".into();
        let names = |order, descending| {
            CatalogRow::collect(
                &repos,
                &catalogs,
                &[],
                &[],
                &PackageFilter {
                    order,
                    descending,
                    ..Default::default()
                },
                false,
                Some(Catalog),
            )
            .into_iter()
            .map(|r| r.name)
            .collect::<Vec<_>>()
        };
        assert_eq!(
            names(PackageOrder::Name, false),
            ["alpha", "Reader", "Zulu"]
        );
        assert_eq!(names(PackageOrder::Name, true), ["Zulu", "Reader", "alpha"]);
        assert_eq!(
            names(PackageOrder::Version, true),
            ["alpha", "Zulu", "Reader"]
        );
    }
}
