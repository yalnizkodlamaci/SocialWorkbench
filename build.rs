//! `moduller/` altındaki her klasörü uygulamaya bağlar.
//! Ekran dosyalarını `gen/arayuz/` içinde toplar.

use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};

const EKRAN: [&str; 9] = ["html", "css", "js", "json", "webp", "png", "svg", "ico", "woff2"];

fn ekran_dosyalari(kok: &Path, klasor: &Path, l: &mut Vec<PathBuf>) {
    for k in fs::read_dir(klasor).into_iter().flatten().filter_map(Result::ok) {
        let y = k.path();
        if y.is_dir() {
            ekran_dosyalari(kok, &y, l);
        } else if y.extension().is_some_and(|u| EKRAN.iter().any(|e| u.eq_ignore_ascii_case(e))) {
            l.push(y.strip_prefix(kok).unwrap().to_path_buf());
        }
    }
}

fn ekrani_topla(kaynaklar: [&Path; 2], hedef: &Path) {
    let mut kalan = BTreeSet::new();
    for kok in kaynaklar {
        let mut l = Vec::new();
        ekran_dosyalari(kok, kok, &mut l);
        for y in l {
            let (icerik, yeni) = (fs::read(kok.join(&y)).unwrap(), hedef.join(&y));
            assert!(kalan.insert(y.clone()), "Aynı adda iki ekran dosyası var: {}", y.display());
            if fs::read(&yeni).ok().as_ref() != Some(&icerik) {
                fs::create_dir_all(yeni.parent().unwrap()).unwrap();
                fs::write(yeni, icerik).unwrap();
            }
        }
    }
    let mut eski = Vec::new();
    ekran_dosyalari(hedef, hedef, &mut eski);
    for y in eski.into_iter().filter(|y| !kalan.contains(y)) {
        fs::remove_file(hedef.join(y)).unwrap();
    }
}

fn main() {
    println!("cargo:rerun-if-changed=moduller");
    println!("cargo:rerun-if-changed=arayuz");
    let proje = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    ekrani_topla([&proje.join("arayuz"), &proje.join("moduller")], &proje.join("gen").join("arayuz"));
    let kok = proje.join("moduller");
    let mut klasorler: Vec<_> = fs::read_dir(&kok)
        .expect("moduller klasörü okunamadı")
        .filter_map(Result::ok)
        .filter(|k| k.path().join("modul.js").is_file())
        .map(|k| k.file_name().into_string().expect("modül klasörünün adı okunamadı"))
        .collect();
    klasorler.sort();

    let kod = format!("pub const LISTE: &[&str] = &{klasorler:?};\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("moduller.rs"), kod).unwrap();
    tauri_build::build();
}
