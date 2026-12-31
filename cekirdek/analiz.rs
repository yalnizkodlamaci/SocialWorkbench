//! Defterdeki sayılardan çıkan özet ve her gönderi için kısa kontrol listesi.
//! Yalnızca okunan veriyi söyler; sayılar küçükse iyi / kötü demez.

use crate::kasa::{self, Gonderi, Hesap, Karne, Ses};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

/// Bunun altındaki ortancada fark tesadüf sayılır.
const EN_AZ_ORTANCA: u64 = 10;

/// Gönderinin karşılaştırma ölçüsü: izlenme varsa o, yoksa beğeni.
fn olcu(g: &Gonderi, izlenmeli: bool) -> Option<u64> {
    if izlenmeli { g.izlenme } else { g.begeni }
}

fn izlenmeli_mi(gs: &[Gonderi]) -> bool {
    !gs.is_empty() && gs.iter().filter(|g| g.izlenme.is_some()).count() * 2 >= gs.len()
}

fn ortanca(mut v: Vec<u64>) -> Option<u64> {
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

pub fn hesap_ozeti(h: &Hesap) -> Value {
    let gs = &h.istatistik.gonderiler;
    let izlenmeli = izlenmeli_mi(gs);
    let mut sirali: Vec<&Gonderi> = gs.iter().filter(|g| olcu(g, izlenmeli).is_some()).collect();
    sirali.sort_by_key(|g| std::cmp::Reverse(olcu(g, izlenmeli)));
    let orta = ortanca(sirali.iter().filter_map(|g| olcu(g, izlenmeli)).collect());

    // İki grupta da en az 4 gönderi varsa karşılaştırılır.
    let mut farklar = Vec::new();
    let mut kiyas = |ad: &str, f: &dyn Fn(&Gonderi) -> bool| {
        let (a, b): (Vec<&Gonderi>, Vec<&Gonderi>) = sirali.iter().copied().partition(|g| f(g));
        let deger = |l: &[&Gonderi]| ortanca(l.iter().filter_map(|g| olcu(g, izlenmeli)).collect()).unwrap_or(0);
        if a.len() >= 4 && b.len() >= 4 {
            farklar.push(json!({ "ozellik": ad, "olan_ortanca": deger(&a), "olmayan_ortanca": deger(&b), "olan_adet": a.len(), "olmayan_adet": b.len() }));
        }
    };
    kiyas("etiket (#) var", &|g| g.baslik.contains('#'));
    kiyas("soru soruyor", &|g| soru_mu(&g.baslik));
    kiyas("rakam geçiyor", &|g| g.baslik.chars().any(|c| c.is_ascii_digit()));
    kiyas("60 karakterden kısa", &|g| g.baslik.chars().count() < 60);

    let degisim = match (h.gecmis.first(), h.gecmis.last()) {
        (Some(a), Some(b)) if a.gun != b.gun => json!({ "baslangic": a, "son": b, "fark": b.takipci as i64 - a.takipci as i64 }),
        _ => Value::Null,
    };
    json!({
        "olcu": if izlenmeli { "izlenme" } else { "begeni" },
        "olculen_gonderi": sirali.len(),
        "ortanca": orta,
        "farklar": farklar,
        "takipci_degisimi": degisim,
        "veri_az": sirali.len() < 8 || orta.unwrap_or(0) < EN_AZ_ORTANCA,
    })
}

/// Soru işareti konmamış soruları da tanır ("who should i draw next", "sizce düşer mi").
fn soru_mu(s: &str) -> bool {
    static SORU: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\?|\b(who|what|which)( \w+){0,4} (next|should|would|do you)\b|\bshould i\b|\bwho remembers\b|\b(anyone|did|do) (else|u|you)\b|\b(sence|sizce|hangisi|hangi|ne dersin\w*|ne düşünüyorsun\w*|m[ıiuü])\b").unwrap()
    });
    SORU.is_match(s)
}

/// Reddit gönderiyi neden göstermiyor. Yazarı kendi gönderisini hep görür, bu yüzden ayrıca söylenir.
pub fn engel_yazisi(engel: &str) -> Option<&'static str> {
    Some(match engel {
        "" => return None,
        "reddit" => "Reddit'in filtresine takılmış, senden başka kimse görmüyor. Moderatörler onaylarsa açılır.",
        "automod_filtered" => "AutoModerator bekletiyor. Moderatörler onaylayınca görünür.",
        "moderator" => "Moderatörler kaldırmış.",
        "deleted" | "author" => "Silinmiş.",
        _ => "Reddit kaldırmış.",
    })
}

fn linkli(s: &str) -> bool {
    ["http", "youtu.be/", "youtube.com/", "t.me/", ".com/"].iter().any(|k| s.contains(k))
}

/// "8,3" saniye; şarkının içindeki yer için "1:07".
fn sn(x: f64) -> String {
    format!("{x:.1}").trim_end_matches(".0").replace('.', ",")
}

fn dakika(x: f64) -> String {
    let t = x.max(0.0).round() as u64;
    format!("{}:{:02}", t / 60, t % 60)
}

/// Müzik videoda nasıl durmuş: ölçülen sayılardan çıkan, videoya bakınca doğrulanabilen satırlar.
pub fn ses_yorumu(s: &Ses) -> Vec<Karne> {
    let mut l: Vec<Karne> = Vec::new();
    let mut yaz = |alan: &str, durum: &str, sorun: String, coz: String| l.push(Karne { alan: alan.into(), durum: durum.into(), sorun, coz });
    if s.sessiz {
        yaz("Müzik", "kotu", "Videoda duyulan bir ses yok.".into(), "Oyunun kendi müziğini ekle.".into());
    }
    if let Some(b) = s.sarki_bas {
        let tam = s.sarki_tam.filter(|t| *t > 0.0).map(|t| format!(" Şarkı {} sürüyor.", dakika(t))).unwrap_or_default();
        yaz("Alınan kısım", "bilgi", format!("Şarkının {} ile {} arasını almışsın.{tam}", dakika(b), dakika(b + s.sure)), String::new());
    }
    match s.onde {
        Some(true) => yaz("Bilinen yeri", "iyi", "Instagram'ın bu şarkıda öne çıkardığı bölüm videonda var.".into(), String::new()),
        Some(false) => yaz("Bilinen yeri", "orta", "Instagram'ın bu şarkıda öne çıkardığı bölüm videonda yok.".into(), "Müziği seçerken Instagram'ın ilk gösterdiği yeri de dene.".into()),
        None => {}
    }
    if !s.sessiz {
        match (s.giris, s.ilk_db) {
            (Some(g), _) if g > 0.5 => yaz("Giriş", "kotu", format!("İlk {} saniye ses yok.", sn(g)), "Müzik ilk kareyle birlikte başlasın.".into()),
            (_, Some(d)) if d < -12.0 => yaz("Giriş", "kotu", "Müzik çok kısık giriyor. İlk saniyede kulağa bir şey gelmiyor.".into(), "Şarkının daha dolu bir yerinden başlat.".into()),
            (_, Some(d)) if d < -7.0 => yaz("Giriş", "orta", "Müzik kısık giriyor, asıl gücü sonra geliyor.".into(), "Birkaç saniye ilerisinden başlat.".into()),
            (_, Some(_)) => yaz("Giriş", "iyi", "Müzik ilk andan dolu giriyor.".into(), String::new()),
            _ => {}
        }
        if let (Some(p), Some(guc)) = (s.patlama, s.patlama_db) {
            // Belirgin bir görüntü sıçraması yoksa çizimin son hâline geldiği an esas alınır.
            let hedef = s.gorsel.filter(|_| s.gorsel_guc.unwrap_or(0.0) >= 12.0).map(|g| (g, "görüntü en çok")).or(s.bitmis.filter(|b| *b > 1.0).map(|b| (b, "çizim son hâline")));
            let olay = |g: f64, ne: &str| if ne.starts_with("çizim") { format!("çizim son hâline {}. saniyede geliyor", sn(g)) } else { format!("görüntü en çok {}. saniyede değişiyor", sn(g)) };
            if guc < 4.0 {
                yaz("Uyum", "orta", "Müzik baştan sona aynı güçte. Çizimin çıktığı anı vurgulayan bir yükseliş yok.".into(), "Şarkının güçlendiği yeri al, o an çizimin bittiği ana gelsin.".into());
            } else if let Some((g, ne)) = hedef {
                let fark = p - g;
                let cumle = format!("Müzik {}. saniyede güçleniyor, {}.", sn(p), olay(g, ne));
                if fark.abs() <= 0.4 {
                    yaz("Uyum", "iyi", format!("{cumle} Denk gelmiş."), String::new());
                } else {
                    let coz = match s.sarki_bas {
                        Some(b) if b + fark >= 0.0 => format!("Şarkıyı {} yerine {} civarından başlat, ikisi üst üste gelir.", dakika(b), dakika(b + fark)),
                        _ if fark > 0.0 => format!("Şarkıyı {} saniye ilerisinden başlat, ikisi üst üste gelir.", sn(fark)),
                        _ => format!("Görüntüdeki o anı {}. saniyeye çek.", sn(p)),
                    };
                    yaz("Uyum", if fark.abs() <= 1.2 { "orta" } else { "kotu" }, format!("{cumle} Arada {} saniye var.", sn(fark.abs())), coz);
                }
            } else {
                yaz("Uyum", "bilgi", format!("Müzik {}. saniyede güçleniyor.", sn(p)), String::new());
            }
        }
        if let (Some(k), Some(v)) = (s.kesim, s.vurusta)
            && k >= 4
        {
            let oran = v as f64 / k as f64;
            yaz("Kesimler", if oran >= 0.6 { "iyi" } else if oran >= 0.35 { "orta" } else { "kotu" }, format!("{k} sert geçişin {v} tanesi müziğin vuruşuna denk geliyor."), if oran >= 0.6 { String::new() } else { "Geçişleri vuruşa oturt.".into() });
        }
        if let Some(t) = s.tempo {
            let hiz = if t < 85 { "yavaş" } else if t < 125 { "orta" } else { "hızlı" };
            yaz("Tempo", "bilgi", format!("Dakikada yaklaşık {t} vuruş, {hiz}."), String::new());
        }
    }
    if let Some(b) = s.beyaz.filter(|b| *b >= 0.3) {
        yaz("Açılış", "kotu", format!("İlk {} saniye ekranın neredeyse tamamı beyaz.", sn(b)), "Bitmiş çizimle aç.".into());
    }
    l
}

/// Her gönderinin durumu ve gözden geçirilecek noktalar. Sıra gönderilerle aynıdır.
pub fn gonderi_durumlari(h: &Hesap) -> Vec<Value> {
    let gs = &h.istatistik.gonderiler;
    let izlenmeli = izlenmeli_mi(gs);
    let orta = ortanca(gs.iter().filter_map(|g| olcu(g, izlenmeli)).collect()).unwrap_or(0);
    let yeterli = gs.iter().filter(|g| olcu(g, izlenmeli).is_some()).count() >= 5 && orta >= EN_AZ_ORTANCA;
    let kayma = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    let simdi = kasa::simdi_ms();
    gs.iter()
        .map(|g| {
            let tarih = g.zaman();
            let kat = olcu(g, izlenmeli).filter(|_| yeterli).map(|m| m as f64 / orta as f64);
            let taze = tarih.is_some_and(|t| simdi.saturating_sub(t) < 24 * 3_600_000);
            let durum = match kat {
                _ if taze => "yeni",
                None => "belirsiz",
                Some(k) if k >= 1.5 => "iyi",
                Some(k) if k <= 0.6 => "zayif",
                Some(_) => "orta",
            };
            let engel = g.engel.as_deref().and_then(engel_yazisi);
            let mut bak: Vec<String> = engel.iter().map(|e| e.to_string()).collect();
            let etiket = g.baslik.matches('#').count();
            let en_cok = if h.id == "x" { 2 } else { 5 };
            if matches!(h.id.as_str(), "x" | "instagram" | "linkedin" | "tiktok") && etiket > en_cok {
                bak.push(format!("{etiket} etiket var, {en_cok} yeter."));
            }
            if h.id == "x" && linkli(&g.baslik) {
                bak.push("Link gönderinin içinde. Altına yanıt olarak koymayı dene.".into());
            }
            if h.id == "youtube" && g.baslik.chars().count() > 65 {
                bak.push("Başlık uzun, aramada sonu kesilebilir.".into());
            }
            if !matches!(h.id.as_str(), "youtube" | "telegram") && !soru_mu(&g.baslik) {
                bak.push("Cevap verilecek bir soru yok.".into());
            }
            if let Some(t) = tarih {
                let saat = time::OffsetDateTime::from_unix_timestamp((t / 1000) as i64).map(|z| z.to_offset(kayma).hour()).unwrap_or(12);
                if (1..7).contains(&saat) {
                    bak.push(format!("Gece {saat:02}.00 civarında atılmış. Takipçilerin çoğu Türkiye'deyse uyuyordur."));
                }
                let once = gs.iter().filter_map(|d| d.zaman()).filter(|d| *d < t).max();
                if let Some(dk) = once.map(|o| (t - o) / 60_000).filter(|dk| *dk < 120) {
                    bak.push(format!("Bir öncekinden {dk} dakika sonra atılmış, birbirinin önünü kesmiş olabilir."));
                }
            }
            json!({ "tarih": tarih, "durum": durum, "engel": engel, "kat": kat.map(|k| (k * 10.0).round() / 10.0), "bak": bak, "ses": g.ses.as_ref().map(ses_yorumu).unwrap_or_default() })
        })
        .collect()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn muzik_ne_kadar_kaymis_soylenir() {
        let mut s = Ses { sure: 12.0, sarki_bas: Some(20.0), sarki_tam: Some(160.0), onde: Some(false), giris: Some(0.0), ilk_db: Some(-2.0), patlama: Some(3.0), patlama_db: Some(9.0), gorsel: Some(10.0), gorsel_guc: Some(40.0), beyaz: Some(1.0), ..Default::default() };
        let bul = |l: &[Karne], ad: &str| l.iter().find(|x| x.alan == ad).cloned().unwrap();
        let l = ses_yorumu(&s);
        assert!(bul(&l, "Alınan kısım").sorun.starts_with("Şarkının 0:20 ile 0:32 arasını"), "{l:?}");
        assert_eq!((bul(&l, "Uyum").durum.as_str(), bul(&l, "Uyum").coz.as_str()), ("kotu", "Şarkıyı 0:20 yerine 0:13 civarından başlat, ikisi üst üste gelir."));
        assert_eq!(bul(&l, "Açılış").durum, "kotu");
        s.patlama = Some(10.2);
        assert_eq!(bul(&ses_yorumu(&s), "Uyum").durum, "iyi");
        s.sessiz = true;
        assert!(!ses_yorumu(&s).iter().any(|x| x.alan == "Uyum"));
    }

    #[test]
    fn isaretsiz_soru_taninir() {
        for s in ["lol who next #terraria", "drop who i should draw next", "what kind of boss should i make next", "anyone else used to play", "Sizce düşer mi", "Kaç para?"] {
            assert!(soru_mu(s), "{s}");
        }
        for s in ["send this to ur friend who kept dying", "Yeni video yayında", "mimari proje"] {
            assert!(!soru_mu(s), "{s}");
        }
    }

    #[test]
    fn ozet_ve_durumlar() {
        let mut h = Hesap { id: "instagram".into(), ..Default::default() };
        for i in 1..=10u64 {
            h.istatistik.gonderiler.push(Gonderi { baslik: format!("{}n", if i > 5 { "neden? " } else { "" }), url: i.to_string(), izlenme: Some(i * 100), ..Default::default() });
        }
        let o = hesap_ozeti(&h);
        assert_eq!((o["olcu"].as_str(), o["ortanca"].as_u64(), o["veri_az"].as_bool()), (Some("izlenme"), Some(600), Some(false)));
        let soru = o["farklar"].as_array().unwrap().iter().find(|f| f["ozellik"] == "soru soruyor").unwrap();
        assert!(soru["olan_ortanca"].as_u64() > soru["olmayan_ortanca"].as_u64());
        let d = gonderi_durumlari(&h);
        assert_eq!((d[0]["durum"].as_str(), d[5]["durum"].as_str(), d[9]["durum"].as_str()), (Some("zayif"), Some("orta"), Some("iyi")));
        assert!(d[0]["bak"][0].as_str().unwrap().contains("soru") && d[9]["bak"].as_array().unwrap().is_empty());
        assert_eq!(hesap_ozeti(&Hesap::default())["veri_az"], true);
    }

    #[test]
    fn filtreye_takilan_gonderi_soylenir() {
        let mut h = Hesap { id: "reddit".into(), ..Default::default() };
        for (n, e) in [None, Some(""), Some("reddit"), Some("moderator")].into_iter().enumerate() {
            h.istatistik.gonderiler.push(Gonderi { baslik: "Sizce?".into(), url: n.to_string(), engel: e.map(String::from), ..Default::default() });
        }
        let d = gonderi_durumlari(&h);
        assert!(d[0]["engel"].is_null() && d[1]["engel"].is_null() && d[1]["bak"].as_array().unwrap().is_empty());
        assert!(d[2]["engel"].as_str().unwrap().contains("filtresine") && d[2]["bak"][0] == d[2]["engel"] && d[3]["engel"].as_str().unwrap().contains("Moderatör"));
    }

    #[test]
    fn kucuk_sayilarda_yargi_yok() {
        let mut h = Hesap { id: "x".into(), ..Default::default() };
        for i in 0..10u64 {
            h.istatistik.gonderiler.push(Gonderi { baslik: "a #b #c #d youtu.be/1".into(), url: i.to_string(), begeni: Some(i % 3), ..Default::default() });
        }
        let d = gonderi_durumlari(&h);
        assert!(d.iter().all(|x| x["durum"] == "belirsiz"));
        assert_eq!(d[0]["bak"].as_array().unwrap().len(), 3);
    }
}
