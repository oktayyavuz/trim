//! Trim: video kes, küçült, gönder. `trim <video...>` ile açılır.
mod kopru;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::{env, process::ExitCode};

pub const KIMLIK: &str = "io.github.oktayyavuz.trim";
const YARDIM: &str = "Trim: video kes, küçült, gönder\n\n  trim [video...]     pencereyi aç; birden çok video verilirse toplu küçültme açılır\n  trim --surum";

/// `file://` adresi ya da yol; tam yola çevrilir.
fn yola(a: &str) -> String {
    let y = a.strip_prefix("file://").map_or(a.to_string(), |s| {
        let (b, mut o, mut i) = (s.as_bytes(), Vec::new(), 0);
        while i < b.len() { match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) { (b'%', Some(h)) => { o.push(h); i += 3 } (c, _) => { o.push(c); i += 1 } } }
        String::from_utf8_lossy(&o).into_owned()
    });
    std::path::absolute(&y).map_or(y, |p| p.to_string_lossy().into_owned())
}
pub fn dosyalar() -> Vec<String> { env::args().skip(1).filter(|a| !a.is_empty()).map(|a| yola(&a)).collect() }

fn main() -> ExitCode {
    match env::args().nth(1).as_deref() {
        Some("--surum" | "--version") => { println!("trim {}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS }
        Some("-h" | "--yardim" | "--help") => { println!("{YARDIM}"); return ExitCode::SUCCESS }
        Some(a) if a.starts_with("--") => { eprintln!("Bilinmeyen seçenek: {a}\n\n{YARDIM}"); return ExitCode::FAILURE }
        _ => {}
    }
    trim_cekirdek::dosya::supur();
    // Dosya seçme penceresi masaüstünün kendisinden (portal) gelsin. Başlatılan programlara geçmesin diye hemen silinir.
    unsafe { std::env::set_var("QT_QPA_PLATFORMTHEME", "xdgdesktopportal"); }
    let mut app = QGuiApplication::new();
    unsafe { std::env::remove_var("QT_QPA_PLATFORMTHEME"); }
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK));
    if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("Trim")); }
    let mut m = QQmlApplicationEngine::new();
    if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/trim/arayuz/Ana.qml")); }
    let kod = app.as_mut().map_or(1, |a| a.exec());
    trim_cekirdek::hizmet::kapat();
    std::process::exit(kod);
}
