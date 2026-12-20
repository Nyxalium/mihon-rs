# mihon-rs v0.1.0 — Release Notes / Sürüm Notları

## English

### Highlights

- **Local library & reader:** folder and CBZ/ZIP manga, Mihon-style chapter recognition, LTR/RTL and
  continuous Webtoon modes, fit width/height, zoom, keyboard shortcuts and reading progress.
- **Android extensions on Windows:** built-in Suwayomi/AndroidCompat Java bridge and bundled JRE;
  install/update/remove extensions from Keiyoushi or compatible repositories.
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

1. Download `mihon-rs-windows-x64-0.1.0.zip` and extract the whole archive.
2. Run `run.cmd`. If SmartScreen appears, choose **More info → Run anyway** (the executable is
   currently unsigned).
3. Extensions start empty by default. Open **Browse → Extensions**, add a repository URL such as
   `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`, then install extensions.
4. Requirements: Windows 10/11 x64. Edge, Chrome or Brave is needed only for captcha solving.
   Java and Rust are not required for end users.

### Notes

- No third-party manga extensions or user data are included.
- Verify the ZIP with the attached `-SHA256SUMS.txt` file.
- See `README.en.md`, `KURULUM.md` and `THIRD_PARTY_NOTICES.md` for details and licenses.

## Türkçe

### Öne çıkanlar

- **Yerel kütüphane ve okuyucu:** klasör ve CBZ/ZIP bölümleri, Mihon tarzı bölüm tanıma, LTR/RTL ve
  kesintisiz Webtoon modları, genişliğe sığdırma, yakınlaştırma, klavye kısayolları ve okuma ilerlemesi.
- **Windows'ta Android eklentileri:** gömülü Suwayomi/AndroidCompat Java köprüsü ve paketli JRE;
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

1. `mihon-rs-windows-x64-0.1.0.zip` dosyasını indirip arşivin tamamını bir klasöre çıkarın.
2. `run.cmd` dosyasını çalıştırın. SmartScreen çıkarsa **Daha fazla bilgi → Yine de çalıştır** seçin
   (exe şu an imzasızdır).
3. Eklentiler varsayılan olarak boş gelir. **Göz At → Extensions** ekranından depo adresi ekleyin
   (örnek: `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`), ardından eklenti kurun.
4. Gereksinimler: Windows 10/11 x64. Captcha çözümü için Edge, Chrome veya Brave gerekir.
   Son kullanıcıların Java veya Rust kurması gerekmez.

### Notlar

- Üçüncü taraf manga eklentisi veya kullanıcı verisi pakete dâhil değildir.
- ZIP'i yanındaki `-SHA256SUMS.txt` dosyasıyla doğrulayabilirsiniz.
- Ayrıntılar ve lisanslar için `README.en.md`, `KURULUM.md`, `THIRD_PARTY_NOTICES.md` dosyalarına bakın.
