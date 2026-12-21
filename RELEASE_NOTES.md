# mihon-rs v0.2.1 - Release Notes / Sürüm Notları

## English

### What's new in v0.2.1

- **Smoother large libraries and chapter lists:**
  - Manga details now borrow chapter data instead of cloning the whole chapter list on every redraw,
    and off-screen chapter rows skip text layout and painting. Scrolling and opening large chapter
    lists (e.g. a 1,000-chapter series) stays smooth.
  - The **Recently read** library sort scans reading history once and caches sort keys per title
    instead of rescanning history for every comparison. Libraries with thousands of history entries
    sort almost instantly.
- **Smarter cover loading:**
  - Only visible covers are requested and painted; the cover texture cache holds 32 entries
    (~10.5 MiB at 240×360) and never evicts a cover visible in the current frame, with at most 6
    concurrent requests per cover queue. Large grids use less memory and no longer reload the same
    covers repeatedly.
  - Covers are still extracted automatically from `cover.*`/`folder.*` or the first page for local
    manga, and cached thumbnails are reused for remote covers.
- **Faster, lighter page rendering:**
  - Page images are prepared on worker threads directly as egui `ColorImage`; RGB and grayscale
    pages take a direct fast path without an intermediate RGBA copy, and RGBA pages are cropped and
    flattened without extra allocations.
  - Search results, suggestions, global search and Java bridge replies are moved instead of cloned,
    reducing per-frame memory copies.
- **Local file fixes:**
  - Directory page names containing repeated dots (for example `page..01.png`) now open correctly;
    empty names, `.`, `..` and path separators are still rejected.
  - Exporting ZIP/CBZ/EPUB chapters reuses a single archive reader for all pages instead of reopening
    the archive for every page.
- Removed a duplicated line in the reader pagination code.

### Still included from v0.2.0

- Local manga: image folders, **CBZ/ZIP, CBR/RAR, CB7/7Z, CBT/TAR, EPUB** and single image files;
  add them from the Library toolbar with the built-in file/folder picker, drag and drop, command
  line, or the `library/` folder; local sources are remembered and covers are extracted automatically.
- Appearance: dark/light theme, six accent colors, **OLED black** mode, cover corner rounding and
  90%–130% interface scale.
- Android APK/JAR extensions via the embedded Suwayomi/AndroidCompat bridge and bundled JRE on both
  Windows and Linux; Cloudflare/Turnstile helpers use a hidden browser when available.

### Installation

**Windows x64**
1. Download `mihon-rs-windows-x64-0.2.1.zip` and extract the whole archive.
2. Run `run.cmd`. If SmartScreen appears, choose **More info → Run anyway** (unsigned build).
3. Requirements: Windows 10/11 x64. Edge, Chrome or Brave is needed only for captcha solving.

**Linux x64**
1. Download `mihon-rs-linux-x64-0.2.1.tar.gz` and extract it.
2. Run `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh`.
3. Requirements: desktop Linux x64 with OpenGL and X11/Wayland (Ubuntu 20.04+ / Debian 11+ or similar).
   Chrome, Chromium, Edge or Brave is needed only for captcha solving.

**All platforms:** Extensions start empty. Open **Browse → Extensions**, add a repository URL such as
`https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`, then install extensions.

### Notes

- 63 automated tests pass in release mode.
- No third-party manga extensions or user data are included.
- Verify the Windows ZIP and Linux archive with the attached `-SHA256SUMS.txt` files.
- See `README.md`, `KURULUM.en.md`, `KURULUM.md` and `THIRD_PARTY_NOTICES.md` for details and licenses.

## Türkçe

### v0.2.1'de yenilikler

- **Büyük kütüphaneler ve bölüm listeleri daha akıcı:**
  - Manga detay ekranı bölüm listesini her yeniden çizimde kopyalamak yerine ödünç alıyor; ekran
    dışındaki bölüm satırlarında yazı ölçümü ve çizimi atlanıyor. Binlerce bölümlük serilerde kaydırma
    ve bölüm açma takılmıyor.
  - **Son okunan** kütüphane sıralaması geçmişi tek seferde tarayıp her başlık için sıralama anahtarını
    önbelleğe alıyor; binlerce geçmiş kaydı olan kütüphanelerde sıralama neredeyse anlık.
- **Daha akıllı kapak yükleme:**
  - Yalnızca ekranda görünen kapaklar istenip çiziliyor; kapak önbelleği 32 doku (~10,5 MiB, 240×360)
    tutuyor, o karede görünen kapakları asla tahliye etmiyor ve her kapak kuyruğunda en fazla 6 eşzamanlı
    istek bulunuyor. Büyük ızgaralarda bellek kullanımı azalıyor, aynı kapaklar tekrar tekrar yüklenmiyor.
  - Yerel mangalarda kapaklar hâlâ `cover.*`/`folder.*` dosyasından ya da ilk sayfadan otomatik
    çıkarılıyor; uzak kapaklarda önbellekteki küçük resimler kullanılıyor.
- **Daha hızlı ve hafif sayfa çizimi:**
  - Sayfa görüntüleri arka plan iş parçacıklarında doğrudan egui `ColorImage` olarak hazırlanıyor;
    RGB ve gri tonlu sayfalar ara RGBA kopyası olmadan doğrudan yola giriyor, RGBA sayfalar ekstra
    ayırma yapılmadan kırpılıp beyaz zemine düzleştiriliyor.
  - Arama sonuçları, öneriler, genel arama ve Java köprüsü yanıtları kopyalanmak yerine taşınıyor;
    kare başına bellek kopyaları azalıyor.
- **Yerel dosya düzeltmeleri:**
  - İçinde birden fazla nokta bulunan klasör sayfa adları (örnek: `page..01.png`) artık doğru açılıyor;
    boş ad, `.`, `..` ve yol ayırıcıları yine reddediliyor.
  - ZIP/CBZ/EPUB bölümlerini dışa aktarma tüm sayfalar için tek arşiv okuyucusu kullanıyor; arşiv her
    sayfada yeniden açılmıyor.
- Okuyucu sayfalama kodundaki yinelenen bir satır temizlendi.

### v0.2.0'dan gelen özellikler

- Yerel manga: resim klasörleri, **CBZ/ZIP, CBR/RAR, CB7/7Z, CBT/TAR, EPUB** ve tek resim dosyaları;
  Kütüphane araç çubuğundaki dosya/klasör seçici, sürükle-bırak, komut satırı veya `library/` klasörü
  ile eklenebilir; eklenen kaynaklar hatırlanır ve kapaklar otomatik çıkarılır.
- Görünüm: koyu/açık tema, altı vurgu rengi, **OLED siyah** modu, kapak köşe yuvarlaklığı ve %90–130
  arayüz ölçeği.
- Windows ve Linux'ta gömülü Suwayomi/AndroidCompat köprüsü ve paketli JRE ile Android APK/JAR
  eklentileri; Cloudflare/Turnstile yardımcıları uygun tarayıcı varsa gizli pencerede çalışır.

### Kurulum

**Windows x64**
1. `mihon-rs-windows-x64-0.2.1.zip` dosyasını indirip arşivin tamamını bir klasöre çıkarın.
2. `run.cmd` dosyasını çalıştırın. SmartScreen çıkarsa **Daha fazla bilgi → Yine de çalıştır** seçin.
3. Gereksinim: Windows 10/11 x64. Edge, Chrome veya Brave yalnızca captcha çözümü için gerekir.

**Linux x64**
1. `mihon-rs-linux-x64-0.2.1.tar.gz` dosyasını indirip çıkarın.
2. `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh` komutunu çalıştırın.
3. Gereksinim: OpenGL ve X11/Wayland destekli Linux x64 masaüstü (Ubuntu 20.04+ / Debian 11+ veya
   benzeri). Chrome, Chromium, Edge veya Brave yalnızca captcha çözümü için gerekir.

**Tüm platformlar:** Uzantılar boş başlar. **Göz At → Extensions** ekranından bir depo adresi ekleyin
(örnek: `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`), ardından eklenti kurun.

### Notlar

- Release modunda 63 otomatik test geçmektedir.
- Üçüncü taraf manga eklentisi veya kullanıcı verisi pakete dâhil değildir.
- Windows ZIP ve Linux arşivini yanındaki `-SHA256SUMS.txt` dosyalarıyla doğrulayabilirsiniz.
- Ayrıntılar ve lisanslar için `README.md`, `KURULUM.en.md`, `KURULUM.md` ve `THIRD_PARTY_NOTICES.md`.
