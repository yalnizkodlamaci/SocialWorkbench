//! Gönderinin özgün dosyasına bakar: ölçü, süre, ses var mı, küçük görüntü. Dosyayı değiştirmez.

use crate::hata::{Hata, Sonuc};
use base64::Engine;
use image::{DynamicImage, ImageDecoder, ImageReader};
use regex::Regex;
use serde_json::{Value, json};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::LazyLock,
};

const PENCERESIZ: u32 = 0x0800_0000;

fn hata(m: impl Into<String>) -> Hata {
    Hata::yeni("medya", m)
}

pub fn video_mu(yol: &str) -> bool {
    Path::new(yol).extension().and_then(|u| u.to_str()).is_some_and(|u| ["mp4", "mov", "webm", "mkv", "avi"].iter().any(|v| u.eq_ignore_ascii_case(v)))
}

fn ac(yol: &Path) -> Sonuc<DynamicImage> {
    let oku = || -> image::ImageResult<DynamicImage> {
        let mut c = ImageReader::open(yol)?.with_guessed_format()?.into_decoder()?;
        let yon = c.orientation()?;
        let mut im = DynamicImage::from_decoder(c)?;
        im.apply_orientation(yon);
        Ok(im)
    };
    oku().map_err(|e| hata(format!("Fotoğraf açılamadı: {e}")))
}

fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(b)
}

/// Yapay zekânın görmesi için küçültülmüş JPEG.
fn kucuk(im: &DynamicImage, en: u32) -> Sonuc<String> {
    let mut o = std::io::Cursor::new(Vec::new());
    let im = if im.width().max(im.height()) > en { im.thumbnail(en, en) } else { im.clone() };
    im.to_rgb8().write_to(&mut o, image::ImageFormat::Jpeg).map_err(|e| hata(e.to_string()))?;
    Ok(b64(&o.into_inner()))
}

fn yuvarla(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn ffmpeg_yolu() -> Option<PathBuf> {
    let ev = std::env::var("USERPROFILE").unwrap_or_default();
    [
        "ffmpeg".to_string(),
        format!("{ev}\\scoop\\shims\\ffmpeg.exe"),
        format!("{ev}\\AppData\\Local\\Microsoft\\WinGet\\Links\\ffmpeg.exe"),
        "C:\\ProgramData\\chocolatey\\bin\\ffmpeg.exe".into(),
        "C:\\ffmpeg\\bin\\ffmpeg.exe".into(),
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|p| Command::new(p).arg("-version").creation_flags(PENCERESIZ).output().is_ok_and(|o| o.status.success()))
}

fn ffmpeg(arg: &[&str]) -> Sonuc<Output> {
    static YOL: LazyLock<Option<PathBuf>> = LazyLock::new(ffmpeg_yolu);
    let y = YOL.as_ref().ok_or_else(|| hata("Video düzenlemek için FFmpeg gerekiyor. Terminalde `winget install Gyan.FFmpeg` ile kurulur."))?;
    Command::new(y).args(["-hide_banner", "-nostdin", "-y"]).args(arg).creation_flags(PENCERESIZ).output().map_err(|e| hata(e.to_string()))
}

struct Bilgi {
    en: u32,
    boy: u32,
    sure: f64,
    ses: bool,
}

fn bilgi_coz(s: &str) -> Option<Bilgi> {
    static SURE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Duration: (\d+):(\d+):([\d.]+)").unwrap());
    static OLCU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Video:.*?[ ,](\d{2,5})x(\d{2,5})").unwrap());
    static DON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"rotation of -?(\d+)").unwrap());
    let (t, o) = (SURE.captures(s)?, OLCU.captures(s)?);
    let n = |i: usize| t[i].parse::<f64>().unwrap_or(0.0);
    let (mut en, mut boy) = (o[1].parse().ok()?, o[2].parse().ok()?);
    // Telefon videosu yan kaydedilip döndürülmüş olabilir.
    if DON.captures(s).is_some_and(|d| &d[1] == "90" || &d[1] == "270") {
        std::mem::swap(&mut en, &mut boy);
    }
    Some(Bilgi { en, boy, sure: n(1) * 3600.0 + n(2) * 60.0 + n(3), ses: s.contains("Audio:") })
}

fn video_bilgi(yol: &str) -> Sonuc<Bilgi> {
    let o = ffmpeg(&["-i", yol])?;
    bilgi_coz(&String::from_utf8_lossy(&o.stderr)).ok_or_else(|| hata("Video okunamadı."))
}

fn kare(yol: &str, sn: f64) -> Sonuc<DynamicImage> {
    let o = ffmpeg(&["-ss", &format!("{sn:.2}"), "-i", yol, "-frames:v", "1", "-f", "image2pipe", "-c:v", "png", "-"])?;
    image::load_from_memory(&o.stdout).map_err(|_| hata("Videodan kare alınamadı; daha erken bir saniye dene."))
}

/// Dosyanın ölçüsü ve görüntüsü; videoda birkaç kare.
pub fn goster(yol: &str) -> Sonuc<(Value, Vec<String>)> {
    if !video_mu(yol) {
        let im = ac(Path::new(yol))?;
        return Ok((json!({ "path": yol, "tur": "foto", "en": im.width(), "boy": im.height() }), vec![kucuk(&im, 1024)?]));
    }
    let v = video_bilgi(yol)?;
    let anlar: Vec<f64> = [0.02, 0.3, 0.6, 0.9].iter().map(|o| v.sure * o).collect();
    let kareler: Vec<String> = anlar.iter().map(|a| kare(yol, *a).and_then(|k| kucuk(&k, 640))).collect::<Sonuc<_>>()?;
    Ok((json!({ "path": yol, "tur": "video", "en": v.en, "boy": v.boy, "sure_sn": yuvarla(v.sure), "ses": v.ses, "kare_saniyeleri": anlar.iter().map(|a| yuvarla(*a)).collect::<Vec<_>>() }), kareler))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ffmpeg_ciktisi_cozulur() {
        let b = bilgi_coz("  Duration: 00:01:02.50, start\n  Stream #0:0: Video: h264 (High) (avc1 / 0x31637661), yuv420p, 1920x1080 [SAR 1:1]\n displaymatrix: rotation of -90.00 degrees\n Stream #0:1: Audio: aac").unwrap();
        assert_eq!((b.en, b.boy, b.sure, b.ses), (1080, 1920, 62.5, true));
    }
}
