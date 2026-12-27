//! Kullanıcının yaptığı kurgu ve istediği çıktı.
use crate::kaynak::Kaynak;
use serde::{Deserialize, Serialize};

fn bir() -> f64 { 1. }
fn evet() -> bool { true }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Proje {
    /// Kalan parçalar, oynama sırasıyla (saniye).
    pub parcalar: Vec<[f64; 2]>,
    /// Görünen ölçüye göre x, y, en, boy
    #[serde(default)] pub kirp: Option<[f64; 4]>,
    #[serde(default)] pub don: i32,
    #[serde(default)] pub ayna: bool,
    #[serde(default = "bir")] pub hiz: f64,
    #[serde(default = "bir")] pub ses: f64,
}
impl Default for Proje { fn default() -> Self { Self { parcalar: vec![], kirp: None, don: 0, ayna: false, hiz: 1., ses: 1. } } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tur { Boyut, Kayipsiz, Kalite, Gif }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kod { H264, Hevc, Av1 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cikti {
    pub tur: Tur,
    #[serde(default)] pub bayt: u64,
    #[serde(default = "h264")] pub kod: Kod,
    /// Kısa kenarın üst sınırı, 0 = kendisi seçsin
    #[serde(default)] pub enbuyuk: u32,
    /// Konum ve cihaz bilgisi gibi gizli alanları siler
    #[serde(default = "evet")] pub temizle: bool,
    #[serde(default)] pub klasor: String,
    #[serde(default)] pub ad: String,
}
fn h264() -> Kod { Kod::H264 }

impl Proje {
    /// Bozuk ya da taşan değerleri düzeltir; parça yoksa bütün videoyu alır.
    pub fn duzelt(mut self, k: &Kaynak) -> Self {
        let enaz = (1. / k.kare).max(0.001);
        self.parcalar = self.parcalar.iter().map(|p| [p[0].clamp(0., k.sure), p[1].clamp(0., k.sure)]).filter(|p| p[1] - p[0] >= enaz * 0.9).collect();
        if self.parcalar.is_empty() { self.parcalar = vec![[0., k.sure]]; }
        self.hiz = if self.hiz.is_finite() { self.hiz.clamp(0.25, 8.) } else { 1. };
        self.ses = if self.ses.is_finite() { self.ses.clamp(0., 4.) } else { 1. };
        self.don = self.don.rem_euclid(360) / 90 * 90;
        self.kirp = self.kirp.and_then(|[x, y, w, h]| {
            let (en, boy) = (k.en as f64, k.boy as f64);
            let (x, y) = (x.clamp(0., en - 16.).round(), y.clamp(0., boy - 16.).round());
            let (w, h) = ((w.min(en - x) / 2.).floor() * 2., (h.min(boy - y) / 2.).floor() * 2.);
            (w >= 16. && h >= 16. && (w < en - 1. || h < boy - 1.)).then_some([x, y, w, h])
        });
        self
    }
    pub fn sure(&self) -> f64 { self.parcalar.iter().map(|p| p[1] - p[0]).sum::<f64>() / self.hiz }
    /// Kırpma ve döndürmeden sonraki ölçü
    pub fn olcu(&self, k: &Kaynak) -> (u32, u32) {
        let (w, h) = self.kirp.map_or((k.en, k.boy), |c| (c[2] as u32, c[3] as u32));
        if self.don % 180 == 90 { (h, w) } else { (w, h) }
    }
    /// Yalnız kesim var mı; görüntüye ya da sese dokunulduysa kayıpsız olamaz.
    pub fn yalin(&self) -> bool { self.kirp.is_none() && self.don == 0 && !self.ayna && self.hiz == 1. && (self.ses == 1. || self.ses == 0.) }
    pub fn butun(&self, k: &Kaynak) -> bool { self.parcalar.len() == 1 && self.parcalar[0][0] < 0.001 && k.sure - self.parcalar[0][1] < 0.02 }
}
