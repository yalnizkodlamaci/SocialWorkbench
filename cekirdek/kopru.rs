//! Canlı köprü: açık uygulama ile yapay zekânın başlattığı `SocialWorkbench.exe mcp` süreci arasındaki yerel bağ.
//! - Yalnızca 127.0.0.1'i dinler. Kapı ve anahtar her açılışta rastgele seçilir, `kopru.json` dosyasına yazılır,
//!   uygulama kapanınca silinir. Anahtarı bilmeyen program ve tarayıcıdaki hiçbir site kabul edilmez.
//! - Her istekte kullanıcının seçtiği izne burada, uygulama tarafında bakılır. Ne yapıldığı Yapay Zekâ ekranında yazar.

use crate::{
    gezgin,
    kasa::{self, Hesap, Izin, KasaVeri},
    okuyucu, taslak,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter};

const EN_COK_GOVDE: usize = 256 * 1024;
/// Bundan uzun süren yenilemenin cevabı beklenmez; okuma arkada biter, sonucu durum sorusuyla alınır.
const YENILEME_BEKLE: Duration = Duration::from_secs(50);
/// Son okumadan bu kadar sonra sayılar bayat sayılır.
pub const BAYAT: u64 = 24 * 3_600_000;

pub const KAPALI: &str = "Social Workbench masaüstü uygulaması açık değil, yalnız son kayıtlı defter okundu.";

#[derive(Serialize, Deserialize)]
struct Kopru {
    port: u16,
    token: String,
    pid: u32,
    surum: String,
}

fn yol() -> PathBuf {
    kasa::kasa_klasoru().join("kopru.json")
}

/// 256 bitlik anahtar. Rastgele sayı alınamazsa köprü açılmaz.
fn anahtar() -> io::Result<String> {
    let mut b = [0u8; 32];
    #[cfg(windows)]
    {
        use windows_sys::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
        let d = unsafe { BCryptGenRandom(std::ptr::null_mut(), b.as_mut_ptr(), b.len() as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
        if d != 0 {
            return Err(io::Error::other(format!("rastgele sayı alınamadı ({d:#x})")));
        }
    }
    #[cfg(not(windows))]
    fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/* ---------- Uygulama tarafı ---------- */

/// Köprüyü açar. Açılamazsa uygulama çalışmaya devam eder, yapay zekâ yalnız defteri okur.
pub fn baslat(app: &AppHandle) {
    let kol = app.clone();
    let sonuc = ac(&yol(), move |v| tauri::async_runtime::block_on(istek_isle(&kol, v)));
    if let Err(e) = sonuc {
        crate::hatalar::yaz("kopru", &format!("canlı köprü açılamadı: {e}"), vec![]);
    }
}

/// `kopru.json` yalnızca bu uygulamanınsa silinir.
pub fn kapat() {
    if oku_dosya().is_some_and(|k| k.pid == std::process::id()) {
        let _ = fs::remove_file(yol());
    }
}

fn ac(yol: &std::path::Path, isle: impl Fn(Value) -> Value + Send + Sync + 'static) -> io::Result<u16> {
    let mut son_hata = None;
    let mut dinleyici = None;
    for _ in 0..4 {
        match TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) {
            Ok(d) => {
                dinleyici = Some(d);
                break;
            }
            Err(e) => {
                son_hata = Some(e);
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    }
    let dinleyici = dinleyici.ok_or_else(|| son_hata.unwrap_or_else(|| io::Error::other("kapı açılamadı")))?;
    let k = Kopru { port: dinleyici.local_addr()?.port(), token: anahtar()?, pid: std::process::id(), surum: env!("CARGO_PKG_VERSION").into() };
    if let Some(p) = yol.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = yol.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&k)?)?;
    fs::rename(&tmp, yol)?;
    let (port, isle, acik) = (k.port, Arc::new(isle), Arc::new(AtomicUsize::new(0)));
    let k = Arc::new(k);
    std::thread::spawn(move || {
        for b in dinleyici.incoming().flatten() {
            if acik.load(Ordering::SeqCst) >= 8 {
                continue;
            }
            acik.fetch_add(1, Ordering::SeqCst);
            let (k, isle, acik) = (k.clone(), isle.clone(), acik.clone());
            std::thread::spawn(move || {
                let _ = konus(b, &k, &*isle);
                acik.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    Ok(port)
}

fn konus(b: TcpStream, k: &Kopru, isle: &dyn Fn(Value) -> Value) -> io::Result<()> {
    b.set_read_timeout(Some(Duration::from_secs(5)))?;
    b.set_write_timeout(Some(Duration::from_secs(15)))?;
    let mut o = BufReader::new(b.try_clone()?);
    let (kod, govde) = match istek_oku(&mut o, k.port, &k.token) {
        // İşin çökmesi köprüyü kapatmaz.
        Ok(v) => match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| isle(v))) {
            Ok(c) => (200, c),
            Err(_) => (500, json!({ "ok": false, "mesaj": "Bu işte beklenmeyen bir sorun çıktı." })),
        },
        Err((kod, m)) => (kod, json!({ "ok": false, "mesaj": m })),
    };
    let govde = govde.to_string();
    let mut b = b;
    write!(b, "HTTP/1.1 {kod} X\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{govde}", govde.len())?;
    b.flush()
}

/// Uzunluğu aynı iki yazıyı hep aynı sürede karşılaştırır.
fn esit(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |t, (x, y)| t | (x ^ y)) == 0
}

/// İsteği okur. Tarayıcıdan gelen istek `Origin` / `Sec-Fetch-Site` taşır; başka adla gelen `Host` DNS hilesidir.
fn istek_oku(b: &mut impl BufRead, port: u16, token: &str) -> Result<Value, (u16, &'static str)> {
    let bozuk = |_: io::Error| -> (u16, &'static str) { (400, "İstek okunamadı.") };
    let mut bas = b.by_ref().take(8 * 1024);
    let mut s = String::new();
    bas.read_line(&mut s).map_err(bozuk)?;
    if s.trim_end() != "POST /canli HTTP/1.1" {
        return Err((404, "Bulunamadı."));
    }
    let (mut boy, mut izinli, mut ev, mut site) = (None, false, false, false);
    loop {
        s.clear();
        bas.read_line(&mut s).map_err(bozuk)?;
        if !s.ends_with('\n') {
            return Err((431, "Başlıklar çok uzun ya da eksik."));
        }
        let s = s.trim_end();
        if s.is_empty() {
            break;
        }
        let Some((ad, deger)) = s.split_once(':') else { return Err((400, "Başlık bozuk.")) };
        match ad.to_ascii_lowercase().as_str() {
            "host" => ev = deger.trim() == format!("127.0.0.1:{port}"),
            "authorization" => izinli = esit(deger.trim(), &format!("Bearer {token}")),
            "content-length" => boy = deger.trim().parse::<usize>().ok(),
            "origin" | "referer" | "cookie" | "sec-fetch-site" => site = true,
            _ => {}
        }
    }
    if site || !ev {
        return Err((403, "Bu istek kabul edilmez."));
    }
    if !izinli {
        return Err((401, "Anahtar yanlış."));
    }
    let Some(boy) = boy.filter(|n| *n <= EN_COK_GOVDE) else { return Err((413, "Gövde boyu uygun değil.")) };
    let mut g = vec![0; boy];
    b.read_exact(&mut g).map_err(bozuk)?;
    serde_json::from_slice(&g).map_err(|_| (400, "Gövde JSON değil."))
}

/* ---------- İstekler ---------- */

/// Yapay zekânın son canlı işleri; kullanıcı ne yapıldığını buradan görür.
static ISLER: Mutex<VecDeque<Value>> = Mutex::new(VecDeque::new());

fn is_yaz(app: &AppHandle, is: &str, platform: &str, oldu: bool, mesaj: &str) {
    {
        let mut l = ISLER.lock().unwrap();
        l.push_front(json!({ "zaman": kasa::simdi_ms(), "is": is, "platform": platform, "oldu": oldu, "mesaj": mesaj }));
        l.truncate(30);
    }
    let _ = app.emit_to("main", "canli_is", ());
}

pub fn izin_adi(i: Izin) -> &'static str {
    match i {
        Izin::Kapali => "Yalnız Defter (Kapalı)",
        Izin::Oku => "Canlı Okuma",
        Izin::Taslak => "Canlı Okuma + Taslak Hazırlama",
    }
}

async fn istek_isle(app: &AppHandle, v: Value) -> Value {
    let (is, veri) = (v["is"].as_str().unwrap_or("").to_string(), v["veri"].clone());
    let izin = kasa::yukle().izin();
    if is == "durum" {
        return json!({ "ok": true, "veri": durum() });
    }
    let gerek = match is.as_str() {
        "yenile" | "oku" | "gez_git" | "gez_kaydir" | "gez_oku" | "gez_goruntu" | "gez_tikla" => Izin::Oku,
        "taslak" => Izin::Taslak,
        _ => return json!({ "ok": false, "mesaj": format!("Bilinmeyen iş: {is}") }),
    };
    let yazi = |ad: &str| veri[ad].as_str().unwrap_or("").trim().to_string();
    let platform = yazi("platform");
    let sonuc = if izin < gerek {
        Err(format!("İzin yok. Uygulamadaki Yapay Zekâ ekranında \"{}\" seçili, bu iş için \"{}\" gerekiyor. İzni yalnız kullanıcı değiştirir.", izin_adi(izin), izin_adi(gerek)))
    } else {
        match is.as_str() {
            "yenile" => okuyucu::yenile(app, if platform.is_empty() || platform == "all" { vec![] } else { vec![platform.clone()] }, true, YENILEME_BEKLE).await,
            "oku" => okuyucu::oku(app, &platform, &yazi("url"), &yazi("mod")).await,
            "gez_git" => gezgin::git(app, &yazi("url"), &platform, veri["bekle_ms"].as_u64().unwrap_or(2200)).await,
            "gez_kaydir" => gezgin::kaydir(app, &platform, veri["yon"].as_str().unwrap_or("down"), veri["miktar"].as_i64().unwrap_or(750), veri["bekle_ms"].as_u64().unwrap_or(900)).await,
            "gez_oku" => gezgin::sayfa_oku(app, &platform, veri["en_cok"].as_u64().unwrap_or(8000) as usize).await,
            "gez_goruntu" => gezgin::ekran_goruntusu(app, &platform, veri["en"].as_u64().unwrap_or(1024) as u32).await,
            "gez_tikla" => gezgin::tikla(app, &platform, &yazi("metin"), &yazi("secici"), veri["bekle_ms"].as_u64().unwrap_or(1200)).await,
            _ => match serde_json::from_value(veri.clone()) {
                Ok(i) => taslak::hazirla(app, i).await,
                Err(e) => Err(crate::hata::Hata::yeni("veri", e.to_string())),
            },
        }
        .map_err(|e| e.mesaj)
    };
    let kayit_p = if !platform.is_empty() { platform.clone() } else { sonuc.as_ref().ok().and_then(|v| v["platform"].as_str()).unwrap_or("").to_string() };
    is_yaz(app, &if is == "oku" { format!("oku:{}", yazi("mod")) } else { is }, &kayit_p, sonuc.is_ok(), sonuc.as_ref().err().map_or("", |s| s));
    match sonuc {
        Ok(v) => json!({ "ok": true, "veri": v }),
        Err(m) => json!({ "ok": false, "mesaj": m }),
    }
}

/// Oturumlar ve son okumalar. Uygulama kapalıyken de defterden söylenir.
pub fn platformlar(k: &KasaVeri) -> Vec<Value> {
    let simdi = kasa::simdi_ms();
    let oturum = |h: &Hesap| if okuyucu::okunur(h) { "acik" } else if h.kullanici.is_empty() { "bagli_degil" } else { "kapali" };
    k.hesaplar
        .iter()
        .map(|h| {
            let z = h.istatistik.zaman;
            json!({
                "platform": h.id, "hesap": h.kullanici, "oturum": if h.id == "telegram" { if h.kanallar.is_empty() { "kanal_eklenmemis" } else { "gerekmez" } } else { oturum(h) },
                "son_okuma": (z > 0).then(|| kasa::yerel(z)), "kac_dakika_once": (z > 0).then(|| simdi.saturating_sub(z) / 60_000), "guncel": z > 0 && simdi.saturating_sub(z) < BAYAT,
                "takipci": h.istatistik.takipci, "gonderi": h.istatistik.gonderiler.len()
            })
        })
        .collect()
}

/// Yapay zekâya giden canlı durum.
fn durum() -> Value {
    let (k, o) = (kasa::yukle(), okuyucu::durum());
    json!({
        "uygulama_acik": true, "surum": env!("CARGO_PKG_VERSION"), "izin": k.canli_izin_adi(), "izin_adi": izin_adi(k.izin()), "simdi": kasa::yerel(kasa::simdi_ms()),
        "platformlar": platformlar(&k), "okuma": o, "bu_saat_kalan_sayfa": okuyucu::kalan_hak(),
        "taslak": taslak::son().map(|t| json!({ "id": t.id, "platform": t.platform, "durum": t.durum, "kutuya_yazildi": t.yazildi, "metin": t.metin.chars().take(120).collect::<String>() }))
    })
}

/// Yapay Zekâ ekranının gösterdiği.
pub fn ekran() -> Value {
    json!({ "izin": kasa::yukle().canli_izin_adi(), "acik": yol().exists(), "isler": *ISLER.lock().unwrap(), "okuma": okuyucu::durum(), "taslak": taslak::son() })
}

/* ---------- MCP süreci tarafı ---------- */

pub enum Sorun {
    /// Uygulama kapalı ya da köprüsü yok.
    Kapali,
    /// Uygulama cevap verdi: olmadı.
    Olmadi(String),
}

fn oku_dosya() -> Option<Kopru> {
    serde_json::from_str(&fs::read_to_string(yol()).ok()?).ok()
}

/// Açık uygulamaya sorar.
pub fn sor(is: &str, veri: Value, bekle: Duration) -> Result<Value, Sorun> {
    oku_dosya().map_or(Err(Sorun::Kapali), |k| sor_ile(&k, is, veri, bekle))
}

/// Uygulama çöktüyse dosya kalır ama kapıyı dinleyen yoktur. VPN yeniden bağlanırken Windows yerel bağlantıyı da
/// kısa süre reddeder; o zaman uygulama kapalı denmez, biraz beklenir.
fn baglan(port: u16) -> Result<TcpStream, Sorun> {
    let mut kalan = 8;
    loop {
        let e = match TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_secs(2)) {
            Ok(b) => return Ok(b),
            Err(e) => e,
        };
        if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::TimedOut) {
            return Err(Sorun::Kapali);
        }
        kalan -= 1;
        if kalan == 0 {
            return Err(Sorun::Olmadi(format!("Uygulamaya şu an bağlanılamadı ({e}). Güvenlik duvarı ya da VPN, bilgisayarın içindeki bağlantıyı kesmiş olabilir; birazdan yeniden dene.")));
        }
        std::thread::sleep(Duration::from_millis(400));
    }
}

fn sor_ile(k: &Kopru, is: &str, veri: Value, bekle: Duration) -> Result<Value, Sorun> {
    let mut b = baglan(k.port)?;
    let govde = json!({ "is": is, "veri": veri }).to_string();
    let git = |b: &mut TcpStream| -> io::Result<String> {
        b.set_read_timeout(Some(bekle))?;
        write!(b, "POST /canli HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{govde}", k.port, k.token, govde.len())?;
        let mut s = String::new();
        b.read_to_string(&mut s)?;
        Ok(s)
    };
    let cevap = git(&mut b).map_err(|e| match e.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Sorun::Olmadi("Uygulama zamanında cevap vermedi. socialworkbench_live_status ile duruma bak.".into()),
        _ => Sorun::Kapali,
    })?;
    // Kapıyı sonradan başka bir program almışsa cevabı bizim biçimimizde değildir.
    let v: Value = cevap.split_once("\r\n\r\n").and_then(|(_, g)| serde_json::from_str(g).ok()).ok_or(Sorun::Kapali)?;
    match (v["ok"].as_bool(), v["mesaj"].as_str()) {
        (Some(true), _) => Ok(v["veri"].clone()),
        (Some(false), m) => Err(Sorun::Olmadi(m.unwrap_or("Olmadı.").into())),
        _ => Err(Sorun::Kapali),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn istek(satirlar: &[&str], govde: &str) -> Result<Value, (u16, &'static str)> {
        istek_oku(&mut io::Cursor::new(format!("{}\r\n\r\n{govde}", satirlar.join("\r\n"))), 5000, "gizli")
    }

    #[test]
    fn yalniz_anahtari_bilen_yerel_program_kabul_edilir() {
        let (ilk, ev, izin, boy) = ("POST /canli HTTP/1.1", "Host: 127.0.0.1:5000", "Authorization: Bearer gizli", "Content-Length: 12");
        assert_eq!(istek(&[ilk, ev, izin, boy], r#"{"is":"dur"}"#).unwrap()["is"], "dur");
        for (kod, l) in [
            (401, vec![ilk, ev, boy]),
            (401, vec![ilk, ev, "Authorization: Bearer gizlj", boy]),
            (401, vec![ilk, ev, "Authorization: Bearer giz", boy]),
            (403, vec![ilk, "Host: kotu.site:5000", izin, boy]),
            (403, vec![ilk, "Host: 127.0.0.1:5001", izin, boy]),
            (403, vec![ilk, ev, izin, boy, "Origin: https://www.instagram.com"]),
            (403, vec![ilk, ev, izin, boy, "sec-fetch-site: cross-site"]),
            (403, vec![ilk, izin, boy]),
            (404, vec!["GET /canli HTTP/1.1", ev, izin]),
            (404, vec!["POST /baska HTTP/1.1", ev, izin, boy]),
            (413, vec![ilk, ev, izin]),
            (413, vec![ilk, ev, izin, "Content-Length: 99999999"]),
            (400, vec![ilk, ev, izin, "Content-Length: 40"]),
        ] {
            assert_eq!(istek(&l, r#"{"is":"dur"}"#).unwrap_err().0, kod, "{l:?}");
        }
        assert_eq!(istek(&[ilk, ev, izin, &format!("X: {}", "a".repeat(9000)), boy], "{}").unwrap_err().0, 431);
    }

    #[test]
    fn iki_surec_konusur() {
        let yol = std::env::temp_dir().join(format!("sw-kopru-{}/kopru.json", kasa::simdi_ms()));
        ac(&yol, |v| match v["is"].as_str() {
            Some("yanki") => json!({ "ok": true, "veri": v["veri"] }),
            Some("cok") => panic!("deneme"),
            _ => json!({ "ok": false, "mesaj": "İzin yok." }),
        })
        .unwrap();
        let k: Kopru = serde_json::from_str(&fs::read_to_string(&yol).unwrap()).unwrap();
        assert!(k.token.len() == 64 && k.token != anahtar().unwrap() && k.pid == std::process::id());
        let sure = Duration::from_secs(5);
        assert_eq!(sor_ile(&k, "yanki", json!({ "metin": "çğı\n🎨" }), sure).ok().unwrap()["metin"], "çğı\n🎨");
        assert!(matches!(sor_ile(&k, "x", json!({}), sure), Err(Sorun::Olmadi(m)) if m == "İzin yok."));
        assert!(matches!(sor_ile(&k, "cok", json!({}), sure), Err(Sorun::Olmadi(_))));
        // Çökmeden sonra da cevap verir; yanlış anahtar reddedilir, dinleyen yoksa uygulama kapalıdır.
        assert!(sor_ile(&k, "yanki", json!(1), sure).is_ok());
        assert!(matches!(sor_ile(&Kopru { token: "0".repeat(64), ..k }, "yanki", json!(1), sure), Err(Sorun::Olmadi(m)) if m.contains("Anahtar")));
        let bos = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port();
        assert!(matches!(sor_ile(&Kopru { port: bos, token: String::new(), pid: 0, surum: String::new() }, "yanki", json!(1), sure), Err(Sorun::Kapali)));
        let _ = fs::remove_dir_all(yol.parent().unwrap());
    }

    #[test]
    fn durum_bayat_okumayi_ayirir() {
        let mut k = KasaVeri::yeni();
        let x = k.hesaplar.iter_mut().find(|h| h.id == "x").unwrap();
        (x.web_bagli, x.kullanici, x.istatistik.zaman) = (true, "@ben".into(), kasa::simdi_ms() - BAYAT - 1);
        let l = platformlar(&k);
        let bul = |p: &str| l.iter().find(|x| x["platform"] == p).unwrap();
        assert!(bul("x")["oturum"] == "acik" && bul("x")["guncel"] == false && bul("x")["kac_dakika_once"] == 1440);
        assert!(bul("tiktok")["oturum"] == "bagli_degil" && bul("tiktok")["son_okuma"].is_null() && bul("telegram")["oturum"] == "kanal_eklenmemis");
    }
}
