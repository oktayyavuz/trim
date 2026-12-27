//! Rust ile QML arasındaki tek nesne. Mantık `trim-cekirdek` içinde.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::Value;
use std::sync::Mutex;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        /// Komut satırında verilen dosyalar (JSON dizi)
        #[qinvokable]
        fn dosyalar(self: &Arka) -> QString;
        #[qinvokable]
        fn cagir(self: Pin<&mut Arka>, istek: &QString) -> QString;
        /// Haberleri almaya başlar.
        #[qinvokable]
        fn hazir(self: Pin<&mut Arka>);
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;

type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
pub fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }
impl ffi::Arka {
    fn dosyalar(&self) -> QString { QString::from(&serde_json::json!(crate::dosyalar()).to_string()) }
    fn cagir(self: Pin<&mut Self>, istek: &QString) -> QString {
        let i: Value = serde_json::from_str(&istek.to_string()).unwrap_or_default();
        QString::from(&trim_cekirdek::hizmet::cagir(i, yay).to_string())
    }
    fn hazir(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| a.olay(QString::from(&s))); }));
    }
}
