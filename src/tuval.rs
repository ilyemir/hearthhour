//! Düşük çözünürlüklü tuval. Yazı dahil her şey aynı piksel ızgarasına çizilir.
use std::{collections::HashMap, sync::LazyLock};

pub type Renk = u32;

/// Bu işareti taşıyan pikselin yerine sahnenin ince karesi basılır. Üstüne bir şey çizilince işaret kalkar.
pub const INCE: Renk = 1 << 24;

// Yazı tipleri
pub const NORMAL: u8 = 0;
pub const KALIN: u8 = 1;
pub const GOTIK: u8 = 2;
pub const DAKTILO: u8 = 3;

pub fn karistir(a: Renk, b: Renk, t: f32) -> Renk {
    let t = t.clamp(0.0, 1.0);
    let k = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    k(16) | k(8) | k(0)
}

/// Rengi ortam ışığıyla çarpar.
pub fn isikla(a: Renk, isik: [f32; 3]) -> Renk {
    let k = |s: u32, i: usize| (((a >> s & 255) as f32 * isik[i]).min(255.0) as u32) << s;
    k(16, 0) | k(8, 1) | k(0, 2)
}

/// Konuma bağlı, her karede aynı kalan rastgele sayı (0..1).
pub fn rast(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
    (h ^ h >> 15) as f32 / u32::MAX as f32
}

/// 4x4 Bayer eşiği (0..1).
pub fn bayer(x: i32, y: i32) -> f32 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (B[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize] as f32 + 0.5) / 16.0
}

#[derive(Clone)]
pub struct Tuval {
    pub g: i32,
    pub y: i32,
    pub px: Vec<Renk>,
}

impl Tuval {
    pub fn yeni(g: i32, y: i32) -> Self {
        Tuval { g, y, px: vec![0; (g * y) as usize] }
    }
    pub fn al(&self, x: i32, y: i32) -> Renk {
        if x >= 0 && y >= 0 && x < self.g && y < self.y { self.px[(y * self.g + x) as usize] } else { 0 }
    }
    pub fn nokta(&mut self, x: i32, y: i32, r: Renk) {
        if x >= 0 && y >= 0 && x < self.g && y < self.y {
            self.px[(y * self.g + x) as usize] = r;
        }
    }
    pub fn harman(&mut self, x: i32, y: i32, r: Renk, t: f32) {
        self.nokta(x, y, karistir(self.al(x, y), r, t));
    }
    pub fn kutu(&mut self, x: i32, y: i32, g: i32, h: i32, r: Renk) {
        for j in y..y + h {
            for i in x..x + g {
                self.nokta(i, j, r);
            }
        }
    }
    /// Harflerle çizilmiş resim; `boya` harfi renge çevirir, `None` saydamdır.
    pub fn resim(&mut self, x: i32, y: i32, satirlar: &[&str], ters: bool, boya: impl Fn(u8) -> Option<Renk>) {
        for (j, s) in satirlar.iter().enumerate() {
            let n = s.len() as i32;
            for (i, c) in s.bytes().enumerate() {
                let i = if ters { n - 1 - i as i32 } else { i as i32 };
                if let Some(r) = boya(c) {
                    self.nokta(x + i, y + j as i32, r);
                }
            }
        }
    }

    pub fn yazi(&mut self, x: i32, y: i32, s: &str, r: Renk, golge: Option<Renk>) -> i32 {
        self.yazi_tipi(x, y, s, r, golge, NORMAL)
    }
    pub fn yazi_tipi(&mut self, x: i32, y: i32, s: &str, r: Renk, golge: Option<Renk>, tip: u8) -> i32 {
        if let Some(g) = golge {
            for (dx, dy) in [(1, 1), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                self.harfler(x + dx, y + dy, s, g, tip);
            }
        }
        self.harfler(x, y, s, r, tip)
    }
    fn harfler(&mut self, mut x: i32, y: i32, s: &str, r: Renk, tip: u8) -> i32 {
        for c in s.chars() {
            let Some((gen_, satir)) = HARFLER.get(&(tip, c)).or_else(|| HARFLER.get(&(tip, '?'))) else { continue };
            for (j, bit) in satir.iter().enumerate() {
                for i in 0..16 {
                    if bit >> (15 - i) & 1 == 1 {
                        self.nokta(x + i, y + j as i32, r);
                    }
                }
            }
            x += gen_;
        }
        x
    }
}

static HARFLER: LazyLock<HashMap<(u8, char), (i32, [u16; 16])>> = LazyLock::new(|| {
    include_bytes!("../assets/yazi.bin")
        .chunks_exact(37)
        .map(|b| {
            let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
            let c = char::from_u32(u(1) as u32).unwrap_or('?');
            ((b[0], c), (u(3) as i32, std::array::from_fn(|j| u(5 + j * 2))))
        })
        .collect()
});

pub fn yazi_gen(s: &str, tip: u8) -> i32 {
    s.chars().map(|c| HARFLER.get(&(tip, c)).map_or(8, |h| h.0)).sum()
}
