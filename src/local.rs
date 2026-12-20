//! Port of Mihon's local source reading pieces: `LocalSource` library/chapter listing,
//! `Format`/`Archive` detection, `DirectoryPageLoader`/`ArchivePageLoader` page listing and
//! `ImageUtil.isImage`. Adapted from https://github.com/mihonapp/mihon (Apache-2.0).

use crate::chapter_recognition::{parse_chapter_numbers, to_double, ChapterInput};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub const SUPPORTED_ARCHIVE_TYPES: [&str; 8] =
    ["zip", "cbz", "rar", "cbr", "7z", "cb7", "tar", "cbt"];
pub const IMAGE_EXTENSIONS: [&str; 9] = [
    "avif", "gif", "heif", "jpg", "jxl", "png", "webp", "jp2", "jpx",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChapterKind {
    Directory,
    Archive,
    Epub,
    Unsupported,
}

impl ChapterKind {
    pub fn label(self) -> &'static str {
        match self {
            ChapterKind::Directory => "Directory",
            ChapterKind::Archive => "Archive",
            ChapterKind::Epub => "Epub",
            ChapterKind::Unsupported => "Unsupported",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MangaDir {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ChapterEntry {
    pub path: PathBuf,
    pub name: String,
    pub kind: ChapterKind,
    pub volume: Option<String>,
    pub number: Option<String>,
    pub number_value: f64,
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
}

pub fn chapter_kind(path: &Path) -> ChapterKind {
    if path.is_dir() {
        return ChapterKind::Directory;
    }
    match extension(path).as_deref() {
        Some("epub") => ChapterKind::Epub,
        Some(ext) if SUPPORTED_ARCHIVE_TYPES.contains(&ext) => ChapterKind::Archive,
        _ => ChapterKind::Unsupported,
    }
}

/// Case-insensitive natural order, matching `compareToCaseInsensitiveNaturalOrder`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let start_i = i;
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            let start_j = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let num_a: String = a[start_i..i].iter().collect();
            let num_b: String = b[start_j..j].iter().collect();
            let trimmed_a = num_a.trim_start_matches('0');
            let trimmed_b = num_b.trim_start_matches('0');
            let ord = trimmed_a
                .len()
                .cmp(&trimmed_b.len())
                .then_with(|| trimmed_a.cmp(trimmed_b));
            if ord != Ordering::Equal {
                return ord;
            }
        } else {
            let ord = a[i].cmp(&b[j]);
            if ord != Ordering::Equal {
                return ord;
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

/// `ImageUtil.isImage(name)`: the extension is one of `ImageType`'s.
pub fn is_image_name(name: &str) -> bool {
    let ext = name.rsplit_once('.').map_or(name, |(_, ext)| ext);
    IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
}

/// `ImageUtil.findImageType(stream)`: magic-byte sniffing used when the extension doesn't tell.
pub fn sniff_image(bytes: &[u8]) -> bool {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return true; // JPEG
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return true; // PNG
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return true; // GIF
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return true; // WEBP
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if [
            b"avif", b"avis", b"heic", b"heix", b"mif1", b"msf1", b"heif",
        ]
        .iter()
        .any(|b| brand == *b)
        {
            return true; // AVIF / HEIF
        }
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0x0A {
        return true; // JXL codestream
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"JXL " {
        return true; // JXL container
    }
    if bytes.len() >= 12
        && bytes[0..4] == [0, 0, 0, 0x0C]
        && &bytes[4..8] == b"jP  "
        && bytes[8..12] == [0x0D, 0x0A, 0x87, 0x0A]
    {
        return true; // JP2 / JPX
    }
    false
}

fn read_prefix<R: Read>(reader: &mut R, len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    let mut read = 0;
    while read < len {
        match reader.read(&mut buf[read..]) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(_) => break,
        }
    }
    buf.truncate(read);
    buf
}

fn is_image_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if is_image_name(&name) {
        return true;
    }
    File::open(path)
        .ok()
        .map(|mut file| sniff_image(&read_prefix(&mut file, 64)))
        .unwrap_or(false)
}

/// `LocalSource.getMangaList`: non-hidden directories of the base directory.
pub fn scan_library(base: &Path) -> io::Result<Vec<MangaDir>> {
    let mut mangas = Vec::new();
    let mut seen = HashSet::new();
    for entry in fs::read_dir(base)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || !seen.insert(name.clone()) {
            continue;
        }
        mangas.push(MangaDir { name, path });
    }
    mangas.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(mangas)
}

/// `LocalSource.getChapterList` + chapter-number recognition, returned in reading order
/// (ascending recognized chapter number, unnumbered chapters last).
pub fn list_chapters(manga_dir: &Path) -> io::Result<Vec<ChapterEntry>> {
    let title = manga_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut files: Vec<(PathBuf, String, ChapterKind)> = Vec::new();
    for entry in fs::read_dir(manga_dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') {
            continue;
        }
        let kind = chapter_kind(&path);
        if kind == ChapterKind::Unsupported {
            continue;
        }
        let name = if path.is_dir() {
            file_name
        } else {
            path.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or(file_name)
        };
        files.push((path, name, kind));
    }

    // Recognition reads the list from the most to the least recent; local files have no source
    // order, so feed it names in descending natural order.
    files.sort_by(|a, b| natural_cmp(&b.1, &a.1));
    let inputs: Vec<ChapterInput> = files
        .iter()
        .map(|(_, name, _)| ChapterInput {
            name: name.clone(),
            number: None,
            volume: None,
        })
        .collect();
    let numbering = parse_chapter_numbers(&title, &inputs);

    let mut chapters: Vec<ChapterEntry> = files
        .into_iter()
        .zip(numbering)
        .map(|((path, name, kind), numbers)| ChapterEntry {
            path,
            name,
            kind,
            number_value: numbers.chapter.as_deref().map_or(-1.0, to_double),
            volume: numbers.volume,
            number: numbers.chapter,
        })
        .collect();

    chapters.sort_by(|a, b| match (a.number.is_some(), b.number.is_some()) {
        (true, true) => a
            .number_value
            .partial_cmp(&b.number_value)
            .unwrap_or(Ordering::Equal)
            .then_with(|| natural_cmp(&a.name, &b.name)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => natural_cmp(&a.name, &b.name),
    });
    Ok(chapters)
}

fn open_zip(path: &Path) -> Result<ZipArchive<File>, String> {
    let file = File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    ZipArchive::new(file).map_err(|e| format!("cannot read zip {}: {e}", path.display()))
}

/// Page entries of a chapter, in reading order (`DirectoryPageLoader` / `ArchivePageLoader`).
pub fn list_pages(chapter_path: &Path) -> Result<Vec<String>, String> {
    match chapter_kind(chapter_path) {
        ChapterKind::Directory => {
            let mut pages = Vec::new();
            let entries = fs::read_dir(chapter_path)
                .map_err(|e| format!("cannot list {}: {e}", chapter_path.display()))?;
            for entry in entries {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                if path.is_dir() || !is_image_file(&path) {
                    continue;
                }
                pages.push(entry.file_name().to_string_lossy().into_owned());
            }
            pages.sort_by(|a, b| natural_cmp(a, b));
            Ok(pages)
        }
        ChapterKind::Archive => {
            let ext = extension(chapter_path).unwrap_or_default();
            if ext != "zip" && ext != "cbz" {
                return Err(format!(
                    "archive type '.{ext}' is not readable yet in mihon-rs (zip/cbz and folders work; Mihon uses libarchive)"
                ));
            }
            let mut archive = open_zip(chapter_path)?;
            let mut pages = Vec::new();
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
                if entry.is_dir() {
                    continue;
                }
                let name = entry.name().to_string();
                let sniffed = if is_image_name(&name) {
                    true
                } else {
                    let prefix = read_prefix(&mut entry, 64);
                    sniff_image(&prefix)
                };
                if sniffed {
                    pages.push(name);
                }
            }
            pages.sort_by(|a, b| natural_cmp(a, b));
            Ok(pages)
        }
        ChapterKind::Epub => Err("EPUB chapters are not supported yet in mihon-rs".to_string()),
        ChapterKind::Unsupported => Err(format!(
            "unsupported chapter format: {}",
            chapter_path.display()
        )),
    }
}

/// Reads one page listed by `list_pages`.
pub fn read_page(chapter_path: &Path, page: &str) -> Result<Vec<u8>, String> {
    match chapter_kind(chapter_path) {
        ChapterKind::Directory => {
            if page.contains('/') || page.contains('\\') || page.contains("..") {
                return Err("invalid page name".to_string());
            }
            fs::read(chapter_path.join(page)).map_err(|e| format!("cannot read page {page}: {e}"))
        }
        ChapterKind::Archive => {
            let ext = extension(chapter_path).unwrap_or_default();
            if ext != "zip" && ext != "cbz" {
                return Err(format!(
                    "archive type '.{ext}' is not readable yet in mihon-rs"
                ));
            }
            let mut archive = open_zip(chapter_path)?;
            let mut entry = archive
                .by_name(page)
                .map_err(|e| format!("cannot find page {page}: {e}"))?;
            let mut bytes = Vec::with_capacity(entry.size() as usize);
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| format!("cannot read page {page}: {e}"))?;
            Ok(bytes)
        }
        _ => Err("chapter format is not readable in mihon-rs yet".to_string()),
    }
}

/// Writes every page of a chapter to `out_dir`, numbered so the folder sorts in reading order.
pub fn export_chapter(chapter_path: &Path, out_dir: &Path) -> Result<usize, String> {
    let pages = list_pages(chapter_path)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    for (i, page) in pages.iter().enumerate() {
        let bytes = read_page(chapter_path, page)?;
        let base = page
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(page)
            .replace([':', '*', '?', '"', '<', '>', '|'], "_");
        let target = out_dir.join(format!("{:04}_{base}", i + 1));
        fs::write(&target, bytes).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
    }
    Ok(pages.len())
}

pub fn content_type_for(page: &str, bytes: &[u8]) -> &'static str {
    let ext = page
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "heif" | "heic" => "image/heic",
        "jxl" => "image/jxl",
        "jp2" => "image/jp2",
        "jpx" => "image/jpx",
        _ => {
            if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
                "image/jpeg"
            } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
                "image/png"
            } else if bytes.starts_with(b"GIF8") {
                "image/gif"
            } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
                "image/webp"
            } else {
                "application/octet-stream"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order_compares_numbers_numerically() {
        let mut names = vec!["page10.jpg", "page2.jpg", "page1.jpg", "Page3.jpg"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            names,
            vec!["page1.jpg", "page2.jpg", "Page3.jpg", "page10.jpg"]
        );
        assert_eq!(natural_cmp("file2", "file10"), Ordering::Less);
        assert_eq!(natural_cmp("abc", "ABC"), Ordering::Equal);
    }

    #[test]
    fn image_names_and_magic_bytes() {
        assert!(is_image_name("001.JPG"));
        assert!(is_image_name("cover.webp"));
        assert!(!is_image_name("ComicInfo.xml"));
        assert!(sniff_image(&[0xFF, 0xD8, 0xFF, 0xE0]));
        assert!(sniff_image(&[
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A
        ]));
        assert!(!sniff_image(b"<html>not an image</html>"));
    }

    #[test]
    fn chapter_kinds() {
        assert_eq!(chapter_kind(Path::new("x.cbz")), ChapterKind::Archive);
        assert_eq!(chapter_kind(Path::new("x.EPUB")), ChapterKind::Epub);
        assert_eq!(chapter_kind(Path::new("x.txt")), ChapterKind::Unsupported);
    }
}
