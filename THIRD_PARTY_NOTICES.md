# Third-Party Notices / Üçüncü Taraf Bildirimleri

`mihon-rs` is licensed under the Apache License, Version 2.0 (see `LICENSE`).
`mihon-rs` kendi kodu Apache License 2.0 ile lisanslanmıştır (`LICENSE` dosyası).

This project ports, bundles or links against the following third-party works. Their licenses
continue to apply to their respective code and binaries. / Bu proje aşağıdaki üçüncü taraf
çalışmaları port eder, paketler veya bağlar; ilgili lisanslar kendi kod ve ikili dosyaları için
geçerlidir.

## Mihon / Tachiyomi

- **Project:** https://github.com/mihonapp/mihon
- **License:** Apache License 2.0
- Parts of the Rust implementation (`src/chapter_recognition.rs`, `src/local.rs`,
  `src/extensions.rs`, UI theme colors and several domain models) are ports/adaptations of
  Mihon / Tachiyomi Kotlin code. Copyright belongs to the Mihon/Tachiyomi contributors.

## Suwayomi-Server v2.4.2373 and AndroidCompat

- **Projects:** https://github.com/Suwayomi/Suwayomi-Server and https://github.com/Suwayomi/AndroidCompat
- **License:** Mozilla Public License 2.0 (MPL-2.0)
- The embedded Java worker uses `Suwayomi-Server-v2.4.2373.jar` and modified/added Java sources
  under `bridge/suwayomi-src/` and `bridge/suwayomi-overlay-src/`. The source of those modified
  files and the build scripts (`bridge/build_suwayomi.cmd`, `bridge/build_suwayomi.sh`) are included
  in this repository. The prebuilt runtime JAR is distributed in the release archives (ZIP/TAR.GZ),
  not in the git repository.
- MPL-2.0 metinleri ve değiştirilmiş dosyaların kaynak kodu bu depodadır.

## Bundled Java runtimes

- **Windows x64:** BellSoft Liberica JRE 21.0.5+11-LTS (https://bell-sw.com/liberica-jdk/), bundled
  under `bridge/jre/`.
- **Linux x64:** the OpenJDK runtime (JAVA_VERSION 25.0.5.1) shipped with the official
  `Suwayomi-Server-v2.4.2373-linux-x64.tar.gz` distribution from
  https://github.com/Suwayomi/Suwayomi-Server/releases/tag/v2.4.2373, bundled under `bridge/jre/`.
- **License:** GPLv2 with Classpath Exception (GPL-2.0-with-classpath-exception). The runtimes are
  bundled so end users do not need to install Java. License notices are included in
  `bridge/jre/legal/`; source code is available from the respective vendors and the OpenJDK project.

## Rust crates

The executable is built from Rust crates listed with exact versions in `Cargo.lock`.
Direct dependencies (check the linked crates for their transitive dependencies):

| Crate | License |
|---|---|
| eframe / egui 0.29 | MIT OR Apache-2.0 |
| image 0.25 | MIT OR Apache-2.0 |
| regex 1 | MIT OR Apache-2.0 |
| zip 2 | MIT |
| ureq 2 | MIT OR Apache-2.0 |
| tar 0.4 | MIT OR Apache-2.0 |
| rar-reader 0.1 | BSD-2-Clause (port of libarchive RAR readers; see its NOTICE/LICENSE) |
| sevenz-rust2 0.28 | Apache-2.0 |
| serde_json 1 | MIT OR Apache-2.0 |
| flate2 1 | MIT OR Apache-2.0 |
| rhai 1 | MIT OR Apache-2.0 |
| url 2 | MIT OR Apache-2.0 |
| native-tls / schannel (via ureq, Windows) | MIT OR Apache-2.0 |
| rustls / webpki-roots (via ureq, Linux) | MIT OR Apache-2.0 |
| x11-dl / wayland-client / glutin (via eframe, Linux) | MIT |

## Android extensions

No third-party manga extension APKs/JARs are bundled in this repository or in the release archives.
Users choose and install their own extensions from repositories they configure at runtime.
Third-party extensions are not covered by this project's license.

## Language flags

The desktop interface uses a rasterized subset of [flag-icons 7.3.2](https://github.com/lipis/flag-icons).

The MIT License (MIT)

Copyright (c) 2013 Panayiotis Lipiridis

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
