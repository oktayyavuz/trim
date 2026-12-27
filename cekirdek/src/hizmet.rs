//! Arayüzün istekleri. Uzun sürenler ayrı iş parçacığında yürür, haberler `yay` ile döner.
use crate::{calis::{self, Iptal, acikla}, dosya::Gecici, is, kaynak::Kaynak, kodla::{self, Secim}, proje::{Cikti, Proje}, serit};
use serde_json::{Value, json};
use std::{collections::{HashMap, VecDeque}, fs, path::PathBuf, process::Command, sync::{Condvar, LazyLock, Mutex}, thread};

pub type Yay = fn(Value);
struct Is { id: u64, kaynak: Kaynak, proje: Proje, cikti: Cikti, iptal: Iptal }
#[derive(Default)]
struct Durum { kaynaklar: HashMap<String, Kaynak>, serit: Option<Iptal>, seritler: Option<Gecici>, onizleme: Option<Iptal>, secim: Option<(String, Secim)>, kuyruk: VecDeque<Is>, suren: Option<(u64, Iptal)>, no: u64, isci: bool }
static D: LazyLock<Mutex<Durum>> = LazyLock::new(Default::default);
static VAR: Condvar = Condvar::new();

fn durum_yolu() -> PathBuf { std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")).join("trim/son.json") }
fn oku() -> Vec<Value> { fs::read_to_string(durum_yolu()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() }
fn yaz(l: &[Value]) { let y = durum_yolu(); let _ = fs::create_dir_all(y.parent().unwrap()); let g = y.with_extension("yeni"); if fs::write(&g, serde_json::to_string(l).unwrap()).is_ok() { let _ = fs::rename(g, y); } }

fn bul(yol: &str) -> Result<Kaynak, String> {
    if let Some(k) = D.lock().unwrap().kaynaklar.get(yol) { return Ok(k.clone()); }
    let k = Kaynak::ac(yol)?; D.lock().unwrap().kaynaklar.insert(yol.into(), k.clone()); Ok(k)
}
fn ikili(i: &Value) -> Result<(Kaynak, Proje, Cikti), String> {
    let k = bul(i["yol"].as_str().unwrap_or(""))?;
    let p = serde_json::from_value::<Proje>(i["proje"].clone()).unwrap_or_default().duzelt(&k);
    Ok((k, p, serde_json::from_value(i["cikti"].clone()).map_err(|e| e.to_string())?))
}
fn anahtar(k: &Kaynak, p: &Proje, c: &Cikti) -> String { format!("{}|{}|{:?}|{}|{}", k.yol, serde_json::to_string(p).unwrap(), c.kod, c.bayt, c.enbuyuk) }

fn isci(yay: Yay) {
    loop {
        let is = { let mut d = D.lock().unwrap(); loop { if let Some(i) = d.kuyruk.pop_front() { d.suren = Some((i.id, i.iptal.clone())); break i; } d.suren = None; d = VAR.wait(d).unwrap(); } };
        let hazir = { let d = D.lock().unwrap(); let a = anahtar(&is.kaynak, &is.proje, &is.cikti); d.secim.as_ref().filter(|s| s.0 == a).map(|s| s.1.clone()) };
        let (id, bas) = (is.id, std::time::Instant::now()); let mut son = std::time::Instant::now() - std::time::Duration::from_secs(1);
        let r = is::yap(&is.kaynak, &is.proje, &is.cikti, hazir, &is.iptal, |o, m| if son.elapsed().as_millis() > 90 { son = std::time::Instant::now(); let g = bas.elapsed().as_secs_f64(); yay(json!({ "o": "is", "id": id, "durum": "suruyor", "oran": o, "mesaj": m, "kalan": if o > 0.08 && g > 2. { g / o - g } else { -1. } })); });
        yay(match r { Ok(s) => json!({ "o": "is", "id": id, "durum": "bitti", "sonuc": s }), Err(h) if h == calis::IPTAL => json!({ "o": "is", "id": id, "durum": "iptal" }), Err(h) => json!({ "o": "is", "id": id, "durum": "hata", "mesaj": h }) });
    }
}
pub fn adres(y: &str) -> String { y.bytes().fold("file://".to_string(), |mut a, b| { if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { a.push(b as char) } else { a += &format!("%{b:02X}") } a }) }
fn pano(y: &str) -> Result<(), String> {
    use wl_clipboard_rs::copy::{MimeSource, MimeType, Options, Source};
    let a = adres(y); let m = |t: &str, s: String| MimeSource { source: Source::Bytes(s.into_bytes().into()), mime_type: MimeType::Specific(t.into()) };
    Options::new().copy_multi(vec![m("text/uri-list", format!("{a}\r\n")), m("x-special/gnome-copied-files", format!("copy\n{a}")), m("text/plain;charset=utf-8", y.into())]).map_err(|e| format!("Kopyalanamadı: {e}"))
}
fn calistir(p: &str, a: &[&str]) { if let Ok(mut c) = Command::new(p).args(a).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() { thread::spawn(move || c.wait()); } }

pub fn cagir(i: Value, yay: Yay) -> Value {
    let yol = i["yol"].as_str().unwrap_or("").to_string();
    let r: Result<Value, String> = (|| Ok(match i["k"].as_str().unwrap_or("") {
        "ac" => { D.lock().unwrap().kaynaklar.remove(&yol); let k = bul(&yol)?; let e = oku().into_iter().find(|x| x["yol"] == yol.as_str() && x["boyut"] == k.boyut); json!({ "kaynak": k, "kayit": e }) }
        // Görünen aralığın küçük kareleri; yeni istek eskisini durdurur.
        "serit" => {
            let k = bul(&yol)?; let n = i["n"].as_u64().unwrap_or(16) as usize; let nesil = i["nesil"].clone(); let (a, b) = (i["a"].as_f64().unwrap_or(0.), i["b"].as_f64().unwrap_or(k.sure));
            let (ip, kl) = { let mut d = D.lock().unwrap(); if let Some(e) = d.serit.take() { e.et(); } let ip = Iptal::default(); d.serit = Some(ip.clone()); if d.seritler.is_none() { d.seritler = Some(Gecici::klasor()?); } let kl = d.seritler.as_ref().unwrap().s(&format!("n{}", nesil)); (ip, kl) };
            fs::create_dir_all(&kl).map_err(|e| acikla(&e.to_string()))?;
            thread::spawn(move || serit::kareler(&k, a, b, n, 96, &kl, &ip, |j, y| if !ip.mi() { yay(json!({ "o": "kare", "nesil": nesil, "j": j, "yol": y })) })); Value::Null
        }
        "dalga" => { let k = bul(&yol)?; thread::spawn(move || { let v = serit::dalga(&k, 3000, &Iptal::default()); yay(json!({ "o": "dalga", "yol": k.yol, "v": v })) }); Value::Null }
        "tahmin" => { let (k, p, c) = ikili(&i)?; let mut t = json!(is::tahmin(&k, &p, &c)); t["klasor"] = json!(crate::dosya::klasor(&k, &c)); let a = anahtar(&k, &p, &c); if let Some((b, s)) = D.lock().unwrap().secim.as_ref() { if *b == a { t["secim"] = json!(s); } } t }
        "onizle" => {
            let (k, p, c) = ikili(&i)?; let ip = Iptal::default(); if let Some(e) = D.lock().unwrap().onizleme.replace(ip.clone()) { e.et(); }
            thread::spawn(move || { let r = kodla::sec(&k, &p, &c, &ip, |x| yay(json!({ "o": "onizleme", "oran": x }))); if ip.mi() { return; }
                match r { Ok(s) => { let v = json!({ "o": "onizleme", "secim": s }); D.lock().unwrap().secim = Some((anahtar(&k, &p, &c), s)); yay(v) } Err(h) => yay(json!({ "o": "onizleme", "hata": h })) } }); Value::Null
        }
        "onizleme-dur" => { if let Some(e) = D.lock().unwrap().onizleme.take() { e.et(); } Value::Null }
        "kaydet" => {
            let (k, p, c) = ikili(&i)?; let mut d = D.lock().unwrap(); d.no += 1; let id = d.no; d.kuyruk.push_back(Is { id, kaynak: k, proje: p, cikti: c, iptal: Iptal::default() });
            if !d.isci { d.isci = true; thread::spawn(move || isci(yay)); } VAR.notify_all(); json!({ "id": id })
        }
        "iptal" => { let id = i["id"].as_u64().unwrap_or(0); let mut d = D.lock().unwrap(); if d.kuyruk.iter().any(|x| x.id == id) { d.kuyruk.retain(|x| x.id != id); drop(d); yay(json!({ "o": "is", "id": id, "durum": "iptal" })); } else if let Some((_, e)) = d.suren.as_ref().filter(|s| s.0 == id) { e.et(); } Value::Null }
        "kopyala" => { pano(&yol)?; Value::Null }
        "oynat" => { calistir("systemd-run", &["--user", "--collect", "--quiet", "--property=ExitType=cgroup", "xdg-open", &yol]); Value::Null }
        "goster" => { calistir("busctl", &["--user", "call", "org.freedesktop.FileManager1", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1", "ShowItems", "ass", "1", &adres(&yol), ""]); Value::Null }
        "bildir" => { calistir("notify-send", &["-a", "Trim", "-i", "trim-video", i["baslik"].as_str().unwrap_or(""), i["yazi"].as_str().unwrap_or("")]); Value::Null }
        // Son 12 kurgu; elektrik kesilse de kaldığı yerden açılır.
        "sakla" => { let k = bul(&yol)?; let mut l = oku(); l.retain(|x| x["yol"] != yol.as_str()); l.insert(0, json!({ "yol": yol, "boyut": k.boyut, "sure": k.sure, "proje": i["proje"], "cikti": i["cikti"] })); l.truncate(12); yaz(&l); Value::Null }
        "sonlar" => json!(oku().into_iter().filter(|x| x["yol"].as_str().is_some_and(|y| fs::metadata(y).is_ok_and(|m| x["boyut"] == m.len()))).collect::<Vec<_>>()),
        "unut" => { let mut l = oku(); l.retain(|x| x["yol"] != yol.as_str()); yaz(&l); Value::Null }
        x => return Err(format!("bilinmeyen istek: {x}")),
    }))();
    r.unwrap_or_else(|h| json!({ "hata": h }))
}
/// Pencere kapanırken: süren işleri durdurur, geçici dosyaları siler.
pub fn kapat() {
    let mut d = D.lock().unwrap(); d.kuyruk.clear(); for e in [d.suren.take().map(|s| s.1), d.serit.take(), d.onizleme.take()].into_iter().flatten() { e.et(); }
    d.seritler = None; d.secim = None; drop(d); thread::sleep(std::time::Duration::from_millis(250));
}
