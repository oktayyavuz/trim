//! Yeniden kodlama: süzgeç zinciri, kodlayıcı seçimi, örneklerle kalite karşılaştırma, hedef boyut döngüsü.
use crate::{calis::{self, Iptal, dizi, ffmpeg}, dosya::Gecici, kaynak::Kaynak, plan::{self, Plan}, proje::{Cikti, Kod, Proje}};
use serde::Serialize;
use std::{collections::HashMap, sync::Mutex};

const TON: &str = "zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=tonemap=hable:desat=0,zscale=t=bt709:m=bt709:r=tv,";
fn s(x: f64) -> String { format!("{x:.6}") }

/// Her parça ayrı girdi olur; uzun videonun sonundan kesmek başını çözmeyi gerektirmez.
pub fn girdiler(k: &Kaynak, p: &Proje) -> Vec<String> {
    p.parcalar.iter().flat_map(|[a, b]| { let mut v = if k.en.max(k.boy) > 2000 { dizi(["-hwaccel", "auto"]) } else { vec![] }; v.extend([String::from("-ss"), s(*a), "-t".into(), s(b - a), "-i".into(), k.yol.clone()]); v }).collect()
}
pub fn suzgec(k: &Kaynak, p: &Proje, en: u32, boy: u32, kare: f64, sesli: bool) -> String {
    let n = p.parcalar.len(); let mut g = String::new();
    let on = if k.esit { String::new() } else { format!("scale={}:{},setsar=1,", k.en, k.boy) };
    for i in 0..n {
        g += &format!("[{i}:V:0]{on}setpts=PTS-STARTPTS[v{i}];");
        if sesli { g += &format!("[{i}:a:0]aresample=async=1:first_pts=0[a{i}];"); }
    }
    for i in 0..n { g += &format!("[v{i}]"); if sesli { g += &format!("[a{i}]"); } }
    g += &format!("concat=n={n}:v=1:a={}[v]{};[v]", sesli as u8, if sesli { "[a]" } else { "" });
    if let Some([x, y, w, h]) = p.kirp { g += &format!("crop={w}:{h}:{x}:{y},"); }
    if p.ayna { g += "hflip,"; }
    g += match p.don { 90 => "transpose=1,", 180 => "hflip,vflip,", 270 => "transpose=2,", _ => "" };
    if p.hiz != 1. { g += &format!("setpts=PTS/{},", p.hiz); }
    if k.hdr { g += TON; }
    g += &format!("fps={},scale={en}:{boy}:flags=lanczos,setsar=1,format=yuv420p[cv]", s(kare));
    if sesli {
        g += ";[a]"; let mut h = p.hiz; while h < 0.5 { g += "atempo=0.5,"; h /= 0.5; } if h != 1. { g += &format!("atempo={h},"); }
        if p.ses != 1. { g += &format!("volume={},", p.ses); if p.ses > 1. { g += "alimiter=limit=0.95:level=0,"; } }
        g += "aformat=channel_layouts=stereo|mono[ca]";
    }
    g
}
fn ad(k: Kod, donanim: bool) -> &'static str { match (k, donanim) { (Kod::H264, true) => "h264_nvenc", (Kod::Hevc, true) => "hevc_nvenc", (Kod::Av1, true) => "av1_nvenc", (Kod::H264, _) => "libx264", (Kod::Hevc, _) => "libx265", _ => "libsvtav1" } }
/// Ekran kartı bu biçimi gerçekten kodlayabiliyor mu; bir kez denenir.
pub fn donanim(k: Kod) -> bool {
    static B: Mutex<Option<HashMap<&'static str, bool>>> = Mutex::new(None);
    let a = ad(k, true);
    if let Some(v) = B.lock().unwrap().get_or_insert_default().get(a) { return *v; }
    let v = calis::cikti("ffmpeg", &["-v", "error", "-f", "lavfi", "-i", "color=s=640x360:r=30", "-frames:v", "4", "-c:v", a, "-f", "null", "-"]).is_ok();
    B.lock().unwrap().get_or_insert_default().insert(a, v); v
}
/// Kısa işte işlemci aynı boyutta daha temiz görüntü verir; uzun işte ekran kartı bekletmez.
fn kart(kod: Kod, x: &Plan, sure: f64) -> bool { let is = x.en as f64 * x.boy as f64 * x.kare * sure; x.en >= 256 && x.boy >= 144 && is > if kod == Kod::H264 { 1280. * 720. * 30. * 200. } else { 1280. * 720. * 30. * 8. } && donanim(kod) }

fn hiz_ayari(kod: Kod, donanim: bool, v: u64, gecis: Option<(u8, &str)>) -> Vec<String> {
    let mut a = dizi(["-c:v", ad(kod, donanim)]);
    let vb = [String::from("-b:v"), v.to_string()];
    let vbv = [String::from("-maxrate"), (v * 3 / 2).to_string(), "-bufsize".into(), (v * 2).to_string()];
    match (kod, donanim) {
        (_, true) => { a.extend(dizi(["-preset", "p6", "-tune", "hq", "-multipass", "fullres", "-rc", "vbr", "-spatial-aq", "1"])); a.extend(vb); a.extend(vbv) }
        (Kod::H264, _) => { a.extend(dizi(["-preset", "medium", "-profile:v", "high"])); a.extend(vb); a.extend(vbv); if let Some((n, g)) = gecis { a.extend(["-pass".into(), n.to_string(), "-passlogfile".into(), g.into()]) } }
        (Kod::Hevc, _) => { a.extend(dizi(["-preset", "fast", "-x265-params", "log-level=error"])); a.extend(vb); a.extend(vbv) }
        _ => { a.extend(dizi(["-preset", "8", "-svtav1-params", "rc=1"])); a.extend(vb) }
    }
    a
}
fn kalite_ayari(kod: Kod, donanim: bool) -> Vec<String> {
    let mut a = dizi(["-c:v", ad(kod, donanim)]);
    a.extend(match (kod, donanim) {
        (_, true) => { let q = match kod { Kod::H264 => "20", Kod::Hevc => "22", Kod::Av1 => "27" }; let mut v = dizi(["-preset", "p6", "-tune", "hq", "-rc", "vbr", "-b:v", "0", "-spatial-aq", "1", "-cq"]); v.push(q.into()); v }
        (Kod::H264, _) => dizi(["-preset", "medium", "-crf", "18"]), (Kod::Hevc, _) => dizi(["-preset", "fast", "-crf", "20", "-x265-params", "log-level=error"]), _ => dizi(["-preset", "7", "-crf", "24"]),
    }); a
}
fn son(kod: Kod, temizle: bool, sesli: bool, ses: u64) -> Vec<String> {
    let mut a = vec![];
    if sesli { a.extend(["-c:a".into(), "aac".into(), "-b:a".into(), ses.to_string(), "-ac".into(), "2".into()]); }
    a.extend(dizi(["-g", "250", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", "-map_chapters", "-1", "-movflags", "+faststart", "-fflags", "+bitexact"]));
    if temizle { a.extend(dizi(["-map_metadata", "-1"])); }
    if kod == Kod::Hevc { a.extend(dizi(["-tag:v", "hvc1"])); }
    a
}
fn komut(k: &Kaynak, p: &Proje, x: &Plan, sesli: bool) -> Vec<String> {
    let mut a = girdiler(k, p); a.extend(["-filter_complex".into(), suzgec(k, p, x.en, x.boy, x.kare, sesli), "-map".into(), "[cv]".into()]);
    if sesli { a.extend(dizi(["-map", "[ca]"])); } a
}

/// Denenen örneklerin en iyisi.
#[derive(Clone, Debug, Serialize)]
pub struct Secim { pub plan: Plan, pub puan: f64, pub once: String, pub sonra: String, #[serde(skip)] pub yer: std::sync::Arc<Gecici> }
impl std::fmt::Debug for Gecici { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}", self.yol.display()) } }

/// Kurgunun `t` anından `u` saniyelik örnek
fn ornek(p: &Proje, t: f64, u: f64) -> Vec<[f64; 2]> {
    let (mut l, mut g, mut kalan) = (vec![], t, u);
    for [a, b] in &p.parcalar { let d = b - a; if g >= d { g -= d; continue; } let al = kalan.min(d - g); l.push([a + g, a + g + al]); kalan -= al; g = 0.; if kalan < 0.05 { break; } }
    l
}
/// Adayları videonun üç yerinden alınan kısa örneklerle gerçekten kodlar, kaynağa en yakın olanı seçer (VMAF).
pub fn sec(k: &Kaynak, p: &Proje, c: &Cikti, i: &Iptal, mut ilerle: impl FnMut(f64)) -> Result<Secim, String> {
    let aday = plan::adaylar(k, p, c.kod, c.bayt, c.enbuyuk)?;
    let g = std::sync::Arc::new(Gecici::klasor()?);
    let ham = p.sure() * p.hiz; let u = 1.2 * p.hiz;
    let mut o = p.clone();
    o.parcalar = if ham <= u * 4. { ornek(p, (ham - u * 2.).max(0.) / 2., u * 2.) } else { [0.18, 0.5, 0.82].iter().flat_map(|y| ornek(p, ham * y - u / 2., u)).collect() };
    let olcu = plan::sigdir(p.olcu(k), 1080); let ust = aday.iter().map(|x| x.kare).fold(0., f64::max);
    let ref_ = g.s("ref.mkv");
    let mut a = komut(k, &o, &Plan { en: olcu.0, boy: olcu.1, kare: ust, video: 0, ses: 0 }, false);
    a.extend(dizi(["-c:v", "libx264", "-preset", "ultrafast", "-crf", "4"])); a.push(ref_.clone());
    ffmpeg(&a, o.sure(), i, |x| ilerle(x * 0.25))?;
    ilerle(0.3);
    let dene = |n: usize, x: &Plan| -> Result<(f64, String), String> {
        let cik = g.s(&format!("{n}.mkv")); let gun = g.s(&format!("{n}.json"));
        let mut a = vec!["-i".into(), ref_.clone(), "-vf".into(), format!("fps={},scale={}:{}:flags=lanczos,format=yuv420p", s(x.kare), x.en, x.boy)];
        a.extend(hiz_ayari(c.kod, kart(c.kod, x, p.sure()), x.video, None)); a.push(cik.clone());
        ffmpeg(&a, o.sure(), i, |_| {})?;
        ffmpeg(&["-i".into(), cik.clone(), "-i".into(), ref_.clone(), "-lavfi".into(), format!("[0:v]scale={}:{}:flags=bicubic,settb=1/100,setpts=N[d];[1:v]fps={},settb=1/100,setpts=N[r];[d][r]libvmaf=n_threads=4:n_subsample=3:log_fmt=json:log_path='{}'", olcu.0, olcu.1, s(x.kare), gun.replace('\'', "")), "-f".into(), "null".into(), "-".into()], o.sure(), i, |_| {})?;
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&gun).unwrap_or_default()).unwrap_or_default();
        Ok((v["pooled_metrics"]["vmaf"]["mean"].as_f64().unwrap_or(0.), cik))
    };
    // Adaylar yan yana denenir.
    let sonuc: Vec<_> = std::thread::scope(|t| { let dene = &dene; let h: Vec<_> = aday.iter().enumerate().map(|(n, x)| t.spawn(move || dene(n, x))).collect(); h.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("Örnek hazırlanamadı.".into()))).collect() });
    ilerle(0.9);
    let mut en: Option<(f64, f64, Plan, String)> = None;
    for (x, r) in aday.iter().zip(sonuc) {
        let (puan, cik) = r?;
        // Akıcılık yarıya inince küçük bir bedel; eşitlikte büyük görüntü kazanır.
        let net = puan - if ust > x.kare * 1.5 { 3. } else { 0. };
        if en.as_ref().is_none_or(|e| net > e.0 + 1.) { en = Some((net, puan, *x, cik)); }
    }
    let (_, puan, plan, cik) = en.ok_or("Örnek hazırlanamadı.")?;
    let (once, sonra) = (g.s("once.png"), g.s("sonra.png")); let orta = s(o.sure() * 0.5);
    ffmpeg(&["-ss".into(), orta.clone(), "-i".into(), ref_, "-frames:v".into(), "1".into(), once.clone()], 1., i, |_| {})?;
    ffmpeg(&["-ss".into(), orta, "-i".into(), cik, "-frames:v".into(), "1".into(), "-vf".into(), format!("scale={}:{}:flags=bicubic", olcu.0, olcu.1), sonra.clone()], 1., i, |_| {})?;
    Ok(Secim { plan, puan, once, sonra, yer: g })
}

/// Hedef boyut: kodlar, dosyayı ölçer, aşarsa yeniden kodlar. Sınırı aşan dosya asla teslim edilmez.
pub fn boyuta(k: &Kaynak, p: &Proje, c: &Cikti, x: &Plan, cik: &str, i: &Iptal, mut ilerle: impl FnMut(f64, u32)) -> Result<(), String> {
    let sesli = k.ses.is_some() && p.ses > 0.; let mut x = *x; let sure = p.sure();
    let g = Gecici::klasor()?; let mut yazilimla = false;
    for tur in 1..=6u32 {
        let d = !yazilimla && kart(c.kod, &x, sure); let iki = c.kod == Kod::H264 && !d; let gunluk = g.s("gecis");
        let mut sonuc = Ok(());
        for n in if iki { 1..=2u8 } else { 2..=2 } {
            let mut a = komut(k, p, &x, sesli && n == 2);
            a.extend(hiz_ayari(c.kod, d, x.video, iki.then_some((n, gunluk.as_str()))));
            if n == 1 { a.extend(dizi(["-an", "-f", "null", "/dev/null"])) } else { a.extend(son(c.kod, c.temizle, sesli, x.ses)); a.push(cik.into()) }
            sonuc = ffmpeg(&a, sure, i, |y| ilerle(if iki { (y + (n - 1) as f64 * 1.2) / 2.2 } else { y }, tur));
            if sonuc.is_err() { break; }
        }
        if let Err(h) = sonuc { if d && h != calis::IPTAL { yazilimla = true; continue; } return Err(h); }
        let b = std::fs::metadata(cik).map_err(|e| e.to_string())?.len();
        if b <= c.bayt { return Ok(()); }
        let v = plan::yeniden(&x, b, c.bayt, sure).min(x.video * 97 / 100);
        // Bit hızı tabana dayandıysa görüntüyü küçültmek gerekir.
        if v <= plan::ENAZ_VIDEO || tur == 3 { let m = x.en.min(x.boy); if m > 144 { (x.en, x.boy) = plan::sigdir((x.en, x.boy), (m * 3 / 4).max(144)); } }
        x.video = v.max(plan::ENAZ_VIDEO / 2);
    }
    Err("Bu video seçtiğin sınıra sığdırılamadı. Kısalt ya da daha büyük bir sınır seç.".into())
}
/// Boyut sınırı olmadan, kaynağa çok yakın kalitede.
pub fn kaliteyle(k: &Kaynak, p: &Proje, c: &Cikti, cik: &str, i: &Iptal, mut ilerle: impl FnMut(f64)) -> Result<(), String> {
    let sesli = k.ses.is_some() && p.ses > 0.;
    let (en, boy) = plan::sigdir(p.olcu(k), if c.enbuyuk > 0 { c.enbuyuk } else { u32::MAX });
    let x = Plan { en, boy, kare: (k.kare * p.hiz).min(k.kare.max(30.)), video: 0, ses: 0 };
    let mut son_hata = String::new();
    for d in [kart(c.kod, &x, p.sure()), false] {
        let mut a = komut(k, p, &x, sesli); a.extend(kalite_ayari(c.kod, d)); a.extend(son(c.kod, c.temizle, sesli, k.ses_bit.clamp(128_000, 256_000))); a.push(cik.into());
        match ffmpeg(&a, p.sure(), i, &mut ilerle) { Ok(()) => return Ok(()), Err(h) if h == calis::IPTAL || !d => return Err(h), Err(h) => son_hata = h }
    }
    Err(son_hata)
}
pub fn gif(k: &Kaynak, p: &Proje, c: &Cikti, cik: &str, i: &Iptal, mut ilerle: impl FnMut(f64, u32)) -> Result<(), String> {
    let l = [(720, 15.), (540, 15.), (480, 15.), (400, 15.), (360, 12.), (320, 12.), (280, 10.), (240, 10.), (200, 8.), (160, 8.), (120, 6.)];
    let olcu = p.olcu(k); let alan = |n: usize| { let (e, b) = plan::sigdir(olcu, l[n].0); e as f64 * b as f64 * l[n].1 };
    let ust = if c.enbuyuk > 0 { c.enbuyuk } else { 480 };
    let mut n = l.iter().position(|x| x.0 <= ust && x.0 <= olcu.0.min(olcu.1)).unwrap_or(l.len() - 1); let mut tur = 1;
    loop {
        let (e, b) = plan::sigdir(olcu, l[n].0); let kare = l[n].1.min(k.kare * p.hiz);
        let mut a = girdiler(k, p); a.extend(["-filter_complex".into(), format!("{};[cv]split[x][y];[x]palettegen=stats_mode=diff[r];[y][r]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle[g]", suzgec(k, p, e, b, kare, false)), "-map".into(), "[g]".into(), cik.into()]);
        ffmpeg(&a, p.sure(), i, |x| ilerle(x, tur))?;
        let boy = std::fs::metadata(cik).map_err(|e| e.to_string())?.len();
        if c.bayt == 0 || boy <= c.bayt { return Ok(()); }
        let oran = c.bayt as f64 / boy as f64; let simdi = alan(n);
        n = (n + 1..l.len()).find(|m| alan(*m) / simdi <= oran * 1.05).unwrap_or(if n + 1 < l.len() { l.len() - 1 } else { return Err("Bu GIF seçtiğin sınıra sığmıyor. Kısalt ya da video olarak kaydet.".into()) }); tur += 1;
    }
}
