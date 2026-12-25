//! Tema geçişleri. Hepsi aynı noktalama dokusunu kullanır; kenarı, girilen temaya göre değişir:
//! fenerde ışık huzmesi süpürür, şövalyede kâğıt yanar, kedide yağmur akar, peronda tren geçer, neonda sinyal bozulur.
use crate::cizim::gurultu;
use crate::tuval::*;

pub const TEMA: i32 = 20;
/// Aynı temada hâl değişimi (başla, mola, bitir) için kısa eriyiş.
pub const HAL: i32 = 7;

pub struct Gecis {
    pub eski: Tuval,
    pub adim: i32,
    /// `None` ise düz noktalı eriyiş.
    pub tema: Option<usize>,
}

impl Gecis {
    pub fn yeni(eski: &Tuval, tema: Option<usize>) -> Self {
        Gecis { eski: eski.clone(), adim: 0, tema }
    }
    pub fn bitti(&self) -> bool {
        self.adim >= if self.tema.is_some() { TEMA } else { HAL }
    }

    pub fn uygula(&self, t: &mut Tuval) {
        let e = &self.eski;
        if (e.g, e.y) != (t.g, t.y) {
            return;
        }
        let Some(tema) = self.tema else {
            let m = (self.adim + 1) as f32 / (HAL + 1) as f32;
            for y in 0..t.y {
                for x in 0..t.g {
                    if m < bayer(x / 2, y / 2) {
                        t.nokta(x, y, e.al(x, y));
                    }
                }
            }
            return;
        };
        let m = (self.adim + 1) as f32 / (TEMA + 1) as f32;
        // Yavaş başlar, hızlanır, yumuşak oturur
        let m = m * m * (3.0 - 2.0 * m);
        let (g, h) = (t.g as f32, t.y as f32);
        if tema == 3 {
            return self.tren(t, m);
        }
        for y in 0..t.y {
            for x in 0..t.g {
                let (fx, fy) = (x as f32, y as f32);
                // Bu nokta ne zaman değişecek (0..1)
                let sira = match tema {
                    0 => {
                        let (dx, dy) = (g * 0.87 - fx, fy - h * 0.14);
                        (dy.atan2(dx.abs() + 1.0) / 1.7 + 0.12 + if dx < 0.0 { 0.35 } else { 0.0 }).clamp(0.0, 1.0)
                    }
                    1 => {
                        let (dx, dy) = ((fx - g * 0.5) / g, (fy - h * 0.8) / h);
                        (dx * dx + dy * dy).sqrt() * 0.75 + (gurultu(fx * 0.05, fy * 0.05) - 0.5) * 0.55 + (gurultu(fx * 0.2, fy * 0.2) - 0.5) * 0.14 + 0.14
                    }
                    2 => fy / h * 0.55 + rast(x / 3, 71) * 0.35 + gurultu(fx * 0.04, 5.0) * 0.12,
                    _ => rast(y / 7, 72 + self.adim / 4) * 0.55 + rast(x / 26, y / 7) * 0.40,
                };
                let fark = m * 1.32 - 0.06 - sira;
                let nokta = (bayer(x / 2, y / 2) - 0.5) * 0.10;
                if fark > 0.13 + nokta {
                    continue;
                }
                let r = match tema {
                    _ if fark < nokta * 0.6 => {
                        if tema == 4 && fark > -0.25 && m < 0.95 {
                            // Bozulan satırlar yana kayar
                            let kay = ((rast(y / 7, self.adim) - 0.5) * 34.0) as i32;
                            e.al((x + kay).clamp(0, t.g - 1), y)
                        } else if tema == 1 && fark > -0.07 {
                            karistir(e.al(x, y), 0x1a0c08, 0.65)
                        } else {
                            e.al(x, y)
                        }
                    }
                    0 => karistir(t.al(x, y), if fark < 0.07 { 0xfff3c4 } else { 0xf9cf6a }, 0.75),
                    1 => [0xfff6cf, 0xffdc7c, 0xfbab42, 0xeb7530, 0x972c24, 0x1a0c08][((fark / 0.13 * 6.0) as usize).min(5)],
                    2 => karistir(t.al(x, y), if fark < 0.03 { 0xdfe4e0 } else { 0x8493a2 }, 0.65),
                    _ => [0xff6a4d, 0x5fe0b0, 0x060b0e][((rast(y / 7, x / 26 + self.adim) * 3.0) as usize).min(2)],
                };
                t.nokta(x, y, r);
            }
        }
    }

    /// Ekranı boydan boya geçen kırmızı tren; ardından yeni sahne kalır.
    fn tren(&self, t: &mut Tuval, m: f32) {
        const BOY: i32 = 260;
        let burun = t.g - (m * (t.g + BOY) as f32) as i32;
        let h = t.y;
        for y in 0..h {
            let savur = (rast(y / 3, self.adim) * 26.0) as i32;
            for x in 0..t.g {
                let i = x - burun - ((y - h / 2) * (y - h / 2)) / (h * 2);
                if i < -savur {
                    t.nokta(x, y, self.eski.al(x, y));
                } else if i < 0 {
                    if bayer(x, y) < 0.5 {
                        t.nokta(x, y, 0xf6faf4);
                    } else {
                        t.nokta(x, y, self.eski.al(x, y));
                    }
                } else if i < BOY - savur * 2 {
                    let v = y * 100 / h;
                    let pencere = (24..52).contains(&v) && (i % 64) > 9 && i > 22;
                    let r = match v {
                        0..6 => 0xf6faf4,
                        6..12 => 0x29425e,
                        _ if pencere => {
                            if (i % 64) < 12 || (i / 3 + y / 2) % 23 == 0 { 0xffeeb4 } else { 0xf8cd74 }
                        }
                        22..54 => 0xad3b37,
                        58..64 => 0xe8e3d2,
                        84.. => 0x0e1624,
                        80..84 => 0x4c1a22,
                        _ => 0xd65a48,
                    };
                    // Hız çizgileri
                    t.nokta(x, y, if rast(y / 2, (i / 40) + self.adim) > 0.93 && !pencere { karistir(r, 0xf6faf4, 0.35) } else { r });
                } else if i < BOY && bayer(x, y) < (BOY - i) as f32 / (savur * 2).max(1) as f32 {
                    t.nokta(x, y, 0xf6faf4);
                }
            }
        }
    }
}
