//! Karlı, eski bir gar. Kimse yok; bankın yanında unutulmuş bir bavul var.
//! Tren gerçek perspektifle uzaktan gelir, durur, bakanın yanından geçip gider.
//! Her on dakika peronun kenarında bir gaz feneri yakar.
use super::palettes;
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use chrono::Timelike;
use std::{cell::RefCell, f32::consts::TAU, sync::LazyLock};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/station.png")));
static VAGON: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/train.png")));
static PALET: LazyLock<Palet> = LazyLock::new(|| Palet::yeni(palettes::STATION));

/// Rayların birleştiği nokta (tablo).
const KACIS: (f32, f32) = (255.0, 185.0);
// Derinlik = 1 / (x - kaçış). Vagonun uzak ucu, yakın ucu ve kapıdan kapıya desen aralığı.
const UZAK: f32 = 1.0 / 112.0;
const YAKIN: f32 = -0.010;
/// Ön yüzün eni, yan yüzün bakana uzaklığına oranla.
const GENIS: f32 = 0.85;
const DESEN: f32 = 1.0 / 117.0 - 1.0 / 312.0;
/// Bir sefer: gelir, durur, gider, ray boş kalır.
const TUR: u64 = 80 * KARE;

pub struct Tren {
    n: Nabiz,
    /// Seferin kaçıncı karesi.
    sefer: u64,
    h: RefCell<Option<(Hazir, Hazir)>>,
}

/// Trenin duruş yerinden derinlik farkı; `None` ise görünürde tren yok.
fn konum(sefer: u64) -> Option<f32> {
    let s = sefer as f32 / KARE as f32;
    match s {
        // Uzaktan yavaşlayarak gelir
        ..9.0 => Some(0.055 * (1.0 - s / 9.0).powi(3)),
        ..27.0 => Some(0.0),
        // Kalkar, hızlanır, yanımızdan geçer
        ..35.0 => Some(-0.0105 * ((s - 27.0) / 8.0).powi(2)),
        _ => None,
    }
}

impl Tren {
    pub fn yeni() -> Self {
        Tren { n: Nabiz::yeni(), sefer: 12 * KARE, h: Default::default() }
    }

    fn tren_ciz(&self, t: &mut Tuval, v: &Hazir, d: f32, isik: (N3, N3)) {
        let e = v.yer;
        let k = (KACIS.0 * e.s + e.ox, KACIS.1 * e.s + e.oy);
        let bas = (k.0 + e.s / (UZAK + d)).floor() as i32;
        for x in bas.max(k.0 as i32 + 2)..t.g {
            let dx = (x as f32 + 0.5 - k.0) / e.s;
            let z = 1.0 / dx - d;
            if !(YAKIN..=UZAK).contains(&z) {
                continue;
            }
            // Resimde olmayan yakın kısım, kapı aralığıyla yinelenir
            let mut zz = z;
            while zz < 1.0 / 384.0 {
                zz += DESEN;
            }
            let kx = 1.0 / zz;
            let oran = kx / dx;
            let ix = (k.0 + kx * e.s).floor() as i32;
            for y in 0..t.y {
                let iy = (k.1 + (y as f32 + 0.5 - k.1) * oran).floor() as i32;
                if v.kati(ix.min(t.g - 1), iy) > 127 {
                    let c = v.renk[(iy * v.g + ix.min(t.g - 1)) as usize];
                    t.nokta(x, y, renk_yap(std::array::from_fn(|i| c[i] * isik.0[i] + isik.1[i])));
                }
            }
        }
        // Far
        if d > 0.0008 {
            let z = YAKIN + d;
            if z > 0.0 {
                let ox = 1.0 / z;
                Self::on_yuz(t, k, ox * e.s, isik);
                // İki far, rayların üstünde parlar
                for u in [0.16, 0.84] {
                let (x, y) = ((k.0 + ox * (1.0 + u * GENIS) * e.s) as i32, (k.1 + ox * 0.17 * e.s) as i32);
                let r = (ox * 0.045 * e.s).clamp(1.0, 7.0) as i32;
                pirilti(t, x, y, (r * 9) as f32, 0.9, [1.3, 1.0, 0.6]);
                for j in -r..=r {
                    for i in -r..=r {
                        if i * i + j * j <= r * r {
                            t.nokta(x + i, y + j, if i * i + j * j < r * r / 2 + 1 { 0xf4f7f8 } else { 0xffe9b0 });
                        }
                    }
                }
                }
            }
        }
    }

    /// Gelen trenin önü. `b`: yan yüzün o derinlikteki yatay uzaklığı (piksel).
    fn on_yuz(t: &mut Tuval, k: (f32, f32), b: f32, isik: (N3, N3)) {
        let (x0, x1) = (k.0 + b, k.0 + b * (1.0 + GENIS));
        let (y0, y1) = (k.1 - b * 0.34, k.1 + b * 0.37);
        for y in y0 as i32..=y1 as i32 {
            for x in x0 as i32..=(x1 as i32).min(t.g - 1) {
                let (u, v) = ((x as f32 + 0.5 - x0) / (x1 - x0), (y as f32 + 0.5 - y0) / (y1 - y0));
                let m = (u - 0.5).abs() * 2.0;
                // Çatı kavisli
                if v < m * m * 0.10 {
                    continue;
                }
                let cam = (0.24..0.46).contains(&v) && (0.10..0.92).contains(&m) && !(0.30..0.36).contains(&m);
                let kapi = m < 0.30 && (0.22..0.90).contains(&v);
                let c: N3 = match v {
                    _ if v < 0.07 + m * m * 0.10 => [150.0, 172.0, 188.0],
                    _ if v > 0.93 => [22.0, 24.0, 34.0],
                    _ if cam => if v + u * 0.2 < 0.38 { [243.0, 217.0, 160.0] } else { [214.0, 170.0, 110.0] },
                    _ if kapi && !(0.03..0.27).contains(&m) => [70.0, 36.0, 40.0],
                    _ if (0.09..0.16).contains(&v) && m < 0.42 => [255.0, 233.0, 176.0],
                    _ if v < 0.20 => [173.0, 74.0, 68.0],
                    _ if v < 0.54 => [199.0, 169.0, 135.0],
                    _ => [173.0, 74.0, 68.0],
                };
                let golge = if m > 0.94 { 0.6 } else { 0.92 };
                t.nokta(x, y, renk_yap(std::array::from_fn(|i| (c[i] * isik.0[i] + isik.1[i]) * golge)));
            }
        }
    }

    /// Çatıdan sarkan iki yüzlü gar saati; gerçek saati gösterir.
    fn saat(t: &mut Tuval, e: Yer) {
        let (cx, cy) = (e.x(291.0), e.y(126.0));
        let r = (15.0 * e.s).round().max(8.0) as i32;
        t.kutu(cx, e.y(88.0), 1, cy - r - e.y(88.0), 0x2a1a18);
        t.kutu(cx - 3, cy - r - 2, 7, 2, 0x2a1a18);
        for y in -r..=r {
            for x in -r..=r {
                let m = x * x + y * y;
                if m <= r * r + 1 {
                    t.nokta(cx + x, cy + y, if m > (r - 2) * (r - 2) { if x + y < 0 { 0xc7a987 } else { 0x2a1a18 } } else { 0xf3d9a0 });
                }
            }
        }
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let m = (r - 3) as f32;
            t.nokta(cx + (a.sin() * m).round() as i32, cy - (a.cos() * m).round() as i32, 0x83383c);
        }
        let s = chrono::Local::now();
        let dk = s.minute() as f32 / 60.0;
        for (a, boy) in [((s.hour() % 12) as f32 / 12.0 + dk / 12.0, r as f32 * 0.42), (dk, r as f32 * 0.68)] {
            for i in 0..=(boy * 2.0) as i32 {
                let m = i as f32 / 2.0;
                t.nokta(cx + ((a * TAU).sin() * m).round() as i32, cy - ((a * TAU).cos() * m).round() as i32, 0x2a1a18);
            }
        }
    }
}

impl Sahne for Tren {
    fn kare_kur(&mut self, k: u64) {
        self.n.kare = k;
        if self.n.hal == Hal::Calisiyor {
            self.sefer = k % TUR;
        }
    }
    fn yerles(&mut self, d: &Durum) {
        self.n.yerles(d);
        self.sefer = 12 * KARE;
    }
    fn ilerle(&mut self, d: &Durum) {
        self.n.ilerle(d);
        // Beklerken ve molada tren peronda kalır; mola başladığında yoldaysa seferini tamamlayıp gelir
        if d.hal == Hal::Calisiyor || !(9 * KARE..=20 * KARE).contains(&self.sefer) {
            self.sefer += 1;
            let bos = konum(self.sefer).is_none();
            if self.sefer >= TUR || (bos && d.hal != Hal::Calisiyor) {
                self.sefer = 0;
            }
        }
    }
    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32) {
        let y = Yer::yeni(t.g, t.y);
        (y.x(268.0), y.y(88.0), (46.0 * y.s) as i32, (62.0 * y.s) as i32)
    }
    /// Saate dokununca sıradaki tren çağrılır.
    fn dokun(&mut self) {
        self.n.dokunus = self.n.kare + 2 * KARE;
        if konum(self.sefer).is_none() {
            self.sefer = 0;
        }
    }

    fn ciz(&self, t: &mut Tuval, d: &Durum) {
        let n = &self.n;
        let mut h = self.h.borrow_mut();
        if h.as_ref().is_none_or(|h| (h.0.g, h.0.y) != (t.g, t.y)) {
            *h = Some((Hazir::kur(&TABLO, t.g, t.y, (0, 0)), Hazir::kur(&VAGON, t.g, t.y, (360, 60))));
        }
        let (h, v) = h.as_mut().unwrap();
        const S: N3 = [0.0; 3];
        let (adim, [ic, dis]) = n.isik(
            [([1.1, 0.98, 0.98], S), ([1.25, 1.05, 1.05], [16.0, 4.0, 6.0])],
            [([0.94, 0.95, 1.0], S), ([0.92, 0.95, 1.0], S)],
            [([1.35, 1.25, 1.12], [8.0; 3]), ([1.5, 1.2, 1.1], [88.0, 56.0, 52.0])],
        );
        h.bas(t, adim, ic, dis);
        let (e, k) = (h.yer, n.kare);

        if let Some(x) = konum(self.sefer) {
            self.tren_ciz(t, v, x, ic);
            // Camların peron karına düşen ışığı
            if x.abs() < 0.004 {
                let g = 1.0 - x.abs() / 0.004;
                for i in 0..5 {
                    let u = 150.0 + i as f32 * 58.0;
                    pirilti(t, e.x(KACIS.0 + u - 24.0), e.y(KACIS.1 + u * 0.47), (24.0 + u * 0.12) * e.s, 0.55 * g * (1.0 - n.gun * 0.7), [0.9, 0.65, 0.3]);
                }
            }
            // Dururken alttan buhar bırakır
            if (8 * KARE..13 * KARE).contains(&self.sefer) || self.sefer > 26 * KARE {
                for i in 0..5 {
                    let u = 160.0 + i as f32 * 50.0;
                    buhar(t, e.x(KACIS.0 + u), e.y(KACIS.1 + u * 0.38), (26.0 * e.s) as i32, k + i * 17, 0xf4f7f8, 0.6);
                }
            }
        }
        Self::saat(t, e);

        // Lamba: ara sıra göz kırpar, çevresinde pervane
        let sonuk = k % 211 < 3 || (6..8).contains(&(k % 211));
        let (lx, ly) = (e.x(363.0), e.y(71.0));
        pirilti(t, lx, ly, 150.0 * e.s, if sonuk { -0.35 } else { (0.25 + 0.55 * n.guc) * (1.0 - n.gun * 0.7) }, [1.1, 0.72, 0.36]);
        pirilti(t, e.x(330.0), e.y(272.0), 130.0 * e.s, if sonuk { -0.2 } else { 0.18 + 0.4 * n.guc * (1.0 - n.gun) }, [0.9, 0.6, 0.32]);
        for i in 0..2 {
            let z = k as f32 * (0.23 + i as f32 * 0.07) + i as f32 * 3.0;
            t.nokta(lx + (z.sin() * 9.0) as i32, ly + 3 + ((z * 1.7).cos() * 4.0) as i32, 0xf3d9a0);
        }

        // Peron kenarındaki gaz fenerleri: aralıkları uzaklaştıkça daralır
        for i in (0..24).rev() {
            // Yakından başlar, her yeni fener biraz daha ötede yanar
            let u = 1.0 / (1.0 / 235.0 + i as f32 * 0.00085);
            if i >= d.on_dakika.min(24) as i32 {
                continue;
            }
            let (x, y) = (e.x(KACIS.0 + u), e.y(KACIS.1 + u * 0.49));
            let b = (u / 235.0 * 9.0 * e.s / 0.75).round().max(3.0) as i32;
            let p = 0.8 + 0.2 * gurultu(k as f32 * 0.2, i as f32 * 5.0);
            pirilti(t, x, y - b / 2, b as f32 * 3.0, p * 0.75 * (u / 170.0).min(1.0), [1.0, 0.65, 0.3]);
            let g = (b / 2).max(2);
            t.kutu(x - g / 2, y - b, g, b, 0x2a1a18);
            t.kutu(x - g / 2 + (g > 3) as i32, y - b + (b / 3).max(1), (g - 2 * (g > 3) as i32).max(1), (b / 2).max(1), 0xffb95a);
            t.nokta(x, y - b / 2, 0xffe9b0);
        }

        // Hemzemin geçidin kırmızı ışığı tren yoldayken yanıp söner
        if self.sefer < 9 * KARE && k / 5 % 2 == 0 {
            t.kutu(e.x(106.0), e.y(168.0), 2, 2, 0xe04a38);
            pirilti(t, e.x(106.0), e.y(168.0), 16.0 * e.s, 1.0, [1.6, 0.3, 0.3]);
        }

        // Kar çatının altına girmez, ama rüzgâr birkaç taneyi perona savurur
        let once = t.clone();
        kar(t, k, 0.0, -0.35, (t.g * t.y) / 620, t.y);
        let onde = |x: i32, y: i32| y > e.y(210.0) && rast(x / 3, y / 40) > 0.55;
        for (i, p) in once.px.iter().enumerate() {
            if h.kat[i] != DIS && !onde(i as i32 % t.g, i as i32 / t.g) {
                t.px[i] = *p;
            }
        }
        PALET.uygula(t);
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tren_calisirken_gider_molada_doner_ve_bekler() {
        let mut t = Tren::yeni();
        let d = |hal| Durum { gece: 0.5, fener: hal == Hal::Calisiyor, hal, on_dakika: 3 };
        t.yerles(&d(Hal::Bekliyor));
        for _ in 0..40 * KARE {
            t.ilerle(&d(Hal::Bekliyor));
        }
        assert_eq!(konum(t.sefer), Some(0.0));
        for _ in 0..30 * KARE {
            t.ilerle(&d(Hal::Calisiyor));
        }
        assert_eq!(konum(t.sefer), None);
        for _ in 0..90 * KARE {
            t.ilerle(&d(Hal::Molada));
        }
        assert_eq!(konum(t.sefer), Some(0.0));
    }
}
