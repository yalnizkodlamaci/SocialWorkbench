# Social Workbench

[English](README.md)

Sosyal medya sitelerini tek pencerede açan, ne paylaştığının ve nasıl gittiğinin defterini tutan Windows uygulaması. Yapay zekâ defteri okuyup sırada ne deneyeceğini söyleyebilir.

[**Windows için indir**](https://github.com/yalnizkodlamaci/SocialWorkbench/releases/latest/download/SocialWorkbench-Setup.exe) · [Tanıtım sayfası](https://yalnizkodlamaci.com/social-workbench.html)

![Örnek gönderilerle defter](docs/ekran.webp)

Kurulum dosyası imzalı değil, Windows ilk açılışta uyarı gösterebilir.

**Sen de destek olmak istemez misin?** [Buradan başla](#sen-de-destek-ol).

## Ne yapar?

- **Siteler:** YouTube, X, Instagram, TikTok, LinkedIn, Reddit, Facebook ve Telegram uygulamanın içinde olduğu gibi açılır. Bir kez giriş yaparsın, oturum bilgisayarında kalır.
- **Defter:** kendi profiline girince gördüğün gönderiler ve sayılar yazılır. Her gönderi kendi ortancanla karşılaştırılır.
- **Not ve deneme:** konu, ilk an, müzik ve özgün dosya eklersin. Denediğin şeyi, tutup tutmadığını yazarsın. Öğrendiğin kural olarak kalır.
- **Müzik:** kendi Reel'in oynarken müziğin nerede yükseldiğini, görüntünün aynı anda değişip değişmediğini ölçer. Ses ve görüntü kaydedilmez.
- **Kuyruk:** gönderiyi planlarsın. Saati gelince haber verir, metni kopyalar, siteyi açar. Paylaş düğmesine sen basarsın.
- **Obsidian:** defter `Belgeler\Sosyal Medya Defteri` klasörüne Markdown olarak da yazılır.

**Bot değildir.** Uygulama kendiliğinden gezmez, tıklamaz, beğenmez, cevap yazmaz, paylaşmaz.

Kuyruk, gönderi karnesi ve müzik ölçümü 2.1.0 kurulum dosyasından sonra eklendi. Denemek için kaynaktan derle.

## Yapay zekâ ile

`social-workbench.exe mcp` bilgisayarında bir MCP sunucusu açar. Claude, Cursor ya da Antigravity için gereken ayarı uygulama sana gösterir.

Yapay zekâ defteri okur, gönderiye bağladığın dosyaya bakar, değerlendirmesini yazar, deneme ve kural tutar. Şifreni, çerezlerini ve herkese açık olmayan videolarını göremez, paylaşım yapamaz.

## Kaynaktan derlemek

Windows 10 ya da 11, güncel [Rust](https://rustup.rs) ve MSVC derleme araçları gerekir. WebView2 Windows 11'de hazır gelir. Node yalnızca yardımcı betikler içindir.

```
git clone https://github.com/yalnizkodlamaci/SocialWorkbench
cd SocialWorkbench
cargo test
cargo build --release
```

Program `target\release\social-workbench.exe` olarak çıkar.

`SOCIAL_WORKBENCH_DENEME` ortam değişkenine boş bir klasör verirsen uygulama ve testler asıl defterine dokunmaz.

| Dosya | İçinde ne var |
|---|---|
| `cekirdek/canli_web.js` | Kendi profil sayfanı okur. Site değişirse burası düzeltilir |
| `cekirdek/kasa.rs`, `cekirdek/defter.rs` | Defter ve Markdown kopyası |
| `cekirdek/analiz.rs` | Kendi ortancanla karşılaştırma |
| `cekirdek/muzik.js` | Müzik ölçümü |
| `cekirdek/mcp.rs` | Yapay zekâ araçları |
| `moduller/<ad>/modul.js` | Her biri bir ekran |

## Sen de destek ol

Bu programı buraya kadar tek kişi getirdi, yapılacak çok şey var. Kod yazman şart değil: kur, dene, bozulan yeri [bildir](https://github.com/yalnizkodlamaci/SocialWorkbench/issues).

Kolay başlangıçlar:

- **Bir siteyi düzelt.** Site görünümünü değiştirince sayılar okunmaz olur. Okuyan dosya `cekirdek/canli_web.js`.
- **Çalışmayan siteyi bildir.** Hangi site, hangi sayfa, onu yaz.
- **Arayüzü İngilizceye çevir.** Yazılar `moduller/*/modul.js` ve `arayuz/` içinde.

Depoyu fork'la, değişikliğini yap, `cargo test` geçsin, pull request yolla. Büyük bir işse önce issue aç, aynı şeyi iki kişi yapmasın.

## Gizlilik

- Defterin ve oturumların bilgisayarında, `%APPDATA%\com.yalnizkodlamaci.socialworkbench` klasöründe kalır. Kullanım bilgisi ya da hata kaydı gönderilmez.
- Şifre ve çerez değeri okunmaz.
- Yalnızca açtığın sayfa okunur. Tek istisna Telegram: eklediğin kanalların herkese açık sayfası, giriş yapılmadan okunur.
- Kurulu uygulama açılırken bu depodaki son sürüme bakar.

## Lisans

[GPL-3.0-or-later](LICENSE), © 2026 Metehan Öztürk

Açtığı sitelerin hiçbiriyle bağlantısı yoktur.
