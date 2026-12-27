//! Kayıpsız kesim. Görüntü olduğu gibi kopyalanır; yalnız kesim yerindeki birkaç kare
//! (bir sonraki anahtar kareye kadar) yeniden kodlanır. Böylece kesim tam istenen karede olur.
use crate::{calis::{Iptal, cikti, dizi, ffmpeg}, dosya::Gecici, kaynak::{Kaynak, Paket, paketler}, proje::{Cikti, Proje}};

/// Bir parçanın nasıl kurulacağı.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Yol { pub bas: Option<(f64, usize)>, pub orta: Option<(f64, usize)>, pub kuyruk: Option<(f64, usize)>, pub ilk: f64, pub kare: usize }

/// `l` çözme sırasındaki paketler. [a, b) aralığını baş / kopya / kuyruk olarak böler.
pub fn bol(l: &[Paket], a: f64, b: f64, yarim: f64) -> Yol {
    let ic = |p: f64| p >= a - yarim && p < b - yarim;
    let kare = l.iter().filter(|p| ic(p.pts)).count();
    let ilk = l.iter().map(|p| p.pts).filter(|p| ic(*p)).fold(f64::MAX, f64::min);
    if kare == 0 { return Yol::default(); }
    // Sonrakilerin en küçüğü: temiz sınır aramak için
    let mut kucuk = vec![f64::MAX; l.len() + 1];
    for i in (0..l.len()).rev() { kucuk[i] = kucuk[i + 1].min(l[i].pts); }
    // Kendisinden önceki kareye ihtiyaç duymayan anahtar kare
    let k = (0..l.len()).find(|i| l[*i].anahtar && l[*i].pts >= a - yarim && l[*i].pts < b - yarim && kucuk[*i] >= l[*i].pts - yarim / 2.);
    let Some(k) = k else { return Yol { bas: Some((ilk, kare)), ilk, kare, ..Default::default() } };
    let (mut buyuk, mut m) = (f64::MIN, k);
    for i in k..l.len() { buyuk = buyuk.max(l[i].pts); if buyuk >= b - yarim { break; } if buyuk < kucuk[i + 1] { m = i + 1; } }
    if m == k { return Yol { bas: Some((ilk, kare)), ilk, kare, ..Default::default() } }
    let bas = l.iter().filter(|p| ic(p.pts) && p.pts < l[k].pts - yarim / 2.).count();
    let kuy: Vec<f64> = l[m..].iter().map(|p| p.pts).filter(|p| ic(*p)).collect();
    Yol { bas: (bas > 0).then_some((ilk, bas)), orta: Some((l[k].pts, m - k)), kuyruk: (!kuy.is_empty()).then(|| (kuy.iter().copied().fold(f64::MAX, f64::min), kuy.len())), ilk, kare }
}
/// Ses parçaları bölünemez (yaklaşık 21 ms). Kayma birikmesin diye her parçada en yakın olan seçilir.
pub fn ses_sec(l: &[Paket], a: f64, sure: f64, sapma: f64, adim: f64) -> Option<(f64, usize, f64)> {
    let bas = l.iter().map(|p| p.pts).filter(|p| *p >= a + sapma - adim / 2.).fold(f64::MAX, f64::min);
    if bas == f64::MAX { return None; }
    let n = ((sure - sapma) / adim).round().max(1.) as usize;
    let var = l.iter().filter(|p| p.pts >= bas - adim / 4.).count();
    let n = n.min(var); Some((bas, n, sapma + n as f64 * adim - sure))
}

pub fn uygun(k: &Kaynak) -> Result<(), &'static str> {
    if k.titresimli { Err("Bu video eski tip taramalı (interlaced) kayıt.") }
    else if !matches!(k.video.as_str(), "h264" | "hevc") { Err("Bu video biçiminde tam karede kayıpsız kesim yapılamıyor.") }
    else { Ok(()) }
}
fn kodlayici(k: &Kaynak) -> Vec<String> {
    let mut a = if k.video == "h264" { let mut v = dizi(["-c:v", "libx264", "-crf", "12", "-preset", "fast"]); let p = match k.profil.as_str() { "Constrained Baseline" | "Baseline" => "baseline", "Main" => "main", "High 10" => "high10", "High 4:2:2" => "high422", "High 4:4:4 Predictive" => "high444", _ => "high" }; v.extend(["-profile:v".into(), p.into()]); v }
        else { dizi(["-c:v", "libx265", "-crf", "12", "-preset", "fast", "-x265-params", "log-level=error:open-gop=0:repeat-headers=1"]) };
    a.extend(["-pix_fmt".into(), k.piksel.clone()]);
    for (b, d) in ["-color_range", "-colorspace", "-color_trc", "-color_primaries"].iter().zip(&k.renk) { if !d.is_empty() && d != "unknown" { a.extend([b.to_string(), d.clone()]); } }
    a
}
/// Birkaç karelik parça, biçimi tanınamayacak kadar küçük kalır; sonuna MPEG-TS boş paketleri eklenir.
fn doldur(y: &str) -> Result<(), String> {
    use std::io::Write; let mut b = [0xffu8; 188]; b[..4].copy_from_slice(&[0x47, 0x1f, 0xff, 0x10]);
    std::fs::OpenOptions::new().append(true).open(y).and_then(|mut f| f.write_all(&b.repeat(64))).map_err(|e| crate::calis::acikla(&e.to_string()))
}
fn tirnak(y: &str) -> String { format!("file '{}'\n", y.replace('\'', "'\\''")) }

/// Uzantı: bu biçimleri taşıyabilen kapsayıcı.
pub fn uzanti(k: &Kaynak) -> &'static str {
    let mp4 = matches!(k.video.as_str(), "h264" | "hevc" | "av1" | "mpeg4") && k.ses.as_deref().is_none_or(|s| matches!(s, "aac" | "mp3" | "ac3" | "eac3" | "opus" | "alac"));
    let u = k.yol.rsplit('.').next().unwrap_or("").to_lowercase();
    if u == "mov" && mp4 { "mov" } else if mp4 && u != "mkv" { "mp4" } else { "mkv" }
}

pub fn kes(k: &Kaynak, p: &Proje, c: &Cikti, cik: &str, i: &Iptal, mut ilerle: impl FnMut(f64)) -> Result<(), String> {
    let g = Gecici::klasor()?;
    let sesli = k.ses.is_some() && p.ses > 0.;
    // Bütün dosya: yalnız kabı yenilenir.
    if p.butun(k) {
        let mut a = vec!["-i".to_string(), k.yol.clone(), "-map".into(), "0:V:0".into()]; if sesli { a.extend(dizi(["-map", "0:a:0"])); }
        a.extend(dizi(["-c", "copy", "-movflags", "+faststart"])); if c.temizle { a.extend(dizi(["-map_metadata", "-1"])); } if k.video == "hevc" { a.extend(dizi(["-tag:v", "hvc1"])); } a.push(cik.into());
        return ffmpeg(&a, k.sure, i, ilerle);
    }
    uygun(k)?;
    let yarim = 0.5 / k.kare; let toplam = p.sure();
    let (mut v, mut s, mut sapma, mut gecen, mut kareler, mut ekler, mut n) = (String::from("ffconcat version 1.0\n"), String::from("ffconcat version 1.0\n"), 0f64, 0f64, 0usize, vec![], 0);
    for [a, b] in &p.parcalar {
        let l = paketler(k, "V:0", *a, b + 3.)?;
        let y = bol(&l, *a, *b, yarim);
        if y.kare == 0 { return Err("Bu aralıkta görüntü bulunamadı.".into()); }
        let mut son = 0.;
        let parca = [(y.bas, true), (y.orta, false), (y.kuyruk, true)];
        for (j, (q, kodla)) in parca.iter().enumerate() {
            let Some((t, adet)) = *q else { continue };
            // Parçanın süresi: bir sonrakinin ilk karesine kadar
            let bitis = parca[j + 1..].iter().find_map(|x| x.0.map(|x| x.0)).unwrap_or_else(|| l.iter().map(|x| x.pts).filter(|x| *x >= b - yarim).fold(f64::MAX, f64::min).min(b.max(t) + yarim));
            let d = g.s(&format!("v{n}.ts")); n += 1;
            let mut m = dizi(["-noautorotate"]);
            m.extend(["-ss".into(), format!("{:.6}", (t - yarim / 2.).max(0.))]);
            if !kodla { m.extend(dizi(["-copypriorss", "0"])); m.remove(0); let ss: Vec<_> = m.drain(..2).collect(); let cp: Vec<_> = m.drain(..).collect(); m.extend(ss); m.extend(["-i".into(), k.yol.clone()]); m.extend(cp); }
            else { m.extend(["-i".into(), k.yol.clone()]); }
            m.extend(["-map".into(), "0:V:0".into(), "-frames:v".into(), adet.to_string()]);
            if *kodla { m.extend(kodlayici(k)); m.extend(dizi(["-fps_mode", "passthrough", "-enc_time_base", "demux"])); } else { m.extend(dizi(["-c", "copy"])); }
            m.extend(dizi(["-muxdelay", "0", "-muxpreload", "0", "-f", "mpegts"])); m.push(d.clone());
            let (g0, pay) = (gecen, (bitis - t) / toplam);
            ffmpeg(&m, bitis - t, i, |x| ilerle((g0 + x * pay) * 0.8))?;
            doldur(&d)?;
            gecen += pay; son += bitis - t; ekler.push(ekler.last().copied().unwrap_or(0.) + bitis - t);
            v += &tirnak(&d); v += &format!("duration {:.6}\n", bitis - t);
        }
        kareler += y.kare;
        if sesli {
            let l = paketler(k, "a:0", (*a - 0.5).max(0.), b + 0.5)?;
            let adim = { let mut f: Vec<f64> = l.windows(2).map(|w| w[1].pts - w[0].pts).filter(|x| *x > 0.0005).collect(); f.sort_by(f64::total_cmp); f.get(f.len() / 2).copied().unwrap_or(0.0213333) };
            if let Some((t, adet, yeni)) = ses_sec(&l, y.ilk, son, sapma, adim) {
                let d = g.s(&format!("s{n}.nut")); n += 1; sapma = yeni;
                let m = vec!["-ss".to_string(), format!("{:.6}", (t - adim / 4.).max(0.)), "-i".into(), k.yol.clone(), "-copypriorss".into(), "0".into(), "-map".into(), "0:a:0".into(), "-frames:a".into(), adet.to_string(), "-c".into(), "copy".into(), "-f".into(), "nut".into(), d.clone()];
                ffmpeg(&m, son, i, |_| {})?;
                s += &tirnak(&d); s += &format!("duration {:.6}\n", adet as f64 * adim);
            }
        }
    }
    let (vl, sl) = (g.s("v.txt"), g.s("s.txt")); std::fs::write(&vl, v).map_err(|e| e.to_string())?; std::fs::write(&sl, &s).map_err(|e| e.to_string())?;
    let sesli = sesli && s.contains("file ");
    let mut a = vec![]; if k.don != 0 { a.extend(["-display_rotation:v:0".into(), k.don.to_string()]); }
    a.extend(["-f".into(), "concat".into(), "-safe".into(), "0".into(), "-i".into(), vl]);
    if sesli { a.extend(["-f".into(), "concat".into(), "-safe".into(), "0".into(), "-i".into(), sl]); }
    if !c.temizle { a.extend(["-i".into(), k.yol.clone()]); }
    a.extend(dizi(["-map", "0:v:0"])); if sesli { a.extend(dizi(["-map", "1:a:0"])); }
    a.extend(["-c".into(), "copy".into(), "-map_metadata".into(), if c.temizle { "-1".into() } else { (1 + sesli as u8).to_string() }]);
    a.extend(dizi(["-map_chapters", "-1", "-movflags", "+faststart", "-video_track_timescale", "90000"])); if k.video == "hevc" { a.extend(dizi(["-tag:v", "hvc1"])); }
    a.push(cik.into()); ffmpeg(&a, toplam, i, |x| ilerle(0.8 + x * 0.1))?;
    dogrula(cik, kareler, &ekler, i)?; ilerle(1.); Ok(())
}
/// Kare sayısı tam mı, ek yerleri hatasız çözülüyor mu.
fn dogrula(y: &str, kare: usize, ekler: &[f64], i: &Iptal) -> Result<(), String> {
    let c = cikti("ffprobe", &["-v", "error", "-select_streams", "v:0", "-count_packets", "-show_entries", "stream=nb_read_packets", "-of", "csv=p=0", y])?;
    let n: usize = c.trim().trim_end_matches(',').parse().unwrap_or(0);
    if n != kare { return Err(format!("Kesim doğrulanamadı: {kare} kare beklenirken {n} çıktı.")); }
    let mut yer = vec![0.]; yer.extend(ekler);
    for t in yer {
        if i.mi() { return Err(crate::calis::IPTAL.into()); }
        let c = std::process::Command::new("ffmpeg").args(["-v", "error", "-nostdin", "-ss", &format!("{:.3}", (t - 0.6f64).max(0.)), "-t", "1.2", "-i", y, "-map", "0:v:0", "-f", "null", "-"]).output().map_err(|e| e.to_string())?;
        if !c.status.success() || !c.stderr.is_empty() { return Err("Kesim yerinde görüntü bozuk çıktı.".into()); }
    }
    Ok(())
}
#[cfg(test)]
mod testler {
    use super::*;
    fn p(l: &[(f64, bool)]) -> Vec<Paket> { l.iter().map(|x| Paket { pts: x.0, anahtar: x.1 }).collect() }
    #[test] fn b_kareli_dizide_temiz_sinir() {
        // çözme sırası: I0 P3 B1 B2 | I4 P7 B5 B6 | I8 P11 B9 B10
        let l = p(&[(0., true), (3., false), (1., false), (2., false), (4., true), (7., false), (5., false), (6., false), (8., true), (11., false), (9., false), (10., false)]);
        let y = bol(&l, 2., 10., 0.5);
        assert_eq!((y.bas, y.orta, y.kuyruk, y.kare), (Some((2., 2)), Some((4., 5)), Some((9., 1)), 8));
        assert_eq!(bol(&l, 4., 8., 0.5), Yol { bas: None, orta: Some((4., 4)), kuyruk: None, ilk: 4., kare: 4 });
        assert_eq!(bol(&l, 5., 7., 0.5).bas, Some((5., 2)));
    }
    #[test] fn acik_gop_anahtari_kullanilmaz() {
        // I4'ten sonra gelen B2 B3 önceki kareleri ister
        let l = p(&[(0., true), (1., false), (4., true), (2., false), (3., false), (5., false), (6., true), (7., false)]);
        assert_eq!(bol(&l, 2., 8., 0.5).orta, Some((6., 2)));
    }
    #[test] fn ses_kaymasi_birikmez() {
        let l: Vec<_> = (0..5000).map(|i| Paket { pts: i as f64 * 0.0213333, anahtar: true }).collect(); let mut s = 0.;
        for i in 0..60 { let (_, _, y) = ses_sec(&l, i as f64 + 0.37, 0.7, s, 0.0213333).unwrap(); s = y; assert!(s.abs() <= 0.011, "{i}: {s}"); }
    }
}
