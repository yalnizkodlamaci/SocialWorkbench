//! Yerel hata ve adım günlüğü. Hiçbir veri dışarı gönderilmez; yalnızca `%APPDATA%\SocialWorkbench\gunluk.txt` dosyasına yazılır.

use std::{env, fs, io::Write, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};

const GUNLUK_BOYU: u64 = 512 * 1024;
static YOL: OnceLock<PathBuf> = OnceLock::new();
static KILIT: Mutex<()> = Mutex::new(());

pub fn kur(uygulama: &str, surum: &str) {
    let Some(a) = env::var_os("APPDATA") else { return };
    let k = Path::new(&a).join(uygulama);
    if fs::create_dir_all(&k).is_ok() {
        let _ = YOL.set(k.join("gunluk.txt"));
        yaz_satir(&format!("AÇILDI {surum}"));
    }
}

pub fn kapandi() {
    yaz_satir("KAPANDI");
}

pub fn adim(metin: &str) {
    let kisa: String = metin.chars().take(120).collect();
    yaz_satir(&format!("  {kisa}"));
}

pub fn yaz(tur: &str, ileti: &str, yigin: Vec<String>) {
    let kisa: String = ileti.chars().take(500).collect();
    let ek: String = yigin.iter().take(12).map(|x| format!("\n      {}", x.trim())).collect();
    yaz_satir(&format!("HATA [{tur}] {kisa}{ek}"));
}

fn yaz_satir(satir: &str) {
    let Some(yol) = YOL.get() else { return };
    let Ok(_g) = KILIT.lock() else { return };
    if fs::metadata(yol).is_ok_and(|m| m.len() > GUNLUK_BOYU) {
        let _ = fs::rename(yol, yol.with_file_name("gunluk-eski.txt"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(yol) {
        let _ = writeln!(f, "{} {satir}", yerel_saat());
    }
}

#[cfg(windows)]
fn yerel_saat() -> String {
    let s = unsafe {
        let mut s = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut s);
        s
    };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", s.wYear, s.wMonth, s.wDay, s.wHour, s.wMinute, s.wSecond)
}

#[cfg(not(windows))]
fn yerel_saat() -> String {
    "0000-00-00 00:00:00".into()
}

#[tauri::command]
pub async fn hata_yaz(ileti: String, yigin: Vec<String>, beklenen: bool) {
    if !beklenen {
        yaz("arayuz", &ileti, yigin);
    }
}

#[tauri::command]
pub async fn hata_adim(metin: String) {
    adim(&metin);
}

#[tauri::command]
pub async fn hata_nabiz() {}
