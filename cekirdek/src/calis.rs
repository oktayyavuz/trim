//! ffmpeg çalıştırma: ilerleme, iptal ve anlaşılır hata.
use std::{collections::VecDeque, io::{BufRead, BufReader, Read}, os::unix::process::CommandExt, process::{Child, Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}};

/// Uzun bir işi başka iş parçacığından durdurmak için.
#[derive(Clone, Default)]
pub struct Iptal { bayrak: Arc<AtomicBool>, pid: Arc<Mutex<Vec<i32>>> }
impl Iptal {
    pub fn et(&self) {
        self.bayrak.store(true, Ordering::SeqCst);
        for &p in self.pid.lock().unwrap().iter() { unsafe { libc::kill(p, libc::SIGKILL); } }
    }
    pub fn mi(&self) -> bool { self.bayrak.load(Ordering::SeqCst) }
}
pub const IPTAL: &str = "iptal";

/// Trim kapanırsa ya da çökerse ffmpeg de kapanır; bilgisayarı yormasın diye önceliği düşüktür.
fn hazirla(k: &mut Command) -> &mut Command {
    unsafe { k.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL); libc::nice(8); Ok(()) }) }
}
pub fn cikti(prog: &str, a: &[&str]) -> Result<String, String> {
    let c = Command::new(prog).args(a).stdin(Stdio::null()).output().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("{prog} kurulu değil. ffmpeg paketini kurman gerekiyor.") } else { e.to_string() })?;
    if c.status.success() { Ok(String::from_utf8_lossy(&c.stdout).into_owned()) } else { Err(acikla(&String::from_utf8_lossy(&c.stderr))) }
}
/// ffmpeg'in söylediğini kullanıcının işine yarayacak cümleye çevirir.
pub fn acikla(h: &str) -> String {
    let v = |s: &str| h.contains(s);
    if v("No space left") { "Diskte yer kalmadı. Biraz yer açıp yeniden dene.".into() }
    else if v("Permission denied") || v("Read-only file system") { "Bu klasöre yazılamıyor. Başka bir klasör seç.".into() }
    else if v("No such file or directory") { "Dosya bulunamadı. Taşınmış ya da silinmiş olabilir.".into() }
    else if v("Invalid data found") || v("moov atom not found") { "Videonun bir bölümü okunamadı. Dosya bozuk ya da yarım inmiş olabilir.".into() }
    else { format!("ffmpeg işi bitiremedi: {}", h.lines().rev().find(|s| !s.trim().is_empty()).unwrap_or("neden yazmadı").trim().chars().take(160).collect::<String>()) }
}
fn baslat(k: &mut Command, i: &Iptal) -> Result<Child, String> {
    if i.mi() { return Err(IPTAL.into()); }
    let c = hazirla(k).spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { "ffmpeg kurulu değil.".to_string() } else { e.to_string() })?;
    i.pid.lock().unwrap().push(c.id() as i32);
    if i.mi() { i.et(); }
    Ok(c)
}
/// `sure` saniyelik çıktı bekler, 0-1 arası ilerleme bildirir.
pub fn ffmpeg(a: &[String], sure: f64, i: &Iptal, mut ilerle: impl FnMut(f64)) -> Result<(), String> {
    let mut k = Command::new("ffmpeg");
    k.args(["-hide_banner", "-nostdin", "-y", "-v", "error", "-progress", "pipe:1", "-stats_period", "0.2"]).args(a).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut c = baslat(&mut k, i)?;
    let e = c.stderr.take().unwrap();
    let oku = std::thread::spawn(move || { let mut son = VecDeque::new(); for s in BufReader::new(e).lines().map_while(Result::ok) { son.push_back(s); if son.len() > 30 { son.pop_front(); } } Vec::from(son).join("\n") });
    for s in BufReader::new(c.stdout.take().unwrap()).lines().map_while(Result::ok) {
        if let Some(t) = s.strip_prefix("out_time_us=").and_then(|t| t.parse::<f64>().ok()) { ilerle((t / 1e6 / sure.max(0.01)).clamp(0., 1.)); }
    }
    let d = c.wait().map_err(|e| e.to_string())?;
    i.pid.lock().unwrap().retain(|p| *p != c.id() as i32);
    let h = oku.join().unwrap_or_default();
    if i.mi() { Err(IPTAL.into()) } else if d.success() { Ok(()) } else { Err(acikla(&h)) }
}
/// Çıktısı ham veri olan işler (küçük resim, ses dalgası).
pub fn ham(a: &[String], i: &Iptal, mut al: impl FnMut(&[u8])) -> Result<(), String> {
    let mut k = Command::new("ffmpeg");
    k.args(["-hide_banner", "-nostdin", "-v", "error"]).args(a).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut c = baslat(&mut k, i)?;
    let (mut o, mut t) = (c.stdout.take().unwrap(), vec![0u8; 1 << 16]);
    loop { match o.read(&mut t) { Ok(0) | Err(_) => break, Ok(n) => al(&t[..n]) } }
    let d = c.wait().map_err(|e| e.to_string())?;
    i.pid.lock().unwrap().retain(|p| *p != c.id() as i32);
    if i.mi() { Err(IPTAL.into()) } else if d.success() { Ok(()) } else { Err("okunamadı".into()) }
}
pub fn dizi<const N: usize>(a: [&str; N]) -> Vec<String> { a.map(String::from).to_vec() }
