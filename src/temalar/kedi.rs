//! Yağmurlu pencerede uyuyan kedi. Molada uyanır, yağmur diner.
//! Her on dakika pencerenin üstündeki telde bir ampul yakar.
use super::palettes;
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use std::{cell::RefCell, sync::LazyLock};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/cat.png")));
static PALET: LazyLock<Palet> = LazyLock::new(|| Palet::yeni(palettes::CAT));

pub struct Kedi {
    n: Nabiz,
    h: RefCell<Option<Hazir>>,
}

impl Kedi {
    pub fn yeni() -> Self {
        Kedi { n: Nabiz::yeni(), h: Default::default() }
    }
}

impl Sahne for Kedi {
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
        let y = Yer::yeni(t.g, t.y);
        (y.x(140.0), y.y(166.0), (160.0 * y.s) as i32, (85.0 * y.s) as i32)
    }
    fn dokun(&mut self) {
        self.n.dokunus = self.n.kare + 4 * KARE;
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
            [([0.92, 0.92, 1.0], S), ([1.3, 1.1, 1.1], [20.0, 6.0, 8.0])],
            [([0.92, 0.90, 0.96], S), ([0.95, 0.97, 1.0], S)],
            [([1.15, 1.12, 1.1], [4.0, 5.0, 6.0]), ([1.5, 1.3, 1.15], [92.0, 64.0, 60.0])],
        );
        h.bas(t, adim, ic, dis);
        let (e, k) = (h.yer, n.kare);

        // Camın ardı
        let once = t.clone();
        for i in 0..34 {
            // Uzaktaki pencereler açılıp kapanır
            let (x, y) = (e.x(146.0 + rast(i, 71) * 340.0), e.y(150.0 + rast(i, 72) * 40.0));
            if gurultu(k as f32 * 0.012, i as f32 * 7.0) > 0.60 && n.gun < 0.4 {
                t.kutu(x, y, 1, 2, 0xe8a33a);
            }
        }
        let yag = 1.0 - n.gun;
        if yag > 0.02 {
            yagmur(t, (e.x(138.0), 0, e.x(505.0) - e.x(138.0), e.y(214.0)), k, (130.0 * yag * e.s) as i32, 0x8fb4d8, 0.62);
            // Camdan süzülen damlalar
            for i in 0..16 {
                let omur = 70 + (rast(i, 73) * 60.0) as u64;
                let (tur, yas) = ((k + i as u64 * 31) / omur, (k + i as u64 * 31) % omur);
                let x = e.x(142.0 + rast(i, 100 + tur as i32) * 360.0);
                let y = e.y(rast(i, 200 + tur as i32) * 150.0) + (yas as i32 - 40).max(0) * 2;
                for j in 0..((yas as i32 - 40).max(0)).min(9) {
                    t.harman(x, y - j, 0x8fb4d8, 0.45 - j as f32 * 0.04);
                }
                t.kutu(x, y, 1, 2, 0xdfe8ee);
            }
        }
        if n.gun > 0.4 {
            // Yağmur dinince iki kuş
            for i in 0..2 {
                let x = (k as i32 + i * 14) % (t.g + 60) - 30;
                let y = e.y(56.0) + i * 5 + ((k as f32 * 0.05).sin() * 4.0) as i32;
                let c = if (k / 3 + i as u64) % 2 == 0 { -1 } else { 1 };
                for (dx, dy) in [(0, 0), (-1, c), (1, c), (-2, c), (2, c)] {
                    t.nokta(x + dx, y + dy, 0x2a3348);
                }
            }
        }
        h.maskele(t, &once, |k| k == DIS);

        // Ampul teli
        let ampul = |i: i32| (e.x(494.0 - i as f32 * 14.6), e.y(3.0 + ((i % 6) as f32 / 6.0 * std::f32::consts::PI).sin() * 9.0));
        for i in 0..24 {
            let (a, b) = (ampul(i), ampul(i + 1));
            let u = (a.0 - b.0).max(1);
            for s in 0..u {
                t.nokta(a.0 - s, a.1 + (b.1 - a.1) * s / u, 0x1c1214);
            }
            let kat = (d.on_dakika as i32 + 23 - i) / 24;
            if kat > 0 {
                let p = 0.75 + 0.25 * (k as f32 * 0.06 + i as f32 * 1.7).sin();
                let r = if kat > 1 { 0xf07a8a } else { 0xffd98a };
                pirilti(t, a.0, a.1 + 3, 13.0 * e.s, p, [0.9, 0.6, 0.25]);
                t.kutu(a.0, a.1 + 1, 2, 3, r);
            } else {
                t.kutu(a.0, a.1 + 1, 2, 2, 0x3a3038);
            }
        }

        // Lamba nefes gibi hafifçe oynar
        let titre = gurultu(k as f32 * 0.05, 3.0);
        pirilti(t, e.x(470.0), e.y(180.0), 210.0 * e.s, (0.10 + 0.34 * n.guc) * (0.85 + 0.3 * titre), [1.0, 0.66, 0.30]);
        buhar(t, e.x(429.0), e.y(218.0), (34.0 * e.s) as i32, k, 0xdfe8ee, 0.55);
        buhar(t, e.x(435.0), e.y(218.0), (24.0 * e.s) as i32, k + 40, 0xdfe8ee, 0.4);

        // Kedi: nefes, kulak, göz
        let uyanik = n.hal == Hal::Molada || n.dokunuldu();
        h.nefes(t, (k as f32 * if n.dokunuldu() { 0.5 } else { 0.10 }).sin() > 0.2);
        let c = k % (8 * KARE + 5);
        if c < 2 || (4..6).contains(&c) {
            // Kulak seğirir: ucu bir piksel yana kayar
            for y in e.y(166.0)..e.y(176.0) {
                for x in (e.x(247.0)..e.x(264.0)).rev() {
                    let r = t.al(x - 1, y);
                    t.nokta(x, y, r);
                }
            }
        }
        let goz = |x: f32, y: f32| (e.x(x), e.y(y));
        if uyanik && k % 53 > 2 {
            for (x, y) in [goz(256.0, 203.0), goz(276.5, 210.5)] {
                t.kutu(x - 1, y - 1, 4, 3, 0x120c10);
                t.kutu(x - 1, y - 1, 4, 2, 0xe8a33a);
                t.nokta(x, y - 1, 0xffd98a);
                t.kutu(x + 1, y - 1, 1, 2, 0x120c10);
            }
        } else if !uyanik {
            for i in 0..3 {
                let yas = (k + i * 22) % 66;
                let m = yas as f32 / 66.0;
                let (x, y) = (e.x(292.0) + (m * 16.0) as i32 + ((m * 7.0).sin() * 2.0) as i32, e.y(176.0) - (m * 34.0) as i32);
                let b = 2 + (m * 3.0) as i32;
                if m < 0.85 {
                    t.kutu(x, y, b, 1, 0xdfe8ee);
                    t.kutu(x, y + b, b + 1, 1, 0xdfe8ee);
                    for j in 1..b {
                        t.nokta(x + b - j, y + j, 0xdfe8ee);
                    }
                }
            }
        }
        if n.dokunuldu() {
            for i in 0..3 {
                let m = ((n.dokunus - k) as f32 / (4 * KARE) as f32 * 2.0 + i as f32 / 3.0).fract();
                let (x, y) = (e.x(226.0 + i as f32 * 26.0) + ((m * 6.0).sin() * 2.0) as i32, e.y(150.0) + (m * 22.0) as i32);
                for (j, s) in [0b0101000u8, 0b1111100, 0b1111100, 0b0111000, 0b0010000].iter().enumerate() {
                    for b in 0..7 {
                        if s >> (6 - b) & 1 == 1 {
                            t.nokta(x + b, y + j as i32, 0xf07a8a);
                        }
                    }
                }
            }
        }
        PALET.uygula(t);
    }
}
