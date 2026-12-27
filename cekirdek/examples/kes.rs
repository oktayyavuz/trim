//! Elle deneme: kes <video> <tur json> <bas-son> ...
use trim_cekirdek::{calis::Iptal, is::yap, kaynak::Kaynak, proje::Proje};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let k = Kaynak::ac(&a[0]).unwrap(); println!("{k:?}");
    let p = Proje { parcalar: a[2..].iter().map(|s| { let (x, y) = s.split_once('-').unwrap(); [x.parse().unwrap(), y.parse().unwrap()] }).collect(), ..Default::default() }.duzelt(&k);
    let t = std::time::Instant::now(); let r = yap(&k, &p, &serde_json::from_str(&a[1]).unwrap(), None, &Iptal::default(), |_, _| {}); println!("{:.1} sn {r:?}", t.elapsed().as_secs_f64());
}
