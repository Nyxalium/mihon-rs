# mihon-rs Windows Kurulumu / Installation

## Gereksinimler / Requirements

- Windows 10 veya Windows 11 (64-bit / x64)
- Java veya Rust kurmanız gerekmez; gerekli JRE ve köprü `bridge/` klasörüyle birlikte gelir.
- Bulut doğrulaması (Cloudflare/Turnstile) gereken eklentiler için makinede **Edge, Chrome veya Brave**
  tarayıcılarından biri kurulu olmalıdır. Program bu tarayıcıyı gerektiğinde görünmez/offscreen açar.

## Kurulum / Install

1. `mihon-rs-windows-x64-<sürüm>.zip` dosyasını indirip **tamamen** bir klasöre çıkarın.
   Sadece `mihon-rs.exe` dosyasını taşımayın; `bridge/` klasörü exe ile aynı klasörde kalmalıdır.
2. `run.cmd` dosyasına çift tıklayın (veya `mihon-rs.exe` dosyasını açın).
   `run.cmd` kütüphane klasörü olarak yanındaki `library/` klasörünü kullanır; yoksa oluşturulur.
3. Windows SmartScreen "Windows korumalı bilgisayarınızı korudu" derse **Daha fazla bilgi → Yine de çalıştır**
   seçin (dosya imzasızdır).
4. Program ilk açılışta boş bir kütüphane ve boş bir uzantı kataloğuyla gelir.

## Uzantıları ekleme / Adding extensions

1. Üst menüden **Göz At** (Browse) ekranına gidin.
2. Üst sağdaki uzantı yönetim simgesine tıklayın (**Extensions**).
3. **Repository URL (index.json / index.pb)** alanına kullanmak istediğiniz depo adresini yazıp
   **Add repository** düğmesine basın. Örnek Keiyoushi adresi:
   `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`
4. Katalogdan istediğiniz eklentileri **Install** ile kurun; **Göz At** ekranında kaynaklar görünecektir.
5. Dilerseniz depo eklemeden de yerel manga klasörlerinizi kütüphaneye ekleyebilirsiniz:
   `mihon-rs.exe "C:\path\to\library"`.

## Verileriniz / Your data

- Kütüphane, ayarlar, okuma ilerlemesi, indirilen bölümler ve eklentiler kullanıcı profilinde tutulur:
  `%LOCALAPPDATA%\mihon-rs`
- Programı silmek için uygulamayı kapatıp bu klasörü ve uygulama klasörünü silebilirsiniz.
- İndirilen bölümler `%LOCALAPPDATA%\mihon-rs\downloads` altında CBZ olarak saklanır.
- Yedek almak için uygulamayı kapatıp `%LOCALAPPDATA%\mihon-rs` klasörünü kopyalamanız yeterlidir.

## Sorun giderme / Troubleshooting

- **"Java bridge not found"**: `bridge` klasörü `mihon-rs.exe` ile aynı dizinde olmalıdır (yanlışlıkla
  sadece exe kopyalanmış olabilir).
- **Uzantı kataloğu boş**: Henüz depo eklenmemiştir; yukarıdaki adımla bir depo URL'si ekleyin.
- **Ekran kartı / pencere açılmıyor**: Windows sürücülerini güncelleyin; uygulama OpenGL (glow) kullanır.
- **Bazı kaynaklarda doğrulama hatası**: Edge/Chrome/Brave kurulu olduğundan emin olun ve tekrar deneyin.
- **Güvenlik doğrulaması / SHA-256**: İndirdiğiniz ZIP'in özetini yanındaki `SHA256SUMS` dosyasıyla
  karşılaştırabilirsiniz (`Get-FileHash .\mihon-rs-windows-x64-*.zip -Algorithm SHA256`).

## Lisans / License

Ayrıntılar için `LICENSE` ve `THIRD_PARTY_NOTICES.md` dosyalarına bakın. Bu pakette üçüncü taraf
manga eklentisi bulunmaz. / See `LICENSE` and `THIRD_PARTY_NOTICES.md`; no third-party manga extensions
are included in this package.
