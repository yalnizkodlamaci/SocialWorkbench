//! Zamanlanmış yayın kuyruğu: hem uygulama içi Kuyruk ekranı hem de arka plan otomasyonları
//! aynı `kuyruk.json` dosyasını kullanır. Otomatik bot paylaşımı yerine güvenli, tek tıkla yayınlama sağlar.

use crate::{
    hata::{Hata, Sonuc},
    kasa,
};
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct KuyrukGirdi {
    pub id: Option<String>,
    pub platform: String,
    pub tarih_saat: String,
    pub baslik: String,
    pub metin: String,
    pub dosya: String,
    pub muzik_notu: String,
    pub neden: String,
    pub olusturan: Option<String>,
}

pub fn ekle_veya_guncelle(g: KuyrukGirdi) -> Sonuc<KuyrukOge> {
    let platform = g.platform.trim().to_lowercase();
    if !kasa::PLATFORMLAR.iter().any(|(id, _)| *id == platform) {
        return Err(Hata::yeni("veri", format!("Geçersiz platform: {platform}")));
    }
    let tarih_saat = g.tarih_saat.trim().to_string();
    if tarih_saat.len() < 10 {
        return Err(Hata::yeni("veri", "Tarih ve saat boş olamaz (ör. 2026-12-30 10:15)."));
    }
    let baslik = g.baslik.trim().to_string();
    let metin = g.metin.trim().to_string();
    if baslik.is_empty() && metin.is_empty() {
        return Err(Hata::yeni("veri", "Başlık veya gönderi metni yazmalısın."));
    }

    let _g = KUYRUK_KILIT.lock().unwrap();
    let _d = dosya_kilidi();
    let yol = kuyruk_yolu();
    let mut v = oku(&yol);
    v.surum = 1;
    let simdi = kasa::simdi_ms();

    let id = g.id.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| format!("k-{simdi}"));
    let oge = if let Some(mevcut) = v.ogeler.iter_mut().find(|x| x.id == id) {
        mevcut.platform = platform;
        mevcut.tarih_saat = tarih_saat;
        mevcut.baslik = if baslik.is_empty() { metin.chars().take(48).collect() } else { baslik };
        mevcut.metin = metin;
        mevcut.dosya = g.dosya.trim().to_string();
        mevcut.muzik_notu = g.muzik_notu.trim().to_string();
        mevcut.neden = g.neden.trim().to_string();
        mevcut.clone()
    } else {
        let yeni = KuyrukOge {
            id,
            platform,
            tarih_saat,
            baslik: if baslik.is_empty() { metin.chars().take(48).collect() } else { baslik },
            metin,
            dosya: g.dosya.trim().to_string(),
            muzik_notu: g.muzik_notu.trim().to_string(),
            neden: g.neden.trim().to_string(),
            durum: "bekliyor".into(),
            olusturan: g.olusturan.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "kullanici".into()),
            olusturma: simdi,
            yayinlanma: None,
        };
        v.ogeler.push(yeni.clone());
        yeni
    };

    sirala(&mut v.ogeler);
    kaydet(&yol, &v)?;
    Ok(oge)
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
    if durum == "yayinlandi" {
        oge.yayinlanma = Some(kasa::simdi_ms());
    }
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
    v.ogeler.retain(|x| x.id != id);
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
}
