//! Uygulamanın kendini güncellemesi. Yeni yapı GitHub'dan arkada iner; imzası doğrulanmayan paket kurulmaz.
//! Yalnızca kurulu uygulama (uninstall.exe yanında) güncellenir; tek dosya çalıştırılan exe olduğu gibi kalır.

use crate::hata::{Hata, Sonuc};
use std::{env, fs, path::{Path, PathBuf}, sync::Mutex, time::Duration};
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

pub struct Guncelleme {
    paket: PathBuf,
    deneme: PathBuf,
    gunluk: PathBuf,
    hazir: Mutex<Option<(Update, Vec<u8>)>>,
}

fn kurulu() -> bool {
    env::current_exe().is_ok_and(|e| e.with_file_name("uninstall.exe").is_file())
}

fn artiklari_sil() {
    for k in fs::read_dir(env::temp_dir()).into_iter().flatten().filter_map(Result::ok) {
        let ad = k.file_name();
        if ad.to_string_lossy().starts_with("Social Workbench-") && ad.to_string_lossy().contains("-updater-") {
            let _ = fs::remove_dir_all(k.path());
        }
    }
}

impl Guncelleme {
    pub fn kur(klasor: &Path) -> Self {
        Self {
            paket: klasor.join("guncelleme.paket"),
            deneme: klasor.join("guncelleme"),
            gunluk: klasor.join("guncelleme.txt"),
            hazir: Mutex::new(None),
        }
    }

    fn yeni_denendi(&self, surum: &str) -> bool {
        let yas = fs::metadata(&self.deneme).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        yas.is_some_and(|y| y < Duration::from_secs(3600)) && fs::read_to_string(&self.deneme).unwrap_or_default() == surum
    }

    pub fn bekliyor(&self) -> bool {
        self.paket.is_file()
    }

    pub async fn hazirla(&self, app: &AppHandle) -> Sonuc<Option<String>> {
        let s = self.bak_ve_indir(app).await;
        let _ = fs::write(&self.gunluk, match &s {
            Ok(Some(y)) => format!("{y} indi, kurulacak"),
            Ok(None) => "Kurulacak yeni yapı yok".into(),
            Err(e) => format!("Bakılamadı: {}", e.mesaj),
        });
        s
    }

    async fn bak_ve_indir(&self, app: &AppHandle) -> Sonuc<Option<String>> {
        if cfg!(debug_assertions) || !kurulu() {
            return Ok(None);
        }
        let hata = |e: tauri_plugin_updater::Error| Hata::yeni("guncelleme", e.to_string());
        let kurucu = app.updater_builder().timeout(Duration::from_secs(10));
        let Some(mut yeni) = kurucu.build().map_err(hata)?.check().await.map_err(hata)? else {
            let _ = fs::remove_file(&self.paket);
            artiklari_sil();
            return Ok(None);
        };
        if self.yeni_denendi(&yeni.version) {
            return Ok(None);
        }
        let paket = match fs::read(&self.paket).ok().filter(|b| yeni.verify(b).is_ok()) {
            Some(b) => b,
            None => {
                yeni.timeout = Some(Duration::from_secs(900));
                let b = yeni.download(|_, _| {}, || {}).await.map_err(hata)?;
                let _ = fs::write(&self.paket, &b);
                b
            }
        };
        let surum = yeni.version.clone();
        *self.hazir.lock().unwrap() = Some((yeni, paket));
        Ok(Some(surum))
    }

    pub async fn kur_ve_ac(&self, app: &AppHandle) -> Sonuc<()> {
        let Some((yeni, paket)) = self.hazir.lock().unwrap().take() else {
            return Err(Hata::yeni("guncelleme", "Güncelleme bulunamadı."));
        };
        let _ = fs::write(&self.deneme, &yeni.version);
        let (bildir, sonuc) = tokio::sync::oneshot::channel();
        let baslatildi = app.run_on_main_thread(move || {
            crate::hatalar::kapandi();
            let _ = bildir.send(yeni.install(paket).map_err(|e| e.to_string()));
        });
        let neden = match (baslatildi, sonuc.await) {
            (Ok(()), Ok(Ok(()))) => return Ok(()),
            (Ok(()), Ok(Err(e))) => e,
            (Err(e), _) => e.to_string(),
            (_, Err(e)) => e.to_string(),
        };
        let _ = fs::write(&self.gunluk, format!("Kurulamadı: {neden}"));
        Err(Hata::yeni("guncelleme", "Güncelleme kurulamadı. Sonra yeniden denenecek."))
    }
}
