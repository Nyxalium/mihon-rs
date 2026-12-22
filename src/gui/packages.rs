use super::*;
pub(super) struct CatalogRow {
    pub source: (usize, usize),
    pub pkg_name: String,
    pub name: String,
    pub version_name: String,
    pub version_code: i64,
    pub summary: String,
    pub icon_url: Option<String>,
    pub installed: Option<(i64, String)>,
}

impl CatalogRow {
    pub(super) fn package<'a>(
        &self,
        repos: &[ExtensionStore],
        catalogs: &'a HashMap<String, Vec<AvailableExtension>>,
    ) -> Option<&'a AvailableExtension> {
        let (repo, index) = self.source;
        catalogs.get(&repos[repo].index_url)?.get(index)
    }

    pub(super) fn collect(
        repos: &[ExtensionStore],
        catalogs: &HashMap<String, Vec<AvailableExtension>>,
        installed: &[InstalledExtension],
        filter: &str,
        selected: &[String],
        show_nsfw: bool,
    ) -> Vec<Self> {
        let filter = filter.to_lowercase();
        let installed_map: HashMap<&str, &InstalledExtension> = installed
            .iter()
            .map(|entry| (entry.pkg_name.as_str(), entry))
            .collect();
        let mut by_pkg: HashMap<
            &str,
            (
                &AvailableExtension,
                Option<&InstalledExtension>,
                (usize, usize),
            ),
        > = HashMap::new();
        for (repo_idx, repo) in repos.iter().enumerate() {
            let Some(list) = catalogs.get(&repo.index_url) else {
                continue;
            };
            for (index, extension) in list.iter().enumerate() {
                if !show_nsfw && extension.content_warning.is_nsfw() {
                    continue;
                }
                if !selected.is_empty()
                    && !selected
                        .iter()
                        .any(|lang| extension.supports_language(lang))
                {
                    continue;
                }
                if !filter.is_empty()
                    && !extension.name.to_lowercase().contains(&filter)
                    && !extension.pkg_name.to_lowercase().contains(&filter)
                {
                    continue;
                }
                let installed = installed_map.get(extension.pkg_name.as_str()).copied();
                match by_pkg.get(extension.pkg_name.as_str()) {
                    Some((current, ..)) if current.version_code >= extension.version_code => {}
                    _ => {
                        by_pkg.insert(
                            extension.pkg_name.as_str(),
                            (extension, installed, (repo_idx, index)),
                        );
                    }
                }
            }
        }
        let mut entries: Vec<CatalogRow> = by_pkg
            .into_values()
            .map(|(extension, installed, source)| CatalogRow {
                source,
                pkg_name: extension.pkg_name.clone(),
                name: extension.name.clone(),
                version_name: extension.version_name.clone(),
                version_code: extension.version_code,
                summary: {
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
                installed: installed.map(|entry| (entry.version_code, entry.version_name.clone())),
            })
            .collect();
        entries.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.pkg_name.cmp(&b.pkg_name))
        });
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

        for repos in [repos.clone(), [repos[1].clone(), repos[0].clone()]] {
            let rows = CatalogRow::collect(&repos, &catalogs, &[], "", &["en".into()], false);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].version_code, 2);
            assert_eq!(
                rows[0].package(&repos, &catalogs).unwrap().apk_url,
                "https://example.org/2.apk"
            );
        }
    }
}
