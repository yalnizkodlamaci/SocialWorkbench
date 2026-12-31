# Social Workbench

[English](README.md)

Sosyal medya sitelerini tek pencerede açan, ne paylaştığının ve nasıl gittiğinin defterini tutan Windows uygulaması. Yapay zekâ defteri okuyup sırada ne deneyeceğini söyleyebilir.

[**Windows için indir**](https://github.com/yalnizkodlamaci/SocialWorkbench/releases/latest/download/SocialWorkbench-Setup.exe) · [Tanıtım sayfası](https://yalnizkodlamaci.com/social-workbench.html)

![Örnek gönderilerle defter](docs/ekran.webp)

Kurulum dosyası imzalı değil, Windows ilk açılışta uyarı gösterebilir.

**Sen de destek olmak istemez misin?** [Buradan başla](#sen-de-destek-ol).

## Ne yapar?

- **Siteler:** YouTube, X, Instagram, TikTok, LinkedIn, Reddit, Facebook ve Telegram uygulamanın içinde olduğu gibi açılır. Bir kez giriş yaparsın, oturum bilgisayarında kalır.
- **Defter:** kendi profiline girince gördüğün gönderiler ve sayılar yazılır. Her gönderi kendi ortancanla karşılaştırılır. Sayıların ne kadar eski olduğu her hesapta yazar, **Tüm Profilleri Yenile** kendi profil sayfalarını yeniden okur.
- **Not ve deneme:** konu, ilk an, müzik ve özgün dosya eklersin. Denediğin şeyi, tutup tutmadığını yazarsın. Öğrendiğin kural olarak kalır.
- **Müzik:** kendi Reel'in oynarken müziğin nerede yükseldiğini, görüntünün aynı anda değişip değişmediğini ölçer. Ses ve görüntü kaydedilmez.
- **Kuyruk:** gönderiyi ve altına yazacağın ilk yorumu planlarsın. Saati gelince haber verir, düz metni kopyalar, siteyi açar. Instagram'da 24 saatten sık gönderiyi ve LinkedIn'de gece saatini söyler. Paylaş düğmesine sen basarsın.
- **Obsidian:** defter `Belgeler\Sosyal Medya Defteri` klasörüne Markdown olarak da yazılır.

**Bot değildir.** Uygulama kendiliğinden beğenmez, takip etmez, cevap yazmaz, paylaşmaz. Sayfaları yalnızca kendi profillerini okumak için açar: ya sen yenilersin ya da izin verdiğin yapay zekâ ister. Ne okunduğu pencerenin altında yazar, oradan durdurursun.

## Yapay zekâ ile

`social-workbench.exe mcp` bilgisayarında bir MCP sunucusu açar. Claude, Cursor ya da Antigravity için gereken ayarı uygulama sana gösterir.

Yapay zekâ defteri okur, gönderiye bağladığın dosyaya bakar, değerlendirmesini yazar, deneme ve kural tutar, kuyruğa gönderi ekler.

Uygulama açıkken canlı da okuyabilir. Ne kadarına izin verdiğini **Yapay Zekâ** ekranında sen seçersin:

| İzin | Yapay zekâ ne yapabilir |
|---|---|
| Yalnız Defter (Kapalı) | Son kayıtlı defteri okur |
| Canlı Okuma + Canlı Gezinti (varsayılan) | Profillerini yeniler; gönderi, yorum, analiz ve Reddit kutusunu okur; **açık oturumlu sitelerde canlı gezer** (sayfaya git, kaydır, akış/metin oku, gerçek WebView2 ekran görüntüsü al, salt-okunur gezinti tıkla) |
| Canlı Gezinti + Taslak Hazırlama | Ek olarak sitenin yazma ekranını metinle doldurur. Sen onaylar, sitenin Paylaş düğmesine sen basarsın |

Canlı gezinti araçları: `live_navigate`, `live_scroll`, `live_read_page`, `live_screenshot`, `live_click`. Canlı okuma ve taslak araçları: `live_status`, `live_refresh`, `live_read`, `live_draft`. Kuyruk araçları: `list_queue`, `upsert_queue`, `set_queue_status`, `delete_queue`.

Yapay zekânın süreci uygulamayla yalnızca `127.0.0.1` üzerinden konuşur; anahtar her açılışta yenilenir, uygulama kapanınca silinir. Yapay zekâ şifreni, çerezlerini, hesap güvenliği sayfalarını ve özel mesajlarını (`/direct`, `/messages`, `/messaging`) göremez; paylaşma, beğenme, takip etme, silme veya cevap gönderme yapamaz. Kalıcı kural ve hafıza notları doğrudan Obsidian kasanda (`Belgeler\Sosyal Medya Defteri`) tutulur.

## Kaynaktan derlemek

Windows 10 ya da 11, güncel [Rust](https://rustup.rs) ve MSVC derleme araçları gerekir. WebView2 Windows 11'de hazır gelir. Node yalnızca yardımcı betikler içindir.

```
git clone https://github.com/yalnizkodlamaci/SocialWorkbench
cd SocialWorkbench
cargo test
cargo build --release
```

Program `target\release\social-workbench.exe` olarak çıkar.

Testler geçici bir klasör kullanır. `SOCIAL_WORKBENCH_DENEME` ortam değişkenine boş bir klasör verirsen uygulama da asıl defterine dokunmaz.

| Dosya | İçinde ne var |
|---|---|
| `cekirdek/canli_web.js`, `cekirdek/okuma.js` | Kendi profilini, gönderilerini, yorumlarını ve analizlerini okur. Site değişirse burası düzeltilir |
| `cekirdek/okuyucu.rs`, `cekirdek/gezgin.rs` | Yenilemede sayfaları açar; canlı WebView gezintisi ve gerçek WebView2 ekran görüntüsü alır |
| `cekirdek/kopru.rs`, `cekirdek/taslak.rs` | Yapay zekâya yerel köprü ve onayını bekleyen taslak |
| `cekirdek/kasa.rs`, `cekirdek/defter.rs` | Defter ve Markdown kopyası |
| `cekirdek/analiz.rs` | Kendi ortancanla karşılaştırma |
| `cekirdek/muzik.js` | Müzik ölçümü |
| `cekirdek/mcp.rs` | Yapay zekâ araçları |
| `moduller/<ad>/modul.js` | Her biri bir ekran |

## Sen de destek ol

Bu programı buraya kadar tek kişi getirdi, yapılacak çok şey var. Kod yazman şart değil: kur, dene, bozulan yeri [bildir](https://github.com/yalnizkodlamaci/SocialWorkbench/issues).

Kolay başlangıçlar:

- **Bir siteyi düzelt.** Site görünümünü değiştirince sayılar okunmaz olur. Okuyan dosyalar `cekirdek/canli_web.js` ve `cekirdek/okuma.js`.
- **Çalışmayan siteyi bildir.** Hangi site, hangi sayfa, onu yaz.
- **Arayüzü İngilizceye çevir.** Yazılar `moduller/*/modul.js` ve `arayuz/` içinde.

Depoyu fork'la, değişikliğini yap, `cargo test` geçsin, pull request yolla. Büyük bir işse önce issue aç, aynı şeyi iki kişi yapmasın.

## Gizlilik

- Defterin ve oturumların bilgisayarında, `%APPDATA%\com.yalnizkodlamaci.socialworkbench` klasöründe kalır. Kullanım bilgisi ya da hata kaydı gönderilmez.
- Şifre ve çerez değeri okunmaz.
- Yalnızca açtığın sayfalar ile kendi profillerin, gönderilerin ve analizlerin okunur. Telegram'da eklediğin kanalların herkese açık sayfası, giriş yapılmadan okunur.
- Siteler sayfalarının programla okunmasını istemeyebilir, çok sık yenilemek hesabını riske atabilir. Yapay zekâ aynı profili üç dakikadan sık yeniletemez, bir saatte 60 sayfadan çok açtıramaz.
- Kurulu uygulama açılırken bu depodaki son sürüme bakar.

## Lisans

[GPL-3.0-or-later](LICENSE), © 2026 Metehan Öztürk

Açtığı sitelerin hiçbiriyle bağlantısı yoktur.
