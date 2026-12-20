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
  files and the build scripts (`bridge/build_suwayomi.cmd`) are included in this repository.
  The prebuilt runtime JAR is distributed in the release ZIP, not in the git repository.
- MPL-2.0 metinleri ve değiştirilmiş dosyaların kaynak kodu bu depodadır.

## BellSoft Liberica JRE 21.0.5+11-LTS

- **Vendor:** BellSoft (https://bell-sw.com/liberica-jdk/)
- **License:** GPLv2 with Classpath Exception (GPL-2.0-with-classpath-exception)
- The Windows release ZIP bundles a runtime under `bridge/jre/` so end users do not need to
  install Java. License notices are included in `bridge/jre/legal/`. Source code for the
  runtime is available from BellSoft/Liberica and the OpenJDK project.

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
| serde_json 1 | MIT OR Apache-2.0 |
| flate2 1 | MIT OR Apache-2.0 |
| rhai 1 | MIT OR Apache-2.0 |
| url 2 | MIT OR Apache-2.0 |
| native-tls / schannel (via ureq) | MIT OR Apache-2.0 |

## Android extensions

No third-party manga extension APKs/JARs are bundled in this repository or in the release ZIP.
Users choose and install their own extensions from repositories they configure at runtime.
Third-party extensions are not covered by this project's license.
