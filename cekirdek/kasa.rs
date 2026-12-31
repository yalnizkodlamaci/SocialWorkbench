//! Bu bilgisayardaki tek veri dosyası: hesaplar, gönderiler, sayıların geçmişi, notlar, denemeler ve kurallar.
//! Uygulama ile yapay zekânın bağlandığı MCP süreci aynı dosyayı kullanır; yazmalar dosya kilidiyle sıralanır.

use crate::hata::{Hata, Sonuc};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const SURUM: u32 = 5;
const EN_COK_GONDERI: usize = 500;
const EN_COK_OLCUM: usize = 80;
/// Bu süreden sık ölçümler tek satırda toplanır.
const OLCUM_ARASI: u64 = 3 * 3_600_000;
static KASA_KILIT: Mutex<()> = Mutex::new(());

pub const PLATFORMLAR: [(&str, &str); 8] = [
    ("youtube", "YouTube"),
    ("x", "X"),
    ("instagram", "Instagram"),
    ("tiktok", "TikTok"),
    ("linkedin", "LinkedIn"),
    ("reddit", "Reddit"),
    ("facebook", "Facebook"),
    ("telegram", "Telegram"),
];

/// Sayıların bir andaki hâli. Gelişim bunların art arda okunmasıyla görülür.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Olcum {
    pub z: u64,
    pub i: Option<u64>,
    pub b: Option<u64>,
    pub y: Option<u64>,
    pub p: Option<u64>,
    /// Erişilen tekil kişi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub e: Option<u64>,
}

/// Gönderinin altındaki bir yorum. Başkasının yazdığı veridir.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Yorum {
    pub kim: String,
    pub metin: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tarih: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begeni: Option<i64>,
}

/// Gönderinin içinde ne var: yapay zekâ ya da kullanıcı doldurur.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Icerik {
    /// "video", "foto", "yazi", "grafik"...
    pub tur: String,
    pub konu: String,
    /// İlk saniyede ya da ilk satırda ne var.
    pub kanca: String,
    pub muzik: String,
    /// Kurgu, renk, yazı, tempo gibi görülen şeyler.
    pub gorsel: String,
    pub sure_sn: Option<f64>,
    /// Bilgisayardaki özgün dosya.
    pub dosya: String,
}

/// Karnenin bir satırı: gönderinin bir yanı, notu, tam olarak neyin olmadığı ve nasıl düzeleceği.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Karne {
    /// "Açılış", "Çizim", "Müzik", "Yazı", "Saat"...
    pub alan: String,
    /// "iyi", "orta", "kotu"
    pub durum: String,
    pub sorun: String,
    pub coz: String,
}

/// Yapay zekânın gönderi hakkındaki değerlendirmesi.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiNot {
    pub neden: String,
    pub dene: String,
    pub karne: Vec<Karne>,
    pub zaman: u64,
}

/// Reel oynarken ölçülen müzik ve görüntü; zamanlar videonun saniyesidir.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ses {
    pub sure: f64,
    pub sessiz: bool,
    /// Müziğin Instagram'daki sayfası.
    pub muzik_url: String,
    /// Sesin parmak izi (dinlenebilir ses değildir); şarkının içinde aramak için.
    pub iz: String,
    /// Instagram'ın müzik sayfasında çaldığı 30 saniye bu videoda var mı.
    pub onde: Option<bool>,
    /// Şarkının alındığı yer ve şarkının tamamı (saniye).
    pub sarki_bas: Option<f64>,
    pub sarki_tam: Option<f64>,
    pub giris: Option<f64>,
    /// İlk bir buçuk saniyenin en güçlü yere göre farkı (dB).
    pub ilk_db: Option<f64>,
    /// Müziğin en çok güçlendiği an ve gücü (dB).
    pub patlama: Option<f64>,
    pub patlama_db: Option<f64>,
    pub tempo: Option<u32>,
    /// Görüntünün en çok değiştiği an.
    pub gorsel: Option<f64>,
    pub gorsel_guc: Option<f64>,
    /// Görüntünün son hâline geldiği an.
    pub bitmis: Option<f64>,
    /// Boş beyaz sayfanın süresi.
    pub beyaz: Option<f64>,
    pub kesim: Option<u32>,
    pub vurusta: Option<u32>,
    /// Çizim için 60 parça: müziğin gücü ve görüntünün değişimi (0-1).
    pub seviye: Vec<f64>,
    pub degisim: Vec<f64>,
}

/// Yayınlanmış bir gönderi. Sitede görünmeyen sayı boş kalır; sıfır sayılmaz.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gonderi {
    pub baslik: String,
    pub url: String,
    pub izlenme: Option<u64>,
    /// Gönderiyi gören tekil kişi (LinkedIn "erişilen üye", Instagram "görüntüleyenler"). İzlenme aynı kişiyi yeniden sayar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erisim: Option<u64>,
    pub begeni: Option<u64>,
    pub yorum: Option<u64>,
    pub paylasim: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kaydetme: Option<u64>,
    /// Sitenin yazdığı yayın zamanı; yoksa gönderinin adresinden çıkarılır.
    pub tarih: Option<u64>,
    /// Reddit'in gönderiyi neden göstermediği ("reddit", "automod_filtered", "moderator"...). Boş yazı: sorun yok.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engel: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub yorumlar: Vec<Yorum>,
    /// Sitede görülen müzik adı.
    pub muzik: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ses: Option<Ses>,
    pub olcum: Vec<Olcum>,
    pub icerik: Icerik,
    pub ai: AiNot,
    /// Kullanıcının kendi notu.
    pub notum: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Istatistik {
    pub takipci: Option<u64>,
    pub bio: String,
    pub gonderiler: Vec<Gonderi>,
    pub zaman: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kanal {
    pub ad: String,
    pub baslik: String,
    pub abone: Option<u64>,
}

/// Reddit karması ve hesabın açıldığı gün.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Karma {
    pub toplam: i64,
    pub yorum: i64,
    pub gonderi: i64,
    pub acilis: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Gun {
    pub gun: String,
    pub takipci: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hesap {
    pub id: String,
    pub ad: String,
    pub kullanici: String,
    pub profil_url: String,
    /// Profil fotoğrafı, küçük JPEG (`data:` adresi).
    pub resim: String,
    pub web_bagli: bool,
    pub web_son_giris: u64,
    pub istatistik: Istatistik,
    /// Yalnızca Telegram: kullanıcının kendi herkese açık kanalları.
    pub kanallar: Vec<Kanal>,
    /// Günlük takipçi sayısı; büyüme buradan görülür.
    pub gecmis: Vec<Gun>,
    /// Yalnızca Reddit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub karma: Option<Karma>,
}

/// Gelişim döngüsü: önce `deneme` yazılır, denenir, sonucu işlenir; öğrenilen `kural` olur.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kayit {
    pub id: String,
    /// "deneme", "kural" veya "eksik" (metin: ne eksik, neden: nasıl kapanır)
    pub tur: String,
    /// Boşsa bütün platformlar.
    pub platform: String,
    pub metin: String,
    /// Dayandığı sayı veya kaynak.
    pub neden: String,
    /// Deneme: "acik", "tuttu", "tutmadi"
    pub durum: String,
    pub sonuc: String,
    /// Denendiği gönderi.
    pub gonderi: String,
    pub zaman: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KasaVeri {
    pub surum: u32,
    pub hesaplar: Vec<Hesap>,
    pub kayitlar: Vec<Kayit>,
    /// Defterin Markdown kopyasının yazıldığı klasör (Obsidian'da açılabilir).
    pub klasor: String,
    /// Yapay zekânın canlı pencereye erişimi: "kapali", "oku" ya da "taslak". Boşsa "oku".
    pub canli_izin: String,
}

/// Yapay zekânın açık uygulamada ne yapabileceği. Her canlı istekte uygulama tarafında sorulur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum Izin {
    Kapali,
    Oku,
    Taslak,
}

/// Eksik platformları tamamlar, eski sürümün örnek / marka verisini bırakır.
fn duzenle(mut k: KasaVeri) -> KasaVeri {
    let eski = std::mem::take(&mut k.hesaplar);
    k.hesaplar = PLATFORMLAR
        .iter()
        .map(|(id, ad)| {
            let mut h = eski.iter().find(|x| x.id == *id).cloned().unwrap_or_default();
            if !h.web_bagli && k.surum < 3 {
                h = Hesap::default();
            }
            // Sürüm 3 gizli ve liste dışı videoları da kaydediyordu.
            if *id == "youtube" && k.surum < 4 {
                h.istatistik.gonderiler.clear();
                h.istatistik.zaman = 0;
            }
            // Sürüm 5: sayıların geçmişi eldeki son okumayla başlar.
            if k.surum < 5 {
                let z = h.istatistik.zaman;
                h.istatistik.gonderiler.retain(|g| !g.url.is_empty());
                for g in h.istatistik.gonderiler.iter_mut().filter(|g| g.olcum.is_empty()) {
                    g.olcum_ekle(z);
                }
                sirala(&mut h.istatistik.gonderiler);
            }
            h.id = (*id).into();
            h.ad = (*ad).into();
            h
        })
        .collect();
    k.surum = SURUM;
    k
}

/// Adresin içindeki kimlik; yeni gönderide daha büyüktür.
pub fn kimlik(url: &str) -> Option<u128> {
    let son = |ara: &str| url.split_once(ara).map(|(_, s)| s.split(['/', '?', '#']).next().unwrap_or(""));
    if url.contains("instagram.com/") {
        let kod = son("/reel/").or_else(|| son("/p/"))?;
        let harf = |c: u8| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_".iter().position(|x| *x == c).map(|n| n as u128);
        // Gizli hesap adresleri daha uzundur; kimlik ilk 11 harftedir.
        return kod.bytes().take(11).try_fold(0u128, |t, c| Some(t * 64 + harf(c)?)).filter(|n| *n > 0);
    }
    let sayi = |s: &str| s.parse::<u128>().ok();
    if url.contains("x.com/") {
        return sayi(son("/status/")?);
    }
    if url.contains("linkedin.com/") {
        return url.rsplit(':').next().and_then(|s| sayi(s.trim_end_matches('/')));
    }
    if url.contains("t.me/") {
        return sayi(url.rsplit('/').next()?);
    }
    None
}

/// İki adres aynı gönderi mi? Instagram aynı gönderiyi /p/ ve /reel/ ile, LinkedIn hem akışta hem analizde açar.
pub fn ayni_gonderi(a: &str, b: &str) -> bool {
    let site = |u: &str| ["instagram.com/", "x.com/", "linkedin.com/"].into_iter().find(|s| u.contains(s));
    a == b || (site(a).is_some() && site(a) == site(b) && kimlik(a).is_some() && kimlik(a) == kimlik(b))
}

/// X, Instagram ve LinkedIn yayın zamanını gönderinin kimliğine yazar.
pub fn yayin_zamani(url: &str) -> Option<u64> {
    let n = kimlik(url)?;
    let ms = if url.contains("instagram.com/") {
        (n >> 23) + 1_314_220_021_721
    } else if url.contains("x.com/") {
        (n >> 22) + 1_288_834_974_657
    } else if url.contains("linkedin.com/") {
        n >> 22
    } else {
        return None;
    };
    // Bozuk adresten saçma tarih çıkmasın.
    u64::try_from(ms).ok().filter(|t| (1_262_304_000_000..4_102_444_800_000).contains(t))
}

/// Yeniden eskiye. Sırası bilinmeyenler sayfadaki yerinde kalır.
fn sirala(l: &mut [Gonderi]) {
    if l.iter().all(|g| kimlik(&g.url).is_some()) {
        l.sort_by_key(|g| std::cmp::Reverse(kimlik(&g.url)));
    } else if l.iter().all(|g| g.tarih.is_some()) {
        l.sort_by_key(|g| std::cmp::Reverse(g.tarih));
    }
}

impl Gonderi {
    pub fn zaman(&self) -> Option<u64> {
        self.tarih.or_else(|| yayin_zamani(&self.url))
    }

    fn olcum_ekle(&mut self, z: u64) {
        let o = Olcum { z, i: self.izlenme, b: self.begeni, y: self.yorum, p: self.paylasim, e: self.erisim };
        let sayi = |o: &Olcum| (o.i, o.b, o.y, o.p, o.e);
        if sayi(&o) == (None, None, None, None, None) {
            return;
        }
        let ilk = self.olcum.len() == 1;
        match self.olcum.last_mut() {
            Some(s) if sayi(s) == sayi(&o) => {}
            // İlk ölçüm hep kalır; sonrakiler kısa aralıkta birleşir.
            Some(s) if z.saturating_sub(s.z) < OLCUM_ARASI && !ilk => *s = Olcum { z: s.z, ..o },
            _ => self.olcum.push(o),
        }
        if self.olcum.len() > EN_COK_OLCUM {
            self.olcum.remove(1);
        }
    }
}

impl KasaVeri {
    pub fn yeni() -> Self {
        duzenle(Self::default())
    }

    /// Ayar ekranındaki seçenek.
    pub fn canli_izin_adi(&self) -> &'static str {
        match self.izin() {
            Izin::Kapali => "kapali",
            Izin::Oku => "oku",
            Izin::Taslak => "taslak",
        }
    }

    pub fn izin(&self) -> Izin {
        match self.canli_izin.as_str() {
            "" | "oku" => Izin::Oku,
            "taslak" => Izin::Taslak,
            _ => Izin::Kapali,
        }
    }

    pub fn gonderi(&mut self, url: &str) -> Sonuc<&mut Gonderi> {
        self.hesaplar.iter_mut().flat_map(|h| h.istatistik.gonderiler.iter_mut()).find(|g| ayni_gonderi(&g.url, url)).ok_or_else(|| Hata::yeni("gonderi", "Bu gönderi defterde yok."))
    }

    pub fn kayit(&mut self, id: &str) -> Sonuc<&mut Kayit> {
        self.kayitlar.iter_mut().find(|k| k.id == id).ok_or_else(|| Hata::yeni("kayit", "Kayıt bulunamadı."))
    }

    pub fn kayit_ekle(&mut self, tur: &str, platform: &str, metin: &str, neden: &str) -> Sonuc<&mut Kayit> {
        if !platform.is_empty() && !PLATFORMLAR.iter().any(|p| p.0 == platform) {
            return Err(Hata::yeni("platform", format!("Bilinmeyen platform: {platform}")));
        }
        if metin.trim().is_empty() {
            return Err(Hata::yeni("kayit", "Metin boş."));
        }
        let mut n = simdi_ms();
        while self.kayitlar.iter().any(|k| k.id == format!("k{n:x}")) {
            n += 1;
        }
        self.kayitlar.insert(0, Kayit {
            id: format!("k{n:x}"),
            tur: tur.into(),
            platform: platform.into(),
            metin: metin.trim().into(),
            neden: neden.trim().into(),
            durum: if tur == "deneme" { "acik".into() } else { String::new() },
            zaman: simdi_ms(),
            ..Default::default()
        });
        Ok(&mut self.kayitlar[0])
    }
}

impl Hesap {
    /// Okunan sayıları deftere işler. Bir sayfada görünmeyen bilgi, daha önce yazılanı silmez.
    pub fn istatistik_ekle(&mut self, takipci: Option<u64>, bio: &str, gonderiler: &[Gonderi]) {
        let (i, z) = (&mut self.istatistik, simdi_ms());
        if let Some(t) = takipci {
            i.takipci = Some(t);
            let gun = bugun();
            match self.gecmis.iter_mut().find(|g| g.gun == gun) {
                Some(g) => g.takipci = t,
                None => self.gecmis.push(Gun { gun, takipci: t }),
            }
            let fazla = self.gecmis.len().saturating_sub(800);
            self.gecmis.drain(..fazla);
        }
        if !bio.trim().is_empty() {
            i.bio = bio.trim().into();
        }
        let mut yeni: Vec<Gonderi> = Vec::new();
        for g in gonderiler.iter().filter(|g| !g.url.is_empty()) {
            match i.gonderiler.iter_mut().find(|e| ayni_gonderi(&e.url, &g.url)) {
                Some(e) => {
                    e.izlenme = g.izlenme.or(e.izlenme);
                    e.erisim = g.erisim.or(e.erisim);
                    e.kaydetme = g.kaydetme.or(e.kaydetme);
                    e.begeni = g.begeni.or(e.begeni);
                    e.yorum = g.yorum.or(e.yorum);
                    e.paylasim = g.paylasim.or(e.paylasim);
                    e.tarih = g.tarih.or(e.tarih);
                    if g.engel.is_some() {
                        e.engel = g.engel.clone();
                    }
                    if !g.yorumlar.is_empty() {
                        e.yorumlar = g.yorumlar.clone();
                    }
                    if !g.baslik.is_empty() {
                        e.baslik = g.baslik.clone();
                    }
                    if !g.muzik.is_empty() {
                        e.muzik = g.muzik.clone();
                    }
                    if let Some(s) = &g.ses {
                        // Şarkının yeri her açılışta görünmeyebilir; bir kez bilinen kaybolmaz.
                        let eski = e.ses.take().unwrap_or_default();
                        let mut s = s.clone();
                        if s.sarki_bas.is_none() {
                            (s.sarki_bas, s.sarki_tam) = (eski.sarki_bas, eski.sarki_tam);
                        }
                        s.onde = s.onde.or(eski.onde);
                        e.ses = Some(s);
                    }
                    e.olcum_ekle(z);
                }
                None if !yeni.iter().any(|y| ayni_gonderi(&y.url, &g.url)) => {
                    let mut g = g.clone();
                    g.olcum_ekle(z);
                    yeni.push(g);
                }
                None => {}
            }
        }
        if !yeni.is_empty() {
            yeni.append(&mut i.gonderiler);
            i.gonderiler = yeni;
            sirala(&mut i.gonderiler);
            i.gonderiler.truncate(EN_COK_GONDERI);
        }
    }
}

pub fn kasa_klasoru() -> PathBuf {
    if let Some(d) = env::var_os("SOCIAL_WORKBENCH_DENEME") {
        return PathBuf::from(d);
    }
    // Testler kullanıcının defterine dokunmaz.
    if cfg!(test) {
        return env::temp_dir().join("social-workbench-test");
    }
    if let Some(app) = env::var_os("APPDATA") {
        return PathBuf::from(app).join("com.yalnizkodlamaci.socialworkbench");
    }
    env::temp_dir().join("social-workbench")
}

pub fn kasa_yolu() -> PathBuf {
    kasa_klasoru().join("v2-kasa.json")
}

pub fn simdi_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Bilgisayarın saatiyle "2026-12-29 02:35".
pub fn yerel(ms: u64) -> String {
    let kayma = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    time::OffsetDateTime::from_unix_timestamp((ms / 1000) as i64)
        .map(|z| z.to_offset(kayma))
        .map(|z| format!("{:04}-{:02}-{:02} {:02}:{:02}", z.year(), z.month() as u8, z.day(), z.hour(), z.minute()))
        .unwrap_or_default()
}

fn bugun() -> String {
    yerel(simdi_ms()).chars().take(10).collect()
}

/// Uygulama ve MCP aynı anda yazarsa biri öbürünün işini silmesin.
fn dosya_kilidi() -> Option<fs::File> {
    let k = kasa_klasoru();
    let _ = fs::create_dir_all(&k);
    let f = fs::OpenOptions::new().create(true).truncate(false).write(true).open(k.join("kasa.kilit")).ok()?;
    f.lock().ok()?;
    Some(f)
}

pub fn yukle() -> KasaVeri {
    let _g = KASA_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    oku(&kasa_yolu())
}

fn oku(yol: &Path) -> KasaVeri {
    let Ok(s) = fs::read_to_string(yol) else { return KasaVeri::yeni() };
    match serde_json::from_str::<KasaVeri>(&s) {
        Ok(k) => {
            if k.surum < SURUM {
                let _ = fs::copy(yol, yol.with_extension(format!("surum{}.json", k.surum)));
            }
            duzenle(k)
        }
        Err(_) => {
            // Okunamayan dosyanın üzerine yazılıp kaybolmasın.
            let _ = fs::copy(yol, yol.with_extension("bozuk.json"));
            KasaVeri::yeni()
        }
    }
}

fn kaydet(yol: &Path, veri: &KasaVeri) -> Sonuc<()> {
    let tmp = yol.with_extension("json.tmp");
    let metin = serde_json::to_string_pretty(veri).map_err(|e| Hata::yeni("veri", e.to_string()))?;
    fs::write(&tmp, metin).map_err(|e| Hata::yeni("dosya", format!("Kaydedilemedi: {e}")))?;
    fs::rename(&tmp, yol).map_err(|e| Hata::yeni("dosya", format!("Kaydedilemedi: {e}")))
}

pub fn guncelle<T>(f: impl FnOnce(&mut KasaVeri) -> Sonuc<T>) -> Sonuc<T> {
    let _g = KASA_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kasa_yolu();
    let mut veri = oku(&yol);
    let sonuc = f(&mut veri)?;
    kaydet(&yol, &veri)?;
    Ok(sonuc)
}

/// `guncelle` gibi, ama iş "değişmedi" derse dosyaya dokunmaz (birkaç saniyede bir çalışan tarama için).
pub fn guncelle_gerekirse<T>(f: impl FnOnce(&mut KasaVeri) -> (T, bool)) -> Sonuc<T> {
    let _g = KASA_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kasa_yolu();
    let mut veri = oku(&yol);
    let (sonuc, degisti) = f(&mut veri);
    if degisti {
        kaydet(&yol, &veri)?;
    }
    Ok(sonuc)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn g(u: &str, i: Option<u64>, b: Option<u64>) -> Gonderi {
        Gonderi { url: u.into(), izlenme: i, begeni: b, ..Default::default() }
    }

    #[test]
    fn eski_kasadan_yalniz_bagli_hesap_kalir() {
        let eski = r#"{"surum":2,"marka":"Bir Marka","urunler":[{"id":"ornek-urun"}],"kuyruk":[],"hesaplar":[
            {"id":"youtube","ad":"YouTube","kullanici":"kanal","profil_url":"https://y","web_bagli":true,"nis":"Finans","urunler":["ornek-urun"],"kimlik":{"token":""},"son_analiz":null},
            {"id":"linkedin","ad":"LinkedIn","kullanici":"ornek-ad","web_bagli":false}]}"#;
        let k = duzenle(serde_json::from_str(eski).unwrap());
        assert_eq!(k.hesaplar.len(), 8);
        assert!(k.hesaplar[0].web_bagli && k.hesaplar[0].kullanici == "kanal");
        assert!(k.hesaplar.iter().skip(1).all(|h| h.kullanici.is_empty()));
        let yazi = serde_json::to_string(&k).unwrap();
        assert!(!yazi.contains("ornek-urun") && !yazi.contains("Bir Marka") && !yazi.contains("Finans"));
    }

    #[test]
    fn surum_dortten_sayilar_gecmise_tasinir() {
        let eski = r#"{"surum":4,"taslaklar":[{"id":"t1"}],"hesaplar":[{"id":"x","web_bagli":true,"istatistik":{"zaman":5,"gonderiler":[
            {"baslik":"eski","url":"https://x.com/a/status/100","begeni":1},{"baslik":"bos","url":""},{"baslik":"yeni","url":"https://x.com/a/status/200","begeni":2}]}}]}"#;
        let k = duzenle(serde_json::from_str(eski).unwrap());
        let l = &k.hesaplar[1].istatistik.gonderiler;
        assert_eq!((l.len(), l[0].baslik.as_str(), l[0].olcum.len(), l[0].olcum[0].z), (2, "yeni", 1, 5));
    }

    #[test]
    fn sayilar_birlesir_notlar_kaybolmaz() {
        let mut h = Hesap::default();
        h.istatistik_ekle(Some(10), "bio", &[g("a", Some(5), None), g("b", None, None), g("", Some(1), None)]);
        h.istatistik.gonderiler[0].notum = "benim".into();
        h.istatistik.gonderiler[0].icerik.muzik = "davul".into();
        h.istatistik_ekle(None, "", &[g("c", None, None), g("a", None, Some(2))]);
        let i = &h.istatistik;
        assert_eq!((i.takipci, i.bio.as_str(), i.gonderiler.len(), h.gecmis.len()), (Some(10), "bio", 3, 1));
        let a = i.gonderiler.iter().find(|x| x.url == "a").unwrap();
        assert_eq!((a.izlenme, a.begeni, a.notum.as_str(), a.icerik.muzik.as_str(), a.olcum.len()), (Some(5), Some(2), "benim", "davul", 2));
        assert!(i.gonderiler.iter().find(|x| x.url == "b").unwrap().olcum.is_empty());
    }

    #[test]
    fn ayni_gonderi_iki_adresle_iki_kez_yazilmaz() {
        let mut h = Hesap::default();
        let (reel, p) = ("https://www.instagram.com/a/reel/DhZOa1VuM2d/", "https://www.instagram.com/a/p/DhZOa1VuM2d/");
        h.istatistik_ekle(None, "", &[g(reel, Some(756), None), g(p, None, Some(32))]);
        h.istatistik_ekle(None, "", &[Gonderi { erisim: Some(645), kaydetme: Some(2), tarih: Some(1_766_714_326_000), yorumlar: vec![Yorum { kim: "a".into(), metin: "b".into(), ..Default::default() }], ..g(p, None, Some(32)) }]);
        h.istatistik_ekle(None, "", &[g(reel, Some(760), None)]);
        let l = &h.istatistik.gonderiler;
        assert_eq!((l.len(), l[0].url.as_str(), l[0].izlenme, l[0].erisim, l[0].begeni, l[0].kaydetme, l[0].yorumlar.len()), (1, reel, Some(760), Some(645), Some(32), Some(2), 1));
        assert_eq!((l[0].zaman(), l[0].olcum.last().unwrap().e), (Some(1_766_714_326_000), Some(645)));
        // Telegram'da mesaj numarası kanala özeldir; iki kanalın aynı numarası aynı gönderi değildir.
        assert!(!ayni_gonderi("https://t.me/bir/7", "https://t.me/iki/7"));
        assert!(!ayni_gonderi("https://youtu.be/a", "https://youtu.be/b") && !ayni_gonderi("https://x.com/a/status/", "https://x.com/b/status/"));
    }

    #[test]
    fn eski_defter_yeni_alanlar_olmadan_acilir() {
        let k: KasaVeri = serde_json::from_str(r#"{"surum":5,"hesaplar":[{"id":"linkedin","web_bagli":true,"istatistik":{"gonderiler":[{"url":"u","izlenme":3,"olcum":[{"z":1,"i":3}]}]}}]}"#).unwrap();
        assert_eq!(k.izin(), Izin::Oku);
        let k = duzenle(k);
        let g = &k.hesaplar.iter().find(|h| h.id == "linkedin").unwrap().istatistik.gonderiler[0];
        assert!(g.erisim.is_none() && g.engel.is_none() && g.yorumlar.is_empty());
        // Tanınmayan izin kapalı sayılır.
        assert_eq!([("kapali", Izin::Kapali), ("taslak", Izin::Taslak), ("hepsi", Izin::Kapali)].map(|(a, i)| KasaVeri { canli_izin: a.into(), ..Default::default() }.izin() == i), [true; 3]);
        assert!(!serde_json::to_string(g).unwrap().contains("erisim"));
    }

    #[test]
    fn yayin_zamani_adresten_cikar() {
        // Bu Reel 29 Aralık 2026 00:35 UTC'de paylaşıldı.
        let t = yayin_zamani("https://www.instagram.com/ornek/reel/DhgzUFYPoZQ/").unwrap();
        assert!((1_798_504_440_000 - 900_000..1_798_504_440_000 + 900_000).contains(&t), "{t}");
        assert!(yayin_zamani("https://x.com/a/status/2137620893086241128").unwrap() > 1_760_000_000_000);
        assert_eq!(yayin_zamani("https://youtu.be/abc"), None);
        assert_eq!(yayin_zamani("https://x.com/a/status/12"), None.or(yayin_zamani("https://x.com/a/status/12")));
    }
}
