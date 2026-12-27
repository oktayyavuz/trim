//! Gerçek ffmpeg ile uçtan uca. Kaynakta her karenin numarası parlaklık desenine yazılıdır,
//! böylece kesimin doğru karede olduğu tek tek denetlenir.
use std::{path::{Path, PathBuf}, process::Command, sync::OnceLock};
use trim_cekirdek::{calis::Iptal, is::yap, kaynak::Kaynak, proje::{Cikti, Proje}};

fn kok() -> &'static PathBuf {
    static K: OnceLock<PathBuf> = OnceLock::new();
    K.get_or_init(|| { let k = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("trim-gercek"); let _ = std::fs::remove_dir_all(&k); std::fs::create_dir_all(&k).unwrap();
        unsafe { std::env::set_var("XDG_STATE_HOME", k.join("durum")); std::env::set_var("XDG_CACHE_HOME", k.join("onbellek")); } k })
}
fn ff(a: &[&str]) { let c = Command::new("ffmpeg").args(["-v", "error", "-y", "-nostdin"]).args(a).output().unwrap(); assert!(c.status.success(), "{}", String::from_utf8_lossy(&c.stderr)); }
/// Kare numarasını 12 dikey şeritte ikili sayı olarak taşıyan video
const NUMARA: &str = "geq=lum='if(bitand(floor(N/pow(2,floor(X*12/W))),1),200,40)':cb=128:cr=128";
fn uret(ad: &str, sure: u32, kare: u32, ek: &[&str]) -> String {
    let y = kok().join(ad); if !y.exists() {
        let (v, s) = (format!("color=black:s=384x216:r={kare}:d={sure},{NUMARA}"), format!("sine=f=440:r=48000:d={sure}"));
        let mut a = vec!["-f", "lavfi", "-i", &v, "-f", "lavfi", "-i", &s]; a.extend(ek); a.push(y.to_str().unwrap()); ff(&a);
    } y.to_string_lossy().into_owned()
}
fn numaralar(y: &str) -> Vec<u32> {
    let c = Command::new("ffmpeg").args(["-v", "error", "-nostdin", "-noautorotate", "-i", y, "-map", "0:v:0", "-fps_mode", "passthrough", "-vf", "scale=12:1:flags=area,format=gray", "-f", "rawvideo", "-"]).output().unwrap();
    assert!(c.stderr.is_empty(), "çözme hatası: {}", String::from_utf8_lossy(&c.stderr));
    c.stdout.chunks(12).map(|k| k.iter().enumerate().map(|(i, p)| ((*p > 120) as u32) << i).sum()).collect()
}
fn proje(l: &[[f64; 2]]) -> Proje { Proje { parcalar: l.to_vec(), ..Default::default() } }
fn cikti(j: &str) -> Cikti { serde_json::from_str(j).unwrap() }
fn is(y: &str, p: Proje, c: &str) -> Result<trim_cekirdek::is::Sonuc, String> { let k = Kaynak::ac(y).unwrap(); yap(&k, &p.duzelt(&k), &cikti(c), None, &Iptal::default(), |_, _| {}) }
/// Çözülen sesin gerçek süresi
fn sesli_mi(y: &str) -> f64 { let c = Command::new("ffmpeg").args(["-v", "error", "-nostdin", "-i", y, "-map", "0:a:0?", "-ac", "1", "-ar", "48000", "-f", "s16le", "-"]).output().unwrap(); c.stdout.len() as f64 / 96000. }
fn aralik(a: f64, b: f64, f: f64) -> Vec<u32> { ((a * f - 0.5).ceil() as u32..(b * f - 0.5).ceil() as u32).collect() }

fn kayipsiz_dene(y: &str, f: f64) {
    let l = [[7.33, 14.8], [1.0, 2.1], [18.07, 19.9]];
    let s = is(y, proje(&l), r#"{"tur":"kayipsiz"}"#).unwrap();
    assert!(s.kayipsiz, "{}", s.not);
    let bek: Vec<u32> = l.iter().flat_map(|x| aralik(x[0], x[1], f)).collect();
    assert_eq!(numaralar(&s.yol), bek);
    let v = bek.len() as f64 / f; assert!((sesli_mi(&s.yol) - v).abs() < 0.05, "ses {} görüntü {v}", sesli_mi(&s.yol));
    std::fs::remove_file(s.yol).unwrap();
}
#[test] fn kayipsiz_h264_b_kareli() { kayipsiz_dene(&uret("b.mp4", 20, 30, &["-c:v", "libx264", "-preset", "medium", "-g", "120", "-bf", "3", "-c:a", "aac"]), 30.); }
#[test] fn kayipsiz_h264_kart() { if trim_cekirdek::kodla::donanim(trim_cekirdek::proje::Kod::H264) { kayipsiz_dene(&uret("n.mp4", 20, 60, &["-c:v", "h264_nvenc", "-preset", "p4", "-g", "250", "-c:a", "aac"]), 60.); } }
#[test] fn kayipsiz_hevc_acik_gop() { kayipsiz_dene(&uret("h.mp4", 20, 30, &["-c:v", "libx265", "-preset", "fast", "-g", "60", "-x265-params", "log-level=error:open-gop=1", "-tag:v", "hvc1", "-c:a", "aac"]), 30.); }
#[test] fn kayipsiz_mkv_opus() { kayipsiz_dene(&uret("o.mkv", 20, 25, &["-c:v", "libx264", "-g", "100", "-c:a", "libopus"]), 25.); }
#[test] fn telefon_videosu_dik_kalir() {
    let d = uret("yatik.mp4", 20, 30, &["-c:v", "libx264", "-g", "90", "-c:a", "aac"]); let y = kok().join("dik.mp4"); ff(&["-display_rotation:v:0", "-90", "-i", &d, "-c", "copy", y.to_str().unwrap()]);
    let k = Kaynak::ac(y.to_str().unwrap()).unwrap(); assert_eq!((k.en, k.boy), (216, 384));
    let s = is(&k.yol, proje(&[[3.4, 9.]]), r#"{"tur":"kayipsiz"}"#).unwrap(); assert!(s.kayipsiz, "{}", s.not); assert_eq!((s.en, s.boy, Kaynak::ac(&s.yol).unwrap().don), (216, 384, k.don));
    let s = is(&k.yol, proje(&[[3.4, 9.]]), r#"{"tur":"kalite"}"#).unwrap(); assert_eq!((s.en, s.boy), (216, 384));
}
fn agir(ad: &str, sure: u32) -> String { let y = kok().join(ad); if !y.exists() { let (v, s) = (format!("testsrc2=s=1280x720:r=60:d={sure},noise=alls=14:allf=t"), format!("anoisesrc=a=0.1:c=pink:r=48000:d={sure}")); ff(&["-f", "lavfi", "-i", &v, "-f", "lavfi", "-i", &s, "-c:v", "libx264", "-preset", "ultrafast", "-b:v", "14M", "-c:a", "aac", y.to_str().unwrap()]); } y.to_string_lossy().into_owned() }
#[test] fn hedef_boyut_asilmaz() {
    let y = agir("agir.mp4", 16);
    for (kod, mb) in [("h264", 3u64), ("av1", 2), ("hevc", 2)] {
        let s = is(&y, proje(&[[1., 15.]]), &format!(r#"{{"tur":"boyut","bayt":{},"kod":"{kod}"}}"#, mb << 20)).unwrap();
        assert!(s.bayt <= mb << 20, "{kod} {} > {}", s.bayt, mb << 20); assert!(s.bayt as f64 > (mb << 20) as f64 * 0.8, "{kod} yer boşa gitti: {}", s.bayt); assert!((s.sure - 14.).abs() < 0.2);
        assert!(!Path::new(&s.yol).file_name().unwrap().to_string_lossy().starts_with('.'));
    }
}
#[test] fn sigan_parca_sikistirilmaz() {
    let y = agir("agir2.mp4", 12); let s = is(&y, proje(&[[2.5, 5.]]), r#"{"tur":"boyut","bayt":10485760}"#).unwrap(); assert!(s.kayipsiz && s.bayt < 10 << 20);
}
#[test] fn kirpma_dondurme_hiz_ses() {
    let y = agir("agir3.mp4", 8); let p = Proje { parcalar: vec![[1., 3.], [4., 6.]], kirp: Some([100., 50., 400., 600.]), don: 90, ayna: true, hiz: 2., ses: 1.8 };
    let s = is(&y, p.clone(), r#"{"tur":"kalite"}"#).unwrap(); assert_eq!((s.en, s.boy), (600, 400)); assert!((s.sure - 2.).abs() < 0.1); assert!((sesli_mi(&s.yol) - 2.).abs() < 0.1);
    let s = is(&y, Proje { hiz: 0.25, ses: 0., ..p }, r#"{"tur":"kalite","enbuyuk":240}"#).unwrap(); assert_eq!((s.en, s.boy), (360, 240)); assert!((s.sure - 16.).abs() < 0.2); assert_eq!(sesli_mi(&s.yol), 0.);
}
#[test] fn gif_sinira_sigar() { let y = agir("agir4.mp4", 6); let s = is(&y, proje(&[[1., 4.]]), r#"{"tur":"gif","bayt":2000000}"#).unwrap(); assert!(s.bayt <= 2_000_000 && s.yol.ends_with(".gif")); }
#[test] fn sessiz_ve_bozuk_dosya() {
    let y = kok().join("sessiz.mp4"); ff(&["-f", "lavfi", "-i", "testsrc2=s=320x240:r=30:d=5", "-c:v", "libx264", y.to_str().unwrap()]);
    let s = is(y.to_str().unwrap(), proje(&[[1.2, 3.]]), r#"{"tur":"kayipsiz"}"#).unwrap(); assert!(s.kayipsiz);
    let b = kok().join("bozuk.mp4"); std::fs::write(&b, b"bu bir video degil").unwrap(); assert!(Kaynak::ac(b.to_str().unwrap()).unwrap_err().contains("video olarak"));
    let s = kok().join("ses.m4a"); ff(&["-f", "lavfi", "-i", "sine=d=2", s.to_str().unwrap()]); assert!(Kaynak::ac(s.to_str().unwrap()).unwrap_err().contains("yalnız ses"));
}
#[test] fn iptal_iz_birakmaz() {
    let kl = kok().join("iptal klasörü 'tırnaklı'"); std::fs::create_dir_all(&kl).unwrap(); let y = agir("agir5.mp4", 12);
    let k = Kaynak::ac(&y).unwrap(); let i = Iptal::default(); let j = i.clone(); let once = std::time::Instant::now();
    std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(900)); j.et(); });
    let c = Cikti { klasor: kl.to_string_lossy().into(), ..cikti(r#"{"tur":"boyut","bayt":2000000}"#) };
    assert_eq!(yap(&k, &proje(&[]).duzelt(&k), &c, None, &i, |_, _| {}).unwrap_err(), "iptal");
    assert!(once.elapsed().as_secs_f64() < 2.5); assert_eq!(std::fs::read_dir(&kl).unwrap().count(), 0);
}
#[test] fn ustune_yazmaz() {
    let y = uret("ust.mp4", 6, 30, &["-c:v", "libx264", "-g", "30", "-c:a", "aac"]); let c = r#"{"tur":"kayipsiz","ad":"aynı ad"}"#;
    let (a, b) = (is(&y, proje(&[[1., 2.]]), c).unwrap(), is(&y, proje(&[[1., 3.]]), c).unwrap()); assert_ne!(a.yol, b.yol); assert!(b.yol.ends_with("aynı ad (2).mp4"));
}
