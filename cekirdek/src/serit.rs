//! Zaman çizgisi: küçük kareler ve ses dalgası.
use crate::{calis::{Iptal, dizi, ffmpeg, ham}, kaynak::Kaynak};

/// `n` kareyi yan yana tek resme dizer. Her kare ayrı aranır; uzun videoda da hızlıdır.
pub fn kareler(k: &Kaynak, a: f64, b: f64, n: usize, boy: u32, klasor: &str, i: &Iptal, bitti: impl Fn(usize, String) + Sync) {
    // Uzun aralıkta yalnız anahtar kareler çözülür, yakınlaşınca tam kare gerekir.
    let seyrek = (b - a) / n as f64 > 3.;
    let sira = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let j = sira.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if j >= n || i.mi() { break; }
        let t = (a + (b - a) * (j as f64 + 0.5) / n as f64).min(k.sure - 0.05).max(0.); let d = format!("{klasor}/k{j}.jpg");
        let mut m = if seyrek { dizi(["-skip_frame", "nokey"]) } else { vec![] };
        m.extend(["-ss".into(), format!("{t:.3}"), "-i".into(), k.yol.clone(), "-map".into(), "0:V:0".into(), "-frames:v".into(), "1".into(), "-vf".into(), format!("scale=-2:{boy},setsar=1"), "-q:v".into(), "5".into(), d.clone()]);
        let yalniz = Iptal::default(); let _ = ffmpeg(&m, 1., &yalniz, |_| {});
        // Son anahtar kareden sonraki yer boş dönebilir; o zaman kare kare aranır.
        if !std::path::Path::new(&d).exists() && seyrek { m.drain(..2); let _ = ffmpeg(&m, 1., &yalniz, |_| {}); }
        if std::path::Path::new(&d).exists() { bitti(j, d); }
    }); });
}
/// 0-1 arası tepe değerleri; en yüksek yer 1 olacak şekilde ölçeklenir.
pub fn dalga(k: &Kaynak, n: usize, i: &Iptal) -> Vec<f32> {
    if k.ses.is_none() { return vec![]; }
    let hz = 8000.; let kova = (k.sure * hz / n as f64).max(1.); let (mut v, mut j, mut artik) = (vec![0f32; n], 0u64, None::<u8>);
    let a = vec!["-i".into(), k.yol.clone(), "-map".into(), "0:a:0".into(), "-ac".into(), "1".into(), "-ar".into(), "8000".into(), "-f".into(), "s16le".into(), "-".into()];
    let _ = ham(&a, i, |b| { let mut it = artik.take().into_iter().chain(b.iter().copied()); while let Some(x) = it.next() { let Some(y) = it.next() else { artik = Some(x); break }; let d = i16::from_le_bytes([x, y]) as f32 / 32768.; let m = ((j as f64 / kova) as usize).min(n - 1); v[m] = v[m].max(d.abs()); j += 1; } });
    let t = v.iter().copied().fold(0f32, f32::max); if t > 0.001 { v.iter_mut().for_each(|x| *x = (*x / t).sqrt()); } v
}
