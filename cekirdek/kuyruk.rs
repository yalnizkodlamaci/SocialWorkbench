//! Zamanlanmış yayın kuyruğu: hem uygulama içi Kuyruk ekranı hem de arka plan otomasyonları
//! aynı `kuyruk.json` dosyasını kullanır; yapay zekâ da buraya MCP araçlarıyla yazar. Otomatik bot paylaşımı yerine
//! güvenli, tek tıkla yayınlama sağlar: gönderiyi her zaman kullanıcı paylaşır.

use crate::{
    hata::{Hata, Sonuc},
    kasa::{self, KasaVeri},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, path::PathBuf, sync::Mutex};

static KUYRUK_KILIT: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KuyrukOge {
    pub id: String,
    pub platform: String,
    /// Yerel saat: "2026-12-30 10:15"
    pub tarih_saat: String,
    pub baslik: String,
    pub metin: String,
    /// Gönderi yayınlanınca altına yazılacak ilk yorum (link gibi).
    pub ilk_yorum: String,
    pub dosya: String,
    pub muzik_notu: String,
    pub neden: String,
    /// "bekliyor" | "hazir" | "yayinlandi" | "iptal"
    pub durum: String,
    /// "kullanici" | "otomasyon"
    pub olusturan: String,
    pub olusturma: u64,
    pub yayinlanma: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KuyrukVeri {
    pub surum: u32,
    pub ogeler: Vec<KuyrukOge>,
}

pub fn kuyruk_yolu() -> PathBuf {
    kasa::kasa_klasoru().join("kuyruk.json")
}

fn dosya_kilidi() -> Option<fs::File> {
    let k = kasa::kasa_klasoru();
    let _ = fs::create_dir_all(&k);
    let f = fs::OpenOptions::new().create(true).truncate(false).write(true).open(k.join("kuyruk.kilit")).ok()?;
    f.lock().ok()?;
    Some(f)
}

fn oku(yol: &PathBuf) -> KuyrukVeri {
    let Ok(s) = fs::read_to_string(yol) else {
        return KuyrukVeri { surum: 1, ogeler: Vec::new() };
    };
    serde_json::from_str::<KuyrukVeri>(&s).unwrap_or(KuyrukVeri { surum: 1, ogeler: Vec::new() })
}

fn kaydet(yol: &PathBuf, veri: &KuyrukVeri) -> Sonuc<()> {
    if let Some(p) = yol.parent() {
        let _ = fs::create_dir_all(p);
    }
    let tmp = yol.with_extension("json.tmp");
    let metin = serde_json::to_string_pretty(veri).map_err(|e| Hata::yeni("veri", e.to_string()))?;
    fs::write(&tmp, metin).map_err(|e| Hata::yeni("dosya", format!("Kuyruk kaydedilemedi: {e}")))?;
    fs::rename(&tmp, yol).map_err(|e| Hata::yeni("dosya", format!("Kuyruk kaydedilemedi: {e}")))
}

fn sirala(ogeler: &mut [KuyrukOge]) {
    ogeler.sort_by(|a, b| {
        let sira = |d: &str| match d {
            "hazir" => 0,
            "bekliyor" => 1,
            "yayinlandi" => 2,
            _ => 3,
        };
        sira(&a.durum).cmp(&sira(&b.durum)).then_with(|| a.tarih_saat.cmp(&b.tarih_saat))
    });
}

pub fn yukle() -> KuyrukVeri {
    let _g = KUYRUK_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let mut v = oku(&kuyruk_yolu());
    v.surum = 1;
    sirala(&mut v.ogeler);
    v
}

/// Verilmeyen alan olduğu gibi kalır; yapay zekâ yalnızca saati değiştirirken metni silmesin.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct KuyrukGirdi {
    pub id: Option<String>,
    pub platform: Option<String>,
    pub tarih_saat: Option<String>,
    pub baslik: Option<String>,
    pub metin: Option<String>,
    pub ilk_yorum: Option<String>,
    pub dosya: Option<String>,
    pub muzik_notu: Option<String>,
    pub neden: Option<String>,
    pub olusturan: Option<String>,
}

/// Yapay zekâ metni bazen kod bloğunun içinde verir; çitler gönderiye karışmasın.
pub fn citsiz(s: &str) -> String {
    let s = s.trim();
    let ic = s.strip_prefix("```").and_then(|x| x.strip_suffix("```")).and_then(|x| x.split_once('\n')).filter(|(dil, _)| !dil.trim().contains(' '));
    ic.map_or(s, |(_, x)| x).trim().to_string()
}

/// "2026-12-30 10:15" (bilgisayarın saati) -> milisaniye. Yalnızca gün yazılırsa gece yarısıdır.
fn an(s: &str) -> Option<u64> {
    let p: Vec<u16> = s.trim().split(['-', ' ', ':', 'T']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let (gun, saat) = match p[..] {
        [y, a, g] => ((y, a, g), (0, 0)),
        [y, a, g, s, d] => ((y, a, g), (s, d)),
        _ => return None,
    };
    let kisa = |n: u16| u8::try_from(n).ok();
    let tarih = time::Date::from_calendar_date(gun.0.into(), time::Month::try_from(kisa(gun.1)?).ok()?, kisa(gun.2)?).ok()?;
    let z = tarih.with_hms(kisa(saat.0)?, kisa(saat.1)?, 0).ok()?;
    let kayma = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    u64::try_from(z.assume_offset(kayma).unix_timestamp()).ok().map(|n| n * 1000)
}

/// Paylaşılacağı ana göre uyarılar. Vakti geçmiş gönderi için an, şimdidir.
fn uyarilar(o: &KuyrukOge, hepsi: &[KuyrukOge], k: &KasaVeri, simdi: u64) -> Vec<String> {
    const GUN: u64 = 24 * 3_600_000;
    let mut l = Vec::new();
    let Some(t) = an(&o.tarih_saat).map(|t| t.max(simdi)).filter(|_| !matches!(o.durum.as_str(), "yayinlandi" | "iptal")) else { return l };
    if o.platform == "instagram" {
        let defterde = k.hesaplar.iter().filter(|h| h.id == "instagram").flat_map(|h| &h.istatistik.gonderiler).filter_map(|g| g.zaman());
        let kuyrukta = hepsi.iter().filter(|x| x.platform == "instagram" && x.id != o.id).filter_map(|x| match x.durum.as_str() {
            "yayinlandi" => x.yayinlanma,
            "iptal" => None,
            _ => an(&x.tarih_saat).map(|t| t.max(simdi)),
        });
        if let Some(d) = defterde.chain(kuyrukta).filter(|d| d.abs_diff(t) < GUN).min_by_key(|d| d.abs_diff(t)) {
            let ara = match d.abs_diff(t) / 3_600_000 {
                0 => "1 saatten az".to_string(),
                n => format!("{n} saat"),
            };
            l.push(format!("{} Instagram gönderisiyle arasında {ara} var. En az 24 saat olsun.", if d <= t { "Önceki" } else { "Sonraki" }));
        }
    }
    if o.platform == "linkedin" {
        let saat = kasa::yerel(t).split(' ').nth(1).unwrap_or("").to_string();
        if saat.as_str() >= "22:00" || saat.as_str() < "07:00" {
            l.push(format!("Saat {saat}, gece LinkedIn'e az kişi girer. Gündüz bir saat seç."));
        }
    }
    l
}

/// Kuyruktaki öğeler, her birinin yanında sıklık ve saat uyarılarıyla.
pub fn uyarili(v: &KuyrukVeri, k: &KasaVeri) -> Vec<Value> {
    let simdi = kasa::simdi_ms();
    v.ogeler
        .iter()
        .map(|o| {
            let mut j = json!(o);
            j["uyarilar"] = json!(uyarilar(o, &v.ogeler, k, simdi));
            j
        })
        .collect()
}

pub fn ekle_veya_guncelle(g: KuyrukGirdi) -> Sonuc<KuyrukOge> {
    let _g = KUYRUK_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kuyruk_yolu();
    let mut v = oku(&yol);
    v.surum = 1;
    let simdi = kasa::simdi_ms();

    let id = g.id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("k-{simdi}"));
    let sira = v.ogeler.iter().position(|x| x.id == id);
    let mut o = match sira {
        Some(n) => v.ogeler[n].clone(),
        None => KuyrukOge { id, durum: "bekliyor".into(), olusturan: g.olusturan.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "kullanici".into()), olusturma: simdi, ..Default::default() },
    };
    for (hedef, yeni) in [(&mut o.platform, g.platform), (&mut o.tarih_saat, g.tarih_saat), (&mut o.baslik, g.baslik), (&mut o.metin, g.metin), (&mut o.ilk_yorum, g.ilk_yorum), (&mut o.dosya, g.dosya), (&mut o.muzik_notu, g.muzik_notu), (&mut o.neden, g.neden)] {
        if let Some(y) = yeni {
            *hedef = citsiz(&y);
        }
    }
    o.platform = o.platform.to_lowercase();
    if !kasa::PLATFORMLAR.iter().any(|(id, _)| *id == o.platform) {
        return Err(Hata::yeni("veri", format!("Geçersiz platform: {}", o.platform)));
    }
    o.tarih_saat = an(&o.tarih_saat).map(kasa::yerel).ok_or_else(|| Hata::yeni("veri", "Tarih ve saat böyle yazılmalı: 2026-12-30 10:15"))?;
    if o.baslik.is_empty() {
        o.baslik = o.metin.chars().take(48).collect();
    }
    if o.baslik.is_empty() {
        return Err(Hata::yeni("veri", "Başlık veya gönderi metni yazmalısın."));
    }
    match sira {
        Some(n) => v.ogeler[n] = o.clone(),
        None => v.ogeler.push(o.clone()),
    }
    sirala(&mut v.ogeler);
    kaydet(&yol, &v)?;
    Ok(o)
}

pub fn durum_yaz(id: &str, durum: &str) -> Sonuc<KuyrukOge> {
    if !matches!(durum, "bekliyor" | "hazir" | "yayinlandi" | "iptal") {
        return Err(Hata::yeni("veri", format!("Geçersiz kuyruk durumu: {durum}")));
    }
    let _g = KUYRUK_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kuyruk_yolu();
    let mut v = oku(&yol);
    let oge = v.ogeler.iter_mut().find(|x| x.id == id).ok_or_else(|| Hata::yeni("veri", "Kuyruk öğesi bulunamadı."))?;
    oge.durum = durum.into();
    oge.yayinlanma = (durum == "yayinlandi").then(kasa::simdi_ms);
    let don = oge.clone();
    sirala(&mut v.ogeler);
    kaydet(&yol, &v)?;
    Ok(don)
}

pub fn sil(id: &str) -> Sonuc<()> {
    let _g = KUYRUK_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kuyruk_yolu();
    let mut v = oku(&yol);
    let once = v.ogeler.len();
    v.ogeler.retain(|x| x.id != id);
    if v.ogeler.len() == once {
        return Err(Hata::yeni("veri", "Kuyruk öğesi bulunamadı."));
    }
    kaydet(&yol, &v)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kuyruk_siralama_ve_durum() {
        let mut l = vec![
            KuyrukOge { id: "a".into(), tarih_saat: "2026-12-31 10:00".into(), durum: "bekliyor".into(), ..Default::default() },
            KuyrukOge { id: "b".into(), tarih_saat: "2026-12-30 10:00".into(), durum: "yayinlandi".into(), ..Default::default() },
            KuyrukOge { id: "c".into(), tarih_saat: "2026-12-30 09:00".into(), durum: "bekliyor".into(), ..Default::default() },
        ];
        sirala(&mut l);
        assert_eq!(l.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["c", "a", "b"]);
    }

    fn girdi(id: &str) -> KuyrukGirdi {
        KuyrukGirdi { id: Some(id.into()), platform: Some("X".into()), tarih_saat: Some("2026-12-30 9:05".into()), metin: Some(" metin ".into()), ilk_yorum: Some("link".into()), ..Default::default() }
    }

    #[test]
    fn verilmeyen_alan_silinmez_eski_dosya_acilir() {
        let eski: KuyrukVeri = serde_json::from_str(r#"{"surum":1,"ogeler":[{"id":"a","platform":"x","metin":"m","durum":"bekliyor"}]}"#).unwrap();
        assert_eq!(eski.ogeler[0].ilk_yorum, "");

        let o = ekle_veya_guncelle(girdi("t-alan")).unwrap();
        assert_eq!((o.platform.as_str(), o.tarih_saat.as_str(), o.metin.as_str(), o.baslik.as_str()), ("x", "2026-12-30 09:05", "metin", "metin"));
        let o = ekle_veya_guncelle(KuyrukGirdi { id: Some("t-alan".into()), tarih_saat: Some("2026-12-31 20:00".into()), ..Default::default() }).unwrap();
        assert_eq!((o.metin.as_str(), o.ilk_yorum.as_str(), o.tarih_saat.as_str()), ("metin", "link", "2026-12-31 20:00"));
        assert_eq!(["```text\nbir\niki\n```", "```\nbir\n```", "a ``` b", "düz"].map(citsiz), ["bir\niki", "bir", "a ``` b", "düz"]);
        for kotu in ["yarın", "2026-13-01 10:00", "2026-12-30 25:00", ""] {
            assert!(ekle_veya_guncelle(KuyrukGirdi { tarih_saat: Some(kotu.into()), ..girdi("t-kotu") }).is_err(), "{kotu}");
        }
        assert!(durum_yaz("t-alan", "yayinlandi").unwrap().yayinlanma.is_some() && durum_yaz("t-alan", "iptal").unwrap().yayinlanma.is_none());
        assert!(durum_yaz("t-alan", "paylas").is_err());
        sil("t-alan").unwrap();
        assert!(sil("t-alan").is_err() && !yukle().ogeler.iter().any(|x| x.id == "t-alan"));
    }

    #[test]
    fn siklik_ve_gece_uyarisi() {
        let oge = |id: &str, p: &str, z: &str| KuyrukOge { id: id.into(), platform: p.into(), tarih_saat: z.into(), durum: "bekliyor".into(), ..Default::default() };
        let (mut k, simdi) = (KasaVeri::yeni(), an("2026-12-31 12:00").unwrap());
        let ig = k.hesaplar.iter_mut().find(|h| h.id == "instagram").unwrap();
        ig.istatistik.gonderiler.push(kasa::Gonderi { url: "u".into(), tarih: an("2026-12-31 02:00"), ..Default::default() });
        let bak = |o: &KuyrukOge, l: &[KuyrukOge]| uyarilar(o, l, &k, simdi);

        let yakin = oge("a", "instagram", "2026-12-31 20:15");
        assert_eq!(bak(&yakin, &[]), ["Önceki Instagram gönderisiyle arasında 18 saat var. En az 24 saat olsun."]);
        assert!(bak(&oge("b", "instagram", "2027-01-01 20:15"), &[]).is_empty() && bak(&oge("b", "x", "2026-12-31 20:15"), &[]).is_empty());
        // Vakti geçen gönderi şimdi paylaşılacaktır; kuyruktaki sonraki gönderi de sayılır.
        let sonraki = oge("c", "instagram", "2027-01-02 10:00");
        assert!(bak(&oge("d", "instagram", "2027-01-01 20:15"), std::slice::from_ref(&sonraki))[0].starts_with("Sonraki Instagram gönderisiyle arasında 13 saat"));
        assert!(bak(&oge("e", "instagram", "2026-12-20 10:00"), &[])[0].contains("10 saat"));
        assert!(bak(&KuyrukOge { durum: "iptal".into(), ..yakin.clone() }, &[]).is_empty());

        assert!(bak(&oge("f", "linkedin", "2026-12-31 23:30"), &[])[0].starts_with("Saat 23:30, gece LinkedIn"));
        assert!(!bak(&oge("f", "linkedin", "2027-01-01 06:59"), &[]).is_empty() && bak(&oge("f", "linkedin", "2027-01-01 07:00"), &[]).is_empty());
    }
}
