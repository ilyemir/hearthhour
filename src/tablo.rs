//! Tablo: 640x360 katmanlı resim. Pencereye göre küçültülür, saate göre boyanır, dar palete oturur.
//! Alfa kanalı saydamlık değil katman kodudur (bkz. tools/plates.py).
use crate::cizim::{Durum, Hal};
use crate::tuval::*;
use std::io::Cursor;

pub const DIS: u8 = 250;
pub const GOVDE: u8 = 245;
pub const BOSLUK: u8 = 240;
pub type N3 = [f32; 3];

/// Çözülmüş kaynak resim.
pub struct Tablo {
    pub g: i32,
    pub y: i32,
    pub px: Vec<[u8; 4]>,
}

impl Tablo {
    pub fn coz(b: &'static [u8]) -> Self {
        let mut o = png::Decoder::new(Cursor::new(b)).read_info().expect("gömülü resim");
        let mut v = vec![0; o.output_buffer_size().expect("gömülü resim")];
        let i = o.next_frame(&mut v).expect("gömülü resim");
        assert!(i.color_type == png::ColorType::Rgba);
        Tablo { g: i.width as i32, y: i.height as i32, px: v[..i.buffer_size()].chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect() }
    }
    pub fn al(&self, x: i32, y: i32) -> [u8; 4] {
        if x >= 0 && y >= 0 && x < self.g && y < self.y { self.px[(y * self.g + x) as usize] } else { [0; 4] }
    }
}

/// Tablo koordinatını tuvale çevirir.
#[derive(Clone, Copy, PartialEq)]
pub struct Yer {
    pub s: f32,
    pub ox: f32,
    pub oy: f32,
}

impl Yer {
    pub fn yeni(g: i32, y: i32) -> Self {
        let s = (g as f32 / 640.0).max(y as f32 / 360.0);
        Yer { s, ox: (g as f32 - 640.0 * s) / 2.0, oy: (y as f32 - 360.0 * s) / 2.0 }
    }
    pub fn x(&self, x: f32) -> i32 {
        (x * self.s + self.ox).round() as i32
    }
    pub fn y(&self, y: f32) -> i32 {
        (y * self.s + self.oy).round() as i32
    }
}

/// Pencere boyuna indirilmiş tablo.
pub struct Hazir {
    pub g: i32,
    pub y: i32,
    pub yer: Yer,
    pub renk: Vec<N3>,
    pub kat: Vec<u8>,
    boyali: Vec<Renk>,
    adim: i32,
}

impl Hazir {
    /// `kay`: kaynağın tablodaki sol üst köşesi (tren gibi parçalar için).
    pub fn kur(k: &Tablo, g: i32, y: i32, kay: (i32, i32)) -> Self {
        let yer = Yer::yeni(g, y);
        let (mut renk, mut kat) = (Vec::with_capacity((g * y) as usize), Vec::with_capacity((g * y) as usize));
        for j in 0..y {
            for i in 0..g {
                let ters = |v: i32, o: f32| (v as f32 - o) / yer.s;
                let (x0, y0) = (ters(i, yer.ox) - kay.0 as f32, ters(j, yer.oy) - kay.1 as f32);
                let (x1, y1) = (x0 + 1.0 / yer.s, y0 + 1.0 / yer.s);
                // Alan ortalaması; saydam yerler sayılmaz
                let (mut t, mut a) = ([0.0f32; 3], 0.0f32);
                for yy in y0.floor() as i32..y1.ceil() as i32 {
                    for xx in x0.floor() as i32..x1.ceil() as i32 {
                        let w = ((x1.min(xx as f32 + 1.0) - x0.max(xx as f32)) * (y1.min(yy as f32 + 1.0) - y0.max(yy as f32))).max(0.0);
                        let p = k.al(xx, yy);
                        if p[3] > 0 {
                            for c in 0..3 {
                                t[c] += p[c] as f32 * w;
                            }
                            a += w;
                        }
                    }
                }
                renk.push(if a > 0.0 { t.map(|v| v / a) } else { [0.0; 3] });
                kat.push(k.al(((x0 + x1) / 2.0).floor() as i32, ((y0 + y1) / 2.0).floor() as i32)[3]);
            }
        }
        // Hafif keskinleştirme: küçültmede yumuşayan çizgiler geri gelir
        let ham = renk.clone();
        for j in 1..y - 1 {
            for i in 1..g - 1 {
                let p = (j * g + i) as usize;
                if [p - 1, p + 1, p - g as usize, p + g as usize].iter().all(|q| kat[*q] > 0) {
                    for c in 0..3 {
                        let ort = (ham[p - 1][c] + ham[p + 1][c] + ham[p - g as usize][c] + ham[p + g as usize][c]) / 4.0;
                        renk[p][c] = (ham[p][c] + (ham[p][c] - ort) * 0.45).clamp(0.0, 255.0);
                    }
                }
            }
        }
        Hazir { g, y, yer, renk, kat, boyali: vec![], adim: -1 }
    }
    pub fn kati(&self, x: i32, y: i32) -> u8 {
        if x >= 0 && y >= 0 && x < self.g && y < self.y { self.kat[(y * self.g + x) as usize] } else { 0 }
    }
    /// Tabanı basar. Boyama yalnızca `adim` değişince yeniden hesaplanır.
    pub fn bas(&mut self, t: &mut Tuval, adim: i32, ic: (N3, N3), dis: (N3, N3)) {
        if self.adim != adim || self.boyali.is_empty() {
            self.adim = adim;
            self.boyali = (self.renk.iter().zip(&self.kat)).map(|(r, k)| {
                let (c, e) = if matches!(*k, DIS | BOSLUK) { dis } else { ic };
                renk_yap(std::array::from_fn(|i| r[i] * c[i] + e[i]))
            }).collect();
        }
        t.px.copy_from_slice(&self.boyali);
    }
    /// `once`den sonra çizilenleri yalnızca izin verilen katmanda bırakır.
    pub fn maskele(&self, t: &mut Tuval, once: &Tuval, izin: impl Fn(u8) -> bool) {
        for (i, k) in self.kat.iter().enumerate() {
            if !izin(*k) {
                t.px[i] = once.px[i];
            }
        }
    }
    /// Nefes: gövde katmanı bir piksel yükselir.
    pub fn nefes(&self, t: &mut Tuval, dolu: bool) {
        if !dolu {
            return;
        }
        for y in 0..self.y - 1 {
            for x in 0..self.g {
                if self.kati(x, y + 1) == GOVDE {
                    t.nokta(x, y, self.boyali[((y + 1) * self.g + x) as usize]);
                }
            }
        }
    }
}

pub fn renk_yap(c: N3) -> Renk {
    let k = |v: f32| v.clamp(0.0, 255.0) as u32;
    k(c[0]) << 16 | k(c[1]) << 8 | k(c[2])
}

pub fn ara(a: (N3, N3), b: (N3, N3), t: f32) -> (N3, N3) {
    let l = |a: N3, b: N3| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    (l(a.0, b.0), l(a.1, b.1))
}

/// Yüzeyi kendi rengiyle aydınlatır ya da (eksi güçle) karartır; basamakları noktalıdır.
pub fn pirilti(t: &mut Tuval, cx: i32, cy: i32, r: f32, guc: f32, renk: N3) {
    let b = r as i32;
    for y in (cy - b).max(0)..(cy + b).min(t.y) {
        for x in (cx - b).max(0)..(cx + b).min(t.g) {
            let m = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt() / r;
            if m < 1.0 {
                let f = ((1.0 - m) * (1.0 - m) * 6.0 + bayer(x, y) * 0.9).floor() / 6.0 * guc;
                let p = t.al(x, y);
                t.nokta(x, y, renk_yap(std::array::from_fn(|i| (p >> (16 - i * 8) & 255) as f32 * (1.0 + f * renk[i]) + f.max(0.0) * renk[i] * 4.0)));
            }
        }
    }
}

/// Sahnelerin ortak hâli: yumuşayan gece, ışık gücü ve gün doğumu.
pub struct Nabiz {
    pub kare: u64,
    pub gece: f32,
    /// Çalışırken 1'e çıkan ışık.
    pub guc: f32,
    /// Molada 1'e çıkan gün.
    pub gun: f32,
    pub hal: Hal,
    pub dokunus: u64,
}

impl Nabiz {
    pub fn yeni() -> Self {
        Nabiz { kare: 0, gece: 0.0, guc: 0.0, gun: 0.0, hal: Hal::Bekliyor, dokunus: 0 }
    }
    fn hedef(d: &Durum) -> (f32, f32) {
        (if d.hal == Hal::Calisiyor && d.fener { 1.0 } else if d.hal == Hal::Molada { 0.7 } else { 0.35 }, (d.hal == Hal::Molada) as i32 as f32)
    }
    pub fn yerles(&mut self, d: &Durum) {
        (self.guc, self.gun) = Self::hedef(d);
        self.gece = d.gece;
        self.hal = d.hal;
    }
    pub fn ilerle(&mut self, d: &Durum) {
        let (g, n) = Self::hedef(d);
        self.kare += 1;
        self.guc += (g - self.guc).clamp(-0.05, 0.05);
        self.gun += (n - self.gun).clamp(-0.03, 0.03);
        self.gece += (d.gece - self.gece).clamp(-0.012, 0.012);
        self.hal = d.hal;
    }
    pub fn dokunuldu(&self) -> bool {
        self.kare < self.dokunus
    }
    /// Akşamdan gece yarısına, molada sabaha: iç ve dış ışık.
    pub fn isik(&self, aksam: [(N3, N3); 2], gece: [(N3, N3); 2], sabah: [(N3, N3); 2]) -> (i32, [(N3, N3); 2]) {
        let a = (1.0 - self.gece / 0.35).clamp(0.0, 1.0);
        // Çalışmanın son çeyreğinde gün ağarmaya başlar
        let s = self.gun.max(((self.gece - 0.78) / 0.22).clamp(0.0, 1.0) * 0.45);
        let (a, s) = ((a * 24.0).round(), (s * 32.0).round());
        ((a * 100.0 + s) as i32, std::array::from_fn(|i| ara(ara(gece[i], aksam[i], a / 24.0), sabah[i], s / 32.0)))
    }
}

/// Sahnenin bütün renkleri dar bir palete oturur.
pub struct Palet(Vec<Renk>);

impl Palet {
    pub fn yeni(renkler: &[Renk]) -> Self {
        let tablo = (0..32768u32)
            .map(|i| {
                let c = [(i >> 10) as i32 * 8 + 4, (i >> 5 & 31) as i32 * 8 + 4, (i & 31) as i32 * 8 + 4];
                *renkler
                    .iter()
                    .min_by_key(|r| {
                        let d = [(**r >> 16) as i32 - c[0], (**r >> 8 & 255) as i32 - c[1], (**r & 255) as i32 - c[2]];
                        let kr = ((**r >> 16) as i32 + c[0]) / 2;
                        // Göze yakın ağırlıklı uzaklık
                        (512 + kr) * d[0] * d[0] / 256 + 4 * d[1] * d[1] + (767 - kr) * d[2] * d[2] / 256
                    })
                    .unwrap()
            })
            .collect();
        Palet(tablo)
    }
    pub fn uygula(&self, t: &mut Tuval) {
        for r in &mut t.px {
            *r = self.0[((*r >> 19 & 31) << 10 | (*r >> 11 & 31) << 5 | (*r >> 3 & 31)) as usize];
        }
    }
}
