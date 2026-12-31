//! Siteler: her platform uygulamanın içinde kendi penceresinde, kullanıcının kendi oturumuyla açılır.
//! - Oturum bu bilgisayardaki `web-oturum` klasöründe kalır; şifre ve çerez değerleri okunmaz.
//! - Kullanıcı kendi profilindeyken ekranda duran gönderi ve sayıları deftere geçirir (`canli_web.js`),
//!   oynayan Reel'inin müziğini ölçer (`muzik.js`). Site penceresinde kendiliğinden gezmez, tıklamaz.
//! - Profilleri sırayla açıp okuyan ayrı pencere `okuyucu.rs`, yapay zekânın taslağı `taslak.rs` içindedir.

use crate::{
    hata::{Hata, Sonuc},
    kasa::{self, Gonderi, Hesap, Kanal, Karma, KasaVeri},
    taslak,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    sync::{
        Mutex,
        atomic::{AtomicU8, AtomicU32, Ordering},
    },
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Webview, WebviewBuilder, WebviewUrl,
    webview::{NewWindowResponse, PageLoadEvent},
};
use url::Url;

pub const OKUYUCU: &str = "okuyucu";
/// Yorum ve analiz okuyan parçalar; tarama da bunları kullanır.
pub const OKUMA_JS: &str = include_str!("okuma.js");
const TARA_JS: &str = concat!(include_str!("muzik.js"), include_str!("okuma.js"), include_str!("canli_web.js"));
/// Okuyucu pencerede video oynatılmaz: ses çıkmasın, kullanıcının kendi izlenmesi şişmesin.
const OKUYUCU_JS: &str = "HTMLMediaElement.prototype.play=function(){return Promise.reject(new DOMException('','NotAllowedError'))};document.addEventListener('play',function(e){e.target.pause()},true);";
/// Oturum düştü demeden önce art arda kaç taramada çıkış görülmeli.
const CIKIS_ESIK: u8 = 2;

/// Ekranda duran site.
static ACIK: Mutex<Option<String>> = Mutex::new(None);
/// Oturumu kapatılan, tarayıcı deposu da silinecek platform (Telegram çerez kullanmaz).
static TEMIZLENECEK: Mutex<Option<String>> = Mutex::new(None);
static CIKIS: AtomicU8 = AtomicU8::new(0);
/// Okuyucu pencerede açılan sayfa sayısı. Artınca eski sayfa gitmiş, yenisi gelmiştir.
pub static OKUYUCU_SAYFA: AtomicU32 = AtomicU32::new(0);

#[derive(Deserialize, Clone, Copy)]
pub struct Konum {
    x: f64,
    y: f64,
    en: f64,
    boy: f64,
}

#[derive(Deserialize)]
pub struct Ac {
    id: String,
    yer: Konum,
    url: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Sarki {
    url: String,
    bas: f64,
    tam: f64,
}

/// Bir taramada sayfada görülen.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Anlik {
    p: String,
    pub ok: bool,
    /// Sayfa kesin olarak "giriş yapılmamış" diyor (yükleniyor değil).
    pub cikis: bool,
    pub u: String,
    url: String,
    bio: String,
    pub takipci: Option<u64>,
    resim: String,
    pub gonderiler: Vec<Gonderi>,
    /// Herkese açık olmayan videolar: defterde varsa silinir, hiç gösterilmez.
    gizli: Vec<String>,
    /// Bu sayfadaki gönderilerden yalnızca defterde olanlar güncellenir (X'te cevaplar da burada görünür).
    yalniz_bilinen: bool,
    /// Telegram kanalının herkese açık sayfası.
    pub kanal: Option<Kanal>,
    /// Reddit karması ve hesabın yaşı.
    karma: Option<Karma>,
    /// YouTube'da oynayan şarkıda bulunan Reel parçaları.
    sarkilar: Vec<Sarki>,
    /// Okunamayan sayfanın yapısı; yalnızca bu bilgisayarda `okuma-tani.txt` dosyasına yazılır.
    tani: String,
}

pub fn adres(ham: &str) -> Sonuc<Url> {
    let u = Url::parse(ham.trim()).map_err(|_| Hata::yeni("adres", "Geçersiz adres."))?;
    if u.scheme() != "https" {
        return Err(Hata::yeni("adres", "Yalnızca https adresleri açılır."));
    }
    Ok(u)
}

pub fn platform_bul(url_str: &str) -> Option<&'static str> {
    const SITELER: [(&str, &str); 11] = [
        ("youtube.com", "youtube"),
        ("youtu.be", "youtube"),
        ("x.com", "x"),
        ("twitter.com", "x"),
        ("instagram.com", "instagram"),
        ("reddit.com", "reddit"),
        ("linkedin.com", "linkedin"),
        ("tiktok.com", "tiktok"),
        ("facebook.com", "facebook"),
        ("telegram.org", "telegram"),
        ("t.me", "telegram"),
    ];
    let u = Url::parse(url_str).ok()?;
    let host = u.host_str()?.to_lowercase();
    SITELER.iter().find(|(d, _)| host == *d || host.strip_suffix(d).is_some_and(|on| on.ends_with('.'))).map(|(_, p)| *p)
}

/// Sitenin ilk sayfası; oturum yoksa site kendi giriş ekranını gösterir.
pub fn ana_sayfa(id: &str) -> Option<&'static str> {
    Some(match id {
        "youtube" => "https://studio.youtube.com/",
        "x" => "https://x.com/home",
        "instagram" => "https://www.instagram.com/",
        "reddit" => "https://www.reddit.com/",
        "linkedin" => "https://www.linkedin.com/feed/",
        "tiktok" => "https://www.tiktok.com/",
        "facebook" => "https://www.facebook.com/",
        "telegram" => "https://web.telegram.org/k/",
        _ => return None,
    })
}

/// Kendi gönderilerinin sayılarıyla göründüğü sayfa.
pub fn profil_sayfasi(h: &Hesap) -> Option<String> {
    let k = h.profil_url.trim_end_matches('/');
    Some(match h.id.as_str() {
        "linkedin" if k.is_empty() => "https://www.linkedin.com/in/me/".into(),
        "telegram" => format!("https://t.me/s/{}", h.kanallar.first()?.ad),
        _ if k.is_empty() => return None,
        "youtube" => format!("{}/videos/upload", k.replace("https://www.youtube.com", "https://studio.youtube.com")),
        "instagram" => format!("{k}/reels/"),
        "reddit" => format!("{k}/submitted/"),
        "linkedin" => format!("{k}/recent-activity/all/"),
        _ => k.to_string(),
    })
}

/// Profil fotoğrafı yalnızca küçük bir JPEG ise alınır.
fn resim_isle(h: &mut Hesap, r: &str) {
    let uygun = r.strip_prefix("data:image/jpeg;base64,").is_some_and(|b| b.len() < 40_000 && b.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'=')));
    if uygun {
        h.resim = r.to_string();
    }
}

/// Taramanın deftere etkisi. `None`: bu sayfa bizi ilgilendirmiyor. İkinci değer: defter değişti mi.
/// `acik`: kullanıcının açtığı site; yalnızca o sitenin hesabı bağlanır.
fn anlik_isle(k: &mut KasaVeri, a: &Anlik, acik: Option<&str>, cikis_kesin: bool) -> Option<(Value, bool)> {
    let h = k.hesaplar.iter_mut().find(|x| x.id == a.p)?;
    if let Some(o) = &a.kanal {
        return kanal_isle(h, o, a);
    }
    if acik != Some(a.p.as_str()) {
        return None;
    }
    if !a.ok {
        let dustu = h.web_bagli && a.cikis && cikis_kesin;
        if dustu {
            h.web_bagli = false;
        }
        return Some((json!({ "platform": h.id, "ad": h.ad, "ok": false, "dustu": dustu, "bagli": h.web_bagli }), dustu));
    }

    let once = h.clone();
    if !h.web_bagli {
        h.web_bagli = true;
        h.web_son_giris = kasa::simdi_ms();
    }
    let u = a.u.trim();
    if !u.is_empty() && h.kullanici != u {
        // Başka hesaba geçildiyse eski hesabın sayıları yenisine yazılmaz.
        if !h.kullanici.is_empty() {
            h.istatistik = Default::default();
            h.gecmis.clear();
            h.profil_url.clear();
            h.resim.clear();
        }
        h.kullanici = u.to_string();
    }
    if a.url.starts_with("https://") {
        h.profil_url = a.url.clone();
    }
    resim_isle(h, &a.resim);
    h.istatistik.gonderiler.retain(|g| !a.gizli.contains(&g.url));
    if a.karma.is_some() {
        h.karma = a.karma.clone();
    }
    let l: Vec<Gonderi> = a.gonderiler.iter().filter(|g| !a.yalniz_bilinen || once.istatistik.gonderiler.iter().any(|e| kasa::ayni_gonderi(&e.url, &g.url))).cloned().collect();
    h.istatistik_ekle(a.takipci, &a.bio, &l);
    let yeni = h.istatistik.gonderiler.len().saturating_sub(once.istatistik.gonderiler.len());
    if a.takipci.is_some() || !a.gonderiler.is_empty() {
        // Dakikada birden sık yazılmaz; ekranda durmak dosyayı yormasın.
        let z = kasa::simdi_ms();
        if once.istatistik != h.istatistik || z.saturating_sub(h.istatistik.zaman) > 60_000 {
            h.istatistik.zaman = z;
        }
    }
    let degisti = once != *h;
    Some((json!({ "platform": h.id, "ad": h.ad, "ok": true, "kullanici": h.kullanici, "gorulen": a.gonderiler.len(), "yeni": yeni }), degisti))
}

/// Yalnızca kullanıcının eklediği kanal kaydedilir.
fn kanal_isle(h: &mut Hesap, o: &Kanal, a: &Anlik) -> Option<(Value, bool)> {
    let once = h.clone();
    let k = h.kanallar.iter_mut().find(|k| k.ad.eq_ignore_ascii_case(&o.ad))?;
    if !o.baslik.is_empty() {
        k.baslik = o.baslik.clone();
    }
    k.abone = o.abone.or(k.abone);
    if h.kanallar[0].ad.eq_ignore_ascii_case(&o.ad) {
        resim_isle(h, &a.resim);
    }
    let toplam = h.kanallar.iter().map(|k| k.abone).sum::<Option<u64>>();
    h.istatistik_ekle(toplam, "", &a.gonderiler);
    // Sayı değişmese de okunduğu an yazılır; yoksa taze okuma bayat görünür.
    let z = kasa::simdi_ms();
    if once != *h || z.saturating_sub(h.istatistik.zaman) > 60_000 {
        h.istatistik.zaman = z;
    }
    let degisti = once != *h;
    Some((json!({ "platform": h.id, "ad": h.ad, "ok": true, "kanal": o.ad }), degisti))
}

/// "@kanal", "t.me/kanal" -> "kanal"
pub fn kanal_adi(ham: &str) -> Sonuc<String> {
    let s = ham.trim().trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("t.me/").trim_start_matches("s/").trim_start_matches('@').trim_end_matches('/');
    let uygun = (4..=32).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && s.starts_with(|c: char| c.is_ascii_alphabetic());
    if uygun { Ok(s.to_string()) } else { Err(Hata::yeni("kanal", format!("Kanal adı uygun değil: {ham}. Örnek: @kanaladi"))) }
}

/// Sayfada betiği çalıştırır, dönen yazıyı bekler. Sayfa o sırada değişirse cevap gelmez.
pub async fn calistir(wv: &Webview, js: String) -> Option<String> {
    let (yolla, al) = tokio::sync::oneshot::channel();
    let yolla = Mutex::new(Some(yolla));
    wv.eval_with_callback(js, move |ham| {
        if let Some(y) = yolla.lock().unwrap().take() {
            let _ = y.send(ham);
        }
    })
    .ok()?;
    let ham = tokio::time::timeout(Duration::from_secs(5), al).await.ok()?.ok()?;
    serde_json::from_str(&ham).ok()
}

/// Açık sayfayı bir kez okur.
pub async fn tara_bir(wv: &Webview) -> Option<Anlik> {
    let asil = || wv.url().ok().and_then(|u| platform_bul(u.as_str()));
    let (p, k) = (asil()?, kasa::yukle());
    let ben = k.hesaplar.iter().find(|h| h.id == p).map(|h| h.kullanici.trim_start_matches("u/").trim_start_matches('@').to_string()).unwrap_or_default();
    // Şarkının yeri aranacak Reel'ler yalnızca YouTube'da bir video açıkken verilir.
    let izler = if p == "youtube" && wv.url().is_ok_and(|u| u.path() == "/watch") {
        let l: Vec<Value> = k.hesaplar.iter().flat_map(|h| &h.istatistik.gonderiler).filter_map(|g| g.ses.as_ref().filter(|s| s.sarki_bas.is_none() && !s.iz.is_empty()).map(|s| json!({ "url": g.url, "iz": s.iz }))).take(20).collect();
        format!("window.__sw_izler={};", json!(l))
    } else {
        String::new()
    };
    let s = calistir(wv, format!("window.__sw_ben={};window.__sw_okuyucu={};{izler}{TARA_JS}", json!(ben), wv.label() == OKUYUCU)).await?;
    // Sayfa kendini başka platform gibi gösteremesin: asıl adres esas alınır.
    serde_json::from_str::<Anlik>(&s).ok().filter(|a| asil() == Some(a.p.as_str()))
}

/// Taramayı deftere geçirir ve ekrana haber verir. `kesin`: çıkış bir an için değil, gerçekten görüldü.
pub fn isle(app: &AppHandle, a: &Anlik, acik: Option<&str>, kesin: bool) {
    if !a.tani.is_empty() {
        static SON: Mutex<String> = Mutex::new(String::new());
        let (metin, mut son) = (format!("{}\n{}", a.p, a.tani), SON.lock().unwrap());
        if *son != metin {
            let _ = std::fs::write(kasa::kasa_klasoru().join("okuma-tani.txt"), &metin);
            *son = metin;
        }
    }
    if !a.sarkilar.is_empty() {
        let _ = kasa::guncelle_gerekirse(|k| {
            let mut degisti = false;
            for s in &a.sarkilar {
                if let Some(h) = k.gonderi(&s.url).ok().and_then(|g| g.ses.as_mut()).filter(|h| h.sarki_bas.is_none()) {
                    (h.sarki_bas, h.sarki_tam) = (Some(s.bas.max(0.0)), Some(s.tam));
                    degisti = true;
                }
            }
            ((), degisti)
        });
    }
    match kasa::guncelle_gerekirse(|k| {
        let s = anlik_isle(k, a, acik, kesin);
        let degisti = s.as_ref().is_some_and(|x| x.1);
        (s.map(|x| x.0), degisti)
    }) {
        Ok(Some(b)) => {
            let _ = app.emit_to("main", "site_durum", b);
        }
        Ok(None) => {}
        Err(e) => {
            let _ = app.emit_to("main", "site_hata", e.mesaj);
        }
    }
}

/// Kullanıcının açtığı sitenin taraması.
fn tara_webview(app: &AppHandle, wv: &Webview) {
    let (app, wv) = (app.clone(), wv.clone());
    tauri::async_runtime::spawn(async move {
        let Some(a) = tara_bir(&wv).await else { return };
        let kesin = if a.cikis {
            CIKIS.fetch_add(1, Ordering::SeqCst) + 1 >= CIKIS_ESIK
        } else {
            CIKIS.store(0, Ordering::SeqCst);
            false
        };
        isle(&app, &a, wv.label().strip_prefix("site-"), kesin);
    });
}

pub fn olustur(app: &AppHandle, etiket: &str, u: Url, konum: LogicalPosition<f64>, boyut: LogicalSize<f64>) -> Sonuc<Webview> {
    let pencere = app.get_window("main").ok_or_else(|| Hata::yeni("pencere", "Ana pencere bulunamadı."))?;
    let profil = kasa::kasa_klasoru().join("web-oturum");
    let _ = std::fs::create_dir_all(&profil);
    let app_load = app.clone();
    let okuyucu_mu = etiket == OKUYUCU;
    let site = etiket.starts_with("site-");
    let mut builder = WebviewBuilder::new(etiket, WebviewUrl::External(u))
        .data_directory(profil)
        // Okuyucu veya arka plan gezgini açılınca kullanıcının yazdığı yerden imleci almasın.
        .focused(site)
        // "Google ile devam et" gibi girişler açılır pencere ister; aynı oturumu paylaşır.
        .on_new_window(move |_u, _f| if site { NewWindowResponse::Allow } else { NewWindowResponse::Deny })
        .on_page_load(move |wv, yuk| {
            if okuyucu_mu {
                // Okuyucunun sayfasını okuyucunun kendisi tarar.
                if yuk.event() == PageLoadEvent::Started {
                    OKUYUCU_SAYFA.fetch_add(1, Ordering::SeqCst);
                }
                return;
            }
            if !site {
                return;
            }
            if yuk.event() != PageLoadEvent::Finished {
                return;
            }
            CIKIS.store(0, Ordering::SeqCst);
            taslak::sayfa_acildi(&app_load, &wv);
            {
                let mut t = TEMIZLENECEK.lock().unwrap();
                if t.is_some() && t.as_deref() == platform_bul(yuk.url().as_str()) {
                    *t = None;
                    let _ = wv.eval("try{localStorage.clear();sessionStorage.clear()}catch(e){}location.reload()");
                    return;
                }
            }
            let (app, wv) = (app_load.clone(), wv.clone());
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(1200)).await;
                tara_webview(&app, &wv);
            });
        });
    if okuyucu_mu {
        builder = builder.initialization_script(OKUYUCU_JS);
    }
    pencere.add_child(builder, konum, boyut).map_err(|e| Hata::yeni("tarayici", format!("Site açılamadı: {e}")))
}

pub fn site(app: &AppHandle, id: &str) -> Option<Webview> {
    app.get_webview(&format!("site-{id}"))
}

pub fn acik_id() -> Option<String> {
    ACIK.lock().unwrap().clone()
}

fn acik_site(app: &AppHandle) -> Option<Webview> {
    let id = ACIK.lock().unwrap().clone()?;
    site(app, &id)
}

fn yerlestir(wv: &Webview, y: Konum) {
    let _ = wv.set_bounds(Rect { position: LogicalPosition::new(y.x, y.y).into(), size: LogicalSize::new(y.en.max(180.0), y.boy.max(180.0)).into() });
}

/// Siteyi açar. İlk açılışta kullanıcının kendi gönderileri gelir, sayılar böylece deftere yazılır; sonra kaldığı yerden gösterir.
pub fn ac(app: &AppHandle, a: Ac) -> Sonuc<()> {
    static ILK: Mutex<()> = Mutex::new(());
    let _kilit = ILK.lock().unwrap();
    let ana = ana_sayfa(&a.id).ok_or_else(|| Hata::yeni("platform", "Bilinmeyen platform."))?;
    let git = a.url.as_deref().map(adres).transpose()?;
    if git.as_ref().is_some_and(|u| platform_bul(u.as_str()) != Some(a.id.as_str())) {
        return Err(Hata::yeni("adres", "Bu adres o siteye ait değil."));
    }
    if let Some(u) = &a.url {
        taslak::ekran_acildi(u);
    }
    gizle(app);
    CIKIS.store(0, Ordering::SeqCst);
    *ACIK.lock().unwrap() = Some(a.id.clone());
    match site(app, &a.id) {
        Some(wv) => {
            yerlestir(&wv, a.yer);
            if let Some(u) = git {
                wv.navigate(u).map_err(|e| Hata::yeni("tarayici", e.to_string()))?;
            }
            let _ = wv.show();
        }
        None => {
            let kendi = kasa::yukle().hesaplar.iter().find(|h| h.id == a.id && h.web_bagli && matches!(h.id.as_str(), "x" | "instagram" | "youtube")).and_then(profil_sayfasi);
            let u = git.map_or_else(|| adres(kendi.as_deref().unwrap_or(ana)), Ok)?;
            olustur(app, &format!("site-{}", a.id), u, LogicalPosition::new(a.yer.x, a.yer.y), LogicalSize::new(a.yer.en.max(180.0), a.yer.boy.max(180.0)))?;
        }
    }
    Ok(())
}

pub fn yer(app: &AppHandle, y: Konum) {
    if let Some(wv) = acik_site(app) {
        yerlestir(&wv, y);
    }
}

pub fn gizle(app: &AppHandle) {
    if let Some(wv) = acik_site(app) {
        let _ = wv.hide();
    }
    *ACIK.lock().unwrap() = None;
}

pub fn tara(app: &AppHandle) {
    if let Some(wv) = acik_site(app) {
        tara_webview(app, &wv);
    }
}

pub fn eylem(app: &AppHandle, is: &str) -> Sonuc<()> {
    let Some(wv) = acik_site(app) else { return Ok(()) };
    let js = match is {
        "geri" => "history.back()",
        "ileri" => "history.forward()",
        "yenile" => "location.reload()",
        "profil" | "ana" => {
            let id = ACIK.lock().unwrap().clone().unwrap_or_default();
            let hedef = if is == "ana" { ana_sayfa(&id).map(String::from) } else { kasa::yukle().hesaplar.iter().find(|h| h.id == id).and_then(profil_sayfasi) };
            let hedef = hedef.ok_or_else(|| Hata::yeni("profil", if id == "telegram" { "Önce Defter'de kanalını ekle." } else { "Profilin henüz tanınmadı. Sitede bir kez kendi profiline gir." }))?;
            return wv.navigate(adres(&hedef)?).map_err(|e| Hata::yeni("tarayici", e.to_string()));
        }
        _ => return Ok(()),
    };
    let _ = wv.eval(js);
    Ok(())
}

/// Oturumu bu bilgisayardan gerçekten siler; yalnızca "bağlı" yazısını kaldırmaz. Defter kalır.
pub async fn oturum_kapat(app: &AppHandle, pid: &str) -> Sonuc<()> {
    let siteler: &[&str] = match pid {
        "youtube" => &["https://www.youtube.com/", "https://studio.youtube.com/", "https://accounts.google.com/"],
        "x" => &["https://x.com/", "https://twitter.com/"],
        "instagram" => &["https://www.instagram.com/"],
        "reddit" => &["https://www.reddit.com/"],
        "linkedin" => &["https://www.linkedin.com/"],
        "tiktok" => &["https://www.tiktok.com/"],
        "facebook" => &["https://www.facebook.com/"],
        "telegram" => &["https://web.telegram.org/"],
        _ => return Err(Hata::yeni("platform", "Bilinmeyen platform.")),
    };
    let wv = site(app, pid).ok_or_else(|| Hata::yeni("site", "Önce siteyi aç."))?;
    let hata = |e: tauri::Error| Hata::yeni("tarayici", format!("Oturum silinemedi: {e}"));
    for s in siteler {
        for c in wv.cookies_for_url(adres(s)?).map_err(hata)? {
            wv.delete_cookie(c).map_err(hata)?;
        }
    }
    // Sayfa açılınca tarayıcı deposu da silinir (on_page_load).
    *TEMIZLENECEK.lock().unwrap() = Some(pid.to_string());
    wv.navigate(adres(ana_sayfa(pid).unwrap_or_default())?).map_err(hata)?;
    kasa::guncelle(|k| {
        if let Some(x) = k.hesaplar.iter_mut().find(|x| x.id == pid) {
            x.web_bagli = false;
        }
        Ok(())
    })
}

#[cfg(test)]
mod testler {
    use super::*;

    fn anlik(p: &str, ok: bool, u: &str) -> Anlik {
        Anlik { p: p.into(), ok, cikis: !ok, u: u.into(), url: if ok { format!("https://ornek.com/{u}") } else { String::new() }, ..Default::default() }
    }
    fn hesap<'a>(k: &'a KasaVeri, id: &str) -> &'a Hesap {
        k.hesaplar.iter().find(|x| x.id == id).unwrap()
    }
    fn g(u: &str) -> Gonderi {
        Gonderi { baslik: u.into(), url: u.into(), izlenme: Some(1), ..Default::default() }
    }

    #[test]
    fn benzer_adresler_platform_sayilmaz() {
        for u in ["https://instagram.com.kotu.site/", "https://notx.com/", "https://sahteinstagram.com/", "https://example.com"] {
            assert_eq!(platform_bul(u), None, "{u}");
        }
        assert_eq!(platform_bul("https://twitter.com/a"), Some("x"));
        assert_eq!(platform_bul("https://studio.youtube.com/channel/UC1"), Some("youtube"));
        assert!(kasa::PLATFORMLAR.iter().all(|(p, _)| platform_bul(ana_sayfa(p).unwrap()) == Some(p)));
    }

    #[test]
    fn yalniz_acik_sitenin_hesabi_baglanir() {
        let mut k = KasaVeri::yeni();
        let (b, degisti) = anlik_isle(&mut k, &anlik("tiktok", false, ""), Some("tiktok"), true).unwrap();
        assert!(b["ok"] == false && !degisti && !hesap(&k, "tiktok").web_bagli);
        // Instagram'a "Facebook ile gir" derken Facebook kendiliğinden bağlanmaz.
        assert!(anlik_isle(&mut k, &anlik("facebook", true, "Ben"), Some("instagram"), false).is_none());
    }

    #[test]
    fn oturum_dusunce_anlasilir() {
        let mut k = KasaVeri::yeni();
        let s = anlik("x", true, "@ben");
        assert!(anlik_isle(&mut k, &s, Some("x"), false).unwrap().1);
        assert!(!anlik_isle(&mut k, &s, Some("x"), false).unwrap().1);
        assert!(!anlik_isle(&mut k, &anlik("x", false, ""), Some("x"), false).unwrap().1);
        assert!(anlik_isle(&mut k, &anlik("x", false, ""), Some("x"), true).unwrap().0["dustu"] == true);
        assert!(!hesap(&k, "x").web_bagli);
    }

    #[test]
    fn gizli_video_silinir_ve_yalniz_eklenen_kanal_okunur() {
        let mut k = KasaVeri::yeni();
        let mut s = anlik("youtube", true, "kanal");
        s.gonderiler = vec![g("acik"), g("sonra-gizlenen")];
        anlik_isle(&mut k, &s, Some("youtube"), false);
        s.gonderiler = vec![g("acik")];
        s.gizli = vec!["sonra-gizlenen".into()];
        anlik_isle(&mut k, &s, Some("youtube"), false);
        let l = &hesap(&k, "youtube").istatistik.gonderiler;
        assert!(l.len() == 1 && l[0].url == "acik");

        let o = |ad: &str| Anlik { p: "telegram".into(), kanal: Some(Kanal { ad: ad.into(), baslik: "B".into(), abone: Some(5) }), ..Default::default() };
        assert!(anlik_isle(&mut k, &o("baskasi"), None, true).is_none());
        k.hesaplar.iter_mut().find(|h| h.id == "telegram").unwrap().kanallar.push(Kanal { ad: "Benim".into(), ..Default::default() });
        assert!(anlik_isle(&mut k, &o("benim"), None, true).unwrap().1);
        let t = hesap(&k, "telegram");
        assert!(t.istatistik.takipci == Some(5) && !t.web_bagli);
        // Sayılar aynı kalsa da son okuma ilerler.
        k.hesaplar.iter_mut().find(|h| h.id == "telegram").unwrap().istatistik.zaman -= 3_600_000;
        assert!(anlik_isle(&mut k, &o("benim"), None, true).unwrap().1 && kasa::simdi_ms() - hesap(&k, "telegram").istatistik.zaman < 60_000);
        assert_eq!(kanal_adi("https://t.me/s/kanal_1/").unwrap(), "kanal_1");
        assert!(kanal_adi("ali veli").is_err() && kanal_adi("t.me/+AbCdEf").is_err());
    }

    #[test]
    fn cevap_gonderi_diye_yazilmaz() {
        let mut k = KasaVeri::yeni();
        let mut s = anlik("x", true, "@ben");
        s.gonderiler = vec![g("gonderi")];
        anlik_isle(&mut k, &s, Some("x"), false);
        s.yalniz_bilinen = true;
        s.gonderiler = vec![Gonderi { izlenme: Some(27), ..g("gonderi") }, g("cevap")];
        anlik_isle(&mut k, &s, Some("x"), false);
        let l = &hesap(&k, "x").istatistik.gonderiler;
        assert!(l.len() == 1 && l[0].izlenme == Some(27));
    }

    #[test]
    fn analiz_sayfasi_bilinen_gonderiyi_gunceller() {
        let mut k = KasaVeri::yeni();
        let mut s = anlik("instagram", true, "@ben");
        s.gonderiler = vec![g("https://www.instagram.com/ben/p/DhZOa1VuM2d/")];
        anlik_isle(&mut k, &s, Some("instagram"), false);
        s.yalniz_bilinen = true;
        s.gonderiler = vec![Gonderi { erisim: Some(645), ..g("https://www.instagram.com/ben/reel/DhZOa1VuM2d/") }, g("https://www.instagram.com/ben/reel/Dhg1blRuRft/")];
        anlik_isle(&mut k, &s, Some("instagram"), false);
        let l = &hesap(&k, "instagram").istatistik.gonderiler;
        assert!(l.len() == 1 && l[0].erisim == Some(645) && l[0].url.contains("/p/"));

        let mut r = anlik("reddit", true, "u/ben");
        r.karma = Some(Karma { toplam: 12, yorum: 9, gonderi: 3, acilis: 1 });
        assert!(anlik_isle(&mut k, &r, Some("reddit"), false).unwrap().1);
        assert_eq!(hesap(&k, "reddit").karma.as_ref().unwrap().yorum, 9);
    }

    #[test]
    fn hesap_degisince_eski_sayilar_tasinmaz() {
        let mut k = KasaVeri::yeni();
        let mut s = anlik("instagram", true, "@eski");
        s.takipci = Some(900);
        anlik_isle(&mut k, &s, Some("instagram"), false);
        anlik_isle(&mut k, &anlik("instagram", true, "@yeni"), Some("instagram"), false);
        let h = hesap(&k, "instagram");
        assert!(h.kullanici == "@yeni" && h.istatistik.takipci.is_none() && h.gecmis.is_empty());
        assert!(profil_sayfasi(h).unwrap().ends_with("/reels/"));
    }
}
