//! Bir işi baştan sona yapar: yolu seçer, geçici dosyaya yazar, bitince asıl adını verir.
use crate::{calis::{self, Iptal}, dosya::{self, Gecici}, kaynak::Kaynak, kes, kodla::{self, Secim}, plan, proje::{Cikti, Kod, Proje, Tur}};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug, Serialize)]
pub struct Sonuc { pub yol: String, pub bayt: u64, pub en: u32, pub boy: u32, pub sure: f64, pub kayipsiz: bool, pub not: String }

/// Hiçbir şey yeniden sıkıştırılmadan hedefe sığıyor mu (ve her yerde açılan biçimde mi)?
pub fn kayipsiz_siger(k: &Kaynak, p: &Proje, c: &Cikti) -> bool {
    let (en, boy) = p.olcu(k);
    p.yalin() && !k.hdr && c.kod == Kod::H264 && k.video == "h264" && k.piksel.starts_with("yuv") && k.piksel.contains("420p") && !k.piksel.contains("10")
        && k.ses.as_deref().is_none_or(|s| s == "aac" || p.ses == 0.) && (c.enbuyuk == 0 || en.min(boy) <= c.enbuyuk)
        && (p.butun(k) || kes::uygun(k).is_ok()) && (k.boyut as f64 / k.sure * p.sure() * 1.03 + 40_000.) <= c.bayt as f64
}
/// Kaba süre-boyut tahmini, arayüzde anında gösterilir.
#[derive(Serialize)]
pub struct Tahmin { pub en: u32, pub boy: u32, pub kare: f64, pub bayt: u64, pub sure: f64, pub kayipsiz: bool, pub hata: String }
pub fn tahmin(k: &Kaynak, p: &Proje, c: &Cikti) -> Tahmin {
    let (en, boy) = plan::sigdir(p.olcu(k), if c.enbuyuk > 0 { c.enbuyuk } else { u32::MAX }); let sure = p.sure(); let kare = (k.kare * p.hiz).min(k.kare.max(30.));
    let oran = (k.boyut as f64 / k.sure * p.sure() * p.hiz) as u64;
    let bos = |hata: String| Tahmin { en, boy, kare, bayt: 0, sure, kayipsiz: false, hata };
    match c.tur {
        Tur::Kayipsiz => match (p.yalin(), p.butun(k) || kes::uygun(k).is_ok()) { (true, true) => Tahmin { en: k.en, boy: k.boy, kare: k.kare, bayt: oran, sure, kayipsiz: true, hata: String::new() }, (false, _) => bos("Kırpma, döndürme, hız ya da ses değişikliği varken kayıpsız kaydedilemez.".into()), _ => bos(kes::uygun(k).unwrap_err().into()) },
        Tur::Boyut if kayipsiz_siger(k, p, c) => Tahmin { en, boy, kare: k.kare, bayt: oran, sure, kayipsiz: true, hata: String::new() },
        Tur::Boyut => match plan::adaylar(k, p, c.kod, c.bayt, c.enbuyuk) { Ok(l) => { let x = l[l.len() / 2]; Tahmin { en: x.en, boy: x.boy, kare: x.kare, bayt: (((x.video + x.ses) as f64 / 8. * sure) as u64).min(c.bayt), sure, kayipsiz: false, hata: String::new() } } Err(h) => bos(h) },
        _ => bos(String::new()),
    }
}
pub fn yap(k: &Kaynak, p: &Proje, c: &Cikti, hazir: Option<Secim>, i: &Iptal, mut haber: impl FnMut(f64, &str)) -> Result<Sonuc, String> {
    let klasor = dosya::klasor(k, c); let ad = dosya::ad(k, c); let sure = p.sure();
    let t = tahmin(k, p, c); if !t.hata.is_empty() { return Err(t.hata); }
    let gereken = match c.tur { Tur::Boyut => c.bayt, Tur::Kayipsiz => t.bayt * 2, _ => (k.boyut / 4).max(20 << 20) };
    if dosya::bos_yer(&klasor) < gereken + (50 << 20) { return Err("Diskte yer kalmadı. Biraz yer açıp yeniden dene.".into()); }
    let uz = match c.tur { Tur::Gif => "gif", Tur::Kayipsiz => kes::uzanti(k), _ => "mp4" };
    let g = Gecici::yeni(klasor.join(format!(".{ad}.trim-{}.{uz}", std::process::id()))); let y = g.yol_s();
    let (mut not, mut kayipsiz) = (String::new(), false);
    let kopya = |haber: &mut dyn FnMut(f64, &str)| kes::kes(k, p, c, &y, i, |x| haber(x, "Kesiliyor"));
    match c.tur {
        Tur::Gif => kodla::gif(k, p, c, &y, i, |x, n| haber(x, if n > 1 { "Sınıra sığması için küçültülüyor" } else { "GIF yapılıyor" }))?,
        Tur::Kalite => kodla::kaliteyle(k, p, c, &y, i, |x| haber(x, "Kaydediliyor"))?,
        Tur::Kayipsiz => match kopya(&mut haber) {
            Ok(()) => kayipsiz = true, Err(h) if h == calis::IPTAL => return Err(h),
            Err(h) => { if uz != "mp4" { return Err(h); } if std::env::var_os("TRIM_AYIKLA").is_some() { eprintln!("kayıpsız olmadı: {h}"); } not = "Bu videoda kayıpsız kesim güvenilir çıkmadı, yüksek kaliteyle yeniden kodlandı.".into(); kodla::kaliteyle(k, p, c, &y, i, |x| haber(x, "Yeniden kodlanıyor"))? }
        },
        Tur::Boyut => {
            if t.kayipsiz { match kopya(&mut haber) { Ok(()) if std::fs::metadata(&y).is_ok_and(|m| m.len() <= c.bayt) => kayipsiz = true, Err(h) if h == calis::IPTAL => return Err(h), _ => {} } }
            if !kayipsiz {
                let sec = match hazir { Some(s) => s, None => kodla::sec(k, p, c, i, |x| haber(x * 0.25, "En iyi ayar aranıyor"))? };
                kodla::boyuta(k, p, c, &sec.plan, &y, i, |x, n| haber(0.25 + x * 0.75, if n > 1 { "Sınırı aştı, yeniden deneniyor" } else { "Küçültülüyor" }))?;
            }
        }
    }
    if i.mi() { return Err(calis::IPTAL.into()); }
    let son = Kaynak::ac(&y)?; let bayt = son.boyut;
    if (son.sure - sure).abs() > 0.35 + sure * 0.01 { return Err(format!("Çıkan videonun süresi tutmadı ({:.1} sn yerine {:.1} sn). Dosya kaydedilmedi.", sure, son.sure)); }
    let hedef = adlandir(&g, &klasor, &ad, uz)?;
    Ok(Sonuc { yol: hedef, bayt, en: son.en, boy: son.boy, sure: son.sure, kayipsiz, not })
}
/// Var olan bir dosyanın üstüne asla yazmaz; iki iş aynı anda bitse bile.
fn adlandir(g: &Gecici, klasor: &Path, ad: &str, uz: &str) -> Result<String, String> {
    use std::os::unix::ffi::OsStrExt; let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes()).unwrap();
    for _ in 0..50 {
        let h = dosya::benzersiz(klasor, ad, uz);
        if unsafe { libc::renameat2(libc::AT_FDCWD, c(&g.yol).as_ptr(), libc::AT_FDCWD, c(&h).as_ptr(), libc::RENAME_NOREPLACE) } == 0 { return Ok(h.to_string_lossy().into_owned()); }
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() == Some(libc::EEXIST) { continue; }
        // Bazı diskler (exFAT, ağ) bu çağrıyı bilmez.
        if e.raw_os_error() == Some(libc::EINVAL) && std::fs::rename(&g.yol, &h).is_ok() { return Ok(h.to_string_lossy().into_owned()); }
        return Err(calis::acikla(&e.to_string()));
    }
    Err("Dosyaya ad verilemedi.".into())
}
