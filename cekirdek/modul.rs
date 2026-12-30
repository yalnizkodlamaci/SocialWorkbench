//! Arayüzden gelen işi çalıştırır, istenince durdurur. Bir işin çökmesi uygulamayı düşürmez.

use crate::hata::{Hata, Sonuc};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::future::Future;

pub async fn yurut(is: impl Future<Output = Sonuc> + Send + 'static) -> Sonuc {
    tokio::spawn(is).await.unwrap_or_else(|e| {
        eprintln!("iş çöktü: {e}");
        Err(Hata::yeni("coktu", "Bu işte beklenmeyen bir sorun çıktı. Uygulama çalışmaya devam ediyor, yeniden deneyebilirsin."))
    })
}

pub async fn arkada<T: Send + 'static>(is: impl FnOnce() -> Sonuc<T> + Send + 'static) -> Sonuc<T> {
    tokio::task::spawn_blocking(is).await.map_err(|e| Hata::yeni("coktu", format!("İş yarıda kaldı: {e}")))?
}

pub fn oku<T: DeserializeOwned>(veri: Value) -> Sonuc<T> {
    serde_json::from_value(veri).map_err(|e| Hata::yeni("veri", format!("Alanlardan biri eksik ya da hatalı: {e}")))
}

pub fn bilinmeyen(is: &str) -> Hata {
    Hata::yeni("veri", format!("Bilinmeyen iş: {is}"))
}
