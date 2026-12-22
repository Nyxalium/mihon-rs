# mihon-rs v0.3.0 - Release Notes / Sürüm Notları

## English

### What's new in v0.3.0

- **Optional Desktop layout:** choose **Settings → Appearance → Layout → Desktop** to use the new
  desktop interface alongside the default Classic layout. It adds sidebar navigation, responsive
  library and source grids, a resume carousel, grouped history (by title or local date), separate
  extension views with package filtering, a dedicated reader header/tools bar and its own settings
  pages (Appearance, Languages, Downloads, Shortcuts, Files). Every existing feature remains
  available in Classic.
- **Reading languages:** choose the languages used by the sidebar, search and extension catalog in
  **Settings → Languages**; the selection is remembered across restarts.
- **Custom download folder:** change where downloaded chapters are stored in
  **Settings → Downloads** (native folder picker). Moving downloads asks for confirmation, verifies
  every copied chapter before deleting the originals, refuses conflicting or unsafe destinations,
  and supports rescanning and restoring the default folder. Downloads and folder moves are blocked
  while downloads or translations are running.
- **History and download cleanup:** clear one chapter's progress, clear all history, or **Forget
  series** to remove its history, library record, downloaded chapters and saved translations.
  Deleting one, a series' or all downloads also removes their saved translation caches.
- **Catalog fixes:** installs the catalog entry selected after duplicate filtering, reuses
  Popular/Latest requests, loads repository indexes on demand and exits a source view cleanly when
  its extension is removed.
- **Branding and flags:** new reading-cat app icon/logo and language flags in the Desktop layout.
- **In-app translation for downloaded chapters (Windows only):**
  - New embedded `comic-translate-core` crate brings on-device text/bubble detection
    (RT-DETR-v2), OCR (PP-OCRv5/v6), AOT-GAN inpainting and outlined text rendering directly
    into mihon-rs. No separate translation app or Tauri shell is needed.
  - Models are bundled in the Windows ZIP (`models/` + `DirectML.dll`, `dxcompiler.dll`,
    `dxil.dll`, `webgpu_dawn.dll`). Detection runs on CPU (the int8 detector falls back from
    DirectML), OCR and inpainting use DirectML GPU when available; no model is loaded until the
    first translation, keeping idle memory unchanged.
  - **Translation only for downloaded chapters:** CBZ chapters in the active downloads folder
    (default `%LOCALAPPDATA%\mihon-rs\downloads`, customizable in Settings → Downloads). Online
    pages, non-downloaded chapters and local-library folders are intentionally excluded.
  - **Reader translation:** `Translate / Translation On` button in the reader header for both
    Classic and Desktop layouts, in paged modes (LTR/RTL) and **Webtoon** mode. Webtoon prefetches
    nearby pages, shows a `Translating…` status pill and swaps each page when ready.
  - **Chapter-list batch translation:** circular progress/translate button on downloaded chapter
    rows next to the download checkmark in both layouts. Starts translating the whole chapter in
    the background without opening the reader; the ring shows the percentage and the subtitle shows
    `translated / total` and remaining pages. Reader headers also show a progress chip with
    `translated / total`, remaining count and percentage.
  - **Cancel & delete:** press the ring while translating (chapter list) or the **Cancel** chip in
    the reader to stop immediately; in-flight pages are not saved. Trash icon in downloaded
    chapter rows and in the reader header deletes saved translations after confirmation and
    resets progress.
  - **Saved translated version:** completed pages are stored as JPEG under
    `%LOCALAPPDATA%\mihon-rs\translations\v1\<source>-<target>\<downloads-folder-id>\<manga>\<chapter>\`.
    Caches are scoped per downloads folder so equally named chapters in different folders never
    collide; moving the downloads folder carries existing translations along, and changing the
    source/target language cancels in-flight jobs for the old pair. Reopening a chapter or
    restarting the app automatically enables translation and loads saved pages from cache without
    loading the models. No-text pages are also completed and saved.
  - **Speed:** two parallel translation workers, 2-page read-ahead in paged reading, and parallel
    batch pages after the first page. Choose source and target languages in
    **Settings → Translation** or **Settings → Languages → Translation** (default Japanese →
    Turkish); translation text uses Google Translate, so an internet connection is required.
- **Page jump / page picker (all platforms):** the reader page counter (`3 / 228`) is clickable in
  both Classic (top bar) and Desktop (page chip) layouts and opens a page picker with slider,
  page-number field, First/Last and Go buttons. Works in paged and Webtoon modes; Webtoon loads
  missing pages up to the target and scrolls there.
- **Direct exe launch:** double-clicking `mihon-rs.exe` now resolves the repo-root `library/`
  folder automatically instead of failing when started from `target\release`.
- Linux builds include the Desktop layout, reading languages, custom download folder, cleanup and
  page-jump improvements; translation is Windows-only.
- Turkish and English settings/UI strings for all new features.

### Installation

**Windows x64**
1. Download `mihon-rs-windows-x64-0.3.0.zip` and extract the whole archive (keep
   `mihon-rs.exe`, `run.cmd`, `bridge/`, `models/`, the DLLs and `library/` together).
2. Run `run.cmd` (or `mihon-rs.exe`). If SmartScreen warns, choose **More info → Run anyway**.
3. Requirements: Windows 10/11 x64. Edge, Chrome or Brave is needed only for captcha solving.

**Linux x64**
1. Download `mihon-rs-linux-x64-0.3.0.tar.gz` and extract it.
2. Run `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh`.
3. Requirements: desktop Linux x64 with OpenGL and X11/Wayland. Translation is not included on Linux.

### Notes

- `cargo test`: 98 automated tests pass (including Windows translation/cache tests).
- Verify the Windows ZIP and Linux archive with the attached `-SHA256SUMS.txt` files.
- No third-party manga extensions or user data are included.
- See `README.md`, `KURULUM.en.md`, `KURULUM.md`, `THIRD_PARTY_NOTICES.md` for details and licenses.

## Türkçe

### v0.3.0'da yenilikler

- **İsteğe bağlı Masaüstü düzeni:** yeni masaüstü arayüzü için **Ayarlar → Görünüm → Düzen →
  Masaüstü** seçeneğini kullanın; varsayılan Klasik düzen korunur. Kenar çubuğu gezinmesi, uyumlu
  kitaplık ve kaynak ızgaraları, okumaya devam et karuseli, gruplanmış geçmiş (başlık veya yerel
  tarihe göre), paket filtreli ayrı uzantı görünümleri, kendine ait okuyucu üst çubuğu/araç çubuğu
  ve ayar sayfaları (Görünüm, Diller, İndirilenler, Kısayollar, Dosyalar) ekler. Mevcut tüm
  özellikler Klasik düzende de kullanılabilir.
- **Okuma dilleri:** kenar çubuğu, arama ve uzantı kataloğunda kullanılacak dilleri
  **Ayarlar → Diller** bölümünden seçin; seçim yeniden başlatmalarda korunur.
- **Özel indirme klasörü:** indirilen bölümlerin saklanacağı klasörü **Ayarlar → İndirilenler**
  bölümünden değiştirin (işletim sisteminin klasör seçicisi). Taşıma işlemi onay ister, asıl
  dosyaları silmeden önce her kopyalanan bölümü doğrular, çakışan veya güvenli olmayan hedefleri
  reddeder; yeniden tarama ve varsayılan klasöre dönme desteklenir. İndirme veya çeviri sürerken
  indirme ve klasör değiştirme işlemleri engellenir.
- **Geçmiş ve indirme temizliği:** tek bölümün ilerlemesini temizleyin, tüm geçmişi silin veya
  **Seriyi unut** ile geçmişini, kütüphane kaydını, indirilen bölümlerini ve kayıtlı çevirilerini
  kaldırın. Tek, seri veya tüm indirilenleri silmek de kayıtlı çeviri önbelleklerini siler.
- **Katalog düzeltmeleri:** yinelenen paket filtresinden sonra seçilen katalog girdisini kurar,
  Popüler/Son çıkanlar isteklerini yeniden kullanır, depo dizinlerini isteğe bağlı yükler ve
  uzantı kaldırıldığında kaynak görünümünden temiz biçimde çıkar.
- **Marka ve bayraklar:** yeni okuyan kedi uygulama simgesi/logosu ve Masaüstü düzeninde dil
  bayrakları.
- **İndirilmiş bölümler için uygulama içi çeviri (yalnızca Windows):**
  - Gömülü `comic-translate-core` crate'i cihaz üzerinde metin/balon tespiti (RT-DETR-v2), OCR
    (PP-OCRv5/v6), AOT-GAN inpainting ve konturlu metin çizimini doğrudan mihon-rs içine getirir.
    Ayrı çeviri uygulaması veya Tauri kabuğu gerekmez.
  - Modeller Windows ZIP'ine paketlenir (`models/` + `DirectML.dll`, `dxcompiler.dll`,
    `dxil.dll`, `webgpu_dawn.dll`). Tespit CPU'da çalışır (int8 dedektör DirectML'den CPU'ya düşer),
    OCR ve inpainting uygun olduğunda DirectML GPU kullanır; ilk çeviriye kadar model yüklenmez,
    boştaki bellek kullanımı değişmez.
  - **Çeviri yalnızca indirilmiş bölümlerde:** etkin indirme klasöründeki CBZ bölümleri
    (varsayılan `%LOCALAPPDATA%\mihon-rs\downloads`, **Ayarlar → İndirilenler** bölümünden
    değiştirilebilir). Çevrimiçi sayfalar, indirilmemiş bölümler ve yerel kütüphane klasörleri
    kapsam dışıdır.
  - **Okuyucuda çeviri:** hem Klasik hem Masaüstü düzeninde okuyucu üst çubuğunda
    `Çevir / Çeviri Açık` düğmesi; sayfa modları (Sol→Sağ / Sağ→Sol) ve **Webtoon** modu desteklenir.
    Webtoon yakındaki sayfaları önceden çevirir, `Çevriliyor…` balonu gösterir ve hazır olan sayfayı
    orijinalin yerine koyar.
  - **Bölüm listesinden toplu çeviri:** her iki düzende de indirilmiş bölüm satırlarında indirme onay
    işaretinin yanındaki dairesel ilerleme/çeviri düğmesi. Okuyucuyu açmadan tüm bölümü arka planda
    çevirir; halka yüzdeyi, alt yazı `çevrilen / toplam` ve kalan sayfa sayısını gösterir. Okuyucu üst
    çubuklarında da ilerleme rozeti (`çevrilen / toplam`, kalan, yüzde) bulunur.
  - **İptal ve silme:** bölüm listesinde çalışırken halkaya veya okuyucuda **İptal** düğmesine
    basmak çeviriyi hemen durdurur; işlenmekte olan sayfalar kaydedilmez. Bölüm satırındaki ve
    okuyucu üst çubuğundaki çöp kutusu simgesi onaydan sonra kayıtlı çevirileri siler ve ilerlemeyi
    sıfırlar.
  - **Kaydedilmiş çevrilmiş sürüm:** tamamlanan sayfalar
    `%LOCALAPPDATA%\mihon-rs\translations\v1\<kaynak>-<hedef>\<indirme-klasörü-kimliği>\<manga>\<bölüm>\`
    altında JPEG olarak saklanır. Önbellek indirme klasörüne göre ayrılır; farklı klasörlerdeki aynı
    adlı manga/bölümler çakışmaz. İndirme klasörü taşındığında kayıtlı çeviriler birlikte taşınır;
    kaynak/hedef dil değiştirildiğinde eski dil çiftinin süren işleri iptal edilir. Bölümü veya
    uygulamayı yeniden açtığınızda çeviri otomatik açılır ve kayıtlı sayfalar model yüklemeden
    önbellekten gelir. Metinsiz sayfalar da tamamlanmış sayılır ve kaydedilir.
  - **Hız:** iki paralel çeviri işçisi, sayfa modunda 2 sayfa ön-okuma ve ilk sayfadan sonra paralel
    toplu çeviri. Kaynak/hedef dil **Ayarlar → Çeviri** veya **Ayarlar → Diller → Çeviri**
    bölümünden seçilir (varsayılan Japonca → Türkçe); metin çevirisi Google Translate kullanır,
    internet gerekir.
- **Sayfaya atlama / sayfa seçici (tüm platformlar):** okuyucu sayfa sayacı (`3 / 228`) hem Klasik
  (üst çubuk) hem Masaüstü (sayfa rozeti) düzeninde tıklanabilir; kaydırıcı, sayfa numarası kutusu,
  İlk/Son ve Git düğmeleriyle sayfa seçilir. Sayfa ve Webtoon modlarında çalışır; Webtoon hedefe
  kadarki eksik sayfaları yükleyip görünümü oraya kaydırır.
- **Doğrudan exe başlatma:** `mihon-rs.exe` çift tıklandığında artık `target\release` içinden
  çalışsa bile kök klasördeki `library/` klasörünü otomatik bulur.
- Linux sürümü Masaüstü düzenini, okuma dillerini, özel indirme klasörünü, temizlik ve sayfaya
  atlama iyileştirmelerini içerir; çeviri yalnızca Windows'tadır.
- Tüm yeni özellikler için Türkçe/İngilizce ayar ve arayüz metinleri eklendi.

### Kurulum

**Windows x64**
1. `mihon-rs-windows-x64-0.3.0.zip` dosyasını indirip **tamamen** çıkarın (`mihon-rs.exe`,
   `run.cmd`, `bridge/`, `models/`, DLL'ler ve `library/` birlikte kalsın).
2. `run.cmd` (veya `mihon-rs.exe`) çalıştırın. SmartScreen uyarısında **Daha fazla bilgi → Yine de çalıştır** seçin.
3. Gereksinim: Windows 10/11 x64. Edge, Chrome veya Brave yalnızca captcha çözümü için gerekir.

**Linux x64**
1. `mihon-rs-linux-x64-0.3.0.tar.gz` dosyasını indirip çıkarın.
2. `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh` çalıştırın.
3. Gereksinim: OpenGL ve X11/Wayland destekli Linux x64 masaüstü. Linux'ta çeviri bulunmaz.

### Notlar

- `cargo test`: 98 otomatik test geçiyor (Windows çeviri/önbellek testleri dahil).
- Windows ZIP ve Linux arşivini yanındaki `-SHA256SUMS.txt` dosyalarıyla doğrulayabilirsiniz.
- Üçüncü taraf manga eklentisi veya kullanıcı verisi paketlenmez.
- Ayrıntılar ve lisanslar: `README.md`, `KURULUM.md`, `KURULUM.en.md`, `THIRD_PARTY_NOTICES.md`.
