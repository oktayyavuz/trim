//! Videoyu tanıma: süre, boyut, kare hızı, ses, HDR, dönüklük ve paket listesi.
use crate::calis::cikti;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Kaynak {
    pub yol: String,
    pub sure: f64,
    /// Ekranda görünen ölçü; telefon videolarındaki dönüklük hesaba katılmıştır.
    pub en: u32,
    pub boy: u32,
    pub kare: f64,
    pub video: String,
    pub profil: String,
    pub piksel: String,
    pub ses: Option<String>,
    pub ses_bit: u64,
    pub boyut: u64,
    pub bit: u64,
    pub don: i32,
    pub hdr: bool,
    pub titresimli: bool,
    pub renk: [String; 4],
    pub baslangic: f64,
    /// Pikseller kare değilse önce düzeltilir.
    pub esit: bool,
}

fn oran(s: &str) -> f64 { s.split_once('/').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?))).filter(|x| x.1 > 0.).map_or(0., |(a, b)| a / b) }
fn sayi(v: &Value) -> f64 { v.as_f64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0.) }

impl Kaynak {
    pub fn ac(yol: &str) -> Result<Self, String> {
        let boyut = std::fs::metadata(yol).map_err(|_| "Dosya bulunamadı ya da okunamıyor.".to_string())?.len();
        if boyut == 0 { return Err("Bu dosya boş.".into()); }
        let c = cikti("ffprobe", &["-v", "error", "-show_streams", "-show_format", "-of", "json", yol]).map_err(|_| "Bu dosya video olarak açılamadı. Bozuk ya da yarım inmiş olabilir.".to_string())?;
        let v: Value = serde_json::from_str(&c).map_err(|e| e.to_string())?;
        let akis = v["streams"].as_array().cloned().unwrap_or_default();
        let g = akis.iter().find(|a| a["codec_type"] == "video" && a["disposition"]["attached_pic"] != 1).ok_or("Bu dosyada görüntü yok, yalnız ses var.")?;
        let s = akis.iter().find(|a| a["codec_type"] == "audio");
        let y = |k: &str| g[k].as_str().unwrap_or("").to_string();
        let don = g["side_data_list"].as_array().into_iter().flatten().find_map(|x| x["rotation"].as_f64()).unwrap_or(0.).round() as i32;
        let mut esit = true;
        let (mut en, mut boy) = (g["width"].as_u64().unwrap_or(0) as u32, g["height"].as_u64().unwrap_or(0) as u32);
        // Kare olmayan pikseller (eski kamera, DVD)
        if let Some((a, b)) = y("sample_aspect_ratio").split_once(':').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?))).filter(|x| x.0 > 0. && x.1 > 0.) { if a != b { esit = false; en = (en as f64 * a / b).round() as u32; } }
        if don.rem_euclid(180) == 90 { std::mem::swap(&mut en, &mut boy); }
        let sure = [sayi(&v["format"]["duration"]), sayi(&g["duration"])].into_iter().find(|x| *x > 0.).ok_or("Videonun süresi okunamadı. Dosya yarım kalmış olabilir.")?;
        if en == 0 || boy == 0 { return Err("Videonun ölçüsü okunamadı. Dosya bozuk olabilir.".into()); }
        let kare = [oran(&y("avg_frame_rate")), oran(&y("r_frame_rate"))].into_iter().find(|x| *x > 0. && *x < 1000.).unwrap_or(30.);
        let gecis = y("color_transfer");
        Ok(Self {
            yol: yol.into(), sure, en, boy, kare, boyut, don,
            video: y("codec_name"), profil: y("profile"), piksel: y("pix_fmt"),
            ses: s.and_then(|s| s["codec_name"].as_str().map(str::to_string)), ses_bit: s.map_or(0, |s| sayi(&s["bit_rate"]) as u64),
            bit: (boyut as f64 * 8. / sure) as u64, hdr: gecis == "smpte2084" || gecis == "arib-std-b67",
            titresimli: !matches!(y("field_order").as_str(), "" | "progressive" | "unknown"),
            renk: [y("color_range"), y("color_space"), gecis, y("color_primaries")],
            baslangic: sayi(&v["format"]["start_time"]), esit,
        })
    }
}

/// Sıkıştırılmış tek kare ya da ses parçası; zamanlar dosyanın başına göre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paket { pub pts: f64, pub anahtar: bool }

pub fn paketler(k: &Kaynak, akis: &str, a: f64, b: f64) -> Result<Vec<Paket>, String> {
    let aralik = format!("{:.6}%{:.6}", (a + k.baslangic).max(0.), b + k.baslangic);
    let c = cikti("ffprobe", &["-v", "error", "-select_streams", akis, "-show_entries", "packet=pts_time,flags", "-of", "csv=p=0", "-read_intervals", &aralik, &k.yol])?;
    let l: Vec<_> = c.lines().filter_map(|s| { let (p, f) = s.split_once(',')?; Some(Paket { pts: p.parse::<f64>().ok()? - k.baslangic, anahtar: f.starts_with('K') }) }).collect();
    if l.is_empty() && !c.trim().is_empty() { Err("Bu dosyada kare zamanları yazılı değil.".into()) } else { Ok(l) }
}
