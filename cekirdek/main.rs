#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Social Workbench: siteler uygulamanın içinde açılır, paylaşılanların defteri tutulur.
//! Yapay zekâ (MCP) aynı defteri okur, değerlendirmesini ve denenecekleri oraya yazar. Uygulama açıkken
//! kullanıcının izni kadar canlı okur ve taslak hazırlar (`kopru.rs`).

mod acilis;
mod analiz;
mod canli_web;
mod defter;
mod gezgin;
mod guncelleme;
mod hata;
mod hatalar;
mod kasa;
mod komut;
mod kopru;
mod kuyruk;
mod mcp;
mod medya;
mod modul;
mod okuyucu;
mod taslak;

mod moduller {
    include!(concat!(env!("OUT_DIR"), "/moduller.rs"));
}

use hata::{Hata, Sonuc};
use modul::{arkada, bilinmeyen, oku};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

const ACILIS: acilis::Tema = acilis::Tema {
    ad: "Social Workbench",
    resim: include_bytes!("acilis.png"),
    vurgu: 0xF59E0B,
    yazi: 0xFFFAF0,
    soluk: 0xA89B86,
    ray: 0x3D2306,
};

#[tauri::command]
async fn cagir(app: AppHandle, kaynak: tauri::Webview, is: String, veri: Value) -> Sonuc {
    // Panelde açılan siteler uygulamaya komut veremez.
    if kaynak.label() != "main" {
        return Err(Hata::yeni("yetki", "Bu sayfa uygulamaya komut veremez."));
    }
    if !matches!(is.as_str(), "acilis" | "acilis_bitti" | "moduller" | "surum" | "kasa_al" | "kuyruk_al" | "canli_ekran" | "site_yer" | "site_tara") {
        hatalar::adim(&is);
    }
    modul::yurut(async move { yap(app, &is, veri).await }).await
}

async fn yap(app: AppHandle, is: &str, veri: Value) -> Sonuc {
    match is {
        "moduller" => Ok(json!(moduller::LISTE)),
        "kasa_al" => {
            let k = kasa::yukle();
            let ozet: serde_json::Map<String, Value> = k.hesaplar.iter().map(|h| (h.id.clone(), analiz::hesap_ozeti(h))).collect();
            let mut v = json!(k);
            v["ozet"] = Value::Object(ozet);
            for (i, h) in k.hesaplar.iter().enumerate() {
                for (n, d) in analiz::gonderi_durumlari(h).into_iter().enumerate() {
                    v["hesaplar"][i]["istatistik"]["gonderiler"][n]["d"] = d;
                }
            }
            Ok(v)
        }

        // Telegram'da istatistiği gösterilecek kendi kanalları.
        "kanallar_yaz" => {
            let l: Vec<String> = oku(veri)?;
            let mut adlar: Vec<String> = Vec::new();
            for x in l.iter().filter(|x| !x.trim().is_empty()) {
                let a = canli_web::kanal_adi(x)?;
                if !adlar.iter().any(|y| y.eq_ignore_ascii_case(&a)) {
                    adlar.push(a);
                }
            }
            kasa::guncelle(|k| {
                let h = k.hesaplar.iter_mut().find(|h| h.id == "telegram").ok_or_else(|| bilinmeyen("telegram"))?;
                let eski = std::mem::take(&mut h.kanallar);
                h.kanallar = adlar.into_iter().map(|a| eski.iter().find(|e| e.ad.eq_ignore_ascii_case(&a)).cloned().unwrap_or(kasa::Kanal { ad: a, ..Default::default() })).collect();
                // Çıkarılan kanalın gönderileri kalmaz.
                let kalir = |u: &str| h.kanallar.iter().any(|k| u.to_lowercase().starts_with(&format!("https://t.me/{}/", k.ad.to_lowercase())));
                h.istatistik.gonderiler.retain(|g| kalir(&g.url));
                h.istatistik.takipci = h.kanallar.iter().map(|k| k.abone).sum::<Option<u64>>().filter(|_| !h.kanallar.is_empty());
                h.gecmis.clear();
                Ok(json!(h))
            })
        }
        "kanallari_oku" => okuyucu::yenile(&app, vec!["telegram".into()], false, Duration::from_secs(120)).await,

        // --- Defter
        "not_yaz" => {
            let (url, metin): (String, String) = oku(veri)?;
            kasa::guncelle(|k| {
                k.gonderi(&url)?.notum = metin.trim().to_string();
                Ok(Value::Null)
            })
        }
        "icerik_yaz" => {
            let (url, konu, kanca, muzik): (String, String, String, String) = oku(veri)?;
            kasa::guncelle(|k| {
                let i = &mut k.gonderi(&url)?.icerik;
                (i.konu, i.kanca, i.muzik) = (konu.trim().into(), kanca.trim().into(), muzik.trim().into());
                Ok(Value::Null)
            })
        }
        // Gönderinin özgün dosyası: süre ve ses buradan öğrenilir, yapay zekâ içine bakabilir.
        "dosya_bagla" => {
            let url: String = oku(veri)?;
            let (yolla, al) = tokio::sync::oneshot::channel();
            app.dialog().file().add_filter("Fotoğraf ve video", &["png", "jpg", "jpeg", "webp", "mp4", "mov", "webm", "mkv", "avi"]).pick_file(move |y| drop(yolla.send(y)));
            let Some(yol) = al.await.ok().flatten().and_then(|y| y.into_path().ok()) else { return Ok(Value::Null) };
            arkada(move || {
                let yol = yol.to_string_lossy().to_string();
                let (b, _) = medya::goster(&yol)?;
                kasa::guncelle(|k| {
                    let i = &mut k.gonderi(&url)?.icerik;
                    i.dosya = yol.clone();
                    i.sure_sn = b["sure_sn"].as_f64();
                    if i.tur.is_empty() {
                        i.tur = b["tur"].as_str().unwrap_or("").into();
                    }
                    if i.muzik.is_empty() && b["ses"] == false {
                        i.muzik = "sessiz".into();
                    }
                    Ok(json!(true))
                })
            })
            .await
        }
        "gonderi_sil" => {
            let url: String = oku(veri)?;
            kasa::guncelle(|k| {
                for h in &mut k.hesaplar {
                    h.istatistik.gonderiler.retain(|g| g.url != url);
                }
                Ok(Value::Null)
            })
        }
        "deneme_ekle" => {
            let (platform, metin): (String, String) = oku(veri)?;
            kasa::guncelle(|k| Ok(json!(k.kayit_ekle("deneme", &platform, &metin, "")?)))
        }
        "kayit_durum" => {
            let (id, durum): (String, String) = oku(veri)?;
            if !matches!(durum.as_str(), "acik" | "tuttu" | "tutmadi") {
                return Err(bilinmeyen(&durum));
            }
            kasa::guncelle(|k| {
                k.kayit(&id)?.durum = durum;
                Ok(Value::Null)
            })
        }
        "kayit_sil" => {
            let id: String = oku(veri)?;
            kasa::guncelle(|k| {
                k.kayitlar.retain(|x| x.id != id);
                Ok(Value::Null)
            })
        }
        "defter_klasoru" => {
            let k = kasa::yukle();
            defter::disa_yaz(&k).map_err(|e| Hata::yeni("dosya", format!("Klasör yazılamadı: {e}")))?;
            std::process::Command::new("explorer").arg(&k.klasor).spawn().map_err(|e| Hata::yeni("dosya", e.to_string()))?;
            Ok(json!(k.klasor))
        }

        // --- Kuyruk & Zamanlayıcı
        "kuyruk_al" => {
            let v = kuyruk::yukle();
            Ok(json!({ "ogeler": kuyruk::uyarili(&v, &kasa::yukle()), "simdi": kasa::yerel(kasa::simdi_ms()) }))
        }
        "kuyruk_ekle" => Ok(json!(kuyruk::ekle_veya_guncelle(oku(veri)?)?)),
        "kuyruk_durum" => {
            let (id, durum): (String, String) = oku(veri)?;
            Ok(json!(kuyruk::durum_yaz(&id, &durum)?))
        }
        "kuyruk_sil" => {
            let id: String = oku(veri)?;
            kuyruk::sil(&id)?;
            Ok(Value::Null)
        }
        "kuyruk_dosya_sec" => {
            let (yolla, al) = tokio::sync::oneshot::channel();
            app.dialog()
                .file()
                .add_filter("Fotoğraf ve video", &["mp4", "mov", "webm", "png", "jpg", "jpeg", "webp"])
                .pick_file(move |y| drop(yolla.send(y)));
            let yol = al.await.ok().flatten().and_then(|y| y.into_path().ok()).map(|p| p.to_string_lossy().to_string());
            Ok(json!(yol))
        }
        "dosya_goster" => {
            let yol: String = oku(veri)?;
            if yol.trim().is_empty() || !std::path::Path::new(&yol).exists() {
                return Err(Hata::yeni("dosya", "Dosya bilgisayarda bulunamadı."));
            }
            std::process::Command::new("explorer")
                .args(["/select,", &yol])
                .spawn()
                .map_err(|e| Hata::yeni("dosya", e.to_string()))?;
            Ok(Value::Null)
        }

        // --- Canlı okuma ve yapay zekâ
        "canli_ekran" => Ok(kopru::ekran()),
        "canli_izin_yaz" => {
            let izin: String = oku(veri)?;
            if !matches!(izin.as_str(), "kapali" | "oku" | "taslak") {
                return Err(bilinmeyen(&izin));
            }
            kasa::guncelle(|k| {
                k.canli_izin = izin;
                Ok(Value::Null)
            })
        }
        // Boş liste: bağlı olan bütün profiller.
        "canli_yenile" => okuyucu::yenile(&app, oku(veri)?, false, Duration::from_secs(900)).await,
        "canli_dur" => {
            okuyucu::dur();
            Ok(Value::Null)
        }
        "taslak_karar" => {
            let (id, karar): (String, String) = oku(veri)?;
            taslak::karar(&app, &id, &karar).await.map(|()| Value::Null)
        }
        "yazma_ekrani" => {
            let (platform, metin, baslik): (String, String, String) = oku(veri)?;
            let (adres, yontem) = taslak::yazma_ekrani(&platform, &metin, "", &baslik)?;
            Ok(json!({ "adres": adres, "yontem": yontem }))
        }
        // Yapay zekâ uygulamalarının ayar dosyaları; içleri okunmaz, yalnızca yerleri söylenir.
        "mcp_yollari" => {
            let ev = app.path().home_dir()?;
            Ok(json!({
                "exe": std::env::current_exe().map_err(|e| Hata::yeni("dosya", e.to_string()))?,
                "antigravity": ev.join(".gemini").join("config").join("mcp_config.json"),
                "claude": app.path().config_dir()?.join("Claude").join("claude_desktop_config.json"),
                "cursor": ev.join(".cursor").join("mcp.json"),
            }))
        }

        // --- Siteler
        "site_ac" => canli_web::ac(&app, oku(veri)?).map(|()| Value::Null),
        "site_yer" => {
            canli_web::yer(&app, oku(veri)?);
            Ok(Value::Null)
        }
        "site_gizle" => {
            canli_web::gizle(&app);
            Ok(Value::Null)
        }
        "site_eylem" => canli_web::eylem(&app, &oku::<String>(veri)?).map(|()| Value::Null),
        "site_tara" => {
            canli_web::tara(&app);
            Ok(Value::Null)
        }
        "site_cikis" => canli_web::oturum_kapat(&app, &oku::<String>(veri)?).await.map(|()| Value::Null),

        "guncelleme_bekliyor" => Ok(json!(app.state::<guncelleme::Guncelleme>().bekliyor())),
        "guncelleme_hazirla" => Ok(json!(app.state::<guncelleme::Guncelleme>().hazirla(&app).await?)),
        "guncelle" => app.state::<guncelleme::Guncelleme>().kur_ve_ac(&app).await.map(|()| Value::Null),
        "acilis" => {
            let (metin, oran): (String, f32) = oku(veri)?;
            acilis::adim(metin, oran);
            Ok(Value::Null)
        }
        "acilis_bitti" => {
            arkada(|| {
                acilis::dolsun();
                Ok(Value::Null)
            })
            .await?;
            goster(&app);
            Ok(Value::Null)
        }
        "surum" => Ok(json!(app.package_info().version.to_string())),
        _ => Err(bilinmeyen(is)),
    }
}

/// `SOCIAL_WORKBENCH_DENEME`: ayrı veriyle, ekran dışında, kullanıcıyı bölmeden çalışan deneme.
pub fn deneme() -> bool {
    std::env::var_os("SOCIAL_WORKBENCH_DENEME").is_some()
}

fn main() {
    if let Some(kod) = komut::calistir() {
        std::process::exit(kod);
    }
    let mut baglam = tauri::generate_context!();
    hatalar::kur("SocialWorkbench", &baglam.package_info().version.to_string());
    let deneme = std::env::var_os("SOCIAL_WORKBENCH_DENEME").map(PathBuf::from);
    if deneme.is_some() {
        // Deneme penceresi, açık duran asıl uygulamanın verisine dokunmaz.
        for p in &mut baglam.config_mut().app.windows {
            p.data_directory = Some(PathBuf::from("deneme"));
            // Çalışanı bölmez; yerini `goster` ekranın dışına alır.
            (p.skip_taskbar, p.focus, p.focusable) = (true, false, false);
        }
    } else if !acilis::zaten_acik(&baglam.config().identifier) {
        acilis::ac(&ACILIS, false);
        acilis::adim("Açılıyor", 0.05);
    }
    tauri::Builder::default()
        .plugin(if deneme.is_some() { bos() } else { tauri_plugin_single_instance::init(|app, _, _| one_getir(app)) })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            let klasor = match deneme {
                Some(k) => k,
                None => app.path().app_data_dir()?,
            };
            app.manage(guncelleme::Guncelleme::kur(&klasor));
            // Defterin Markdown kopyası Belgeler'de durur.
            let belgeler = if crate::deneme() { klasor.clone() } else { app.path().document_dir()? };
            let _ = kasa::guncelle_gerekirse(|k| {
                let bos = k.klasor.is_empty();
                if bos {
                    k.klasor = belgeler.join("Sosyal Medya Defteri").to_string_lossy().into();
                }
                ((), bos)
            });

            kopru::baslat(app.handle());

            // Yapay zekâ ayrı süreçte çalışır; dosya değişince ekran haberdar edilir.
            let kol = app.handle().clone();
            std::thread::spawn(move || {
                let zaman = || std::fs::metadata(kasa::kasa_yolu()).and_then(|m| m.modified()).ok();
                let kzaman = || std::fs::metadata(kuyruk::kuyruk_yolu()).and_then(|m| m.modified()).ok();
                let (mut son, mut kson) = (None, None);
                loop {
                    std::thread::sleep(Duration::from_millis(1200));
                    let z = zaman();
                    if z != son {
                        son = z;
                        let _ = kol.emit_to("main", "kasa_degisti", ());
                        if let Err(e) = defter::disa_yaz(&kasa::yukle()) {
                            eprintln!("defter klasörü yazılamadı: {e}");
                        }
                    }
                    let kz = kzaman();
                    if kz != kson {
                        kson = kz;
                        let _ = kol.emit_to("main", "kuyruk_degisti", ());
                    }
                }
            });

            let kol = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(12));
                if kol.get_window("main").is_some_and(|p| !p.is_visible().unwrap_or(true)) {
                    goster(&kol);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![cagir, hatalar::hata_yaz, hatalar::hata_adim, hatalar::hata_nabiz])
        .build(baglam)
        .expect("uygulama açılamadı")
        .run(|_, o| {
            if let tauri::RunEvent::Exit = o {
                kopru::kapat();
                hatalar::kapandi();
            }
        });
}

fn goster(app: &AppHandle) {
    if let Some(p) = app.get_window("main") {
        if deneme() {
            // Açılış ayarındaki yer hiçbir ekranda değilse tao onu saymaz, bu yüzden göstermeden hemen önce taşınır.
            let _ = p.set_position(tauri::LogicalPosition::new(-6000.0, 0.0));
        } else {
            let _ = p.maximize();
        }
        let _ = p.show();
        if !deneme() {
            let _ = p.set_focus();
        }
    }
    acilis::kapat();
}

fn one_getir(app: &AppHandle) {
    if let Some(p) = app.get_window("main") {
        let _ = p.unminimize();
        let _ = p.show();
        let _ = p.set_focus();
    }
}

fn bos<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("bos").build()
}
