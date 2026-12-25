//! Yıkık kalede kamp ateşi. Zırhın içinde kimse yok; dokununca vizörde iki göz yanar.
//! Her on dakika kemerin bir taşında rün belirir. Kemerin ardından arada bir ejderha geçer.
use super::palettes;
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use std::{cell::RefCell, sync::LazyLock};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/knight.png")));
static PALET: LazyLock<Palet> = LazyLock::new(|| Palet::yeni(palettes::KNIGHT));

/// Kemer taşları, soldan sağa (tablo koordinatı).
const RUN: [(f32, f32); 12] = [
    (416.0, 196.0), (416.0, 160.0), (417.0, 126.0), (425.0, 74.0), (442.0, 44.0), (468.0, 22.0),
    (534.0, 22.0), (560.0, 44.0), (577.0, 74.0), (582.0, 126.0), (584.0, 160.0), (584.0, 196.0),
];
const BICIM: [[u8; 7]; 6] = [
    [0b00100, 0b01110, 0b10101, 0b00100, 0b00100, 0b00100, 0b00100],
    [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
    [0b10000, 0b11100, 0b10010, 0b11100, 0b10000, 0b10000, 0b10000],
    [0b10001, 0b01010, 0b00100, 0b00100, 0b01010, 0b10001, 0b10001],
    [0b00100, 0b00110, 0b00101, 0b00110, 0b01100, 0b10100, 0b00100],
    [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101],
];
const EJDER: u64 = 38 * KARE;

pub struct Sovalye {
    n: Nabiz,
    h: RefCell<Option<Hazir>>,
}

impl Sovalye {
    pub fn yeni() -> Self {
        Sovalye { n: Nabiz::yeni(), h: Default::default() }
    }

    /// Kanat çırpan siluet. `f` 0..1 yolun neresinde.
    fn ejderha(t: &mut Tuval, x: f32, y: f32, k: f32, kare: u64) {
        const R: [Renk; 3] = [0x0b1020; 3];
        let c = (kare as f32 * 0.55).sin();
        let p = |a: f32, b: f32| (x + a * k, y + b * k);
        // Gövde, kuyruk, boyun
        uzuv(t, p(0.0, 0.0), p(-7.0, 1.0), 3.4 * k, &R);
        uzuv(t, p(-7.0, 1.0), p(-14.0, -c), 2.0 * k, &R);
        uzuv(t, p(-14.0, -c), p(-20.0, 1.5 + c), 1.2, &R);
        uzuv(t, p(-20.0, 1.5 + c), p(-22.0, -0.5 + c), 1.8, &R);
        uzuv(t, p(0.0, 0.0), p(6.0, -2.6), 2.2 * k, &R);
        uzuv(t, p(6.0, -2.6), p(10.0, -2.0), 2.0 * k, &R);
        uzuv(t, p(6.5, -3.4), p(4.5, -5.0), 1.0, &R);
        // Kanatlar: iki kemik, arası zar
        for (yon, boy) in [(1.0f32, 1.0f32), (-0.55, 0.8)] {
            let kalk = (-c * 11.0 - 5.0) * yon.abs() * boy;
            let (dirsek, uc) = (p(-1.0 + yon * 2.0, kalk * 0.7), p(-6.0 + yon * 4.0, kalk * 1.7));
            for i in 0..12 {
                let f = i as f32 / 11.0;
                let ust = if f < 0.5 { (p(1.0, -1.0).0 + (dirsek.0 - p(1.0, -1.0).0) * f * 2.0, y + (dirsek.1 - y) * f * 2.0) } else { (dirsek.0 + (uc.0 - dirsek.0) * (f * 2.0 - 1.0), dirsek.1 + (uc.1 - dirsek.1) * (f * 2.0 - 1.0)) };
                uzuv(t, ust, p(-6.0 - f * 9.0, 1.0 + kalk * f * 0.55), 1.6, &R);
            }
        }
    }
}

impl Sahne for Sovalye {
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
        (y.x(156.0), y.y(122.0), (155.0 * y.s) as i32, (185.0 * y.s) as i32)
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
            [([0.74, 0.74, 0.84], S), ([1.3, 1.05, 1.05], [22.0, 5.0, 8.0])],
            [([0.74, 0.76, 0.86], S), ([1.0, 1.0, 1.0], S)],
            [([1.18, 1.16, 1.12], [5.0, 6.0, 7.0]), ([2.0, 1.35, 1.1], [104.0, 60.0, 48.0])],
        );
        h.bas(t, adim, ic, dis);
        let (e, k) = (h.yer, n.kare);
        h.nefes(t, (k as f32 * 0.105).sin() > 0.15);

        // Kemerin ardı: ay, yıldızlar, ejderha
        let once = t.clone();
        for i in 0..14 {
            let (x, y) = (e.x(446.0 + rast(i, 61) * 112.0), e.y(34.0 + rast(i, 62) * 90.0));
            let g = (k as f32 * 0.09 + i as f32 * 2.1).sin() * 0.5 + 0.5;
            t.harman(x, y, 0xb8f4ff, g * 0.7 * (1.0 - n.gun));
        }
        let my = 112.0 - (n.gece * 2.6).min(1.0) * 42.0;
        let (mx, my) = (e.x(480.0 + n.gece * 54.0), e.y(my));
        let r = (13.0 * e.s).round() as i32;
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r + 1 && n.gun < 0.6 {
                    let golge = (x - r / 3).pow(2) + (y + r / 4).pow(2) > r * r + r / 2;
                    t.harman(mx + x, my + y, if golge || matches!((x, y), (-3, 1) | (-2, 1) | (2, 3) | (1, -4) | (2, -4)) { 0xcfc9b4 } else { 0xf6efd8 }, 1.0 - n.gun);
                }
            }
        }
        let z = (k + EJDER * 3 / 4) % EJDER;
        if z < 9 * KARE {
            let f = z as f32 / (9 * KARE) as f32;
            let (x, y) = (420.0 + f * 170.0, 92.0 - (f * 3.0).sin() * 22.0);
            Self::ejderha(t, e.x(x) as f32, e.y(y) as f32, (0.95 + f * 0.7) * e.s / 0.75, k);
        }
        // Yıkıntılar gökten koyudur: çizilenler onların arkasında kalır
        for (i, p) in once.px.iter().enumerate() {
            let c = h.renk[i];
            if h.kat[i] != DIS || c[2] < 50.0 {
                t.px[i] = *p;
            }
        }
        if n.gun > 0.05 {
            // Sabah ışığı kemerden içeri düşer
            for y in e.y(120.0)..t.y {
                let v = (y as f32 - e.oy) / e.s;
                let (sol, sag) = (446.0 - (v - 120.0) * 1.25, 556.0 - (v - 120.0) * 0.72);
                for x in e.x(sol)..e.x(sag) {
                    if h.kati(x, y) != DIS && n.gun * 0.5 > bayer(x, y) * 0.9 {
                        t.harman(x, y, 0xffd9a0, 0.16);
                    }
                }
            }
        }

        // Rünler: her on dakikada bir taş; on ikisi dolunca renk değişir
        let on = d.on_dakika as usize;
        for (i, (x, y)) in RUN.iter().enumerate() {
            let kat = (on + 11 - i) / 12;
            let nabiz = 0.72 + 0.28 * (k as f32 * 0.07 + i as f32 * 0.8).sin();
            let r = [0x17150f, 0xfbbd4a, 0x5fd8f0, 0x9a7cff][kat.min(3)];
            let (x, y) = (e.x(*x) - 2, e.y(*y) - 3);
            for (j, s) in BICIM[i % 6].iter().enumerate() {
                for b in 0..5 {
                    if s >> (4 - b) & 1 == 1 {
                        t.harman(x + b, y + j as i32, r, if kat == 0 { 0.5 } else { nabiz });
                    }
                }
            }
            if kat > 0 {
                pirilti(t, x + 2, y + 3, 15.0 * e.s, nabiz * 0.9, [(r >> 16 & 255) as f32 / 170.0, (r >> 8 & 255) as f32 / 170.0, (r & 255) as f32 / 170.0]);
            }
        }

        // Ateş ve duvardaki oynak ışığı
        let titre = gurultu(k as f32 * 0.32, 4.0) * 0.7 + gurultu(k as f32 * 0.11, 9.0) * 0.3;
        let (fx, fy) = (e.x(394.0), e.y(274.0));
        pirilti(t, fx, fy - (30.0 * e.s) as i32, 330.0 * e.s, n.guc * (0.55 + 0.5 * titre), [1.0, 0.62, 0.26]);
        alev(t, fx, fy, 15.0 * e.s, 74.0 * e.s, k, 0.12 + n.guc * 0.85);
        kivilcim(t, fx, fy - (40.0 * e.s) as i32, 3 + (n.guc * 8.0) as i32, 150.0 * e.s, k);

        // Boş zırhın gözleri
        let kendi = k % (47 * KARE) < 2 * KARE && n.hal == Hal::Bekliyor;
        if n.dokunuldu() || kendi {
            for x in [208.0, 217.0] {
                let (x, y) = (e.x(x), e.y(157.5));
                t.kutu(x, y, 2, 1, 0xb8f4ff);
                t.harman(x - 1, y, 0x5fd8f0, 0.7);
                t.harman(x + 2, y, 0x5fd8f0, 0.7);
            }
            pirilti(t, e.x(213.0), e.y(158.0), 20.0 * e.s, 1.0, [0.2, 0.9, 1.2]);
        }
        // Ateşböcekleri otların üstünde
        for i in 0..7 {
            let z = k as f32 * 0.02 + i as f32 * 9.0;
            let (x, y) = (e.x([60.0, 100.0, 540.0, 600.0, 330.0, 480.0, 30.0][i as usize] + z.sin() * 16.0), e.y(262.0 + (z * 1.7).cos() * 18.0));
            if (z * 5.0).sin() > 0.35 && n.gun < 0.5 {
                t.nokta(x, y, 0xfff3bd);
                t.harman(x + 1, y, 0xfbbd4a, 0.4);
                t.harman(x, y + 1, 0xfbbd4a, 0.4);
            }
        }
        PALET.uygula(t);
    }
}
