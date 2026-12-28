//! Yağmurlu gelecek şehri: viyadükten geçen tren, köprüde durup giden teslimat aracı.
//! Öteki sahnelerden ayrı olarak pencerenin kendi çözünürlüğünde çizilir (`ince`); tuvale küçüğü gider.
//! Her on dakika ortadaki kulede bir pencere altın rengine döner.
use crate::cizim::*;
use crate::tablo::*;
use crate::tuval::*;
use std::{
    cell::{Ref, RefCell},
    sync::LazyLock,
};

static TABLO: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city.png")));
static TREN: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city_train.png")));
static ARAC: LazyLock<Tablo> = LazyLock::new(|| Tablo::coz(include_bytes!("../../assets/city_van.png")));

/// Kaynak resimde bir birime (640x360) düşen piksel.
const B: f32 = 2.1;
const ON: u8 = 240;
/// Aracın bir seferi: bekler, sağa gider, görünmez, soldan geri gelir.
const TUR: u64 = 60 * KARE;
const KALKIS: u64 = 8 * KARE;
const VARIS: u64 = 39 * KARE;
/// Trenler arası.
const TREN_TUR: u64 = 26 * KARE;

/// Aracın durak yerinden uzaklığı; `None` ise görünürde araç yok.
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

/// Pencere boyuna getirilmiş parça.
struct Parca {
    x: i32,
    y: i32,
    g: i32,
    b: i32,
    px: Vec<Renk>,
    kat: Vec<u8>,
}

impl Parca {
    /// `kay`: parçanın büyük resimdeki köşesi. Alan ortalaması alınır: pikseller keskin, kenarları düzgün kalır.
    fn kur(k: &Tablo, kay: (f32, f32), e: Yer, sinir: Option<(i32, i32)>) -> Self {
        let o = e.s / B;
        let (x0, y0) = (e.ox + kay.0 * o, e.oy + kay.1 * o);
        let (x, y, g, b) = match sinir {
            Some((g, b)) => (0, 0, g, b),
            None => (x0.floor() as i32, y0.floor() as i32, (k.g as f32 * o).ceil() as i32 + 1, (k.y as f32 * o).ceil() as i32 + 1),
        };
        // Her hedef pikselin kaynakta kapladığı aralık ve ağırlıkları
        let eksen = |n: i32, bas: i32, sifir: f32| -> Vec<Vec<(i32, f32)>> {
            (0..n)
                .map(|i| {
                    let (a, z) = (((bas + i) as f32 - sifir) / o, ((bas + i + 1) as f32 - sifir) / o);
                    (a.floor() as i32..z.ceil() as i32).map(|c| (c, z.min(c as f32 + 1.0) - a.max(c as f32))).filter(|c| c.1 > 0.001).collect()
                })
                .collect()
        };
        let (ex, ey) = (eksen(g, x, x0), eksen(b, y, y0));
        let (mut px, mut kat) = (Vec::with_capacity((g * b) as usize), Vec::with_capacity((g * b) as usize));
        for wy in &ey {
            for wx in &ex {
                let (mut t, mut a, mut hep, mut en, mut sinif) = ([0.0f32; 3], 0.0, 0.0, 0.0, 0);
                for (cy, vy) in wy {
                    for (cx, vx) in wx {
                        let (p, w) = (k.al(*cx, *cy), vx * vy);
                        hep += w;
                        if w > en {
                            (en, sinif) = (w, p[3]);
                        }
                        if p[3] > 0 {
                            for c in 0..3 {
                                t[c] += p[c] as f32 * w;
                            }
                            a += w;
                        }
                    }
                }
                px.push(if a > 0.0 { renk_yap(t.map(|v| v / a + 0.5)) } else { 0 });
                kat.push(if sinir.is_some() { sinif } else { (a / hep * 255.0) as u8 });
            }
        }
        Parca { x, y, g, b, px, kat }
    }

    /// Kenarları yumuşatarak basar.
    fn bas(&self, t: &mut Tuval, (dx, dy): (i32, i32), izin: impl Fn(i32, i32) -> bool) {
        for j in 0..self.b {
            for i in 0..self.g {
                let p = (j * self.g + i) as usize;
                let (x, y) = (self.x + i + dx, self.y + j + dy);
                match self.kat[p] {
                    0 => {}
                    _ if !izin(x, y) => {}
                    255 => t.nokta(x, y, self.px[p]),
                    k => t.harman(x, y, self.px[p], k as f32 / 255.0),
                }
            }
        }
    }
}

struct Sahnelik {
    ana: Parca,
    tren: Parca,
    van: Parca,
    /// Sabaha göre ağartılmış taban ve oranı (32'de).
    taban: Vec<Renk>,
    gun: i32,
    /// Son çizilen tam çözünürlüklü kare.
    son: Tuval,
}

pub struct Neon {
    n: Nabiz,
    sefer: u64,
    olcek: i32,
    h: RefCell<Option<Sahnelik>>,
}

/// Dikdörtgeni kendi rengiyle parlatır ya da söndürür; etkisi `pay` boyunca dışarı doğru azalır.
fn carp(t: &mut Tuval, e: Yer, (x, y, g, b): (f32, f32, f32, f32), pay: f32, f: f32) {
    let (x0, y0, x1, y1) = (x * e.s + e.ox, y * e.s + e.oy, (x + g) * e.s + e.ox, (y + b) * e.s + e.oy);
    let r = pay * e.s;
    for j in ((y0 - r) as i32).max(0)..((y1 + r) as i32).min(t.y) {
        for i in ((x0 - r) as i32).max(0)..((x1 + r) as i32).min(t.g) {
            let (a, c) = (i as f32, j as f32);
            let (dx, dy) = ((x0 - a).max(a - x1).max(0.0), (y0 - c).max(c - y1).max(0.0));
            let m = 1.0 - (dx * dx + dy * dy).sqrt() / r.max(1.0);
            if m > 0.0 {
                t.nokta(i, j, isikla(t.al(i, j), [1.0 + (f - 1.0) * m * m; 3]));
            }
        }
    }
}

/// Yuvarlak, toplamalı ışık.
fn hale(t: &mut Tuval, cx: f32, cy: f32, r: f32, guc: f32, renk: N3) {
    for y in ((cy - r) as i32).max(0)..((cy + r) as i32 + 1).min(t.y) {
        for x in ((cx - r) as i32).max(0)..((cx + r) as i32 + 1).min(t.g) {
            let m = 1.0 - ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / r;
            if m > 0.0 {
                ekle(t, x, y, renk, m * m * guc);
            }
        }
    }
}

fn ekle(t: &mut Tuval, x: i32, y: i32, renk: N3, guc: f32) {
    let p = t.al(x, y);
    t.nokta(x, y, renk_yap(std::array::from_fn(|i| (p >> (16 - i * 8) & 255) as f32 + renk[i] * guc)));
}

/// Yanan pencereyi duvardan ve kızıl gökten ayırır.
fn yanik(p: Renk) -> bool {
    (p >> 16 & 255) > 150 && (p >> 16 & 255) > (p & 255) + 74
}

impl Neon {
    pub fn yeni() -> Self {
        Neon { n: Nabiz::yeni(), sefer: 0, olcek: 1, h: Default::default() }
    }

    fn durakta(&self) -> bool {
        self.sefer < KALKIS || self.sefer >= VARIS
    }

    fn yagmur(&self, t: &mut Tuval, e: Yer, u: i32, guc: f32) {
        let k = self.n.kare as f32;
        let (gen_, boy) = (t.g as f32 / e.s, t.y as f32 / e.s + 30.0);
        // Uzaktaki ince ve yavaş, yakındaki uzun ve hızlı
        for (kat, adet, hiz, uzun, saydam) in [(0, 330, 11.0, 5.0, 0.20), (1, 190, 17.0, 9.0, 0.34), (2, 60, 24.0, 15.0, 0.46)] {
            for i in 0..(adet as f32 * guc * gen_ / 640.0) as i32 {
                let r = |s: i32| rast(i, 400 + kat * 20 + s);
                let yol = r(1) * boy + k * hiz * (0.85 + r(2) * 0.3);
                // Her düşüşte başka yerden iner
                let tur = (yol / boy) as i32;
                let x = rast(i * 7 + kat, 900 + tur % 211) * gen_;
                let l = (uzun * (0.6 + r(3) * 0.8) * e.s) as i32;
                let (px, py) = ((x * e.s) as i32 / u * u, ((yol % boy - 25.0) * e.s) as i32 / u * u);
                for j in 0..l {
                    // Damlanın başı parlak, kuyruğu soluk
                    let a = saydam * (0.35 + 0.65 * j as f32 / l as f32);
                    for w in 0..if kat == 0 { (u + 1) / 2 } else { u } {
                        t.harman(px + w, py + j, 0xaab8c4, a);
                    }
                }
            }
        }
        // Yüzeylere çarpan damlalar: üç karelik küçük taç
        for i in 0..(70.0 * guc) as i32 {
            let z = self.n.kare + i as u64 * 7;
            let (tur, faz) = ((z / 9 % 509) as i32, (z % 9) as i32);
            if faz > 2 {
                continue;
            }
            let (x0, x1, y0, y1) = [(84.0, 508.0, 274.5, 277.5), (510.0, 640.0, 281.0, 285.0), (40.0, 175.0, 308.0, 316.0), (84.0, 508.0, 274.5, 277.5)][i as usize % 4];
            let (x, y) = (e.x(x0 + rast(i, 700 + tur) * (x1 - x0)) / u * u, e.y(y0 + rast(i, 1300 + tur) * (y1 - y0)) / u * u);
            let mut nok = |dx: i32, dy: i32, a: f32| {
                for j in 0..u * u {
                    t.harman(x + dx * u + j % u, y + dy * u + j / u, 0xc4d0d8, a);
                }
            };
            match faz {
                0 => nok(0, 0, 0.6),
                1 => [(-1, -1), (1, -1), (0, 0)].iter().for_each(|p| nok(p.0, p.1, 0.45)),
                _ => [(-2, -1), (2, -1)].iter().for_each(|p| nok(p.0, p.1, 0.25)),
            }
        }
    }

    fn buhar(&self, t: &mut Tuval, e: Yer, x: f32, y: f32, no: i32) {
        for i in 0..9 {
            let m = (self.n.kare as f32 / 58.0 + i as f32 / 9.0).fract();
            let r = (1.6 + m * 5.0) * e.s;
            let cx = (x + (m * 5.0 + i as f32 * 1.7 + no as f32).sin() * (1.0 + m * 4.0) + m * 7.0) * e.s + e.ox;
            let cy = (y - m * 34.0) * e.s + e.oy;
            let a = (m * 6.0).min(1.0) * (1.0 - m) * 0.15;
            for j in (cy - r) as i32..=(cy + r) as i32 {
                for q in (cx - r) as i32..=(cx + r) as i32 {
                    let d = ((q as f32 - cx).powi(2) + (j as f32 - cy).powi(2)) / (r * r);
                    if d < 1.0 {
                        t.harman(q, j, 0xb49a9c, a * (1.0 - d));
                    }
                }
            }
        }
    }

    fn boya(&self, h: &mut Sahnelik, d: &Durum) {
        let n = &self.n;
        let k = n.kare;
        let (g, b) = (h.son.g, h.son.y);
        let e = Yer::yeni(g, b);
        let u = (e.s * 2.0 / B).round().max(1.0) as i32;
        let gece = 1.0 - n.gun;

        // Taban: gece resmin kendisi, molada ağarır
        let gun = (n.gun * 32.0).round() as i32;
        if h.gun != gun {
            h.gun = gun;
            let w = gun as f32 / 32.0;
            let egri: [Vec<u32>; 3] = std::array::from_fn(|c| {
                let (m, a) = [(1.22, 30.0), (1.18, 22.0), (1.12, 24.0)][c];
                (0..256).map(|v| (v as f32 * (1.0 + (m - 1.0) * w) + a * w).min(255.0) as u32).collect()
            });
            h.taban = h.ana.px.iter().map(|p| egri[0][(p >> 16 & 255) as usize] << 16 | egri[1][(p >> 8 & 255) as usize] << 8 | egri[2][(p & 255) as usize]).collect();
        }
        let t = &mut h.son;
        t.px.copy_from_slice(&h.taban);
        let kat = |x: i32, y: i32| if x >= 0 && y >= 0 && x < g && y < b { h.ana.kat[(y * g + x) as usize] } else { 0 };
        let birim = |x: i32| (x as f32 - e.ox) / e.s;
        let asil = |x: i32, y: i32| if x >= 0 && y >= 0 && x < g && y < b { h.ana.px[(y * g + x) as usize] } else { 0 };

        // Kulelerde ışıklar ağır ağır yanıp söner; yalnızca zaten pencere olan pikseller değişir
        const KULE: [(f32, f32, f32, f32); 6] = [(90.0, 34.0, 36.0, 140.0), (146.0, 96.0, 26.0, 80.0), (261.0, 108.0, 42.0, 78.0), (408.0, 116.0, 38.0, 90.0), (456.0, 60.0, 40.0, 130.0), (520.0, 86.0, 42.0, 84.0)];
        for i in 0..150 {
            let (x, y, w, q) = KULE[i as usize % 6];
            let m = gurultu(k as f32 * 0.018 + i as f32, i as f32 * 13.0);
            let f = if m > 0.62 { 1.45 } else if m < 0.42 { 0.42 } else { continue };
            let (x, y) = (x + (rast(i, 61) * w / 6.0).floor() * 6.0, y + (rast(i, 62) * q / 5.0).floor() * 5.0);
            for yy in e.y(y)..e.y(y + 5.0) {
                for xx in e.x(x)..e.x(x + 6.0) {
                    let p = t.al(xx, yy);
                    if yanik(asil(xx, yy)) && kat(xx, yy) != ON {
                        t.nokta(xx, yy, isikla(p, [f; 3]));
                    }
                }
            }
        }
        // Çalışma kulesi: resimdeki pencereler tek tek altına döner
        for i in 0..d.on_dakika.min(60) as i32 {
            let no = (i * 23) % 60;
            let (x, y) = (336.0 + (no % 6) as f32 * 9.6, 45.0 + (no / 6) as f32 * 11.4);
            for yy in e.y(y)..e.y(y + 10.0) {
                for xx in e.x(x)..e.x(x + 8.4) {
                    let p = t.al(xx, yy);
                    let v = (p >> 16 & 255).max(p >> 8 & 255) as f32;
                    let o = asil(xx, yy);
                    // Kule yukarı doğru daralır
                    let (sol, sag) = if y < 80.0 { (351.0, 387.0) } else if y < 128.0 { (345.0, 392.0) } else { (340.0, 397.0) };
                    if (o >> 16 & 255).max(o >> 8 & 255) > 88 && (sol..sag).contains(&birim(xx)) && kat(xx, yy) != ON {
                        t.nokta(xx, yy, renk_yap([v * 1.75, v * 1.25, v * 0.55]));
                    }
                }
            }
        }
        // Sağdaki uzak hattın pencerelerinden bir ışık dalgası geçer
        let dalga = (k as f32 * 0.9).rem_euclid(150.0) + 470.0;
        for y in e.y(176.0)..e.y(199.0) {
            for x in e.x(494.0)..e.x(572.0) {
                let p = t.al(x, y);
                if (p >> 8 & 255) > 105 {
                    let m = (1.0 - (birim(x) - dalga).abs() / 16.0).max(0.0);
                    t.nokta(x, y, isikla(p, [0.75 + m * 0.9; 3]));
                }
            }
        }

        // Tren viyadükten sola iner, çardağın ve tabelaların arkasından geçer
        let faz = ((k + 6 * KARE) % TREN_TUR) as f32;
        let kay = 190.0 - faz * 3.0;
        if kay > -250.0 {
            h.tren.bas(t, ((kay * e.s).round() as i32, (kay * 0.121 * e.s).round() as i32), |x, y| kat(x, y) != ON && birim(x) < 400.0);
            // Farı önündeki rayı aydınlatır
            let (x, y) = (217.0 + kay, 191.0 + kay * 0.121);
            if (112.0..345.0).contains(&x) {
                hale(t, x * e.s + e.ox, y * e.s + e.oy, 11.0 * e.s, 0.5, [150.0, 110.0, 50.0]);
            }
        }

        // Tabelalar ve vitrinler
        for (i, r) in [(88.0, 111.0, 20.0, 46.0), (87.0, 165.0, 22.0, 40.0), (6.0, 224.0, 69.0, 17.0)].into_iter().enumerate() {
            let z = k + i as u64 * 97;
            let tek = matches!(z % (211 + i as u64 * 40), 0 | 1 | 4 | 7 | 8);
            let f = if tek { 0.45 } else { 1.0 + 0.16 * (z as f32 * 0.09).sin() * gece };
            carp(t, e, r, 16.0, f);
        }
        carp(t, e, (590.0, 234.0, 46.0, 32.0), 22.0, if k % 263 < 3 { 0.7 } else { 1.0 + 0.10 * (k as f32 * 0.05).sin() });
        carp(t, e, (614.0, 212.0, 26.0, 4.0), 12.0, if matches!(k % 149, 0 | 2 | 3) { 0.4 } else { 1.0 });
        for (i, r) in [(20.0, 186.0, 50.0, 26.0), (30.0, 266.0, 32.0, 26.0), (186.0, 347.0, 33.0, 13.0)].into_iter().enumerate() {
            carp(t, e, r, 6.0, 0.92 + 0.18 * gurultu(k as f32 * 0.07, i as f32 * 11.0));
        }
        // Çardağın içindeki ateş ışığı ve hafifçe sallanan fenerler
        carp(t, e, (382.0, 242.0, 62.0, 20.0), 14.0, 0.90 + 0.24 * gurultu(k as f32 * 0.16, 3.0));
        for (i, x) in [334.6, 348.6, 367.4, 432.0, 444.0, 462.4, 476.2].into_iter().enumerate() {
            let y = [241.0, 244.0, 244.0, 241.0, 244.0, 244.0, 240.0][i];
            carp(t, e, (x - 3.0, y - 5.0, 6.0, 10.0), 12.0, 0.88 + 0.34 * gurultu(k as f32 * 0.10, i as f32 * 6.0));
            let kay = (k as f32 * 0.075 + i as f32 * 0.9).sin() * 1.3 * e.s;
            let (x0, x1, y0, y1) = (e.x(x - 5.4), e.x(x + 5.4), e.y(y - 6.0), e.y(y + 9.0));
            for yy in y0..y1 {
                let s = (kay * ((yy - y0) as f32 / (y1 - y0) as f32).min(0.8)).round() as i32;
                let satir: Vec<Renk> = (x0..x1).map(|xx| t.al((xx - s).clamp(x0, x1 - 1), yy)).collect();
                for (j, p) in satir.into_iter().enumerate() {
                    t.nokta(x0 + j as i32, yy, p);
                }
            }
        }
        // Uyarı ışıkları
        for (x, y, f) in [(215.2, 29.4, 0), (359.0, 11.6, 9), (472.6, 24.0, 17), (101.0, 18.0, 23)] {
            let m = (((k + f) as f32 / 30.0).fract() * std::f32::consts::TAU).sin().max(0.0);
            hale(t, x * e.s + e.ox, y * e.s + e.oy, 7.0 * e.s, m, [230.0, 40.0, 30.0]);
        }

        // Çardaktakiler: sırayla biri ağırlık değiştirir
        for (i, (x0, x1)) in [(386.0, 401.0), (408.0, 422.0), (428.0, 442.0)].into_iter().enumerate() {
            if (k + i as u64 * 41) % 124 < 38 {
                let kopya: Vec<(i32, i32, Renk)> = (e.y(246.0)..e.y(261.0)).flat_map(|y| (e.x(x0)..e.x(x1)).map(move |x| (x, y))).filter(|(x, y)| kat(*x, *y) == GOVDE).map(|(x, y)| (x, y, t.al(x, y))).collect();
                for (x, y, p) in kopya {
                    t.nokta(x, y - u, p);
                }
            }
        }

        // Teslimat aracı, farı ve stop lambası
        if let Some(kay) = arac(self.sefer) {
            let gider = !self.durakta();
            let zip = if gider && k % 4 < 2 { -(u / 2).max(1) } else { 0 };
            let dx = (kay * e.s).round() as i32;
            let acik = |x: i32, y: i32| (84.0..508.0).contains(&birim(x)) && (birim(x) > 158.0 || kat(x, y) != ON);
            for y in e.y(255.0)..e.y(275.4) {
                for x in e.x(303.0 + kay)..e.x(350.0 + kay) {
                    let m = (birim(x) - 303.0 - kay) / 47.0;
                    let v = ((y as f32 - e.oy) / e.s - 264.0 - m * 3.0).abs() / (3.0 + m * 8.0);
                    if v < 1.0 && acik(x, y) {
                        ekle(t, x, y, [150.0, 112.0, 48.0], (1.0 - m) * (1.0 - v * v) * (0.4 + 0.6 * gece));
                    }
                }
            }
            h.van.bas(t, (dx, zip), acik);
            let x = 231.0 + kay;
            if (90.0..500.0).contains(&x) && !(116.0..162.0).contains(&x) {
                hale(t, x * e.s + e.ox, 262.5 * e.s + e.oy, 12.0 * e.s, if gider { 0.55 } else { 0.8 }, [190.0, 24.0, 20.0]);
            }
        }

        self.buhar(t, e, 66.0, 262.0, 0);
        self.buhar(t, e, 208.0, 345.0, 5);
        if gece > 0.02 {
            self.yagmur(t, e, u, gece);
        }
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
        if d.hal == Hal::Calisiyor || !self.durakta() {
            self.sefer = (self.sefer + 1) % TUR;
        }
    }
    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32) {
        let e = Yer::yeni(t.g, t.y);
        (e.x(228.0), e.y(236.0), (82.0 * e.s) as i32, (41.0 * e.s) as i32)
    }
    /// Araca dokununca yola çıkar.
    fn dokun(&mut self) {
        if self.durakta() {
            self.sefer = KALKIS;
        }
    }
    fn olcek_kur(&mut self, k: i32) {
        self.olcek = k;
    }
    fn ince(&self) -> Option<Ref<'_, Tuval>> {
        Ref::filter_map(self.h.borrow(), |h| h.as_ref().map(|h| &h.son)).ok()
    }

    fn ciz(&self, t: &mut Tuval, d: &Durum) {
        let k = self.olcek;
        let (g, b) = (t.g * k, t.y * k);
        let mut h = self.h.borrow_mut();
        if h.as_ref().is_none_or(|h| (h.son.g, h.son.y) != (g, b)) {
            let e = Yer::yeni(g, b);
            *h = Some(Sahnelik {
                ana: Parca::kur(&TABLO, (0.0, 0.0), e, Some((g, b))),
                tren: Parca::kur(&TREN, (440.0, 370.0), e, None),
                van: Parca::kur(&ARAC, (470.0, 490.0), e, None),
                taban: vec![],
                gun: -1,
                son: Tuval::yeni(g, b),
            });
        }
        let h = h.as_mut().unwrap();
        self.boya(h, d);
        // Tuvale küçüğü gider; işaretli pikseller ekrana basılırken incesiyle değişir
        for y in 0..t.y {
            for x in 0..t.g {
                t.px[(y * t.g + x) as usize] = h.son.al(x * k + k / 2, y * k + k / 2) | INCE;
            }
        }
    }
}
