//! Font selection for the target language (Windows, Linux and macOS).

use ab_glyph::FontVec;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Bundled fallback font (Noto Sans, SIL OFL 1.1) so translation rendering
/// always has a usable font even on minimal Linux systems without fonts.
const BUNDLED_FONT: &[u8] = include_bytes!("../assets/NotoSans-Regular.ttf");
const BUNDLED_FONT_NAME: &str = "NotoSans-Regular.ttf";

fn candidates(lang: &str) -> Vec<&'static str> {
    let l = lang.to_ascii_lowercase();
    let mut names: Vec<&'static str> = Vec::new();
    if l.starts_with("ja") {
        names.extend([
            "meiryo.ttc", "YuGothM.ttc", "msgothic.ttc", "msmincho.ttc",
            "NotoSansCJK-Regular.ttc", "NotoSansCJKjp-Regular.otf",
            "NotoSansJP-Regular.ttf", "NotoSansJP-Regular.otf",
            "IPAGothic.ttf", "IPAPGothic.ttf", "TakaoGothic.ttf",
            "VL-Gothic-Regular.ttf", "DroidSansFallbackFull.ttf",
        ]);
    } else if l.starts_with("ko") {
        names.extend([
            "malgun.ttf", "gulim.ttc", "batang.ttc",
            "NotoSansCJK-Regular.ttc", "NotoSansCJKkr-Regular.otf",
            "NotoSansKR-Regular.ttf", "NotoSansKR-Regular.otf",
            "NanumGothic.ttf", "UnDotum.ttf", "DroidSansFallbackFull.ttf",
        ]);
    } else if l.starts_with("zh-tw") || l.starts_with("zh-hant") {
        names.extend([
            "msjh.ttc", "mingliu.ttc",
            "NotoSansCJK-Regular.ttc", "NotoSansCJKtc-Regular.otf",
            "NotoSansTC-Regular.ttf", "NotoSansTC-Regular.otf",
            "wqy-zenhei.ttc", "wqy-microhei.ttc", "DroidSansFallbackFull.ttf",
        ]);
    } else if l.starts_with("zh") || l.starts_with("ch") {
        names.extend([
            "msyh.ttc", "simsun.ttc", "simhei.ttf",
            "NotoSansCJK-Regular.ttc", "NotoSansCJKsc-Regular.otf",
            "NotoSansSC-Regular.ttf", "NotoSansSC-Regular.otf",
            "wqy-zenhei.ttc", "wqy-microhei.ttc", "DroidSansFallbackFull.ttf",
        ]);
    } else if l.starts_with("th") {
        names.extend([
            "leelawui.ttf", "tahoma.ttf", "arial.ttf",
            "NotoSansThai-Regular.ttf", "NotoSansThai-Regular.otf",
            "Loma.ttf", "Garuda.ttf", "Norasi.ttf", "Waree.ttf", "Sawasdee.ttf",
        ]);
    } else if l.starts_with("ar") || l.starts_with("fa") || l.starts_with("he") {
        names.extend([
            "tahoma.ttf", "arial.ttf", "segoeui.ttf",
            "NotoSansArabic-Regular.ttf", "NotoSansArabic-Regular.otf",
            "NotoNaskhArabic-Regular.ttf", "DejaVuSans.ttf", "FreeSans.ttf",
            "LiberationSans-Regular.ttf",
        ]);
    } else {
        names.extend([
            "arial.ttf", "segoeui.ttf", "tahoma.ttf", "verdana.ttf",
            "DejaVuSans.ttf", "LiberationSans-Regular.ttf", "NotoSans-Regular.ttf",
            "FreeSans.ttf", "NimbusSans-Regular.otf", "Ubuntu-R.ttf",
        ]);
    }
    for name in [
        "NotoSans-Regular.ttf",
        "DejaVuSans.ttf",
        "LiberationSans-Regular.ttf",
        "FreeSans.ttf",
    ] {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(windows) {
        if let Some(windir) = std::env::var_os("WINDIR").filter(|value| !value.is_empty()) {
            dirs.push(PathBuf::from(windir).join("Fonts"));
        }
        dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
            dirs.push(
                PathBuf::from(local)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Fonts"),
            );
        }
    } else {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Some(data) = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
            dirs.push(PathBuf::from(data).join("fonts"));
        } else if let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) {
            dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
            dirs.push(PathBuf::from(home).join(".fonts"));
        }
        // Flatpak/Snap host fonts and common macOS locations.
        dirs.push(PathBuf::from("/run/host/usr/share/fonts"));
        dirs.push(PathBuf::from("/Library/Fonts"));
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        if let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) {
            dirs.push(PathBuf::from(home).join("Library/Fonts"));
        }
    }
    dirs
}

fn collect_fonts(dir: &Path, map: &mut HashMap<String, PathBuf>, depth: usize) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_fonts(&path, map, depth + 1);
        } else if path.is_file() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.ends_with(".ttf") || name.ends_with(".otf") || name.ends_with(".ttc") {
                map.entry(name).or_insert(path);
            }
        }
    }
}

fn font_index() -> &'static HashMap<String, PathBuf> {
    static INDEX: OnceLock<HashMap<String, PathBuf>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = HashMap::new();
        for dir in font_dirs() {
            collect_fonts(&dir, &mut map, 0);
        }
        map
    })
}

fn load_candidate(name: &str, tried: &mut Vec<String>) -> Option<(FontVec, PathBuf)> {
    for dir in font_dirs() {
        let p = dir.join(name);
        if p.is_file() {
            tried.push(p.display().to_string());
            if let Some(font) = load_path(&p) {
                return Some((font, p));
            }
        }
    }
    let lower = name.to_ascii_lowercase();
    if let Some(path) = font_index().get(&lower) {
        let display = path.display().to_string();
        if !tried.iter().any(|item| item == &display) {
            tried.push(display);
        }
        if let Some(font) = load_path(path) {
            return Some((font, path.clone()));
        }
    }
    None
}

/// Load the first available font for `lang`, falling back to the bundled Noto Sans font.
pub fn load(lang: &str) -> Result<(FontVec, PathBuf), String> {
    let mut tried: Vec<String> = Vec::new();
    for name in candidates(lang) {
        if let Some(found) = load_candidate(name, &mut tried) {
            return Ok(found);
        }
    }
    if let Ok(font) = FontVec::try_from_vec(BUNDLED_FONT.to_vec()) {
        return Ok((
            font,
            PathBuf::from(format!("<bundled>/{BUNDLED_FONT_NAME}")),
        ));
    }
    Err(format!(
        "no usable font found (tried: {})",
        tried.join(", ")
    ))
}

fn load_path(p: &Path) -> Option<FontVec> {
    let data = std::fs::read(p).ok()?;
    if p.extension()
        .map(|e| e.eq_ignore_ascii_case("ttc"))
        .unwrap_or(false)
    {
        FontVec::try_from_vec_and_index(data, 0).ok()
    } else {
        FontVec::try_from_vec(data).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::Font;

    #[test]
    fn bundled_fallback_font_parses_for_all_targets() {
        let font = FontVec::try_from_vec(BUNDLED_FONT.to_vec()).expect("bundled Noto Sans");
        assert!(font.height_unscaled() > 0.0);
        for lang in ["en", "tr", "ja", "ko", "zh-CN", "ar", "th"] {
            assert!(!candidates(lang).is_empty());
        }
        let (_, path) = load("tr").expect("a usable font is always available");
        assert!(!path.as_os_str().is_empty());
    }
}
