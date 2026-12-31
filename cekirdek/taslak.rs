//! Yapay zekânın hazırladığı taslak: sitenin kendi yazma ekranı görünür biçimde açılır, metin oraya konur, kullanıcı onaylar.
//! Paylaş düğmesine uygulama hiçbir zaman basmaz. Aynı anda tek taslak bekler; kullanıcı karar vermeden yenisi gelmez.

use crate::{
    canli_web,
    hata::{Hata, Sonuc},
    kasa, kuyruk,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager, UserAttentionType, Webview};
use url::Url;

/// Onaylanan taslak bu kadar süre ekranda sayılır: kullanıcı paylaşırken sayfası altından değişmesin.
const PAYLASMA_SURESI: u64 = 10 * 60_000;
/// Bundan uzun adresi bazı siteler reddeder; o zaman metin kopyalanıp yapıştırılır.
const EN_UZUN_ADRES: usize = 6000;
/// Açık sayfadaki boş yorum kutusuna düz metin yazar. Dolu kutuya dokunmaz, göndermez.
const KUTU_JS: &str = include_str!("taslak.js");
/// Kullanıcının o sitede yazdığı bir şey var mı. LinkedIn yazma ekranını gölge ağaçta tutar, ona da bakılır.
const YAZI_JS: &str = r#"(function(){var v=false;(function gez(k){[].forEach.call(k.querySelectorAll('*'),function(e){if(v)return;if(e.shadowRoot)gez(e.shadowRoot);if(e.matches('textarea,[contenteditable="true"]')&&e.offsetParent&&getComputedStyle(e).visibility!=='hidden'&&(e.value==null?e.innerText:e.value).trim())v=true})})(document);return String(v)})()"#;
/// Vazgeçilen taslağın sayfası kapanırken site "çıkılsın mı" diye bir daha sormaz.
const SORMA_JS: &str = "(function(){var b=BeforeUnloadEvent.prototype;window.onbeforeunload=null;b.preventDefault=function(){};Object.defineProperty(b,'returnValue',{get:function(){return''},set:function(){}});return'tamam'})()";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Istek {
    pub platform: String,
    pub metin: String,
    pub ilk_yorum: String,
    pub dosya: String,
    /// Yorum ya da yanıt yazılacak gönderi; boşsa yeni gönderi.
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Taslak {
    pub id: String,
    pub platform: String,
    pub ad: String,
    pub metin: String,
    pub ilk_yorum: String,
    pub dosya: String,
    pub url: String,
    /// Açılacak yazma ekranı.
    pub adres: String,
    /// "adres": metin adresle gider. "kutu": açılan gönderinin yorum kutusuna yazılır. "pano": kullanıcı yapıştırır.
    pub yontem: &'static str,
    /// "bekliyor", "onaylandi" ya da "iptal".
    pub durum: &'static str,
    /// Kutuya yazıldı mı; daha denenmediyse boş.
    pub yazildi: Option<bool>,
    /// Sayfa kendiliğinden açılsın mı. Kullanıcının o sitede yazdığı bir şey varsa önce ona sorulur.
    pub acilsin: bool,
    /// Yazma ekranı bu taslak için açıldı mı; açılmadıysa vazgeçince sitedeki sayfaya dokunulmaz.
    #[serde(skip)]
    pub acildi: bool,
    pub zaman: u64,
}

static SON: Mutex<Option<Taslak>> = Mutex::new(None);

pub fn son() -> Option<Taslak> {
    SON.lock().unwrap().clone()
}

fn duyur(app: &AppHandle) {
    let _ = app.emit_to("main", "taslak", son());
}

/// Metnin konacağı sayfa ve nasıl konacağı. Hazır metin kabul eden siteye metin adresle verilir.
pub fn yazma_ekrani(platform: &str, metin: &str, url: &str, baslik: &str) -> Sonuc<(String, &'static str)> {
    let ana = canli_web::ana_sayfa(platform).ok_or_else(|| Hata::yeni("platform", format!("Bilinmeyen platform: {platform}")))?;
    let hedef = if url.trim().is_empty() { None } else { Some(canli_web::adres(url)?) };
    if hedef.as_ref().is_some_and(|u| canli_web::platform_bul(u.as_str()) != Some(platform)) {
        return Err(Hata::yeni("adres", "Bu adres o platforma ait değil."));
    }
    let kur = |taban: &str, alan: &[(&str, &str)]| Url::parse_with_params(taban, alan).ok().map(|u| u.to_string().replace('+', "%20")).filter(|a| a.len() <= EN_UZUN_ADRES);
    let hazir = match (platform, &hedef) {
        ("x", None) => kur("https://x.com/intent/post", &[("text", metin)]),
        ("x", Some(u)) => u.path().split_once("/status/").map(|(_, s)| s.split('/').next().unwrap_or("").to_string()).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).and_then(|n| kur("https://x.com/intent/post", &[("in_reply_to", n.as_str()), ("text", metin)])),
        ("linkedin", None) => kur("https://www.linkedin.com/feed/", &[("shareActive", "true"), ("text", metin)]),
        ("reddit", u) if u.as_ref().is_none_or(|u| !u.path().contains("/comments/")) => {
            // İlk satır başlıktır. Topluluk adresten ya da "r/ad: ..." diye başlayan kuyruk başlığından bulunur.
            let topluluk = |s: &str| s.strip_prefix("r/").map(|s| s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>()).filter(|s| s.len() > 1);
            let r = u.as_ref().and_then(|u| topluluk(u.path().trim_start_matches('/'))).or_else(|| topluluk(baslik)).map(|r| format!("r/{r}/")).unwrap_or_default();
            let (ilk, kalan) = metin.split_once('\n').unwrap_or((metin, ""));
            kur(&format!("https://www.reddit.com/{r}submit"), &[("type", "TEXT"), ("title", ilk.trim()), ("text", kalan.trim())])
        }
        _ => None,
    };
    if let Some(a) = hazir {
        return Ok((a, "adres"));
    }
    if let Some(u) = hedef {
        return Ok((u.to_string(), if matches!(platform, "linkedin" | "instagram") { "kutu" } else { "pano" }));
    }
    Ok((ana.into(), "pano"))
}

/// Kullanıcı o sitede bir şey yazıyorsa sayfası değiştirilmez.
async fn yazi_var_mi(app: &AppHandle, platform: &str) -> bool {
    let Some(w) = canli_web::site(app, platform) else { return false };
    canli_web::calistir(&w, YAZI_JS.into()).await.as_deref() == Some("true")
}

pub async fn hazirla(app: &AppHandle, i: Istek) -> Sonuc<Value> {
    let metin = kuyruk::citsiz(&i.metin.replace("\r\n", "\n"));
    if metin.is_empty() {
        return Err(Hata::yeni("veri", "metin boş."));
    }
    if metin.chars().count() > 40_000 {
        return Err(Hata::yeni("veri", "metin çok uzun."));
    }
    if !i.dosya.trim().is_empty() && !std::path::Path::new(i.dosya.trim()).is_file() {
        return Err(Hata::yeni("dosya", "dosya bilgisayarda bulunamadı."));
    }
    let k = kasa::yukle();
    let h = k.hesaplar.iter().find(|h| h.id == i.platform).ok_or_else(|| Hata::yeni("platform", format!("Bilinmeyen platform: {}", i.platform)))?;
    if !h.web_bagli {
        return Err(Hata::yeni("oturum", format!("{} uygulamada bağlı değil. Kullanıcı siteyi açıp giriş yapmalı.", h.ad)));
    }
    let (adres, yontem) = yazma_ekrani(&h.id, &metin, &i.url, "")?;
    let acilsin = !yazi_var_mi(app, &h.id).await;
    let t = Taslak {
        id: format!("t{:x}", kasa::simdi_ms()),
        platform: h.id.clone(),
        ad: h.ad.clone(),
        metin,
        ilk_yorum: kuyruk::citsiz(&i.ilk_yorum),
        dosya: i.dosya.trim().into(),
        url: i.url.trim().into(),
        adres,
        yontem,
        durum: "bekliyor",
        yazildi: None,
        acilsin,
        acildi: false,
        zaman: kasa::simdi_ms(),
    };
    {
        let mut son = SON.lock().unwrap();
        if let Some(o) = son.as_ref().filter(|o| o.durum == "bekliyor" || (o.durum == "onaylandi" && kasa::simdi_ms().saturating_sub(o.zaman) < PAYLASMA_SURESI)) {
            return Err(Hata::yeni("bekliyor", if o.durum == "bekliyor" { "Kullanıcının karar vermediği bir taslak var. O onaylamadan ya da iptal etmeden yenisi hazırlanmaz." } else { "Kullanıcı onayladığı taslağı şu an paylaşıyor. Bitince yenisi hazırlanır." }));
        }
        *son = Some(t.clone());
    }
    duyur(app);
    if let Some(p) = app.get_window("main").filter(|_| !crate::deneme()) {
        let _ = p.request_user_attention(Some(UserAttentionType::Informational));
    }
    Ok(json!({
        "taslak_id": t.id, "durum": "bekliyor", "platform": t.platform,
        "nasil": match yontem {
            _ if !acilsin => "Kullanıcının o sitede yazdığı bir şey var, sayfası değiştirilmedi. Yazma ekranını çubuktan kendisi açacak.",
            "adres" => "Yazma ekranı metin dolu olarak açıldı.",
            "kutu" => "Gönderi açıldı, metin yorum kutusuna yazılıyor.",
            _ => "Site açıldı. Hazır metin kabul etmiyor, kullanıcı tek tıkla kopyalayıp yapıştıracak.",
        },
        "not": "Paylaşılmadı. Uygulamada Onayla / İptal çubuğu çıktı, Paylaş düğmesine kullanıcı basar. Kararı socialworkbench_live_status içindeki taslak.durum söyler."
    }))
}

/// Uygulama bir site sayfası açtı; taslağın yazma ekranıysa not edilir.
pub fn ekran_acildi(adres: &str) {
    if let Some(s) = SON.lock().unwrap().as_mut().filter(|s| s.adres == adres) {
        s.acildi = true;
    }
}

/// Site sayfası açılınca bekleyen yorum taslağını kutusuna yazar.
pub fn sayfa_acildi(app: &AppHandle, wv: &Webview) {
    // Yalnız taslağın gönderisi açıkken ve kullanıcı daha karar vermemişken yazılır; başka gönderinin kutusuna dokunulmaz.
    let yeri = |t: &Taslak, wv: &Webview| t.yontem == "kutu" && t.durum == "bekliyor" && t.yazildi.is_none() && wv.label() == format!("site-{}", t.platform) && wv.url().is_ok_and(|u| kasa::ayni_gonderi(u.as_str(), &t.adres) || u.as_str() == t.adres);
    let Some(t) = son().filter(|t| yeri(t, wv)) else { return };
    let (app, wv) = (app.clone(), wv.clone());
    tauri::async_runtime::spawn(async move {
        let mut oldu = false;
        for _ in 0..12 {
            tokio::time::sleep(Duration::from_millis(1000)).await;
            if !son().is_some_and(|s| s.id == t.id && yeri(&s, &wv)) {
                break;
            }
            match canli_web::calistir(&wv, format!("({KUTU_JS})({})", json!(t.metin))).await.as_deref() {
                Some("yazildi") => {
                    oldu = true;
                    break;
                }
                Some("dolu") => break,
                _ => {}
            }
        }
        if let Some(s) = SON.lock().unwrap().as_mut().filter(|s| s.id == t.id && s.yazildi.is_none()) {
            s.yazildi = Some(oldu);
        }
        duyur(&app);
    });
}

/// Kullanıcının kararı: "onaylandi", "iptal", "paylastim" ya da "kapat".
pub async fn karar(app: &AppHandle, id: &str, karar: &str) -> Sonuc<()> {
    let t = son().filter(|t| t.id == id).ok_or_else(|| Hata::yeni("taslak", "Taslak artık yok."))?;
    match karar {
        "onaylandi" => {
            if let Some(s) = SON.lock().unwrap().as_mut() {
                (s.durum, s.zaman) = ("onaylandi", kasa::simdi_ms());
            }
        }
        "iptal" => {
            if let Some(s) = SON.lock().unwrap().as_mut() {
                s.durum = "iptal";
            }
            duyur(app);
            // Yazma ekranı metniyle birlikte kapanır.
            if let Some(w) = canli_web::site(app, &t.platform).filter(|w| t.acildi && w.url().is_ok_and(|u| ekran_acik(u.as_str(), &t))) {
                canli_web::calistir(&w, SORMA_JS.into()).await;
                let _ = w.navigate(canli_web::adres(canli_web::ana_sayfa(&t.platform).unwrap_or_default())?);
            }
        }
        "paylastim" => {
            kuyrukta_isaretle(&t);
            *SON.lock().unwrap() = None;
        }
        "kapat" => *SON.lock().unwrap() = None,
        _ => return Err(Hata::yeni("veri", format!("Bilinmeyen karar: {karar}"))),
    }
    duyur(app);
    Ok(())
}

/// Sitede hâlâ taslağın yazma ekranı mı açık. LinkedIn ve X açılınca adresi kendi yazma sayfasına çevirir.
fn ekran_acik(acik: &str, t: &Taslak) -> bool {
    acik == t.adres || (t.yontem == "adres" && ["/intent/post", "/compose/post", "/sharing/compose", "/submit"].iter().any(|y| acik.contains(y))) || (t.yontem == "kutu" && kasa::ayni_gonderi(acik, &t.adres))
}

/// Aynı metin kuyrukta bekliyorsa o da yayınlandı olur.
fn kuyrukta_isaretle(t: &Taslak) {
    let duz = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    for o in kuyruk::yukle().ogeler.iter().filter(|o| o.platform == t.platform && matches!(o.durum.as_str(), "bekliyor" | "hazir") && duz(&o.metin) == duz(&t.metin)) {
        let _ = kuyruk::durum_yaz(&o.id, "yayinlandi");
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn metin_siteye_bozulmadan_gider() {
        let (a, y) = yazma_ekrani("x", "Ağaç & çiçek? #1\n\n%50 + bir", "", "").unwrap();
        assert_eq!((a.as_str(), y), ("https://x.com/intent/post?text=A%C4%9Fa%C3%A7%20%26%20%C3%A7i%C3%A7ek%3F%20%231%0A%0A%2550%20%2B%20bir", "adres"));
        let geri = Url::parse(&a).unwrap().query_pairs().next().unwrap().1.to_string();
        assert_eq!(geri, "Ağaç & çiçek? #1\n\n%50 + bir");
        assert!(yazma_ekrani("linkedin", "a", "", "").unwrap().0.starts_with("https://www.linkedin.com/feed/?shareActive=true&text=a"));
        assert!(yazma_ekrani("x", "a", "https://x.com/biri/status/12", "").unwrap().0.contains("in_reply_to=12"));
    }

    #[test]
    fn hazir_metin_almayan_siteler() {
        let post = "https://www.instagram.com/p/DhZOa1VuM2d/";
        assert_eq!(yazma_ekrani("instagram", "a", post, "").unwrap(), (post.to_string(), "kutu"));
        assert_eq!(yazma_ekrani("instagram", "a", "", "").unwrap(), ("https://www.instagram.com/".to_string(), "pano"));
        assert_eq!(yazma_ekrani("youtube", "a", "https://youtu.be/x", "").unwrap().1, "pano");
        // Uzun metin adrese sığmaz.
        assert_eq!(yazma_ekrani("linkedin", &"ş".repeat(1500), "", "").unwrap(), ("https://www.linkedin.com/feed/".to_string(), "pano"));
        for (p, u) in [("x", "https://instagram.com/a"), ("x", "http://x.com/a/status/1"), ("instagram", "https://instagram.com.kotu.site/"), ("yok", "")] {
            assert!(yazma_ekrani(p, "a", u, "").is_err(), "{p} {u}");
        }
    }

    #[test]
    fn reddit_basligi_ilk_satirdir() {
        let (a, y) = yazma_ekrani("reddit", "Başlık\n\nGövde", "", "r/CodingTR: Program").unwrap();
        assert_eq!((a.as_str(), y), ("https://www.reddit.com/r/CodingTR/submit?type=TEXT&title=Ba%C5%9Fl%C4%B1k&text=G%C3%B6vde", "adres"));
        assert!(yazma_ekrani("reddit", "a", "https://www.reddit.com/r/rust/", "").unwrap().0.starts_with("https://www.reddit.com/r/rust/submit?"));
        assert!(yazma_ekrani("reddit", "a", "", "Karma ısınması").unwrap().0.starts_with("https://www.reddit.com/submit?"));
        assert!(yazma_ekrani("reddit", "a", "https://www.reddit.com/user/ben/", "").unwrap().0.starts_with("https://www.reddit.com/submit?"));
        assert_eq!(yazma_ekrani("reddit", "a", "https://www.reddit.com/r/rust/comments/1a/b/", "").unwrap().1, "pano");
    }
}
