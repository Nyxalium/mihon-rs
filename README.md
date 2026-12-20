# mihon-rs

## English

**mihon-rs** is a native Windows desktop port of Mihon's local library, chapter recognition, reader
and Android extension workflow, built with Rust and egui.

### Download & run

1. Download the latest Windows x64 release: [Releases](https://github.com/vvuqar2003-source/mihon-rs/releases).
2. Extract the **whole** ZIP (`mihon-rs.exe`, `run.cmd`, `bridge/`, `library/` must stay together).
3. Run `run.cmd`. If SmartScreen warns, choose **More info → Run anyway** (the executable is unsigned).
4. Requirements: Windows 10/11 x64. Java and Rust are not required. For Cloudflare/Turnstile-protected
   sources, Microsoft Edge, Google Chrome or Brave must be installed (used invisibly when needed).

### First start

- The app opens with an **empty library** and **empty extension catalog**; no third-party extensions are bundled.
- To add extensions: **Browse → Extensions** (top-right icon) → paste a repository URL and click
  **Add repository**. Example Keiyoushi URL:
  `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`
- Local manga: pass a folder to `mihon-rs.exe "D:\Manga"`, or put manga folders/CBZ files in `library/`.
- User data is stored in `%LOCALAPPDATA%\mihon-rs` (settings, progress, downloads, icons, covers).

### Features

- Local folders + CBZ/ZIP chapters with Mihon-style chapter recognition.
- Android APK/JAR extensions via embedded Suwayomi/AndroidCompat bridge and bundled JRE.
- Browse/search across sources, catalog install/update/remove, cached extension icons and cover fallbacks.
- LTR, RTL and continuous Webtoon reader; zoom, fit width, keyboard shortcuts, reading progress.
- Online update tracking with badges, parallel chapter downloads with segmented HTTP Range resume.
- Turkish/English UI, dark/light themes, persistent reader/download/sort settings.

### Build from source

Requires Windows x64, Rust (`rustup`), and the `bridge/` runtime (JRE, `Suwayomi-Server` JAR, compiled
bridge classes; included in the release ZIP, excluded from Git).

```powershell
cargo build --release
.\test.cmd
.\package_release.ps1 -Version 0.1.0   # creates dist/ ZIP + SHA-256
```

More details: [README.en.md](README.en.md) • [KURULUM.md](KURULUM.md) • [PAYLASIM.md](PAYLASIM.md) •
[RELEASE_NOTES.md](RELEASE_NOTES.md) • [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

### License

Project code: **Apache License 2.0** ([LICENSE](LICENSE)). Third-party components:
Mihon/Tachiyomi (Apache-2.0), Suwayomi-Server/AndroidCompat (MPL-2.0), BellSoft Liberica JRE
(GPLv2 with Classpath Exception) and Rust crates. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

## Türkçe

**mihon-rs**, Mihon'un yerel kütüphane, bölüm tanıma, okuyucu ve Android eklenti altyapısının Rust ve
egui ile yazılmış Windows masaüstü portudur.

### İndirme ve çalıştırma

1. Güncel Windows x64 sürümünü indir: [Releases](https://github.com/vvuqar2003-source/mihon-rs/releases).
2. ZIP'i **tamamen** bir klasöre çıkar (`mihon-rs.exe`, `run.cmd`, `bridge/`, `library/` birlikte kalsın).
3. `run.cmd` dosyasını çalıştır. SmartScreen uyarısında **Daha fazla bilgi → Yine de çalıştır** seç.
4. Gereksinim: Windows 10/11 x64. Java ve Rust gerekmez. Cloudflare/Turnstile doğrulamalı kaynaklar için
   Edge, Chrome veya Brave kurulu olmalıdır (gerektiğinde görünmez açılır).

### İlk açılış

- Uygulama **boş kütüphane** ve **boş uzantı kataloğuyla** açılır; üçüncü taraf eklenti paketlenmez.
- Eklenti eklemek için: **Göz At → Extensions** (sağ üst simge) → depo adresini yazıp **Add repository**
  düğmesine bas. Örnek Keiyoushi adresi:
  `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`
- Yerel manga için `mihon-rs.exe "D:\Manga"` kullan veya manga klasörlerini/CBZ dosyalarını `library/` içine koy.
- Kullanıcı verileri `%LOCALAPPDATA%\mihon-rs` altında tutulur (ayarlar, ilerleme, indirilenler, ikonlar, kapaklar).

### Özellikler

- Klasör ve CBZ/ZIP bölümleri, Mihon tarzı bölüm tanıma.
- Gömülü Suwayomi/AndroidCompat köprüsü ve JRE ile Android APK/JAR eklentileri.
- Kaynaklarda arama, katalogdan kurulum/güncelleme/kaldırma, önbellekli eklenti ikonları ve kapak yedekleri.
- LTR, RTL ve kesintisiz Webtoon okuyucu; yakınlaştırma, genişliğe sığdırma, klavye kısayolları, okuma ilerlemesi.
- Güncelleme takibi ve rozetler, paralel bölüm indirme, parçalı HTTP Range ile kaldığı yerden devam.
- Türkçe/İngilizce arayüz, koyu/açık tema, kalıcı okuyucu/indirme/sıralama ayarları.

### Kaynaktan derleme

Windows x64, Rust (`rustup`) ve `bridge/` çalışma zamanı gerekir (JRE, `Suwayomi-Server` JAR'ı, derlenmiş
köprü sınıfları; Release ZIP'inde gelir, Git deposunda yer almaz).

```powershell
cargo build --release
.\test.cmd
.\package_release.ps1 -Version 0.1.0   # dist/ altında ZIP + SHA-256 üretir
```

Ayrıntılar: [README.en.md](README.en.md) • [KURULUM.md](KURULUM.md) • [PAYLASIM.md](PAYLASIM.md) •
[RELEASE_NOTES.md](RELEASE_NOTES.md) • [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

### Lisans

Proje kodu: **Apache License 2.0** ([LICENSE](LICENSE)). Üçüncü taraf bileşenler:
Mihon/Tachiyomi (Apache-2.0), Suwayomi-Server/AndroidCompat (MPL-2.0), BellSoft Liberica JRE
(GPLv2 + Classpath Exception) ve Rust crate'leri. Ayrıntılar: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
