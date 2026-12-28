//! Yağmurlu gelecek şehri: viyadükten geçen tren, köprüde durup giden teslimat aracı.
//! Her on dakika ortadaki kulede bir pencere yakar.
use super::palettes;
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use std::{cell::RefCell, sync::LazyLock};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city.png")));
static TREN: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city_train.png")));
static ARAC: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city_van.png")));
static PALET: LazyLock<Palet> = LazyLock::new(|| Palet::yeni(palettes::CITY));

/// Aracın bir seferi: bekler, sağa gider, görünmez, soldan geri gelir.
const TUR: u64 = 60 * KARE;
const KALKIS: u64 = 8 * KARE;

/// Aracın durak yerinden uzaklığı (tablo pikseli); `None` ise görünürde araç yok.
fn arac(sefer: u64) -> Option<f32> {
    let s = sefer as f32 / KARE as f32;
    match s {
        ..8.0 => Some(0.0),
        ..15.0 => Some(290.0 * ((s - 8.0) / 7.0).powi(2)),
        ..30.0 => None,
        ..39.0 => Some(-235.0 * (1.0 - (s - 30.0) / 9.0).powi(2)),
        _ => Some(0.0),
    }
}

/// Parçayı `(dx, dy)` kaydırarak basar; `izin` önde duran şeylerin arkasında bırakır.
fn parca(t: &mut Tuval, p: &Hazir, (dx, dy): (i32, i32), isik: (N3, N3), izin: impl Fn(i32, i32) -> bool) {
    for y in 0..t.y {
        for x in 0..t.g {
            if p.kati(x - dx, y - dy) > 127 && izin(x, y) {
                let c = p.renk[((y - dy) * p.g + x - dx) as usize];
                t.nokta(x, y, renk_yap(std::array::from_fn(|i| c[i] * isik.0[i] + isik.1[i])));
            }
        }
    }
}

pub struct Neon {
    n: Nabiz,
    sefer: u64,
    h: RefCell<Option<(Hazir, Hazir, Hazir)>>,
}

impl Neon {
    pub fn yeni() -> Self {
        Neon { n: Nabiz::yeni(), sefer: 0, h: Default::default() }
    }
}

impl Sahne for Neon {
    fn kare_kur(&mut self, k: u64) {
        self.n.kare = k;
        if self.n.hal == Hal::Calisiyor {
            self.sefer = k % TUR;
        }
    }
    fn yerles(&mut self, d: &Durum) {
        self.n.yerles(d);
        self.sefer = 0;
    }
    fn ilerle(&mut self, d: &Durum) {
        self.n.ilerle(d);
        // Çalışırken seferler sürer; beklerken ve molada araç dönüp köprüde kalır
        let durakta = self.sefer < KALKIS || self.sefer >= 39 * KARE;
        if d.hal == Hal::Calisiyor || !durakta {
            self.sefer = (self.sefer + 1) % TUR;
        }
    }
    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32) {
        let e = Yer::yeni(t.g, t.y);
        (e.x(228.0), e.y(236.0), (84.0 * e.s) as i32, (42.0 * e.s) as i32)
    }
    /// Araca dokununca yola çıkar.
    fn dokun(&mut self) {
        self.n.dokunus = self.n.kare + 2 * KARE;
        if self.sefer < KALKIS || self.sefer >= 39 * KARE {
            self.sefer = KALKIS;
        }
    }

    fn ciz(&self, t: &mut Tuval, d: &Durum) {
        let n = &self.n;
        let mut h = self.h.borrow_mut();
        if h.as_ref().is_none_or(|h| (h.0.g, h.0.y) != (t.g, t.y)) {
            *h = Some((Hazir::kur(&TABLO, t.g, t.y, (0, 0)), Hazir::kur(&TREN, t.g, t.y, (0, 0)), Hazir::kur(&ARAC, t.g, t.y, (0, 0))));
        }
        let (h, tren, van) = h.as_mut().unwrap();
        const S: N3 = [0.0; 3];
        let (adim, [ic, dis]) = n.isik(
            [([1.05, 1.0, 1.0], S), ([1.05, 1.0, 1.0], S)],
            [([0.94, 0.95, 1.0], S), ([0.94, 0.95, 1.0], S)],
            [([1.25, 1.2, 1.18], [6.0, 6.0, 8.0]), ([1.35, 1.2, 1.15], [34.0, 28.0, 32.0])],
        );
        h.bas(t, adim, ic, dis);
        let (e, k) = (h.yer, n.kare);
        let gece = 1.0 - n.gun;
        let tx = |x: i32| (x as f32 - e.ox) / e.s;

        // Uzak hava trafiği
        let once = t.clone();
        for i in 0..9 {
            let yon = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = (rast(i, 931) * 700.0 + yon * (0.35 + rast(i, 930) * 0.6) * k as f32).rem_euclid(700.0) - 30.0;
            let (x, y) = (e.x(x), e.y(48.0 + rast(i, 932) * 62.0));
            t.kutu(x, y, 3, 1, 0x07090e);
            t.nokta(if yon > 0.0 { x + 3 } else { x - 1 }, y, 0xfff0c8);
            t.harman(if yon > 0.0 { x - 1 } else { x + 3 }, y, 0xff5a4a, 0.8);
        }
        h.maskele(t, &once, |k| k == DIS);

        // Tren otuz saniyede bir viyadükten geçer; kuleden çıkıp soldaki binanın ardında kaybolur
        let faz = ((k + 9 * KARE) % (30 * KARE)) as f32 / KARE as f32;
        if faz < 15.0 {
            let kay = 190.0 - faz * 32.0;
            let once = t.clone();
            parca(t, tren, ((kay * e.s).round() as i32, (kay * 0.12 * e.s).round() as i32), ic, |x, _| tx(x) < 345.0);
            h.maskele(t, &once, |k| k != BOSLUK);
        }
        // Sağdaki uzak hatta kayan ışıklar
        for i in 0..6 {
            let m = (k as f32 * 0.006 + i as f32 * 0.035).fract();
            if i < 5 && m < 0.9 {
                t.nokta(e.x(498.0 + m * 72.0), e.y(195.0 - (m * 1.9).min(1.0) * 14.0), 0xffd27a);
            }
        }

        // Tabelalar: hafifçe nefes alır, ara sıra tekler
        for (i, (x, y, g, b, renk)) in [(89.0, 111.0, 19.0, 45.0, [1.4, 0.5, 0.35]), (87.0, 165.0, 22.0, 40.0, [0.3, 1.2, 1.1]), (6.0, 224.0, 68.0, 17.0, [0.4, 1.1, 1.0])].into_iter().enumerate() {
            let z = k + i as u64 * 71;
            let tek = z % 157 < 8 && z % 3 != 0;
            let p = 0.7 + 0.3 * gurultu(z as f32 * 0.08, i as f32 * 4.0);
            if tek {
                for yy in e.y(y)..e.y(y + b) {
                    for xx in e.x(x)..e.x(x + g) {
                        t.harman(xx, yy, 0x0b0d14, 0.55);
                    }
                }
            } else {
                pirilti(t, e.x(x + g / 2.0), e.y(y + b / 2.0), b.max(g) * 0.95 * e.s, p * (0.3 + 0.4 * n.guc) * (0.4 + 0.6 * gece), renk);
            }
        }
        // Çardak fenerleri
        for (i, x) in [334.0, 348.0, 367.0, 432.0, 444.0, 462.0, 476.0].into_iter().enumerate() {
            let p = 0.55 + 0.45 * gurultu(k as f32 * 0.11, i as f32 * 6.0);
            let renk = if i % 3 == 0 { [1.4, 0.7, 0.3] } else { [0.3, 1.3, 1.0] };
            pirilti(t, e.x(x), e.y(243.0), 15.0 * e.s, p * (0.6 + 0.5 * n.guc), renk);
        }
        // Otomatlar
        pirilti(t, e.x(612.0), e.y(266.0), 52.0 * e.s, (0.25 + 0.3 * n.guc) * gece + if k % 233 < 4 { -0.25 } else { 0.0 }, [0.5, 1.0, 1.0]);
        // Kule tepelerindeki uyarı ışıkları
        for (x, y, f) in [(102.0, 18.0, 0), (215.0, 29.0, 7), (359.0, 11.0, 13), (472.0, 25.0, 19)] {
            if (k + f) % 26 < 7 {
                t.kutu(e.x(x), e.y(y), 2, 2, 0xff5a4a);
                pirilti(t, e.x(x), e.y(y), 9.0 * e.s, 1.2, [1.5, 0.3, 0.3]);
            }
        }
        // Çalışma kulesi
        for i in 0..d.on_dakika.min(60) as i32 {
            let no = (i * 23) % 60;
            let (x, y) = (e.x(340.0 + (no % 6) as f32 * 8.0), e.y(52.0 + (no / 6) as f32 * 9.0));
            let b = (3.0 * e.s).round().max(2.0) as i32;
            t.kutu(x, y, b, b, 0xffd27a);
            t.harman(x - 1, y, 0xffa85a, 0.5);
            t.harman(x + b, y, 0xffa85a, 0.5);
        }

        // Teslimat aracı ve farı
        if let Some(kay) = arac(self.sefer) {
            let once = t.clone();
            parca(t, van, ((kay * e.s).round() as i32, 0), ic, |x, _| (84.0..508.0).contains(&tx(x)));
            // Soldaki direk öndedir
            for y in e.y(222.0)..e.y(278.0) {
                for x in e.x(120.0)..e.x(158.0) {
                    if h.kati(x, y) == BOSLUK {
                        t.nokta(x, y, once.al(x, y));
                    }
                }
            }
            for i in 0..(46.0 * e.s) as i32 {
                let x = e.x(307.0 + kay) + i;
                if (84.0..508.0).contains(&tx(x)) {
                    let m = i as f32 / (46.0 * e.s);
                    for y in e.y(264.0 - m * 6.0)..=e.y(269.0 + m * 7.0) {
                        t.harman(x, y, 0xffd27a, 0.22 * (1.0 - m) * gece);
                    }
                }
            }
            if (84.0..508.0).contains(&(231.0 + kay)) {
                pirilti(t, e.x(231.0 + kay), e.y(262.0), 11.0 * e.s, 0.9 * gece, [1.6, 0.3, 0.25]);
            }
        }

        // Çardaktakiler ağır ağır kıpırdar, dükkânın önünden buhar yükselir
        h.nefes(t, (k as f32 * 0.07).sin() > 0.55);
        buhar(t, e.x(70.0), e.y(300.0), (30.0 * e.s) as i32, k, 0xb8c4d0, 0.45);
        buhar(t, e.x(196.0), e.y(326.0), (24.0 * e.s) as i32, k + 37, 0xb8c4d0, 0.35);

        // Yağmur ve köprüdeki sıçramalar
        if gece > 0.02 {
            yagmur(t, (0, 0, t.g, t.y), k, (t.g as f32 * 0.4 * gece) as i32, 0xb8c4d0, 0.34);
            for i in 0..26 {
                let z = k / 3 + i as u64 * 5;
                if z % 4 == 0 {
                    let (x, y) = (e.x(85.0 + rast(i, (z / 4 % 97) as i32) * 420.0), e.y(276.0));
                    t.harman(x - 1, y, 0xb8c4d0, 0.6 * gece);
                    t.harman(x + 1, y, 0xb8c4d0, 0.6 * gece);
                    t.harman(x, y - 1, 0xb8c4d0, 0.4 * gece);
                }
            }
        }
        PALET.uygula(t);
    }
}
