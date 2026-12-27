//! Çıktı adları ve yarım kalan geçici dosyaların temizliği.
use crate::{kaynak::Kaynak, proje::{Cikti, Tur}};
use std::{fs, path::{Path, PathBuf}};

fn durum() -> PathBuf { std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")).join("trim") }

/// Kapsam bitince silinen dosya ya da klasör. Elektrik kesilirse bir sonraki açılışta silinir.
pub struct Gecici { pub yol: PathBuf, kayit: PathBuf }
impl Gecici {
    pub fn yeni(yol: PathBuf) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering}; static N: AtomicU64 = AtomicU64::new(0);
        let kayit = durum().join(format!("yarim-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::create_dir_all(durum()); let _ = fs::write(&kayit, yol.to_string_lossy().as_bytes());
        Self { yol, kayit }
    }
    /// Çalışma klasörü; büyük olabileceği için bellekte değil diskte durur.
    pub fn klasor() -> Result<Self, String> {
        use std::sync::atomic::{AtomicU64, Ordering}; static N: AtomicU64 = AtomicU64::new(0);
        let k = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache")).join("trim").join(format!("is-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let g = Self::yeni(k); fs::create_dir_all(&g.yol).map_err(|e| format!("Çalışma klasörü açılamadı: {e}"))?; Ok(g)
    }
    pub fn s(&self, ad: &str) -> String { self.yol.join(ad).to_string_lossy().into_owned() }
    pub fn yol_s(&self) -> String { self.yol.to_string_lossy().into_owned() }
}
fn sil(y: &Path) { if y.is_dir() { let _ = fs::remove_dir_all(y); } else { let _ = fs::remove_file(y); } }
impl Drop for Gecici { fn drop(&mut self) { sil(&self.yol); let _ = fs::remove_file(&self.kayit); } }

/// Önceki çalışmadan kalan yarım dosyaları siler. Yalnız kendi yazdığı adları tanır.
pub fn supur() -> usize {
    let mut n = 0;
    for d in fs::read_dir(durum()).into_iter().flatten().flatten() {
        let ad = d.file_name().to_string_lossy().into_owned();
        let Some(pid) = ad.strip_prefix("yarim-").and_then(|s| s.split('-').next()?.parse::<i32>().ok()) else { continue };
        if fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|e| e.to_string_lossy().contains("trim")) { continue; }
        if let Ok(y) = fs::read_to_string(d.path()) { let y = PathBuf::from(y); let a = y.file_name().unwrap_or_default().to_string_lossy().into_owned(); if a.contains(".trim-") || a.starts_with("is-") { sil(&y); n += 1; } }
        let _ = fs::remove_file(d.path());
    }
    n
}
pub fn benzersiz(klasor: &Path, ad: &str, uz: &str) -> PathBuf {
    let y = klasor.join(format!("{ad}.{uz}")); if !y.exists() { return y; }
    (2..).map(|i| klasor.join(format!("{ad} ({i}).{uz}"))).find(|y| !y.exists()).unwrap()
}
fn yazilir(k: &Path) -> bool { use std::os::unix::ffi::OsStrExt; std::ffi::CString::new(k.as_os_str().as_bytes()).is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) == 0 }) }
/// İstenen klasör, yoksa videonun yanı; oraya yazılamıyorsa Videolar.
pub fn klasor(k: &Kaynak, c: &Cikti) -> PathBuf {
    let ev = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    [PathBuf::from(&c.klasor), Path::new(&k.yol).parent().unwrap_or(Path::new("/")).into(), crate::calis::cikti("xdg-user-dir", &["VIDEOS"]).map(|s| PathBuf::from(s.trim())).unwrap_or_default(), ev.clone()].into_iter().find(|p| p.is_absolute() && p.is_dir() && yazilir(p)).unwrap_or(ev)
}
pub fn ad(k: &Kaynak, c: &Cikti) -> String {
    let t: String = c.ad.trim().chars().map(|h| if h == '/' || h == '\0' { '-' } else { h }).collect();
    if !t.is_empty() && !t.starts_with('.') { return t; }
    let g = Path::new(&k.yol).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    match c.tur { Tur::Boyut if c.bayt > 0 => format!("{g} ({} MB)", (c.bayt as f64 / 1048576.).round()), Tur::Gif => g, _ => format!("{g} (kesildi)") }
}
pub fn bos_yer(k: &Path) -> u64 {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(k.as_os_str().as_bytes()) else { return u64::MAX };
    unsafe { let mut s: libc::statvfs = std::mem::zeroed(); if libc::statvfs(c.as_ptr(), &mut s) == 0 { s.f_bavail as u64 * s.f_frsize as u64 } else { u64::MAX } }
}
