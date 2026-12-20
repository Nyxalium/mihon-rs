# mihon-rs

Mihon (Android manga okuyucu, Kotlin) kaynak kodunun PC'ye Rust ile taşınan ilk çalışan dilimi.
Orijinal kaynak `../mihon-main/` altında olduğu gibi duruyor; burası ondan bağımsız yeni bir crate.

Masaüstü uygulaması **yerel bir pencerede** açılır (egui/eframe + OpenGL); arayüz bir tarayıcı değildir. Android eklentileri
gömülü JVM worker'ında (Suwayomi-Server + AndroidCompat), etkileşimli Cloudflare Turnstile captcha'ları ise yalnızca gerektiğinde
arka planda açılan görünmez yardımcı Chromium tarayıcıda (Edge/Chrome/Brave) çözülür; kullanıcı yine tek bir mihon-rs penceresi görür.

## Mihon arayüzü ve captcha (19 Ara 2026)

- **Tasarım:** Mihon'un Material 3 / Material You görünümü (`TachiyomiColorScheme` koyu + açık renk şemaları, Segoe UI, elle çizilmiş
  Material ikonları, M3 butonlar, çipler, switch'ler, arama alanları, badge'ler). Kaynak: `src/ui_theme.rs`.
- **Ekranlar:** Alt navigasyon çubuğu (Kütüphane, Güncellemeler, Geçmiş, Göz At, Daha Fazla); Kütüphane'de kapak ızgarası, arama,
  sıralama (Alfabetik / Bölüm sayısı / Son okunan); Mihon tarzı manga detayı (kapak, etiketler, "Okumaya başla/devam et", "Baştan başla",
  bölüm listesi); tam ekran okuyucu (üst/alt çubuklar, sayfa sayacı, bölüm geçişi, F sığdırma, kenar tıklamaları ve tuşlar); Geçmiş;
  Güncellemeler; Göz At (kaynak listesi → kaynakta arama → kapaklı sonuç ızgarası → online manga detayı); Daha Fazla (iki panelli
  Uzantılar yönetimi, Ayarlar — koyu/açık tema, NSFW, kitaplık — ve Hakkında).
- **Captcha:** Gölge Bahçesi gibi Turnstile isteyen eklentilerde `keiyoushi.c.a` overlay'i, TachiyomiX'in captcha HTML'ini aynı origin'de
  (`robots.txt`) çalışan görünmez bir yardımcı tarayıcıda açar (CDP: `Page.captureScreenshot`, `Input.dispatchMouseEvent`, durum takibi).
  Token, CEF sayfasındaki `turnstileBridge` üzerinden TachiyomiX'e iletilir; sonuç `/chapters/challenge` → `/manifest` → sayfa listesi olur.
  Rust tarafındaki egui katmanı (`src/captcha.rs`) doğrulama sırasında mihon-rs penceresinin içinde görünür; İptal/Esc akışı temizler.
  Ayrıntılar ve test sonuçları için `DEVAM.md` §0.
- **Dil seçici menü:** **Uzantılar** kataloğunda ve **Göz At** kaynak listesinde dil, çipler yerine açılır menüyle seçilir: butona basınca
  kaydırılabilir dil listesi açılır (Tümü, Türkçe, İngilizce, Çoklu Dil öncelikli, sonra Türkçe adlara göre alfabetik; her satırda dil rozeti,
  Türkçe ad ve kayıt sayısı). Seçim anında uygulanır, dışarı tıklama/Esc kapatır, liste her açılışta başa döner. Çok dilli APK eklentilerinin
  (ör. MangaDex'in 62 dil kaynağı) tüm kaynakları listelenir; TR, EN ve ALL kaynakları en üstte sıralanır. Ayrıntı: `DEVAM.md` §0.4–0.5.
- **Göz At genel arama:** Üstteki "Tüm kaynaklarda manga ara..." alanına yazıp **Ara**'ya (veya Enter'a) basınca seçili dilin **tüm
  kaynaklarında** eşzamanlı arama yapılır (Suwayomi'nin `Search.sourceSearch` yolu: eklentinin `getSearchManga(1, terim, filtreler)` çağrısı,
  script kaynaklarında `search(query)`). "Tümü" seçiliyken her script kaynağı + her APK eklentisinden tek kaynak taranır (MangaDex'in 62 dil
  kaynağı aynı sorguyu 62 kez çalıştırmaz). Sonuçlar kaynak başlıkları altında kapak ızgarası olarak gruplanır; taranırken "aranıyor..." ve
  `taranan/kaynak` sayacı, hata veren kaynaklar kırmızı satırda görünür. Sonuca tıklayınca manga detayı açılır, geri dönünce genel sonuçlara
  (kaydırma konumu korunarak) dönülür. Sonuç ekranındayken dil değiştirilirse arama otomatik yenilenir.
- **Önerilenler, indirmeler ve okuma modları:** Göz At'ta bir kaynağa girince arama yapmadan **Önerilenler** (popüler) otomatik
  yüklenir; **Son Güncellemeler** sekmesi ve **Daha fazla** sayfalama vardır. Manga detayındaki üst çubuk indirme simgesi **toplu indirme
  diyaloğu** açar: "İlk 5 bölüm", "İlk 10 bölüm", "Tüm bölümler" ve "İptal" (kalan bölüm sayısıyla). Her bölümün yanındaki indirme simgesi tek
  bölümü sıraya alır; arka planda CBZ olarak `%LOCALAPPDATA%\mihon-rs\downloads\<manga>\<bölüm>.cbz` altına indirilir.
  **Daha Fazla → İndirilenler** ekranı aktif indirmeyi (sayfa x/y + ilerleme çubuğu + **İptal**), sırayı, başarısızları (hata metniyle) ve
  indirilen bölümleri listeler; indirilen bölüm çevrimdışı açılır, tek tek veya **Tümünü sil** ile onay alınarak silinir. Okuyucuda
  **Sol → Sağ**, **Sağ → Sol** (RTL; kenar tıklamaları ve oklar ters) ve **Webtoon** (dikey kesintisiz kaydırma, sayfalar kaydıkça tembel
  yüklenir) modları vardır; Webtoon'da alt çubuktaki **− %80 +** düğmeleri (veya `+`/`-` / Ctrl+tekerlek) ile genişlik %30–%100 arasında
  elle ölçeklenir.
- **Doğrulama:** `test.cmd` 38/38; release `mihon-rs.exe` ile Göz At → Gölge Bahçesi → "solo" → Yalnız Yükseliş: Ragnarok → Bölüm 1 →
  captcha pencerede otomatik çözüldü → 1/170 sayfa yüklendi. Yeni özellikler arka planda (görünmez/offscreen pencere; gerçek imleç ve ön plan
  penceresi değiştirilmeden, `PostMessage` tabanlı sentetik girdilerle) release exe üzerinde doğrulandı: dil menüsü açma/kaydırma/seçme,
  TR/DE/Tümü genel arama, sonuç → detay → geri, toplu indirme diyaloğu (İlk 5, Tüm bölümler, İptal), aktif indirmeyi iptal etme, silme onayı
  ve dosya silme, Webtoon %80/%70/%85 ölçekleme.

## Logo ve bellek optimizasyonları (19 Ara 2026)

- **Logo:** `assets/logo.png` (512 px; mavi degrade zemin, beyaz "M" ve turuncu yer imi), `assets/icon.png` (256 px pencere ikonu) ve `assets/logo.ico`
  (16–256 px çoklu ikon). Pencere/görev çubuğu ikonu `ViewportBuilder::with_icon` ile, exe dosya ikonu `build.rs` + `assets/app.rc` (Windows SDK
  `rc.exe`; yoksa `windres`) ile gömülür. Daha Fazla ve Hakkında ekranlarındaki eski `MenuBook` dairesi yerine logo dokusu (tembel yüklenir)
  kullanılır; Daha Fazla kartı "mihon-rs" başlığını gösterir.
- **CEF kaldırıldı:** Captcha WebView'ı artık `LightWebViewProvider` (saf Java proxy `WebViewProvider`): sayfa HTML'ini ve `turnstileBridge`
  JavaScript arayüzünü saklar, `loadDataWithBaseURL` sırasında `CaptchaOverlay.show()` başlatır; çözücü (`RealBrowserCaptcha`, görünmez yardımcı
  tarayıcı) token/hatayı doğrudan kayıtlı köprü nesnesinin `postMessage(String)` metoduna iletir. `ensureCef()` çağrılmaz; `jcef_helper`/`cef_server`
  süreçleri ve CEF'in JVM içi belleği hiç oluşmaz. Overlay soketi yalnız ilk kare geldiğinde (etkileşim gerekince veya 6 sn'yi aşınca) bağlanır;
  otomatik çözülen doğrulamalarda pencere hiç görünmez. İptal kancası `keiyoushi.c.a` kurucusunda kaydedilir.
- **Yalın JVM + kaynak listesi önbelleği:** Java worker `-Xms4m -Xmx48m -Xmn12m -Xss384k -XX:+UseSerialGC -XX:MaxMetaspaceSize=64m
  -XX:CompressedClassSpaceSize=20m -XX:ReservedCodeCacheSize=16m -XX:TieredStopAtLevel=1 -XX:MaxHeapFreeRatio=35 -XX:MinHeapFreeRatio=5
  -XX:-UsePerfData` ile başlar; liste/arama/bölüm/sayfa çağrılarından sonra `gc` RPC'si ile boş heap'in OS'a dönmesi istenir.
  Eklenti kaynak listeleri `%LOCALAPPDATA%\mihon-rs\source_cache\<paket>.tsv` altında sürüm koduyla önbelleklenir; açılışta ve Göz At listesinde
  JVM hiç başlamaz, kaynak listesi/dil menüsü önbellekten gelir (Göz At'taki yenile düğmesi listeyi JVM'den tazeleyip önbelleği günceller;
  kurulum/kaldırma önbelleği günceller). Worker yalnız çevrimiçi işlem gerektiğinde başlar ve 90 sn işlem olmazsa kendini kapatır
  (`MIHON_BRIDGE_IDLE_SECS` ile değiştirilebilir, 0 = kapalı); sonraki istekte şeffafça yeniden başlar.
- **Doku önbellekleri:** Kapaklar 240×360'a küçültülerek çözülür ve FIFO ile en fazla 96 kapak tutulur. Webtoon'da en fazla 6 sayfa dokusu
  tutulur; sayfa boyutları (`webtoon_sizes`) korunduğu için kaydırma düzeni bozulmaz, önbellekten çıkan sayfa görünür olunca yer tutucuyla
  yeniden çözülür; okuyucu kapanınca sayfa dokuları serbest bırakılır. `eframe` varsayılan fontları kapatıldı (yalnız Segoe UI yüklenir), release
  profili `opt-level="s" + lto="thin" + codegen-units=1 + strip="symbols"` ile exe 12,76 MB → 8,66 MB oldu.
- **Ölçüm (release, bu makine):** Yeni sürüm boşta Kütüphane/Göz At (önbellek): Rust süreci Working Set ~91 MB (paylaşımlı GPU sürücü
  sayfaları dahil), **Working Set - Private ~61 MB**, Java süreci yok. Çevrimiçi işlem sırasında yalın JVM: WS ~103 MB, private WS ~84 MB,
  commit ~92 MB (eski varsayılan JVM: WS 114–274 MB, commit 370–595 MB); işlem bitince 90 sn sonra kapanır. Eski çalışan örnekle
  karşılaştırma: mihon-rs private WS 349 MB + Java 115 MB + 3 `jcef_helper` (~80 MB WS). Webtoon'da 180 tekerlek adımı ilerleyip 6 sayfa
  sınırına rağmen Rust commit artışı ~13 MB kaldı; başa dönünce eski sayfalar yeniden çözüldü. `test.cmd` 38/38; captcha için CEF'siz akış
  Cloudflare test anahtarıyla (`LightCaptchaProbe`) doğrulandı (token 3,7 sn'de doğrudan köprüye iletildi, tarayıcı profili kalmadı).
  Release exe: `mihon-rs.new.exe` / `target\release\mihon-rs.exe` 8.658.944 bayt (uygulama açıkken kök `mihon-rs.exe` kilitliyse `build.cmd`
  yeni derlemeyi `mihon-rs.new.exe` olarak yazar).

## Webtoon boşluksuz okuma, Geçmiş'ten devam/silme, hızlı kapaklar (19 Ara 2026)

- **Webtoon sayfa araları boşluksuz:** Sayfalar arasında `item_spacing = 0`, yükseklikler tam piksele yuvarlanır (`ceil`) ve ardışık sayfalar
  0,6 px üst üste bindirilir. Kaynak görsellerin baş/sonundaki tamamen şeffaf satırlar kırpılır; kalan yarı saydam pikseller beyaz kâğıda
  harmanlanır (şeffaf kenarlar koyu zeminde siyah "gap" gibi görünmüyordu). Böylece manhwa/webtoon sayfaları arasında boşluk kalmadı.
- **Geçmiş'ten devam etme:** Her okuma kaydı bölüm ve sayfa numarasıyla `%LOCALAPPDATA%\mihon-rs\progress.tsv` dosyasına yazılır. Geçmiş
  ekranındaki bir satıra tıklayınca: yerel kütüphane mangası açılıp ilgili bölüm kaydedilen sayfadan; indirilmiş bölüm çevrimdışı CBZ'den;
  online manga ise kaydedilen kaynak + manga URL'siyle (`%LOCALAPPDATA%\mihon-rs\history_meta.tsv`) bölüm listesi yeniden alınıp bölüm
  kaldığınız sayfadan açılır. Her satırda "Sayfa x/y • zaman • devam et" bilgisi ve çöp kutusu vardır.
- **Geçmiş'ten silme:** Satır çöp kutusu onay diyaloğuyla tek kaydı siler ("Geçmişten sil" / Vazgeç / Sil); üst çubuktaki çöp kutusu
  "Tüm geçmişi sil" onayıyla tüm kayıtları temizler. Silinen mangaların `history_meta` kayıtları da temizlenir.
- **Hızlı kapaklar (thumbnailler):** Kapaklar arka plan iş parçacıklarında indirilip 240×360'a küçültülür ve **disk önbelleğine** küçük JPEG
  olarak yazılır (`%LOCALAPPDATA%\mihon-rs\thumbs\<hash>.img`); sonraki açılışlarda ağa çıkmadan milisaniyeler içinde gelir. Paylaşılan HTTP
  ajanı 32 boşta bağlantı / host başına 10 bağlantı havuzu kullanır; kapakların boyutlandırma/çözme işi UI iş parçacığından arka plana taşındı.
- **Eklenti ekleme Göz At'ta:** Göz At üst çubuğundaki yapboz simgesi ve dil satırındaki **Eklenti ekle** düğmesi iki panelli Uzantılar
  ekranını doğrudan Göz At içinde açar; geri oku Göz At'a döner (alt gezinme çubuğu bu ekranda gizlenir). Kaynak yoksa boş durum düğmesi de
  burayı açar. Depo ekleme, katalog/NSFW/dil filtresi, APK/JAR ve script kurulumu aynı ekrandadır.
- **Ek bellek optimizasyonları:** Java worker daha da yalın (`-Xmx40m -Xmn8m -Xss320k -XX:MaxMetaspaceSize=56m -XX:CompressedClassSpaceSize=16m
  -XX:ReservedCodeCacheSize=12m -XX:CICompilerCount=1`), 30 sn işlem olmayınca kapanır (önce 6 sn boşta kalınca çalışma kümesi kırpılır);
  Rust uygulaması 12 sn giriş/olay olmayınca çalışma kümesini kırpar (Windows `SetProcessWorkingSetSize(-1,-1)`).
  Ölçüm: boşta Göz At (önbellek) ~11 MB private WS (kırpma sonrası ~0,1–0,6 MB); çevrimiçi aktifken Rust ~25 MB + Java ~81 MB
  private WS (~106 MB; eski ~200 MB), 30 sn sonra Java çıkınca yalnızca Rust kalır. Ayrıntılı commit değerleri Görev Yöneticisi ayrıntılarında
  görünür (Rust ~150 MB, Java aktifken ~85 MB); ana "Bellek" sütunu kırpılmış çalışma kümesini gösterir. Release exe 8.744.448 bayt
  (19.12.2026 13:58:01), `test.cmd` 38/38.

## Kütüphaneye ekle/sil, sıralı toplu indirme (19 Ara 2026)

- **Kütüphaneye ekle / Kütüphaneden sil:** Manga detay ekranındaki eylem satırında artık **Kütüphaneye ekle** (kalp) veya zaten
  kütüphanedeyse **Kütüphaneden sil** (çöp kutusu) düğmesi var. Online mangalar `%LOCALAPPDATA%\mihon-rs\library.tsv` dosyasına
  (ad, kaynak kimliği, manga URL'si, yazar, kapak URL'si, açıklama, kaynak etiketi, bölüm sayısı) kalıcı olarak yazılır; Kütüphane
  sekmesinde kapaklarıyla görünür, tıklanınca bölüm listesi kaynaktan çekilir (bölüm sayısı tazelenir). Aynı online manga tekrar
  arandığında mevcut kayıt kullanılır, çift kayıt oluşmaz. İndirilenler/Geçmiş'ten açılan çevrimdışı detayda da düğme vardır:
  `history_meta.tsv`'de kaynak bilgisi varsa manga online kütüphane kaydına yükseltilip tam bölüm listesi alınır; yoksa CBZ'lerle
  çalışan çevrimdışı kütüphane kaydı oluşturulur.
- **Silme onayı ve yerel mangalar:** Kütüphaneden silme onay diyaloğu ister. Online kayıt `library.tsv`'den kaldırılır; indirilen
  CBZ dosyaları ve okuma geçmişi silinmez. Yerel klasör mangaları `%LOCALAPPDATA%\mihon-rs\library_hidden.tsv` listesine yazılarak
  listeden gizlenir (disk klasörü silinmez); detay ekranından **Kütüphaneye ekle** ile geri alınabilir.
- **Toplu indirme sırası düzeltildi:** "İlk 5 / İlk 10 bölüm" artık ekrandaki yeniden-eskiye sırayı (76, 75, …) değil okuma sırasını
  (Bölüm 1, 2, 3, …) kullanır. Başlangıç, okuma geçmişinde **bitirilmiş** (sayfa + 1 >= toplam sayfa) en yüksek bölümün bir sonrasıdır;
  hiç bölüm bitirilmediyse Bölüm 1'den başlar. Kısmen okunan bölüm atlanmaz, indirilmiş/kuyrukta/aktif bölümler atlanır; tüm bölümler
  bittiyse başa döner. "Tüm bölümler" de başlangıç noktasından sona doğru sıralayıp baştaki kalanlarla tamamlar. Diyalog
  "İlk bölümden başlanır: Bölüm 1" veya "Okuduğunuz bölümler atlanır; sıradaki ilk bölüm: Bölüm N" ipucunu gösterir.
- **Doğrulama:** `test.cmd` **39/39** (yeni `batch_download_plan_starts_at_first_or_after_finished_chapters` birim testi); arka plan
  offscreen testlerinde yerel ekle/sil, indirilmiş-detaydan online kütüphaneye yükseltme (Tembel Hükümdarın Günceleri → Gölge Bahçesi
  [APK], 76 bölüm, kapak/yazar/açıklama), kütüphaneden silme onayı ve toplu indirme diyaloğu doğrulandı. Release `mihon-rs.exe`
  8.803.328 bayt (19.12.2026 14:24:12).

## İndirilen bölüm silme, segmentli indirme, tuş atama (19 Ara 2026)

- **İndirilen bölümü / tüm bölümleri silme:** Manga detayında indirilmiş bölümün onay simgesi (✓) üzerine gelince çöp kutusuna döner ve
  tıklanınca "İndirilen bölümü sil" onayı açılır. Detaydaki **İndirilenleri sil (N)** düğmesi o manganın indirdiği tüm bölümleri onayla
  siler. İndirilenler ekranında **Tüm bölümleri sil** düğmesi, kayıt sayısı ve her satırdaki çöp kutusu vardır. Onaylanan silme CBZ
  dosyasını diskten kaldırır; kütüphane kaydı ve okuma geçmişi korunur.
- **İndirme ayarları + segmentli (çok bağlantılı) indirme yöneticisi:** Ayarlar > İndirme bölümünden bağlantı sayısı seçilir:
  Kapalı (1), 4, 8 (varsayılan) veya 16. `download_manager.rs` HTTP `Range: bytes=start-end` ile dosyayı parçalara bölüp paralel indirir
  (en az 8 KB parça, `thread::scope` işçileri), sırayla birleştirir ve tamamlanan parçaları
  `%LOCALAPPDATA%\mihon-rs\download_parts\<hash>\` altında saklar. `meta.json` (URL, boyut, parça sayısı, ETag/Last-Modified) ve
  parça boyutları doğrulanarak iptal/kesinti sonrası **kaldığı yerden devam** edilir. Range desteklemeyen sunucular normal GET'e düşer.
  Bölüm indirmeleri ayrıca sayfa bazında `download_staging` klasöründe saklanır; yarım kalan bölüm tekrar indirilince kalan sayfalar
  tamamlanır ve CBZ diskten akıtılarak yazılır. Doğrudan HTTP sayfa URL'leri önce segmentli istemciyle denenir, görsel doğrulanamazsa
  kaynak köprüsüne (APK/JAR) düşülür.
- **Tuş atama (klavye kısayolları):** Ayarlar > Klavye kısayolları altında her eylem için iki yuva vardır. Varsayılanlar: Yukarı kaydır
  **W / ↑**, Aşağı kaydır **S / ↓**, Önceki bölüm **← / P**, Sonraki bölüm **→ / N**. Bir yuvaya tıklayıp yeni tuşa basınca atanır
  (aynı tuş diğer yuvalardan temizlenir); Backspace/Delete yuvayı boşaltır, Esc iptal eder, "Varsayılan tuşlara dön" sıfırlar.
  Ayarlar `%LOCALAPPDATA%\mihon-rs\settings.tsv` dosyasına kaydedilir. Okuyucuda kaydırma tuşları basılı tutulunca sürekli kaydırır
  (Webtoon ve geniş sayfa modu, 950 px/sn); sol/sağ oklar önceki/sonraki bölüme geçer (Webtoon'da önceki bölüm baştan açılır).
- **Doğrulama:** `test.cmd` **47/47** (segmentli indirme, devam etme, Range'siz sunucu, tek bağlantı, staging ve uçtan uca indirme
  işi testleri dahil). Release `mihon-rs.exe` 8.882.176 bayt (19.12.2026 14:49:32).

## Webtoon titremesi düzeltmesi, okundu işareti ve 2/4 bölüm indirme (19 Ara 2026)

- **Webtoon titremesi / shutter düzeltildi:** `ScrollArea::show_viewport` görünür alanı içerik koordinatında verirken sayfa dikdörtgenleri ekran
  koordinatındaydı; bu yüzden görünür sayfa/odak hesabı yanlış sayfayı buluyor, önbellekteki görünen sayfa texture'ı atılıp yeniden çözülüyor
  ve her karede görünmeyen sayfalar için de placeholder çiziliyordu. Artık görünürlük ve ön yükleme kendi `content_y` imleciyle içerik
  koordinatında hesaplanıyor; yalnızca görünen sayfalar çiziliyor; sayfa okuma/çözme (CBZ veya uzak URL) arka plan iş parçacığında yapılıp
  UI yalnızca texture yüklüyor; görünür alanın 2000 px önü / 1200 px arkası en fazla 3 sayfa önceden isteniyor.
- **Okundu / izlendi işareti:** Bir bölüme tıklamak artık ilerleme kaydı oluşturmuyor (bölüm 2 gibi 0/N kayıtları yüklenirken yok sayılıyor).
  İlerleme yalnızca sayfa çevirince veya webtoon görünür sayfası gerçekten değişince yazılıyor. Yeşil/renkli yer imi simgesi yalnızca son
  sayfaya ulaşılan (bitirilen) bölümlerde görünüyor; kısmen okunan bölümler nötr simgeyle kalıyor.
- **Aynı anda indirilecek bölüm:** Ayarlar > İndirme bölümündeki **Aynı anda indirilecek bölüm sayısı** (1/2/3/4/6/8, varsayılan 2)
  toplu indirmede kaç bölümün aynı anda ineceğini belirler; İlk 5 / İlk 10 / Tüm bölümler yalnızca toplam kuyruğu belirler.
- **Doğrulama:** `test.cmd` **48/48**. Release derleme `mihon-rs.new.exe` (8.889.344 bayt, 19.12.2026 15:09:30); eski pencere açıkken kök
  `mihon-rs.exe` kilitli olduğundan `build.cmd` yeni dosyayı `.new.exe` olarak yazdı ve `run.cmd` artık önce `mihon-rs.new.exe`'yi açar.

## Aynı anda bölüm indirme ayarı (19 Ara 2026)

- **Ayar yeri düzeltildi:** Toplu indirme diyaloğundaki 2/4 bölüm seçenekleri kaldırıldı; diyalog yine **İlk 5 bölüm / İlk 10 bölüm /
  Tüm bölümler** sunar. Paralellik ayarı doğrudan **Ayarlar > İndirme > Aynı anda indirilecek bölüm sayısı** altındadır: 1, 2, 3, 4, 6, 8
  (varsayılan **2**). `download_concurrency` olarak `settings.tsv`'ye yazılır; eski ayar dosyaları okunurken varsayılan 2 kullanılır.
- **Paralel bölüm indirme:** `pump_downloads` artık tek aktif iş yerine ayardaki sayı kadar (varsayılan 2) bölüm indirmesini aynı anda
  çalıştırır ve biri bitince kuyruktan yenisini başlatır. İlk 10 veya Tüm bölümler seçmek toplam kuyruğu belirler; aynı anda çalışan
  bölüm sayısı ayardaki değerdir (4 seçilirse 4). Her bölüm kendi iptal bayrağı, ilerlemesi ve staging klasörüyle çalışır; İndirilenler
  ekranı her aktif bölüm için ayrı ilerleme kartı gösterir, karttaki İptal yalnız o bölümü iptal eder, kuyrukta iş varsa "Tümünü iptal et"
  hepsini durdurur. Dosya başına segmentli (HTTP Range) bağlantı ayarı korunur.
- **Doğrulama:** `test.cmd` **48/48**. Release `mihon-rs.exe` 8.905.216 bayt (19.12.2026 15:37:28) olarak köke yazıldı. Offscreen test
  profilinde eski ayar dosyasıyla Ayarlar'da "2 bölüm" seçili geldi; "4 bölüm" seçilince `download_concurrency=4` kaydedildi; toplu
  indirme diyaloğunda yalnız İlk 5 / İlk 10 / Tüm bölümler görüldü. Kullanıcının gerçek ayar/geçmiş/kütüphane dosyalarına dokunulmadı.

## Webtoon Hattı Cloudflare düzeltmesi ve toplu indirme onayı (19 Ara 2026)

- **Webtoon Hattı çalışıyor:** Site standart Cloudflare "managed challenge" (HTTP 403, `cf-mitigated: challenge`) döndürüyordu; eski
  `CloudflareInterceptor` yalnız geçiş yapıyordu. Artık `CloudflareChallengeSolver` gerçek Brave tarayıcıyı gizli/ekran dışı geçici
  profille açıp challenge çözülmesini bekliyor (~5 sn), `cf_clearance` çerezini ve tarayıcı User-Agent'ını `NetworkHelper` çerez
  deposuna yazıyor ve isteği yeniden deniyor. Webtoon Hattı önerileri HTTP 200 ile listelendi.
- **Toplu indirme onayı:** `İlk 5 / İlk 10 / Tüm bölümler` seçimi artık hemen indirme başlatmıyor; "İndirmeyi onayla" kartı kaç bölümün
  kuyruğa alınacağını ve aynı anda kaç bölüm ineceğini gösteriyor (Geri / Vazgeç / İndirmeyi başlat). Tek bölüm indirme simgesi ise
  yalnız o bölümü indirir. Böylece tek tıklamayla yanlışlıkla diğer bölümlerin indirilmeye başlaması engellendi.
- **Doğrulama:** `test.cmd` **48/48**. Release `mihon-rs.new.exe` (8.912.384 bayt, 19.12.2026 18:16:01); eski pencere açık olduğu için
  kök exe kilitliydi, `run.cmd` yeni dosyayı açar. Köprüdüzeltmesi `bridge/suwayomi-classes` içinde derlendi.

## Webtoon Hattı bölüm sayfası düzeltmesi (19 Ara 2026)

- **"Refresh the chapter list." hatası:** Webtoon Hattı gibi Madara/KeiSource eklentileri bölüm listesinde her bölüm için `memo`
  (ör. `mangaPath`) bilgisi üretir ve sayfa listesi istenirken bu bilgi tekrar gerekir. Köprü bu alanı bölüm listesinde atıyordu;
  sayfa açılınca eklenti `java.lang.IllegalStateException: Refresh the chapter list.` atıyordu. Artık `SuwayomiMain` bölüm
  `memo` JSON'unu `chapters` yanıtına ekliyor (ayrıca çalışan worker içinde yedek önbellek tutuyor), Rust `ScriptChapter` /
  `ChapterUi` / `DownloadJob` bu bilgiyi taşıyor ve `pages` / `fetch-image` isteklerinde köprüye geri gönderiyor.
- **Doğrulama:** Test profilinde Webtoon Hattı → Gosu → Bölüm 231 açıldı; sayfalar yüklendi (1/9, kapak görseli). `test.cmd` **48/48**.
  Release `mihon-rs.new.exe` (8.915.456 bayt, 19.12.2026 18:39:09); `run.cmd` önce `.new.exe`'yi açar.

## Global kapak / thumbnail taraması ve düzeltmeleri (19 Ara 2026, akşam)

- **MangaDex kapakları:** `uploads.mangadex.org` kapak istekleri 302 ile `mangadex.org/edge/challenge` POWBlock
  "Browser verification..." sayfasına (HTTP 200 HTML) yönleniyordu. `CloudflareInterceptor` artık bu doğrulamayı da
  algılıyor; gizli Chromium çözücüsü (başlık algılama + yönlendirme sonrası hedef sayfayı bulma) çerezi alıp isteği
  yineliyor. Kapak 2.589.233 bayt JPEG olarak doğrulandı.
- **Manga Bahçesi (`mangaship`) eksik kapaklar:** Site kartlardan `data-cover-id` alanını kaldırmış; eski eklenti boş
  thumbnail döndürüyordu. Köprüye `manga-cover` RPC'si (`og:image` / `twitter:image` / yaygın kapak seçicileri) ve
  `chaptersJson` içine kapak yedeği eklendi; Rust katalogda boş thumbnail'ları tembel olarak bu yolla çözüp önbelleğe
  alıyor ve sonuç/kütüphane/geçmiş kayıtlarını güncelliyor. 12/12 kapak yüklendi; detay (yazar/açıklama/119 bölüm) ve
  Bölüm 119 sayfa 1/34 doğrulandı.
- **Genel iyileştirmeler:** Göreli/protokol-göreli kapak ve script URL'leri çözülüyor; kapak indirmeleri önce doğrudan
  HTTP, olmazsa köprü üzerinden (çerez/UA/Referer yedeği + Cloudflare/POWBlock) deneniyor ve yalnızca geçerli görsel
  baytları kabul ediliyor. Başarısız kapaklar kalıcı olarak işaretlenmiyor (20 sn yeniden deneme + yeniden çizim);
  eksik detay kapağı 60 sn'de bir yeniden deneniyor. Script arama/bölüm/sayfa sonuçları göreli URL'leri çözüyor.
- **Taramada eklenti/site kaynaklı çıkanlar (uygulama dışı):** Averis Fansub alan adı süresi dolmuş (TLS hatası),
  JuraTempest kapanmış (alan adı duyuru sayfası döndürüyor), Holy Scans misafirlere `locked-cover.png` veriyor
  (giriş üyeliği gerektiren kapaklar). 8Muses/Holy Scans eklentileri `latest` desteklemiyor.
- **Doğrulama:** `test.cmd` **48/48** ✅. Geçici test profilleri/süreçleri temizlendi. Release `mihon-rs.exe`
  (8.951.808 bayt, 19.12.2026 19:13:04) doğrudan yazıldı.

## Arayüz dili: Türkçe / English (19 Ara 2026)

- **Ayarlar > Dil (Settings > Language):** `Türkçe` ve `English` seçenekleri eklendi. Seçim anında tüm arayüze uygulanır
  ve `settings.tsv` içinde `language=tr` / `language=en` olarak saklanır. Eski ayar dosyalarında dil yoksa varsayılan
  Türkçe'dir.
- **Kapsam:** Ana sekmeler, Kütüphane/Güncellemeler/Geçmiş, Göz At ve kaynak sayfaları, arama/indirme onay pencereleri,
  indirme ve uzantı ekranları, okuyucu düğmeleri, Ayarlar/Hakkında, captcha katmanı, klavye atama açıklamaları, dil adları,
  göreli zaman ifadeleri ve indirme hata mesajları çevrildi. `src/i18n.rs` içindeki `t()` ve `trf!` yardımcıları kullanılır;
  kaynak etiketleri gibi diske yazılan iç anahtarlar Türkçe kalır, yalnızca gösterimde çevrilir.
- **Doğrulama:** `test.cmd` **49/49** ✅. İzole profilde Türkçe açılış, Ayarlar'dan English'a geçiş, `language=en`
  kalıcılığı ve yeniden başlatmada İngilizce açılış; Kütüphane, Güncellemeler, Geçmiş, Göz At, Webtoon Hattı, manga detayı,
  okuyucu, More, Settings, Extensions, Downloads ve About ekranları kontrol edildi.

## Güncelleme takibi + kalıcı tercihler (20 Ara 2026)

- **Gerçek Güncellemeler sekmesi:** Çevrimiçi kütüphanedeki her manga için kaynak bölüm listesi arka planda denetlenir
  (sekmeye ilk girişte otomatik + üstteki yenile düğmesi). `library.tsv` artık 9./10. sütun olarak son görülen bölüm
  çıpasını ve bekleyen yeni bölüm listesini saklar (eski 8 sütunlu dosyalar bölüm sayısı farkından yükseltilir).
  Yeni bölümü olanlar kapak + yeni bölüm rozetiyle listelenir; satıra tıklayınca manga yeniden tazelenmiş bölümlerle açılır,
  görülünce bekleyen güncelleme temizlenir. "Tüm güncellemeleri okundu say" toplu temizler.
- **Rozetler:** Güncellemesi olan mangaların kütüphane kartında `+N yeni`, alt gezinme çubuğundaki Güncellemeler
  sekmesinde kırmızı sayı rozeti görünür.
- **Kalıcı tercihler:** `settings.tsv` artık `theme=dark|light`, `show_nsfw=1|0`, `reader_mode=ltr|rtl|webtoon`,
  `fit_width=1|0` ve `library_sort=alphabetical|chapters|recent` alanlarını saklar; eski dosyalarda güvenli varsayılanlar
  kullanılır. Koyu/açık tema, NSFW görünürlüğü, okuyucu modu, genişliğe sığdırma ve kitaplık sıralaması yeniden başlatmada korunur.
- **Doğrulama:** `test.cmd` **50/50** ✅. İzole profilde kopya kütüphane kaydı 75 bölümden 76'ya çekilerek denetim test
  edildi: API'den 76 bölüm alındı, "1 yeni bölüm / Bölüm 76" listelendi, kütüphane kartında `+1 new`, sekmede `1`
  rozeti göründü; manga açılınca 76 bölüm yüklendi ve `library.tsv` çıpası `Bölüm 76` olarak yazıldı. Açık tema seçimi
  `theme=light` olarak kaydedildi ve yeniden başlatmada açık tema + "No updates" olarak doğrulandı. Release `mihon-rs.exe`
  güncellendi (9.080.832 bayt, 20.12.2026 03:05:21).

## Görsel arayüz iyileştirmeleri (20 Ara 2026)

- **Yumuşak arka plan:** Ana ekranlarda düz renk yerine palette uyumlu çok düşük kontrastlı dikey/diyagonal ambient
  gradyan; koyu ve açık temada içerik daha derin görünüyor.
- **Kapaklar:** Gerçek kapaklar artık yuvarlatılmış köşelerle çiziliyor (`egui::Image` rounding), altında yumuşak
  katmanlı gölge ve ince kenar çizgisi var. Kütüphane, katalog, güncellemeler, geçmiş ve indirme listelerindeki
  kapaklar tutarlı görünüyor; yer tutucu kapaklar da aynı gölge/çerçeveyi kullanıyor.
- **Manga detayı hero alanı:** Kapaktan örneklenen ortalama renk (`dominant_cover_tint`, `cover_tints` önbelleği)
  başlık/açıklama arkasında yumuşak renkli bir gradyan oluşturuyor; sağa ve alta doğru şeffaflaşarak arka plana karışıyor.
- **Kartlar ve menüler:** More menüsündeki satır ikonları tonal yuvarlak kutucuklarda; başlık kartı ve Ayarlar kartları
  `surface_container` dolgusu + ince kontur ile daha belirgin. Arama alanları ve metin kutuları odak/üzerine gelme
  durumunda renkli kontur gösteriyor; seçili chip'ler hover'da hafif parlıyor.
- **Gezinme ve okuyucu:** Üst çubuk, alt gezinme çubuğu ve okuyucu panelleri ince ayırıcı çizgiler kullanıyor; seçili
  alt sekme çevresinde yumuşak bir halo var; okuyucudaki sayfa göstergesi yuvarlak bir kapsül içinde.
- **Boş durumlar:** İkonlar tonal halka + iç daire üzerinde birincil renkle çiziliyor.
- **Doğrulama:** `test.cmd` **51/51** ✅ (`dominant_cover_tint` testi dahil). İzole profilde koyu ve açık temada
  Kütüphane, More, Settings, manga detayı, Downloads boş durumu ve güncelleme ekranları görsel olarak kontrol edildi.
  Release `mihon-rs.exe` güncellendi (9.104.384 bayt, 20.12.2026 03:44:27).

## Uzantı ikonları (20 Ara 2026)

- **Kaynak listesi (Göz At):** APK eklentilerinin gerçek ikonları (`iconUrl`, örn. Keiyoushi deposunun
  `resources.iconUrl` alanı) artık kaynak satırlarında yuvarlatılmış, gölgeli 44×44 kutucuklarda gösteriliyor.
  Script eklentileri ikon sağlamadığı için eskisi gibi dil rozetini kullanıyor.
- **Uzantı kataloğu:** Extensions ekranındaki katalog satırlarında da 44×44 eklenti ikonu var; ikon henüz yüklenmediyse
  tonal arka plan üzerinde puzzle simgesi görünüyor.
- **Önbellek:** İkonlar arka planda indirilip 128 px'e küçültülüyor (alfa korunur), GPU dokuları en fazla 160 ikonla
  sınırlı, indirilen dosyalar `%LOCALAPPDATA%\mihon-rs\icons\<hash>.img` altında saklanıyor. Böylece sonraki açılışlarda
  ağa çıkmadan/diskten hızlıca yükleniyor; başarısız indirmeler 60 sn sonra yeniden deneniyor.
- **Doğrulama:** `test.cmd` **52/52** ✅. İzole profilde Göz At kaynak listesinde 17 kurulu eklentinin ikonu ve katalogda
  görünen satırların ikonları yüklendi (24 ikon önbelleğe yazıldı); koyu temada ekran görüntüleriyle doğrulandı.
  Release `mihon-rs.exe` güncellendi (9.127.936 bayt, 20.12.2026 04:06:20).

## Browse / Extensions sadeleştirmeleri (20 Ara 2026)

- **Tek ekleme/yönetme düğmesi:** Göz At ekranındaki dil satırında bulunan ikinci `Eklenti ekle` düğmesi kaldırıldı;
  yalnızca üst çubuktaki uzantı simgesi (`Uzantıları yönet` / `Manage extensions`) kaldı.
- **Boş Extensions varsayılanı:** Uzantılar ekranı artık Keiyoushi kısayolu/önerisi olmadan boş açılıyor; yalnızca depo
  URL'si alanı ve `Depo ekle` düğmesi var. Mevcut profildeki varsayılan Keiyoushi kaydı temizlendi; kullanıcı isterse
  depo URL'sini elle ekleyebilir.
- **Script uzantıları bölümü kaldırıldı:** Extensions sol panelindeki "Script uzantıları" başlığı, listesi, kurulum/kaldırma
  ve yenileme kontrolleri kaldırıldı. Script motoru/CLI desteği arka planda duruyor.
- **Deposuz ikonlar:** Kurulu `.apk`/`.jar` paketlerinin `res/` kaynaklarındaki en büyük launcher ikonu çıkarılarak
  önbelleğe alınıyor; böylece hiç depo yapılandırılmadan da Göz At kaynak listesinde gerçek eklenti ikonları görünüyor.
- **Doğrulama:** `test.cmd` **52/52** ✅. İzole boş depo profiliyle Göz At'ta tek yönetim simgesi + 78 kaynağın ikonları,
  Extensions'da "No repositories yet... / 0 extensions • 17 installed" ve script bölümü olmadığı doğrulandı. Release
  kullanıcı kök exe'yi çalıştırdığı için `mihon-rs.new.exe` olarak yazıldı (9.107.456 bayt, 20.12.2026 04:15:11).

## Paylaşım, lisans ve paketleme

- **Lisans:** Kendi kodu Apache-2.0 (`LICENSE`); üçüncü taraf bileşenler ve yükümlülükler `THIRD_PARTY_NOTICES.md` içinde.
- **GitHub deposu:** Kaynak kodu `.gitignore` sayesinde `target/`, exe'ler, JRE, Suwayomi JAR'ı ve kullanıcı verileri
  olmadan yüklenir; adım adım komutlar `PAYLASIM.md` içinde.
- **Release paketi:** `powershell -ExecutionPolicy Bypass -File .\package_release.ps1 -Version 0.1.0` release exe'sini
  derler, JRE + Suwayomi köprüsü + `library/` klasörü + lisans belgeleriyle birlikte
  `dist\mihon-rs-windows-x64-0.1.0.zip` ve `SHA256SUMS` dosyasını üretir. `-SkipBuild` mevcut release exe'sini kullanır.
- **Son kullanıcı kurulumu:** `KURULUM.md` (Windows x64, Java/Rust gerekmez, SmartScreen notu, depo ekleme adımları).

## Şu an çalışanlar

| Mihon (Kotlin) | Rust karşılığı | Durum |
|---|---|---|
| `ChapterRecognition.kt` (bölüm/cilt numarası tanıma, ortak sayıları eleme, boşlukları doldurma) | `src/chapter_recognition.rs` | Tam port, Kotlin testlerinin tamamı Rust testi olarak geçiyor |
| `MissingChapters.kt` | `src/chapter_recognition.rs` (`missing_chapters_count`, `calculate_chapter_gap`) | Port edildi |
| `LocalSource` (kütüphane ve bölüm listeleme) | `src/local.rs` (`scan_library`, `list_chapters`) | Port edildi |
| `Format` / `Archive` (desteklenen türler) | `src/local.rs` (`chapter_kind`, `SUPPORTED_ARCHIVE_TYPES`) | Port edildi |
| `DirectoryPageLoader` / `ArchivePageLoader` (sayfa sıralama, doğal sıralama) | `src/local.rs` (`list_pages`, `natural_cmp`) | Klasör + zip/cbz çalışıyor |
| `ImageUtil.isImage` (uzantı + sihirli bayt) | `src/local.rs` (`is_image_name`, `sniff_image`) | Port edildi |
| Okuyucu ekranı (Compose UI) | `src/gui.rs` (masaüstü penceresi) | Çalışıyor: kütüphane arama, bölüm listesi, sayfa görüntüleme (PNG/JPEG/GIF/WebP), ilerleme kaydı, klavye ve fare ile gezinme |
| `ExtensionStoreService.kt` (repo indeksi tanıma: v2 `index.json`, legacy `repo.json` + `index_v2`, legacy `index.min.json`) | `src/extensions.rs` (`fetch_store`, `fetch_extensions`) | Port edildi; Keiyoushi gibi v2 repolar ve legacy repolar okunuyor |
| `NetworkExtensionStore.kt` / `NetworkLegacyExtension.kt` / `NetworkLegacyExtensionRepo.kt` | `src/extensions.rs` (ayrıştırıcılar) | Port edildi, birim testleri var |
| `ExtensionStoreRepositoryImpl.kt` (repo ekleme/listeleme/kaldırma) | `src/extensions.rs` + `%LOCALAPPDATA%\mihon-rs\repos.tsv` | Port edildi |
| Eklenti mağazası / indirme (Mihon'da APK kurulumu) | `src/extensions.rs` (`install_extension`, `uninstall_extension`) + GUI "Extensions" sekmesi | Repo ekleme, katalog listeleme/arama, APK indirme (kurulu/güncelleme takibi), kaldırma çalışıyor |

| **Native script eklenti motoru** (`src/script.rs`) | Rhai tabanlı script eklentileri: `extension.json` + `main.rhai` (`search`, `chapters`, `pages`) | PC'de gerçekten çalışır: arama, bölüm listesi, sayfa URL'leri, sayfa görüntülerinin indirilip okuyucuda gösterilmesi |
| Örnek eklenti | `examples/mangadex/` | MangaDex API'si üzerinden canlı test edildi (arama, 763 bölüm, 55 sayfa) |
| Online arayüz | `src/gui.rs` (Library → Online) | Kaynak seçimi, arama, sonuçlar, bölüm listesi, uzaktan sayfa yükleme, ilerleme kaydı |
| APK/JAR eklentileri (Keiyoushi `jarUrl`) | `bridge/` (gömülü JRE 21 + Java shim) + `src/apk_bridge.rs` | Çalışıyor: kaynak listesi, arama, bölümler, sayfalar ve kaynağın kendi client'ıyla (`imageRequest`) görsel indirme; kalıcı JVM worker (`Main --server`) ile tek JVM |

Henüz yok: takip (tracking), yedekleme, EPUB, rar/7z/tar arşivleri ve AVIF/JXL/HEIF görseller. Çevrimiçi manga güncelleme
takibi (Güncellemeler sekmesi), tema/NSFW/okuma modu/sıralama kalıcılığı, çevrimdışı indirme yöneticisi (toplu indirme diyaloğu,
iptal, silme onayı), ayarlar ekranı, dil seçici menü, Göz At genel araması, okuma modları ve Webtoon ölçekleme eklendi
(bkz. yukarıdaki bölümler).

## Native script eklentileri

Mihon'un Android APK eklentileri PC'de çalışmadığı için mihon-rs'nin kendi script eklenti motoru vardır. Bir eklenti
`%LOCALAPPDATA%\mihon-rs\scripts\<id>\` altında iki dosyadır:

- `extension.json` — `{ "id", "name", "lang", "version", "nsfw", "baseUrl", "description" }`
- `main.rhai` — Rhai dilinde üç fonksiyon:
  - `search(query)` → `[#{ title, url, author, thumbnail }]`
  - `chapters(manga_url)` → `[#{ name, url, number, volume }]` (bölüm numarası verilirse `ChapterRecognition` ile normalize edilir ve sıralanır)
  - `pages(chapter_url)` → `["https://.../1.jpg", ...]`

Script'lere açık host fonksiyonları: `base_url()`, `http_get(url)`, `http_post(url, body, mime)`, `json_parse(text)`
(Rhai map/array değerine çevirir), `url(base, href)`, `regex(pattern, text)`, `regex_all(pattern, text)`,
`regex_groups(pattern, text)`, `replace_all(text, pattern, repl)`, `html_unescape(text)`, `url_encode(text)`, `trim(text)`.
Kurallar: `fn search(query)` gibi fonksiyonlar; üst düzey `const` tanımları desteklenir; hata durumunda `http_get` script'i durdurur
ve hata arayüzde gösterilir.

```powershell
# Örnek MangaDex eklentisini kur
.\mihon-rs.exe ext scripts install "examples\mangadex"

# Kendi eklentini oluştur (şablon üretir) ve düzenle
.\mihon-rs.exe ext scripts new mysite "My Site" "https://example.org"
notepad "$env:LOCALAPPDATA\mihon-rs\scripts\mysite\main.rhai"

# CLI ile test et / kullan
.\mihon-rs.exe ext scripts list
.\mihon-rs.exe ext scripts search mangadex "one piece"
.\mihon-rs.exe ext scripts chapters mangadex "https://api.mangadex.org/manga/a2c1d849-af05-4bbc-b2a7-866ebb10331f"
.\mihon-rs.exe ext scripts pages mangadex "https://api.mangadex.org/chapter/2c06a8ed-fb88-4792-b940-bf9e9db1c4ee"
.\mihon-rs.exe ext scripts install "C:\path\to\extension-folder-or.zip"
.\mihon-rs.exe ext scripts remove mangadex
```

Uygulamada: **Library → Online** sekmesi → kaynak seç (örn. MangaDex) → arama yap → sonuca tıkla → bölüm seç.
Bölüm sayfaları arka planda indirilir ve normal okuyucuda gösterilir; `N`/`P` ile sonraki/önceki bölüme geçilir.
Script eklentileri **Extensions** sekmesindeki "Script extensions" bölümünden klasör, `.zip` veya URL ile de kurulabilir/kaldırılabilir.

## Kütüphane düzeni

```
library/
  Test Manga/
    Vol.1 Ch.1/          <- klasör bölüm (içinde resimler)
      001.png
      002.jpg
    Ch.2.cbz             <- zip/cbz arşiv bölüm
    Ch.3.extra.zip
  The Gamer/
    S1 - Chapter 1/...
```

## Kullanım

```powershell
# Masaüstü uygulamasını aç
.\mihon-rs.exe "C:\path\to\library"
.\mihon-rs.exe open "C:\path\to\library"
.\mihon-rs.exe                      # varsayılan: .\library

# Komut satırı
.\mihon-rs.exe library "C:\path\to\library"
.\mihon-rs.exe chapters "C:\path\to\library\Test Manga"
.\mihon-rs.exe pages "C:\path\to\library\Test Manga\Ch.10.cbz"
.\mihon-rs.exe export "C:\path\to\library\Test Manga\Ch.10.cbz" "C:\out\ch10"
.\mihon-rs.exe identify "" "Group 2 Chapter 387" "Group 2 Chapter 386" "Group 2 Chapter 385"
.\mihon-rs.exe missing 1 2 4 5 8

# Eklenti repoları ve eklentiler
.\mihon-rs.exe ext repo add "https://github.com/keiyoushi/extensions/raw/repo/index.pb"
.\mihon-rs.exe ext repo list
.\mihon-rs.exe ext repo remove "<URL>"
.\mihon-rs.exe ext list MangaDex          # --nsfw eklenmezse NSFW eklentiler gizlenir
.\mihon-rs.exe ext install eu.kanade.tachiyomi.extension.all.mangadex
.\mihon-rs.exe ext installed
.\mihon-rs.exe ext uninstall eu.kanade.tachiyomi.extension.all.mangadex
```

Uygulamada **Daha Fazla → Uzantılar** ekranı iki panellidir:
- Solda depolar ("Keiyoushi ekle" veya repo URL'si — `index.json`, `index.min.json`, `index.pb`) ve script uzantıları (klasör/.zip/URL ile kur/kaldır) bulunur.
- Sağda canlı arama, **dil seçici menü** (Tümü / Türkçe / İngilizce / Çoklu Dil / diğer diller; kaydırılabilir liste), `NSFW` anahtarı ve katalog listesi vardır. Her satırda eklenti adı, sürümü, dili, kaynak sayısı ve mağaza rozeti görünür; **Yükle** / **Güncelle** APK'ları `%LOCALAPPDATA%\mihon-rs\extensions\<paket>.apk` olarak indirir ve `jarUrl` artifact'ini de kurar, çöp kutusu simgesi kaldırır.
- Repo URL'si GitHub'ın `/raw/` biçimindeyse otomatik olarak `raw.githubusercontent.com` adresine çevrilir; `.pb` (protobuf) indeks verilirse aynı repodaki `index.json` kullanılır.
- Katalog ilk açılışta arka planda tazelenir; dil menüsü yüklenen katalogdaki dillere göre Türkçe adlar ve kayıt sayılarıyla oluşur.

> Not: İndirilen APK'lar Android/JVM eklentileridir; mihon-rs repodaki `jarUrl` artifact'ini de indirir ve eklentiyi gömülü JRE 21 + Java shim (`bridge/`) üzerinde çalıştırır (aşağıdaki "APK / JAR eklentileri" bölümü).

Okuyucu: `Sol/Sağ`, `Boşluk`, `PageUp/PageDown` sayfa; `P`/`N` bölüm; `Home`/`End`; `F` genişliğe/yüksekliğe sığdır. Görselin sol/sağ kenarına tıklamak da sayfa çevirir; **Sağ → Sol (RTL)** modunda oklar ve kenar tıklamaları ters çalışır. **Webtoon** modunda sayfalar alt alta kesintisiz kaydırılır, kaydırdıkça sonraki sayfalar tembel yüklenir (`P`/`N` bölüm değiştirir); genişlik alt çubuktaki **− %80 +** düğmeleriyle (veya `+`/`-` / Ctrl+tekerlek ile) %30–%100 arasında elle ölçeklenir. Modlar alt çubuktaki çiplerle anında değişir. Son okunan bölüm ve sayfa `%LOCALAPPDATA%\mihon-rs\progress.tsv` dosyasında tutulur.

Çevrimdışı indirilen bölümler `%LOCALAPPDATA%\mihon-rs\downloads\<manga>\<bölüm>.cbz` altında CBZ olarak saklanır; Göz At'taki manga detayında indirilen bölümler yeşil onay işaretiyle görünür ve açıldığında ağa çıkmadan doğrudan CBZ'den okunur.

## Derleme

`build.cmd` / `test.cmd`, `stable-x86_64-pc-windows-gnu` toolchain'i kuruluysa onu (ve varsa
`%LOCALAPPDATA%\mihon-rs-tools\mingw64\bin` dizinini PATH'e ekleyerek) kullanır; değilse varsayılan toolchain ile
düz `cargo build --release` / `cargo test` çalıştırır. Bu makinede MSVC Build Tools 2022 + `stable-x86_64-pc-windows-msvc`
ile doğrulandı (19 Aralık 2026); GNU yolu için `rustup toolchain install stable-x86_64-pc-windows-gnu` + MSYS2
binutils (`as.exe`, `dlltool.exe`, `ld.exe`) gerekir.

```powershell
.\build.cmd          # release derler ve mihon-rs.exe'yi klasöre kopyalar
.\test.cmd           # testler (34 test)
bridge\build_bridge.cmd   # Java köprüsünü (bridge/src → bridge/classes) yeniden derler
```

## APK / JAR eklentileri (Keiyoushi) — gömülü JVM köprüsü

Keiyoushi gibi Mihon repolarındaki **gerçek eklentiler** artık PC'de çalışıyor. Repo indeksindeki her eklentinin
`apkUrl` yanında düz JVM sınıflarından oluşan bir `jarUrl` artifact'i vardır; mihon-rs eklentiyi kurarken ikisini de
indirir (`%LOCALAPPDATA%\mihon-rs\extensions\<paket>.apk` ve `<paket>.jar`). Çalıştırma `bridge/` altındaki köprüyle yapılır:

- `bridge/jre/` — uygulamayla gelen küçük JRE 21 (kullanıcının Java kurması gerekmez)
- `bridge/libs/` — Kotlin stdlib 2.4, kotlinx-coroutines 1.10.2, kotlinx-serialization 1.13, OkHttp 5.4 (+brotli/zstd), Okio, jsoup
- **Aktif worker — gömülü Suwayomi runtime'ı:** `bridge/suwayomi/Suwayomi-Server-v2.4.2373.jar` (183 MB) yalnız kütüphane
  olarak kullanılır; Suwayomi sunucusu/web arayüzü **çalıştırılmaz**. `bridge/suwayomi-src/mihonbridge/SuwayomiMain.java`
  (→ `bridge/suwayomi-classes`, `bridge\build_suwayomi.cmd` ile derlenir) kendi JVM sürecimizde Koin + Suwayomi
  AndroidCompat'i başlatır (`AndroidCompatInitializer`, main Looper thread'i, `ServerConfig`), eklentileri
  `ChildFirstURLClassLoader` + `AndroidManifestParser` (`tachiyomi.extension.class/factory`, yoksa
  `keiyoushi.source.Generated`) ile yükler ve Suwayomi'nin `eu.kanade.tachiyomi.source` API'siyle (`Source`/`SourceFactory`,
  `getSearchManga`, `getMangaUpdate`, `getPageList`, `getImageUrl`, `imageRequest`) çalıştırır. `bridge/suwayomi-src`
  ayrıca Suwayomi master AndroidCompat'ından shadow sınıflar (`Resources`, `Configuration`, `DisplayMetrics`, `CustomContext`),
  pass-through `CloudflareInterceptor` ve `InlineMainDispatcherFactory` (Dispatchers.Main) içerir.
- **Eski/fallback shim:** `bridge/classes` + `bridge/libs` + `mihonbridge.Main` (elle yazılmış `HttpSource`/model stub'ları)
  Suwayomi runtime dosyaları yoksa kullanılır. Rust tarafı (`src/apk_bridge.rs`) worker'ı tek süreç olarak (`--server`,
  stdin/stdout satır bazlı JSON) çalıştırır; jar/kaynak ve bölüm sayfa listesi worker içinde önbelleğe alınır. Sayfa
  görselleri kaynağın kendi `imageRequest(page)` isteği + OkHttp client'ı ile indirilir (mirror, Referer/UA, cookie
  kuralları eklentinin kendisiyle çalışır).

Kullanım:

```powershell
# Extensions sekmesinde: Add Keiyoushi -> Install (APK + jar iner, kaynaklar hazırlanır)
# Library -> Online -> "MangaDex [APK]" (all/en/tr) -> ara -> bölüm seç -> oku

# CLI
.\mihon-rs.exe ext install eu.kanade.tachiyomi.extension.all.mangadex
.\mihon-rs.exe ext apk list MangaDex
.\mihon-rs.exe ext apk search MangaDex 18 "one piece"
.\mihon-rs.exe ext apk chapters MangaDex 0 "/manga/a2c1d849-af05-4bbc-b2a7-866ebb10331f" "One Piece (Official Colored)"
.\mihon-rs.exe ext apk pages MangaDex 0 "/chapter/9b730f6a-8e18-4d9c-a332-f8079cba1c8f" "Vol.76 Ch.763"
.\mihon-rs.exe ext apk image MangaDex 0 "/chapter/9b730f6a-8e18-4d9c-a332-f8079cba1c8f" "Vol.76 Ch.763" 1 out.png
#   (1 tabanlı sayfa numarası; görseli kaynağın kendi imageRequest isteğiyle indirir)
```

Sınırlamalar: Gömülü Suwayomi runtime'ında `CloudflareInterceptor` pass-through'tur; bazı eklentiler hâlâ eksik API
isteyebilir. Eski tip tek kaynaklı jar'lar (`Generated` = kaynağın kendisi; ör. Gölge Bahçesi 1.6.4) desteklenir.
Suwayomi'nin KCEF (offscreen Chromium) WebView'ı süreç içinde bağlıdır: CEF ikilileri `<dataRoot>/bin/kcef` altında
yoksa ilk sayfa isteğinde GitHub'dan indirilir; captcha HTML'i penceresiz CEF'te yüklenir ve JS köprüsü çalışır.
Ancak Turnstile etkileşimli checkbox istediğinde (`before-interactive-callback`) TachiyomiX ön plan Activity/Dialog
bekler; köprüde görünür WebView olmadığı için sayfalar ~6 sn'de net bir mesajla durur ("Cloudflare Turnstile
etkilesimli dogrulama istedi (checkbox) ..."); arama ve bölüm listesi çalışır. Kalıcı JVM worker ilk APK çağrısında bir
kez başlar (~1-3 sn, Suwayomi runtime'ı + jar yükleme); istekler tek sırada işlenir. Aktif worker'ı yeniden derlemek
için: `bridge\build_suwayomi.cmd`; eski fallback shim için: `bridge\build_bridge.cmd`.

## Sonraki adımlar (öneri)

1. Etkileşimli Turnstile checkbox'ını kullanıcıya göstermek (CEF frame'lerini egui penceresine yansıtmak + Activity/
   Dialog shim'leri) → Gölge Bahçesi gibi captcha'lı eklentilerin sayfalarını da açmak; ayrıca `jarUrl`'siz legacy
   APK'lar için Suwayomi tarzı `dex2jar` dönüşümü.
2. Diğer Keiyoushi eklentilerini gömülü Suwayomi runtime'ında deneyip eksik kalan yan sınıfları eklemek.
3. Dil filtresi (çok dilli APK eklentilerinde `all`/`en`/`tr` dışındaki kaynaklar) ve kaynak listesi disk önbelleği.
3. Bölüm sıralama/filtreleme (`ChapterSort.kt`), okundu işaretleme, yerel veritabanı (SQLite).
4. EPUB ve tar/7z desteği; kapak resmi (`LocalCoverManager`); sonraki sayfayı ön yükleme, çift sayfa / webtoon modları.
