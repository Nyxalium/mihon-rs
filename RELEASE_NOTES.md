# mihon-rs v0.1.0 — Release Notes / Sürüm Notları

## English

### Highlights

- **Local library & reader:** folder and CBZ/ZIP manga, Mihon-style chapter recognition, LTR/RTL and
  continuous Webtoon modes, fit width/height, zoom, keyboard shortcuts and reading progress.
- **Android extensions on Windows and Linux:** built-in Suwayomi/AndroidCompat Java bridge and
  bundled JRE; install/update/remove extensions from Keiyoushi or compatible repositories.
- **Browse & catalog:** global source search, per-language filters, extension icons cached locally,
  cover thumbnails fetched with cookies/UA and fallback extraction for missing covers.
- **Cloudflare / POWBlock support:** managed challenges (including MangaDex cover verification) are
  solved in a hidden Edge/Chrome/Brave instance when installed.
- **Download manager:** batch download with confirmation, configurable concurrency, segmented HTTP
  Range downloads with resume, ordered CBZ output, cancel/delete and pending queue controls.
- **Updates tracking:** checks online library entries for new chapters, shows update badges on
  library cards and the navigation bar, and marks items as seen when opened.
- **Interface:** Turkish & English UI setting, dark/light theme, Material 3 styling with rounded
  shadowed covers, hero gradient on manga details, persistent preferences and responsive layouts.

### Installation

**Windows x64:**
1. Download `mihon-rs-windows-x64-0.1.0.zip` and extract the whole archive.
2. Run `run.cmd`. If SmartScreen appears, choose **More info → Run anyway** (the executable is
   currently unsigned).
3. Requirements: Windows 10/11 x64. Edge, Chrome or Brave is needed only for captcha solving.

**Linux x64:**
1. Download `mihon-rs-linux-x64-0.1.0.tar.gz` and extract it.
2. Run `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh`.
3. Requirements: a desktop Linux x64 distribution with OpenGL and X11/Wayland (Ubuntu 20.04+ /
   Debian 11+ or similar). Google Chrome, Chromium, Microsoft Edge or Brave is needed only for
   captcha solving.

**All platforms:** Java and Rust are not required for end users. Extensions start empty by default;
open **Browse → Extensions**, add a repository URL such as
`https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`, then install extensions.

### Notes

- No third-party manga extensions or user data are included.
- Verify the Windows ZIP / Linux archive with the attached `-SHA256SUMS.txt` files.
- See `README.en.md`, `KURULUM.en.md`, `KURULUM.md` and `THIRD_PARTY_NOTICES.md` for details and licenses.

## Türkçe

### Öne çıkanlar

- **Yerel kütüphane ve okuyucu:** klasör ve CBZ/ZIP bölümleri, Mihon tarzı bölüm tanıma, LTR/RTL ve
  kesintisiz Webtoon modları, genişliğe sığdırma, yakınlaştırma, klavye kısayolları ve okuma ilerlemesi.
- **Windows ve Linux'ta Android eklentileri:** gömülü Suwayomi/AndroidCompat Java köprüsü ve paketli JRE;
  Keiyoushi veya uyumlu depolardan eklenti kurma/güncelleme/kaldırma.
- **Göz At ve katalog:** tüm kaynaklarda arama, dil filtreleri, yerel önbellekli eklenti ikonları,
  çerez/UA ile kapak indirme ve eksik kapaklar için detay sayfası yedeği.
- **Cloudflare / POWBlock desteği:** yönetilen doğrulamalar (MangaDex kapak doğrulaması dâhil) kuruluysa
  gizli Edge/Chrome/Brave penceresinde çözülür.
- **İndirme yöneticisi:** onaylı toplu indirme, ayarlanabilir eşzamanlılık, kaldığı yerden devam eden
  parçalı HTTP Range indirme, sıralı CBZ çıktısı, iptal/silme ve kuyruk kontrolleri.
- **Güncelleme takibi:** çevrimiçi kütüphanedeki yeni bölümleri denetler, kart ve alt menüde rozet
  gösterir, manga açıldığında görüldü olarak işaretler.
- **Arayüz:** Türkçe/İngilizce dil ayarı, koyu/açık tema, yuvarlatılmış gölgeli kapaklar ve detayda
  renkli hero gradyanı, kalıcı tercihler ve duyarlı yerleşim.

### Kurulum

**Windows x64:**
1. `mihon-rs-windows-x64-0.1.0.zip` dosyasını indirip arşivin tamamını bir klasöre çıkarın.
2. `run.cmd` dosyasını çalıştırın. SmartScreen çıkarsa **Daha fazla bilgi → Yine de çalıştır** seçin
   (exe şu an imzasızdır).
3. Gereksinimler: Windows 10/11 x64. Captcha çözümü için Edge, Chrome veya Brave gerekir.

**Linux x64:**
1. `mihon-rs-linux-x64-0.1.0.tar.gz` dosyasını indirip çıkarın.
2. `chmod +x run.sh mihon-rs bridge/jre/bin/java && ./run.sh` komutunu çalıştırın.
3. Gereksinimler: OpenGL ve X11/Wayland destekli Linux x64 masaüstü (Ubuntu 20.04+ / Debian 11+ veya
   benzeri). Captcha çözümü için Google Chrome, Chromium, Microsoft Edge veya Brave gerekir.

**Tüm platformlar:** Son kullanıcıların Java veya Rust kurması gerekmez. Eklentiler varsayılan olarak
boş gelir; **Göz At → Extensions** ekranından bir depo adresi ekleyin (örnek:
`https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`), ardından eklenti kurun.

### Notlar

- Üçüncü taraf manga eklentisi veya kullanıcı verisi pakete dâhil değildir.
- Windows ZIP ve Linux arşivini yanındaki `-SHA256SUMS.txt` dosyalarıyla doğrulayabilirsiniz.
- Ayrıntılar ve lisanslar için `README.en.md`, `KURULUM.en.md`, `KURULUM.md` ve `THIRD_PARTY_NOTICES.md` dosyalarına bakın.
