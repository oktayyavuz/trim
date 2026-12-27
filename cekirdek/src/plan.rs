//! Boyut hesabı: hangi çözünürlük, kare hızı ve bit hızı hedefe sığar.
use crate::{kaynak::Kaynak, proje::{Kod, Proje}};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Plan { pub en: u32, pub boy: u32, pub kare: f64, pub video: u64, pub ses: u64 }

/// Bu değerin altında görüntü bulanıklaşmaya başlar (bit / piksel / kare).
fn esik(k: Kod) -> f64 { match k { Kod::H264 => 0.055, Kod::Hevc => 0.038, Kod::Av1 => 0.032 } }
const KENAR: [u32; 9] = [2160, 1440, 1080, 720, 540, 480, 360, 240, 144];
pub const ENAZ_VIDEO: u64 = 40_000;

/// Kısa kenarı `k` olacak şekilde küçültür, büyütmez. Sonuç çift sayıdır.
pub fn sigdir((en, boy): (u32, u32), k: u32) -> (u32, u32) {
    let o = (k as f64 / en.min(boy) as f64).min(1.);
    let c = |x: u32| ((x as f64 * o / 2.).round() as u32 * 2).max(2);
    (c(en), c(boy))
}
/// Kapsayıcının (mp4) kendi yükü: kare ve ses parçası başına birkaç bayt.
fn yuk(sure: f64, kare: f64) -> f64 { 6000. + sure * (kare * 14. + 47. * 9.) }

/// Denenecek adaylar, en büyüğünden küçüğüne. İlki tahminin bir üstü, ortadaki tahmin.
pub fn adaylar(k: &Kaynak, p: &Proje, kod: Kod, bayt: u64, enbuyuk: u32) -> Result<Vec<Plan>, String> {
    let sure = p.sure();
    let sesli = k.ses.is_some() && p.ses > 0.;
    let toplam = |kare: f64| (bayt as f64 * 0.985 - yuk(sure, kare)) * 8. / sure;
    let kareler: Vec<f64> = { let t = (k.kare * p.hiz).min(k.kare.max(30.)).min(120.); if t > 31. { vec![t.min(60.), t.min(60.) / (t.min(60.) / 30.).round()] } else if t > 20. { vec![t] } else { vec![t.max(1.)] } };
    let ses = |t: f64| -> u64 { if !sesli { return 0; } let o = (t * 0.12) as u64; [128_000, 96_000, 64_000, 48_000, 32_000].into_iter().find(|s| *s <= o).unwrap_or(24_000) };
    let olcu = p.olcu(k);
    let ust = if enbuyuk > 0 { enbuyuk } else { u32::MAX };
    let mut kenar: Vec<u32> = vec![olcu.0.min(olcu.1).min(ust)];
    let bas = kenar[0]; kenar.extend(KENAR.into_iter().filter(|x| *x < bas));
    let mut l = vec![];
    for kn in kenar { for f in &kareler {
        let t = toplam(*f); let s = ses(t); let v = t - s as f64;
        if v < ENAZ_VIDEO as f64 { continue; }
        let (en, boy) = sigdir(olcu, kn);
        // Gereğinden fazla bit vermek dosyayı boşuna büyütür
        let tavan = (en as f64 * boy as f64 * f * 0.35).max(300_000.);
        l.push(Plan { en, boy, kare: *f, video: v.min(tavan).min(k.bit as f64 * 1.6).max(ENAZ_VIDEO as f64) as u64, ses: s });
    } }
    if l.is_empty() { return Err(format!("{} saniyelik video bu boyuta sığmaz. Kısalt ya da daha büyük bir sınır seç.", sure.round())); }
    let yogun = |x: &Plan| x.video as f64 / (x.en as f64 * x.boy as f64 * x.kare);
    let n = l.iter().position(|x| yogun(x) >= esik(kod)).unwrap_or(l.len() - 1);
    // Zaten rahat sığıyorsa denemeye gerek yok.
    if n == 0 { return Ok(vec![l[0]]); }
    Ok(l[n - 1..(n + 2).min(l.len())].to_vec())
}
/// Hedefi aşan ya da çok altında kalan sonuca göre yeni video bit hızı.
pub fn yeniden(p: &Plan, cikan: u64, hedef: u64, sure: f64) -> u64 {
    let digeri = yuk(sure, p.kare) + p.ses as f64 / 8. * sure;
    let o = ((hedef as f64 * 0.975 - digeri) / (cikan as f64 - digeri).max(1.)).clamp(0.3, 1.5);
    ((p.video as f64 * o) as u64).max(ENAZ_VIDEO)
}

#[cfg(test)]
mod testler {
    use super::*;
    fn k(en: u32, boy: u32, kare: f64, sure: f64) -> Kaynak { Kaynak { en, boy, kare, sure, bit: 20_000_000, ses: Some("aac".into()), esit: true, ..Default::default() } }
    fn p(s: f64) -> Proje { Proje { parcalar: vec![[0., s]], ..Default::default() } }
    const MB: u64 = 1 << 20;
    #[test] fn kisa_video_kaynakta_kalir() {
        let a = adaylar(&k(1920, 1080, 60., 8.), &p(8.), Kod::H264, 10 * MB, 0).unwrap();
        assert_eq!((a.len(), a[0].en, a[0].boy, a[0].kare), (1, 1920, 1080, 60.));
    }
    #[test] fn uzun_video_kuculur_ve_hedefi_asmaz() {
        for s in [30., 60., 180., 600.] { for x in adaylar(&k(1920, 1080, 60., s), &p(s), Kod::H264, 10 * MB, 0).unwrap() {
            assert!((x.video + x.ses) as f64 / 8. * s < 10. * MB as f64, "{s} {x:?}");
            assert!(x.en % 2 == 0 && x.boy % 2 == 0 && x.boy <= 1080);
        } }
    }
    #[test] fn dik_video_dik_kalir() { let a = adaylar(&k(1080, 1920, 30., 60.), &p(60.), Kod::H264, 10 * MB, 0).unwrap(); assert!(a.iter().all(|x| x.boy > x.en)); }
    #[test] fn sigmayan_sure_soylenir() { assert!(adaylar(&k(1920, 1080, 30., 7200.), &p(7200.), Kod::H264, 10 * MB, 0).unwrap_err().contains("sığmaz")); }
    #[test] fn asan_sonuc_dusurulur() {
        let x = Plan { en: 1280, boy: 720, kare: 30., video: 1_900_000, ses: 96_000 };
        let y = yeniden(&x, 11 * MB, 10 * MB, 40.); assert!(y < x.video && y > x.video / 2);
    }
    #[test] fn kucuk_kaynak_buyutulmez() { assert_eq!(sigdir((640, 360), 1080), (640, 360)); assert_eq!(sigdir((1920, 1080), 720), (1280, 720)); }
}
