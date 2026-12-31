//! Defterin Markdown kopyası. Düz dosyalardır; Obsidian'da kasa olarak açılır, başka yapay zekâya da verilebilir.
//! Her dosyanın sonundaki "Serbest alan" kullanıcınındır, yeniden yazarken korunur.

use crate::{
    analiz,
    kasa::{self, Gonderi, Hesap, KasaVeri},
};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

const SERBEST: &str = "## Serbest alan";
const ACIKLAMA: &str = "Buraya yazdıkların silinmez. Üstünü Social Workbench yazar.";

fn dosya_adi(s: &str, en_cok: usize) -> String {
    let t: String = s.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { ' ' }).collect();
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(en_cok).collect();
    t.trim().to_string()
}

fn sayi(n: Option<u64>) -> String {
    n.map_or("-".into(), |n| n.to_string())
}

fn tirnak(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', " ").replace('"', "'").split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Dosya adı gönderi sayıları ya da yazısı değişse de aynı kalsın diye adresten gelir.
fn gonderi_adi(g: &Gonderi) -> String {
    let gun: String = kasa::yayin_zamani(&g.url).or(g.tarih).map(kasa::yerel).unwrap_or_else(|| "tarihsiz".into()).chars().take(10).collect();
    let kod: String = g.url.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect();
    format!("{gun} {kod}")
}

fn isaret(d: &str) -> &'static str {
    match d {
        "iyi" => "✅",
        "kotu" => "❌",
        "orta" => "🟡",
        "bilgi" => "🎵",
        _ => "",
    }
}

/// Bütün karneler yan yana: hangi yan düzeliyor, hangisi hep aynı yerde kalıyor.
fn karne_md(h: &Hesap) -> String {
    let l: Vec<&Gonderi> = h.istatistik.gonderiler.iter().filter(|g| !g.ai.karne.is_empty()).collect();
    let mut alanlar: Vec<&str> = Vec::new();
    for x in l.iter().flat_map(|g| &g.ai.karne) {
        if !alanlar.contains(&x.alan.as_str()) {
            alanlar.push(&x.alan);
        }
    }
    if l.is_empty() {
        return String::new();
    }
    let mut s = format!("## Karne\n\n| Gönderi | {} | İzlenme | Beğeni |\n|---{}|---|---|\n", alanlar.join(" | "), "|---".repeat(alanlar.len()));
    for g in l {
        let ad = if g.icerik.konu.is_empty() { dosya_adi(&g.baslik, 40) } else { dosya_adi(&g.icerik.konu, 40) };
        let notlar: Vec<&str> = alanlar.iter().map(|a| g.ai.karne.iter().find(|x| x.alan == *a).map_or("", |x| isaret(&x.durum))).collect();
        let _ = writeln!(s, "| [[{}\\|{}]] | {} | {} | {} |", gonderi_adi(g), if ad.is_empty() { "Yazısız gönderi" } else { &ad }, notlar.join(" | "), sayi(g.izlenme), sayi(g.begeni));
    }
    s.push('\n');
    s
}

fn gonderi_md(h: &Hesap, g: &Gonderi, d: &Value) -> String {
    let mut s = String::new();
    let ic = &g.icerik;
    let muzik = if ic.muzik.is_empty() { &g.muzik } else { &ic.muzik };
    let _ = writeln!(s, "---\nplatform: {}\ntarih: {}\nurl: {}\nizlenme: {}\nbegeni: {}\nyorum: {}\ndurum: {}", h.id, g.zaman().map(kasa::yerel).unwrap_or_default(), g.url, sayi(g.izlenme), sayi(g.begeni), sayi(g.yorum), d["durum"].as_str().unwrap_or(""));
    for (ad, v) in [("tur", &ic.tur), ("konu", &ic.konu), ("muzik", muzik)] {
        if !v.is_empty() {
            let _ = writeln!(s, "{ad}: {}", tirnak(v));
        }
    }
    for (ad, n) in [("erisilen_kisi", g.erisim), ("kaydetme", g.kaydetme)] {
        if let Some(n) = n {
            let _ = writeln!(s, "{ad}: {n}");
        }
    }
    let baslik = g.baslik.lines().next().unwrap_or("").chars().take(90).collect::<String>();
    let _ = writeln!(s, "---\n# {}\n\n[[{}]]\n\n> {}\n", if baslik.is_empty() { "Yazısız gönderi" } else { &baslik }, h.ad, g.baslik.replace('\n', "\n> "));
    if let Some(e) = g.engel.as_deref().and_then(analiz::engel_yazisi) {
        let _ = writeln!(s, "**{e}**\n");
    }
    if *ic != Default::default() || !muzik.is_empty() {
        let _ = writeln!(s, "## İçerik\n");
        for (ad, v) in [("Tür", &ic.tur), ("Konu", &ic.konu), ("İlk an", &ic.kanca), ("Müzik", muzik), ("Görüntü", &ic.gorsel)] {
            if !v.is_empty() {
                let _ = writeln!(s, "- **{ad}:** {v}");
            }
        }
        if let Some(n) = ic.sure_sn {
            let _ = writeln!(s, "- **Süre:** {n:.1} sn");
        }
        s.push('\n');
    }
    for (ad, satirlar) in [("Müzik videoda nasıl durmuş", &g.ses.as_ref().map(analiz::ses_yorumu).unwrap_or_default()), ("Karne", &g.ai.karne)].into_iter().filter(|x| !x.1.is_empty()) {
        let _ = writeln!(s, "## {ad}\n");
        for x in satirlar {
            let _ = writeln!(s, "- {} **{}:** {}{}", isaret(&x.durum), x.alan, x.sorun, if x.coz.is_empty() { String::new() } else { format!("\n    - **Düzelt:** {}", x.coz) });
        }
        s.push('\n');
    }
    if !g.ai.neden.is_empty() {
        let _ = writeln!(s, "## Neden böyle gitti\n\n{}\n", g.ai.neden);
    }
    if !g.ai.dene.is_empty() {
        let _ = writeln!(s, "## Sırada dene\n\n{}\n", g.ai.dene);
    }
    if !g.notum.is_empty() {
        let _ = writeln!(s, "## Benim notum\n\n{}\n", g.notum);
    }
    if !g.olcum.is_empty() {
        let kisi = g.olcum.iter().any(|o| o.e.is_some());
        let _ = writeln!(s, "## Sayılar\n\n| Zaman | İzlenme |{} Beğeni | Yorum | Paylaşım |\n|---|---|{}---|---|---|", if kisi { " Erişilen kişi |" } else { "" }, if kisi { "---|" } else { "" });
        for o in &g.olcum {
            let _ = writeln!(s, "| {} | {} |{} {} | {} | {} |", kasa::yerel(o.z), sayi(o.i), if kisi { format!(" {} |", sayi(o.e)) } else { String::new() }, sayi(o.b), sayi(o.y), sayi(o.p));
        }
        s.push('\n');
    }
    if !g.yorumlar.is_empty() {
        let _ = writeln!(s, "## Son yorumlar\n");
        for y in &g.yorumlar {
            let _ = writeln!(s, "- **{}:** {}", y.kim, y.metin.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        s.push('\n');
    }
    s
}

fn kayitlar_md(k: &KasaVeri, p: &str) -> String {
    let mut s = String::new();
    let l = |tur: &str| k.kayitlar.iter().filter(move |x| x.tur == tur && (x.platform == p || (!p.is_empty() && x.platform.is_empty()))).collect::<Vec<_>>();
    let eksikler = l("eksik");
    if !eksikler.is_empty() {
        let _ = writeln!(s, "## Nerede eksiğiz\n");
        for (i, x) in eksikler.iter().enumerate() {
            let _ = writeln!(s, "{}. **{}**\n    - {}", i + 1, x.metin, x.neden);
        }
        s.push('\n');
    }
    let kurallar = l("kural");
    if !kurallar.is_empty() {
        let _ = writeln!(s, "## Öğrendiklerimiz\n");
        for x in kurallar {
            let _ = writeln!(s, "- {}{}", x.metin, if x.neden.is_empty() { String::new() } else { format!(" *({})*", x.neden) });
        }
        s.push('\n');
    }
    let denemeler = l("deneme");
    if !denemeler.is_empty() {
        let _ = writeln!(s, "## Denemeler\n");
        for x in denemeler {
            let (kutu, ad) = match x.durum.as_str() {
                "tuttu" => ("x", " **Tuttu.**"),
                "tutmadi" => ("x", " **Tutmadı.**"),
                _ => (" ", ""),
            };
            let _ = writeln!(s, "- [{kutu}] {}{ad} {}{}", x.metin, x.sonuc, if x.neden.is_empty() { String::new() } else { format!(" *({})*", x.neden) });
        }
        s.push('\n');
    }
    s
}

fn hesap_md(k: &KasaVeri, h: &Hesap) -> String {
    let (o, d) = (analiz::hesap_ozeti(h), analiz::gonderi_durumlari(h));
    let olcu = if o["olcu"] == "izlenme" { "izlenme" } else { "beğeni" };
    let mut s = format!("---\nplatform: {}\nhesap: {}\ntakipci: {}\nson_okuma: {}\n---\n# {}\n\n", h.id, tirnak(&h.kullanici), sayi(h.istatistik.takipci), if h.istatistik.zaman > 0 { kasa::yerel(h.istatistik.zaman) } else { String::new() }, h.ad);
    if let Some(n) = o["ortanca"].as_u64() {
        let _ = writeln!(s, "Ortanca {olcu}: **{n}** ({} gönderi). {}\n", o["olculen_gonderi"], if o["veri_az"] == true { "Sayılar küçük, kesin sonuç çıkarmak için erken." } else { "" });
    }
    s.push_str(&kayitlar_md(k, &h.id));
    s.push_str(&karne_md(h));
    if h.gecmis.len() > 1 {
        let _ = writeln!(s, "## Takipçi\n\n| Gün | Takipçi |\n|---|---|");
        for g in h.gecmis.iter().rev().take(60) {
            let _ = writeln!(s, "| {} | {} |", g.gun, g.takipci);
        }
        s.push('\n');
    }
    let _ = writeln!(s, "## Gönderiler\n\n| Gönderi | Durum | İzlenme | Beğeni | Yorum |\n|---|---|---|---|---|");
    for (g, d) in h.istatistik.gonderiler.iter().zip(&d) {
        let ad = dosya_adi(&g.baslik, 60);
        let _ = writeln!(s, "| [[{}\\|{}]] | {} | {} | {} | {} |", gonderi_adi(g), if ad.is_empty() { "Yazısız gönderi" } else { &ad }, d["durum"].as_str().unwrap_or(""), sayi(g.izlenme), sayi(g.begeni), sayi(g.yorum));
    }
    s.push('\n');
    s
}

fn yaz(yol: &Path, metin: &str) -> std::io::Result<()> {
    let eski = fs::read_to_string(yol).unwrap_or_default();
    let serbest = eski.split_once(SERBEST).map_or_else(|| format!("\n\n{ACIKLAMA}\n"), |(_, s)| s.to_string());
    let yeni = format!("{metin}{SERBEST}{serbest}");
    if yeni == eski {
        return Ok(());
    }
    fs::create_dir_all(yol.parent().unwrap_or(yol))?;
    fs::write(yol, yeni)
}

/// Klasörü günceller. Yalnızca daha önce kendisinin yazdığı ve defterden çıkan dosyayı kaldırır.
pub fn disa_yaz(k: &KasaVeri) -> std::io::Result<()> {
    if k.klasor.is_empty() {
        return Ok(());
    }
    let kok = PathBuf::from(&k.klasor);
    let dolu: Vec<&Hesap> = k.hesaplar.iter().filter(|h| !h.istatistik.gonderiler.is_empty() || h.istatistik.takipci.is_some()).collect();
    let mut yazilan = BTreeSet::new();
    let mut koy = |ad: String, metin: String| {
        let s = yaz(&kok.join(&ad), &metin);
        yazilan.insert(ad);
        s
    };
    let mut bas = String::from("# Sosyal Medya Defteri\n\nHer şey burada: ne paylaştım, içinde ne vardı, nasıl gitti, ne öğrendim, sırada ne deneyeceğim.\n\n## Hesaplar\n\n");
    for h in &dolu {
        let _ = writeln!(bas, "- [[{}]]: {} takipçi, {} gönderi", h.ad, sayi(h.istatistik.takipci), h.istatistik.gonderiler.len());
    }
    bas.push('\n');
    bas.push_str(&kayitlar_md(k, ""));
    koy("Başla.md".into(), bas)?;
    for h in dolu {
        koy(format!("{}.md", h.ad), hesap_md(k, h))?;
        for (g, d) in h.istatistik.gonderiler.iter().zip(analiz::gonderi_durumlari(h)) {
            koy(format!("Gönderiler/{}/{}.md", h.ad, gonderi_adi(g)), gonderi_md(h, g, &d))?;
        }
    }
    fs::create_dir_all(kasa::kasa_klasoru())?;
    let liste = kasa::kasa_klasoru().join("defter-dosyalari.json");
    let eski: BTreeSet<String> = fs::read_to_string(&liste).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    for ad in eski.difference(&yazilan).filter(|a| !a.contains("..")) {
        let yol = kok.join(ad);
        // Kullanıcı serbest alana bir şey yazdıysa dosya kalır.
        let bos = fs::read_to_string(&yol).ok().and_then(|s| s.split_once(SERBEST).map(|(_, s)| s.trim() == ACIKLAMA)).unwrap_or(false);
        if bos {
            let _ = fs::remove_file(yol);
        }
    }
    fs::write(liste, serde_json::to_string(&yazilan).unwrap_or_default())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn klasor_yazilir_serbest_alan_korunur() {
        let kok = std::env::temp_dir().join(format!("sw-defter-{}", kasa::simdi_ms()));
        let mut k = KasaVeri::yeni();
        k.klasor = kok.to_string_lossy().into();
        let g = Gonderi { baslik: "Age of War\n#oyun | deneme".into(), url: "https://www.instagram.com/a/reel/DhgzUFYPoZQ/".into(), izlenme: Some(9), ..Default::default() };
        k.hesaplar[2].istatistik_ekle(Some(6), "", &[g]);
        k.kayit_ekle("deneme", "instagram", "Müzik ekle", "hepsi sessiz").unwrap();
        k.kayit_ekle("eksik", "instagram", "Kimse paylaşmıyor", "Seri yap").unwrap();
        k.hesaplar[2].istatistik.gonderiler[0].ai.karne = vec![kasa::Karne { alan: "Çizim".into(), durum: "kotu".into(), sorun: "Ayaklar kesik".into(), coz: "Zemine bastır".into() }];
        disa_yaz(&k).unwrap();
        let yol = kok.join("Gönderiler/Instagram").join(format!("{}.md", gonderi_adi(&k.hesaplar[2].istatistik.gonderiler[0])));
        let s = fs::read_to_string(&yol).unwrap();
        assert!(s.contains("[[Instagram]]") && s.contains("| 9 |") && s.contains("❌ **Çizim:** Ayaklar kesik"), "{s}");
        let ig = fs::read_to_string(kok.join("Instagram.md")).unwrap();
        assert!(ig.contains("1. **Kimse paylaşmıyor**") && ig.contains("| Çizim | İzlenme"), "{ig}");
        fs::write(&yol, format!("{s}kendi fikrim")).unwrap();
        k.hesaplar[2].istatistik.gonderiler[0].izlenme = Some(20);
        // Sitedeki tarih adresteki günden farklı olsa da dosyanın adı değişmez, kullanıcının yazdığı yerinde kalır.
        let g = &mut k.hesaplar[2].istatistik.gonderiler[0];
        (g.tarih, g.erisim) = (Some(1_700_000_000_000), Some(7));
        g.yorumlar = vec![kasa::Yorum { kim: "biri".into(), metin: "iki\nsatır".into(), ..Default::default() }];
        disa_yaz(&k).unwrap();
        let s = fs::read_to_string(&yol).unwrap();
        assert!(s.ends_with("kendi fikrim") && s.contains("izlenme: 20") && s.contains("erisilen_kisi: 7") && s.contains("- **biri:** iki satır"));
        assert!(fs::read_to_string(kok.join("Instagram.md")).unwrap().contains("- [ ] Müzik ekle"));
        k.hesaplar[2].istatistik.gonderiler.clear();
        disa_yaz(&k).unwrap();
        assert!(yol.exists(), "kullanıcı yazdığı dosya silinmez");
        let _ = fs::remove_dir_all(kok);
    }
}
