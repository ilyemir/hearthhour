//! Yağmurlu gece şehri, balkonda arkası dönük, parkalı biri sigara içiyor.
//! Her on dakika soldaki kulede bir pencere yakar.
use super::palettes;
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use std::{cell::RefCell, sync::LazyLock};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city.png")));
static KISI: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/figure.png")));
static PALET: LazyLock<Palet> = LazyLock::new(|| Palet::yeni(palettes::CITY));

const SARI: Renk = 0xffcf4a;
const KIRMIZI: Renk = 0xff3b4e;
const CAM: Renk = 0x4ff0e8;
const EN: i32 = 84;
const BOY: i32 = 116;
/// Bir sigara nefesi: kol iner, kalkar, duman verilir.
const NEFES: u64 = 15 * KARE;

/// 3x5 tabela harfleri.
fn harf(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'H' => [5, 5, 7, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [7, 5, 5, 5, 7],
        'P' => [6, 5, 6, 4, 4],
        'R' => [6, 5, 6, 5, 5],
        'T' => [7, 2, 2, 2, 2],
        _ => [0; 5],
    }
}

pub struct Neon {
    n: Nabiz,
    h: RefCell<Option<Hazir>>,
}

impl Neon {
    pub fn yeni() -> Self {
        Neon { n: Nabiz::yeni(), h: Default::default() }
    }

    fn acik(&self, no: u64) -> f32 {
        let k = self.n.kare + no * 57;
        // Yorgun tüpler: ara sıra tekler
        let tek = k % 173 < 9 && k % 3 != 0;
        (0.45 + 0.55 * self.n.guc) * if tek { 0.35 } else { 1.0 } * (1.0 - self.n.gun * 0.45)
    }

    /// Dikey ışıklı tabela.
    fn tabela(&self, t: &mut Tuval, e: Yer, (x, y): (f32, f32), yazi: &str, b: i32, r: Renk, no: u64) {
        let (x, y, g) = (e.x(x), e.y(y), self.acik(no));
        let (en, boy) = (3 * b + 4, yazi.len() as i32 * 6 * b + 3);
        let c = [(r >> 16 & 255) as f32 / 150.0, (r >> 8 & 255) as f32 / 150.0, (r & 255) as f32 / 150.0];
        pirilti(t, x + en / 2, y + boy / 2, boy as f32 * 1.05, g * 0.9, c);
        t.kutu(x - 1, y - 1, en + 2, boy + 2, 0x07090e);
        for i in 0..en {
            t.harman(x + i, y, r, g * 0.8);
            t.harman(x + i, y + boy - 1, r, g * 0.8);
        }
        for j in 0..boy {
            t.harman(x, y + j, r, g * 0.8);
            t.harman(x + en - 1, y + j, r, g * 0.8);
        }
        for (i, h) in yazi.chars().enumerate() {
            for (j, s) in harf(h).iter().enumerate() {
                for k in 0..3 {
                    if s >> (2 - k) & 1 == 1 {
                        for q in 0..b * b {
                            t.harman(x + 2 + k * b + q % b, y + 2 + i as i32 * 6 * b + j as i32 * b + q / b, r, g);
                        }
                    }
                }
            }
        }
    }

    /// Reklam panosu: dumanı tüten kâse, altında akan çizgiler.
    fn pano(&self, t: &mut Tuval, e: Yer) {
        let (x, y) = (e.x(515.0), e.y(94.0));
        let (g, k) = (self.acik(9), self.n.kare);
        const KASE: [&str; 13] = [
            "......s.....s.........", ".....s.....s..........", "......s.....s.........", "......................", "..............b...b...",
            ".............b...b....", "..rrrrrrrrrrbrrrbrrr..", "..ryyoyyyoyyyyoyyyyr..", "...rrrrrrrrrrrrrrrr...", "...rwwrwwrwwrwwrwwr...", "....rrrrrrrrrrrrrr....", ".....rrrrrrrrrrrr.....", ".......rrrrrrrr.......",
        ];
        pirilti(t, x + 17, y + 16, 62.0, g * 1.1, [1.5, 0.45, 0.45]);
        t.kutu(x, y, 34, 32, 0x07090e);
        for i in 0..34 {
            t.harman(x + i, y, KIRMIZI, g);
            t.harman(x + i, y + 31, KIRMIZI, g);
        }
        for j in 0..32 {
            t.harman(x, y + j, KIRMIZI, g);
            t.harman(x + 33, y + j, KIRMIZI, g);
        }
        for (j, s) in KASE.iter().enumerate() {
            for (i, c) in s.bytes().enumerate() {
                let dal = if c == b's' { ((k / 4 + j as u64) % 3) as i32 - 1 } else { 0 };
                let r = match c {
                    b's' => 0xc8fff8,
                    b'r' => KIRMIZI,
                    b'y' => SARI,
                    b'o' | b'b' => 0xff8a5c,
                    b'w' => 0xffe0b0,
                    _ => continue,
                };
                t.harman(x + 6 + i as i32 + dal, y + 4 + j as i32, r, g);
            }
        }
        for i in 0..28 {
            let v = rast((i + k as i32 / 2) / 2, 5) > 0.4;
            t.harman(x + 3 + i, y + 22, if v { SARI } else { 0x07090e }, g);
            t.harman(x + 3 + i, y + 25, if rast((i + k as i32 / 3) / 3, 6) > 0.5 { CAM } else { 0x07090e }, g);
        }
        // Tarama çizgisi
        let s = (k / 2 % 40) as i32;
        if s < 30 {
            for i in 1..33 {
                t.harman(x + i, y + 1 + s, 0xc8fff8, 0.25 * g);
            }
        }
    }

    /// Kulelerin arasında yüzen reklam balığı.
    fn balik(&self, t: &mut Tuval, e: Yer) {
        let z = self.n.kare as f32;
        let bas = (z * 0.55).rem_euclid(430.0) + 190.0;
        let mut k = katman(t.g, t.y);
        for i in (0..34).rev() {
            let f = i as f32;
            let y = e.y(104.0) as f32 + ((z - f * 1.9) * 0.045).sin() * 6.0 + (z * 0.28 - f * 0.34).sin() * f * 0.10;
            let x = e.x(bas) as f32 - f * 1.9;
            let r = 1.15 * if i < 5 { 3.0 + f * 0.75 } else if i < 27 { 6.8 - (f - 5.0) * 0.24 } else { 1.6 + (f - 27.0) * 0.95 };
            let benek = gurultu(f * 0.27, 3.0) > 0.52;
            elips(&mut k, x, y, 2.6, r, &[if i >= 27 || benek { 0x4ff0e8 } else { 0x1f8f98 }], (0.0, -1.0));
            if i == 11 {
                let kanat = (z * 0.25).sin() * 3.0;
                uzuv(&mut k, (x, y + 4.0), (x + 1.0, y + 14.0 + kanat), 2.5, &[CAM; 3]);
                uzuv(&mut k, (x, y - 4.0), (x + 1.0, y - 12.0 - kanat * 0.5), 2.0, &[CAM; 3]);
            }
        }
        let bozuk = self.n.kare % 97 < 4;
        let g = 0.25 + 0.5 * self.n.guc;
        for y in 0..k.y {
            let kay = if bozuk && y % 7 < 3 { 3 } else { 0 };
            for x in 0..k.g {
                let r = k.al(x, y);
                if r != BOS {
                    t.harman(x + kay, y, r, g * if (y + self.n.kare as i32 / 3) % 3 == 0 { 0.25 } else { 0.85 });
                }
            }
        }
    }
}

impl Sahne for Neon {
    fn kare_kur(&mut self, k: u64) {
        self.n.kare = k;
    }
    fn yerles(&mut self, d: &Durum) {
        self.n.yerles(d);
    }
    fn ilerle(&mut self, d: &Durum) {
        self.n.ilerle(d);
    }
    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32) {
        let e = Yer::yeni(t.g, t.y);
        (e.x(398.0) - 24, e.y(347.0) - 112, 60, 112)
    }
    /// Dokununca bir nefes çeker.
    fn dokun(&mut self) {
        self.n.dokunus = self.n.kare + 6 * KARE;
    }

    fn ciz(&self, t: &mut Tuval, d: &Durum) {
        let n = &self.n;
        let mut h = self.h.borrow_mut();
        if h.as_ref().is_none_or(|h| (h.g, h.y) != (t.g, t.y)) {
            *h = Some(Hazir::kur(&TABLO, t.g, t.y, (0, 0)));
        }
        let h = h.as_mut().unwrap();
        const S: N3 = [0.0; 3];
        let (adim, [ic, dis]) = n.isik(
            [([1.0, 0.95, 1.0], S), ([1.1, 1.0, 1.05], [6.0, 2.0, 5.0])],
            [([0.95, 0.95, 1.0], S), ([0.95, 0.98, 1.0], S)],
            [([1.3, 1.25, 1.2], [6.0, 7.0, 9.0]), ([1.5, 1.15, 1.05], [72.0, 38.0, 40.0])],
        );
        h.bas(t, adim, ic, dis);
        let (e, k) = (h.yer, n.kare);
        let gece = 1.0 - n.gun;
        let once = t.clone();

        self.balik(t, e);
        // Hava trafiği: iki katlı şerit, uzak ve yakın
        for i in 0..16 {
            let yakin = i % 4 == 0;
            let yon = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = (rast(i, 931) * 330.0 + yon * (0.5 + rast(i, 930) * 0.7) * if yakin { 2.2 } else { 1.0 } * k as f32).rem_euclid(330.0) + 190.0;
            let y = [58.0, 134.0, 140.0, 172.0][i as usize % 4] + (x - 345.0) * [0.05, -0.04, -0.04, 0.02][i as usize % 4] + (i / 4) as f32 * 3.0;
            let (x, y) = (e.x(x), e.y(y));
            let b = if yakin { 5 } else { 2 };
            t.kutu(x, y, b, if yakin { 2 } else { 1 }, 0x07090e);
            t.nokta(if yon > 0.0 { x + b } else { x - 1 }, y, 0xffe0b0);
            for s in 0..b + 2 {
                t.harman(if yon > 0.0 { x - 1 - s } else { x + b + s }, y, KIRMIZI, (0.9 - s as f32 * 0.16) * (0.5 + 0.5 * gece));
            }
        }
        h.maskele(t, &once, |k| k == BOSLUK);

        // Karşı binalarda açılıp kapanan ışıklar
        for i in 0..46 {
            let (x, y) = (rast(i, 950) * 640.0, 40.0 + rast(i, 951) * 200.0);
            if gurultu(k as f32 * 0.02, i as f32 * 9.0) > 0.58 && !(258.0..445.0).contains(&x) {
                t.kutu(e.x(x), e.y(y), 2, 1, if rast(i, 952) > 0.4 { 0xffc65a } else { 0x1f8f98 });
            }
        }
        // Çalışma kulesi
        for i in 0..60 {
            let no = (i * 23) % 60;
            let (x, y) = (e.x(191.0 + (no % 6) as f32 * 9.0), e.y(6.0 + (no / 6) as f32 * 7.6));
            t.kutu(x, y, 4, 3, if i < d.on_dakika as i32 { 0xffc65a } else { 0x0c141c });
            if i < d.on_dakika as i32 && rast(no, 920) > 0.55 {
                t.kutu(x + 1, y + 1, 1, 2, 0x7d5c1f);
            }
        }
        // Kule tepelerindeki uyarı ışıkları
        for (x, y, f) in [(384.0, 26.0, 0), (440.0, 36.0, 9), (283.0, 62.0, 17)] {
            if (k + f) % 26 < 8 {
                t.kutu(e.x(x), e.y(y), 2, 2, KIRMIZI);
            }
        }
        self.tabela(t, e, (126.0, 146.0), "HOTEL", 2, SARI, 1);
        self.tabela(t, e, (217.0, 98.0), "RAMEN", 1, CAM, 2);
        self.tabela(t, e, (242.0, 104.0), "BAR", 2, KIRMIZI, 3);
        self.tabela(t, e, (476.0, 208.0), "OPEN", 1, SARI, 4);
        self.tabela(t, e, (177.0, 206.0), "TEA", 1, 0xff8a5c, 6);
        self.pano(t, e);

        // Yağmur
        if gece > 0.02 {
            let once = t.clone();
            yagmur(t, (0, 0, t.g, e.y(252.0)), k, (t.g as f32 * 0.42 * gece) as i32, 0x78a8b8, 0.42);
            h.maskele(t, &once, |k| k != 255);
        }

        // Islak zemin: üstündeki ışıkların titreşen aksi
        let kopya = t.clone();
        for y in e.y(306.0)..t.y {
            let m = (y - e.y(306.0)) as f32;
            for x in 0..t.g {
                let sal = ((m * 0.7 + k as f32 * 0.17).sin() * (0.6 + m * 0.05)).round() as i32;
                let a = kopya.al((x + sal).clamp(0, t.g - 1), e.y(250.0) - (m * 2.6) as i32);
                let guc = ((a >> 16 & 255).max(a >> 8 & 255).max(a & 255)) as f32 / 255.0;
                t.harman(x, y, a, (guc * 0.85 - 0.12).max(0.05) * if rast(x / 9, y / 2) > 0.35 { 0.75 } else { 0.25 });
            }
        }

        // Balkondaki
        let cek = k % NEFES;
        let elde = n.dokunuldu() && n.dokunus - k > 3 * KARE;
        let agizda = (4 * KARE..6 * KARE + 6).contains(&cek) || elde;
        let sal = ((k as f32 * 0.09).sin() + 0.6 * (k as f32 * 0.23).sin() + 1.0).clamp(0.0, 2.0) as i32;
        let (fx, fy) = (e.x(398.0) - 41, e.y(347.0) - BOY + 3);
        // Yerdeki gölge ve yansıma
        for x in -15..16i32 {
            for y in 0..4 {
                if (x * x) as f32 / 225.0 + ((y - 1) * (y - 1)) as f32 / 5.0 < 1.0 {
                    t.harman(fx + 36 + x, fy + BOY - 5 + y, 0x07090e, 0.7);
                }
            }
        }
        let kare_x = (agizda as i32 * 3 + sal) * EN;
        for y in 0..BOY {
            for x in 0..EN {
                let p = KISI.al(kare_x + x, y);
                if p[3] > 0 {
                    let r = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
                    t.nokta(fx + x, fy + y, isikla(r, [0.80 + 0.35 * n.gun, 0.80 + 0.3 * n.gun, 0.86 + 0.2 * n.gun]));
                    if y > BOY - 40 && y % 2 == 0 {
                        t.harman(fx + x, fy + 2 * BOY - 8 - y, r, 0.35);
                    }
                }
            }
        }
        let (ux, uy) = if agizda { (fx + 54, fy + 16) } else { (fx + 76, fy + 35) };
        let koz = if agizda { 1.0 } else { 0.55 + 0.25 * (k as f32 * 0.2).sin() };
        pirilti(t, ux, uy, 9.0, koz * 1.6, [1.6, 0.7, 0.3]);
        t.nokta(ux, uy, if koz > 0.8 { 0xffe0b0 } else { 0xff8a5c });
        // Sigaranın ince dumanı ve verilen nefes
        buhar(t, ux, uy - 1, 34, k, 0xa8b8bc, 0.6);
        let ver = cek as i32 - (6 * KARE as i32 + 8);
        if (0..46).contains(&ver) {
            for i in 0..34 {
                let yas = ver - i / 3;
                if yas > 0 {
                    let m = yas as f32 / 46.0;
                    let x = fx + 30 - (m * 46.0 * (0.6 + rast(i, 81) * 0.6)) as i32;
                    let y = fy + 14 - (m * 26.0 * rast(i, 82)) as i32 + ((m * 5.0 + i as f32).sin() * 2.0) as i32;
                    let b = 1 + (m * 4.0) as i32;
                    for j in 0..b * b {
                        if bayer(x + j % b, y + j / b) < 0.75 - m * 0.7 {
                            t.harman(x + j % b, y + j / b, 0xa8b8bc, 0.6);
                        }
                    }
                }
            }
        }
        PALET.uygula(t);
    }
}
