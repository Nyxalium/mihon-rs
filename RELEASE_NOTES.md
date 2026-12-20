# mihon-rs v0.2.0 - Release Notes / Sürüm Notları

## English

### Highlights

- **Local manga, CBZ and more formats:** read local folders of images, **CBZ/ZIP, CBR/RAR, CB7/7Z,
  CBT/TAR, EPUB** and single image files (JPG/JPEG, PNG, WebP, GIF, BMP, TIFF, ICO, TGA, QOI, PNM).
  A CBZ/CBR/CB7/CBT/EPUB file can be opened directly as a standalone manga or used as a chapter in a
  manga folder.
- **Add local manga from the UI:** the Library toolbar has **Add local file (+)** and **Add folder**
  buttons with a built-in file/folder picker (Home, Desktop, Documents, Downloads, Library shortcuts,
  Windows drives / Linux roots, editable path bar). You can also **drag and drop** files/folders onto
  the window, pass paths on the command line, or put them in `library/`. Added sources are remembered
  and managed in **Settings → Library → Added local sources**.
- **Automatic local covers:** covers are extracted from `cover.*`/`folder.*` files or from the first
  page of CBZ/CBR/CB7/CBT/EPUB archives and image folders, with generated fallback covers.
- **Improved Appearance settings:** accent colors (**Blue, Purple, Green, Orange, Pink, Teal**),
  **OLED black** mode for dark theme, **cover corner rounding** (Sharp, Standard, Rounded), and
  **interface scale** (90%–130%), plus **Reset appearance defaults**. All options persist in
  `settings.tsv` and apply on both Windows and Linux.
- **Windows and Linux x64 releases** with the same features and bundled runtimes (no Java/Rust needed).

### Other improvements

- Built-in chapter recognition now also handles image-only folders as a single chapter and standalone
  archive/image files as one-chapter manga.
- Local file picker defaults, keyboard support (Enter in path bar, Esc to close) and clear inline errors.
- Library details and removal dialog wording updated for files and folders.

### Installation

**Windows x64**
1. Download `mihon-rs-windows-x64-0.2.0.zip` and extract the whole archive.
2. Run `run.cmd`. If SmartScreen appears, choose **More info → Run anyway** (unsigned build).
3. Requirements: Windows 10/11 x64. Edge, Chrome or Brave is needed only for captcha solving.

**Linux x64**
1. Download `mihon-rs-linux-x64-0.2.0.tar.gz` and extract it.
2. Run `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh`.
3. Requirements: desktop Linux x64 with OpenGL and X11/Wayland (Ubuntu 20.04+ / Debian 11+ or similar).
   Chrome, Chromium, Edge or Brave is needed only for captcha solving.

**All platforms:** Extensions start empty. Open **Browse → Extensions**, add a repository URL such as
`https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`, then install extensions.

### Notes

- No third-party manga extensions or user data are included.
- Verify the Windows ZIP and Linux archive with the attached `-SHA256SUMS.txt` files.
- See `README.md`, `KURULUM.en.md`, `KURULUM.md` and `THIRD_PARTY_NOTICES.md` for details and licenses.

## Türkçe

### Öne çıkanlar

- **Yerel manga, CBZ ve daha fazla biçim:** resim klasörleri, **CBZ/ZIP, CBR/RAR, CB7/7Z, CBT/TAR,
  EPUB** ve tek resim dosyaları (JPG/JPEG, PNG, WebP, GIF, BMP, TIFF, ICO, TGA, QOI, PNM) okunabilir.
  CBZ/CBR/CB7/CBT/EPUB dosyası tek başına manga olarak açılabilir veya manga klasöründe bölüm olarak kullanılabilir.
- **Arayüzden yerel manga ekleme:** Kütüphane araç çubuğunda **Yerel dosya ekle (+)** ve **Klasör ekle**
  düğmeleri ve yerleşik dosya/klasör seçici var (Ana dizin, Masaüstü, Belgeler, İndirilenler, Kitaplık
  kısayolları, Windows sürücüleri / Linux kök dizinleri, düzenlenebilir yol çubuğu). Ayrıca dosya/klasörleri
  pencereye **sürükleyip bırakabilir**, komut satırından yol verebilir veya `library/` klasörüne
  koyabilirsiniz. Eklenen kaynaklar hatırlanır ve **Ayarlar → Kitaplık → Eklenen yerel kaynaklar**
  bölümünden yönetilir.
- **Otomatik yerel kapaklar:** kapaklar `cover.*`/`folder.*` dosyalarından ya da CBZ/CBR/CB7/CBT/EPUB
  arşivlerinin ve resim klasörlerinin ilk sayfasından çıkarılır; bulunamazsa üretilen kapak kullanılır.
- **Geliştirilmiş Görünüm ayarları:** vurgu renkleri (**Mavi, Mor, Yeşil, Turuncu, Pembe, Turkuaz**),
  koyu tema için **OLED siyah** modu, **kapak köşe yuvarlaklığı** (Keskin, Standart, Yuvarlak) ve
  **arayüz ölçeği** (%90–130) ile **Görünüm varsayılanlarına dön**. Tüm seçenekler `settings.tsv`
  dosyasında saklanır ve Windows ile Linux'ta aynı şekilde çalışır.
- **Windows ve Linux x64 sürümleri** aynı özellikler ve paketlenmiş çalışma zamanlarıyla yayınlandı
  (Java/Rust kurulumu gerekmez).

### Diğer iyileştirmeler

- Yerleşik bölüm tanıma artık yalnızca resim içeren klasörleri tek bölüm ve tek başına arşiv/resim
  dosyalarını tek bölümlü manga olarak da işler.
- Yerel dosya seçici başlangıç konumları, klavye desteği (yol çubuğunda Enter, kapatmak için Esc) ve
  anlaşılır satır içi hata mesajları.
- Dosya ve klasörler için kitaplık detay ve kaldırma metinleri güncellendi.

### Kurulum

**Windows x64**
1. `mihon-rs-windows-x64-0.2.0.zip` dosyasını indirip arşivin tamamını bir klasöre çıkarın.
2. `run.cmd` dosyasını çalıştırın. SmartScreen çıkarsa **Daha fazla bilgi → Yine de çalıştır** seçin.
3. Gereksinim: Windows 10/11 x64. Edge, Chrome veya Brave yalnızca captcha çözümü için gerekir.

**Linux x64**
1. `mihon-rs-linux-x64-0.2.0.tar.gz` dosyasını indirip çıkarın.
2. `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh` komutunu çalıştırın.
3. Gereksinim: OpenGL ve X11/Wayland destekli Linux x64 masaüstü (Ubuntu 20.04+ / Debian 11+ veya
   benzeri). Chrome, Chromium, Edge veya Brave yalnızca captcha çözümü için gerekir.

**Tüm platformlar:** Uzantılar boş başlar. **Göz At → Extensions** ekranından bir depo adresi ekleyin
(örnek: `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`), ardından eklenti kurun.

### Notlar

- Üçüncü taraf manga eklentisi veya kullanıcı verisi pakete dâhil değildir.
- Windows ZIP ve Linux arşivini yanındaki `-SHA256SUMS.txt` dosyalarıyla doğrulayabilirsiniz.
- Ayrıntılar ve lisanslar için `README.md`, `KURULUM.en.md`, `KURULUM.md` ve `THIRD_PARTY_NOTICES.md`.
