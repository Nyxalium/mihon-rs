# mihon-rs — English README

A native Windows desktop port of Mihon's local library, chapter recognition, reader and Android
extension workflow, written in Rust with egui/eframe.

## Features

- Local manga library: folders, image pages and CBZ/ZIP chapters with Mihon chapter recognition.
- Online sources through Android APK/JAR extensions via an embedded Suwayomi/AndroidCompat Java
  bridge (bundled JRE).
- Extension repository management (Keiyoushi or any compatible `index.json` / `index.pb` repository)
  with install/update/remove, extension icons, cover and detail-page fallback extraction.
- MangaDex, Webtoon Hattı and other sources with masquerade/Cloudflare handling in an invisible
  helper browser when needed.
- Reader: left-to-right, right-to-left and continuous Webtoon modes, fit width/height, zoom,
  keyboard shortcuts, reading progress and completed-only markers.
- Real update tracking for online library entries with update badges on cards and navigation.
- Parallel chapter downloads (configurable concurrency) with segmented HTTP Range downloads,
  resume, CBZ output, delete/cancel controls.
- Persistent settings: Turkish/English interface, dark/light theme, NSFW visibility, reader mode,
  fit width, library sort, download concurrency/connections and keyboard bindings.
- History, downloaded chapters screen, batch download confirmation and many UI refinements.

## Requirements

- Windows 10 or Windows 11, x64.
- For Cloudflare/Turnstile-protected sources, one of Microsoft Edge, Google Chrome or Brave must be
  installed (the app opens it hidden off-screen only when a challenge needs solving).
- End users do **not** need Java or Rust: the release ZIP bundles the JRE and Java bridge.

## Install (release ZIP)

1. Download `mihon-rs-windows-x64-<version>.zip` from GitHub Releases.
2. Extract the **whole** archive to a folder (keep `mihon-rs.exe` and `bridge/` together).
3. Run `run.cmd` (or `mihon-rs.exe`).
4. If Windows SmartScreen warns about the unsigned executable, choose **More info → Run anyway**.
5. First launch starts with an empty library and empty extension catalog.

### Adding extensions

1. Open **Browse** (Göz At) and click the extension manager icon at the top right (**Extensions**).
2. Paste a repository URL, for example:
   `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`
3. Click **Add repository**, then install extensions from the catalog.
   No third-party extensions are bundled with this project.

### Local library

Pass a folder to the executable, for example `mihon-rs.exe "D:\Manga"`, or put manga folders inside
the bundled `library` folder next to `run.cmd`:

```text
library/
  My Manga/
    Chapter 1/001.jpg ...   (folder chapter)
    Chapter 2.cbz           (ZIP/CBZ chapter)
```

### Data location

User data is stored in `%LOCALAPPDATA%\mihon-rs` (settings, library records, progress, downloaded
chapters, icons, cached thumbnails). Delete that folder to reset the app. Never publish this folder.

## Build from source

Prerequisites: Windows x64, Rust toolchain (`rustup`), and the `bridge` runtime directory
(`bridge/jre`, `bridge/classes`, `bridge/libs`, `bridge/suwayomi-classes`,
`bridge/suwayomi-overlay-classes`, `bridge/suwayomi/Suwayomi-Server-v2.4.2373.jar`). The prebuilt
runtime is distributed in the Release ZIP; large runtime files are intentionally excluded from Git.

```powershell
cargo build --release
.\run.cmd
```

Tests:

```powershell
.\test.cmd
```

Release packaging (creates ZIP + SHA-256 in `dist/`):

```powershell
powershell -ExecutionPolicy Bypass -File .\package_release.ps1 -Version 0.1.0
```

## Documentation

- [KURULUM.md](KURULUM.md) — Turkish end-user installation guide.
- [PAYLASIM.md](PAYLASIM.md) — GitHub publishing and release packaging guide.
- [RELEASE_NOTES.md](RELEASE_NOTES.md) — bilingual release notes.
- [README.md](README.md) — detailed Turkish development notes.
- [DEVAM.md](DEVAM.md) — full engineering/change log.

## License and third-party notices

- Project code: Apache License 2.0 (`LICENSE`).
- Mihon / Tachiyomi, Suwayomi-Server / AndroidCompat (MPL 2.0), BellSoft Liberica JRE (GPLv2 with
  Classpath Exception) and Rust crates: see `THIRD_PARTY_NOTICES.md`.

No third-party manga extensions or user data are included in the source repository or release ZIP.
