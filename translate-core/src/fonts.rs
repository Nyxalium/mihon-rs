//! System font selection for the target language.

use ab_glyph::FontVec;
use std::path::{Path, PathBuf};

const WIN_FONTS: &str = "C:\\Windows\\Fonts\\";

fn candidates(lang: &str) -> Vec<&'static str> {
    let l = lang.to_ascii_lowercase();
    if l.starts_with("ja") {
        vec!["meiryo.ttc", "YuGothM.ttc", "msgothic.ttc", "msmincho.ttc"]
    } else if l.starts_with("ko") {
        vec!["malgun.ttf", "gulim.ttc", "batang.ttc"]
    } else if l.starts_with("zh-tw") || l.starts_with("zh-hant") {
        vec!["msjh.ttc", "mingliu.ttc"]
    } else if l.starts_with("zh") || l.starts_with("ch") {
        vec!["msyh.ttc", "simsun.ttc", "simhei.ttf"]
    } else if l.starts_with("th") {
        vec!["leelawui.ttf", "tahoma.ttf", "arial.ttf"]
    } else if l.starts_with("ar") || l.starts_with("fa") || l.starts_with("he") {
        vec!["tahoma.ttf", "arial.ttf", "segoeui.ttf"]
    } else {
        vec!["arial.ttf", "segoeui.ttf", "tahoma.ttf", "verdana.ttf"]
    }
}

/// Load the first available font for `lang`, falling back to any usable font.
pub fn load(lang: &str) -> Result<(FontVec, PathBuf), String> {
    let mut tried: Vec<String> = Vec::new();
    for name in candidates(lang) {
        let p = Path::new(WIN_FONTS).join(name);
        tried.push(p.display().to_string());
        if let Some(f) = load_path(&p) {
            return Ok((f, p));
        }
    }
    // Latin fallback list, then anything we can find.
    for name in ["arial.ttf", "segoeui.ttf", "tahoma.ttf"] {
        let p = Path::new(WIN_FONTS).join(name);
        if let Some(f) = load_path(&p) {
            return Ok((f, p));
        }
    }
    Err(format!("no usable font found (tried: {})", tried.join(", ")))
}

fn load_path(p: &Path) -> Option<FontVec> {
    let data = std::fs::read(p).ok()?;
    if p.extension().map(|e| e.eq_ignore_ascii_case("ttc")).unwrap_or(false) {
        FontVec::try_from_vec_and_index(data, 0).ok()
    } else {
        FontVec::try_from_vec(data).ok()
    }
}
