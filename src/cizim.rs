//! Temaların ortak çizim araçları: gökyüzü, gölgeli biçimler, ışık, alev, yağış.
use crate::tuval::*;
use std::f32::consts::PI;

/// Saniyedeki kare sayısı.
pub const KARE: u64 = 12;

#[derive(Clone, Copy, PartialEq)]
pub enum Hal {
    Bekliyor,
    Calisiyor,
    Molada,
}

/// Sayaçtan sahneye giden her şey.
pub struct Durum {
    /// 0 akşam, 1 gün doğumu.
    pub gece: f32,
    /// Çalışma sürüyor ve duraklatılmamış.
    pub fener: bool,
    pub hal: Hal,
    /// Bugün çalışılan on dakikaların sayısı; her tema bunu kendince gösterir.
    pub on_dakika: u32,
}

pub trait Sahne {
    /// Geçişleri beklemeden duruma otur.
    fn yerles(&mut self, d: &Durum);
    fn ilerle(&mut self, d: &Durum);
    fn ciz(&self, t: &mut Tuval, d: &Durum);
    /// Tıklanınca tepki veren yer.
    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32);
    fn dokun(&mut self);
    fn kare_kur(&mut self, k: u64);
}

/// Ayın ve güneşin ekrandaki yolu (genişliğe oranla).
pub struct GokYolu {
    pub ay: (f32, f32),
    pub gunes: f32,
    pub bulut: bool,
}

/// Günün beş ânı. Aradakiler bunların karışımı.
pub struct An {
    pub p: f32,
    pub gok: [Renk; 8],
    pub deniz: Renk,
    pub isik: [f32; 3],
    pub yildiz: f32,
}

pub fn an(tablo: &[An; 5], p: f32) -> An {
    let p = p.clamp(0.0, 1.0);
    let i = (0..3).rev().find(|&i| p >= tablo[i + 1].p).map_or(0, |i| i + 1).min(3);
    let (a, b) = (&tablo[i], &tablo[i + 1]);
    let t = (p - a.p) / (b.p - a.p);
    let l = |x: f32, y: f32| x + (y - x) * t;
    An {
        p,
        gok: std::array::from_fn(|k| karistir(a.gok[k], b.gok[k], t)),
        deniz: karistir(a.deniz, b.deniz, t),
        isik: std::array::from_fn(|k| l(a.isik[k], b.isik[k])),
        yildiz: l(a.yildiz, b.yildiz),
    }
}

/// Gökyüzü: bantlar, yıldızlar, ay, güneş ve bulutlar. `u` ufuk satırıdır.
pub fn gok(t: &mut Tuval, a: &An, u: i32, kare: u64, yol: &GokYolu) {
    // Bantlar ufka doğru daralır; aralarda sıralı noktalama.
    for y in 0..u {
        let k = (y as f32 / u as f32).powf(1.25) * 7.0;
        let (i, f) = (k as usize, k.fract());
        let f = ((f - 0.5) * 3.0 + 0.5).clamp(0.0, 1.0);
        for x in 0..t.g {
            t.nokta(x, y, a.gok[(i + (f > bayer(x, y)) as usize).min(7)]);
        }
    }
    if a.yildiz > 0.05 {
        for i in 0..(t.g * u / 420) {
            let x = (rast(i, 1) * t.g as f32) as i32;
            let y = (rast(i, 2).powf(1.4) * u as f32 * 0.86) as i32;
            let parla = 0.65 + 0.35 * (kare as f32 * 0.05 * (0.5 + rast(i, 3)) + i as f32).sin();
            let guc = (a.yildiz * parla * (0.35 + 0.65 * rast(i, 4)) * 4.0).round() / 4.0;
            t.harman(x, y, 0xe8edf2, guc);
            if rast(i, 5) > 0.95 && guc > 0.7 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    t.harman(x + dx, y + dy, 0xb8cbe4, 0.4);
                }
            }
        }
    }
    if let Some((mx, my)) = ay(a.p, t.g, u, yol) {
        const KRATER: [(i32, i32); 7] = [(-3, -2), (-2, -2), (-3, -1), (2, 1), (3, 1), (2, 2), (-1, 4)];
        for y in -8i32..=8 {
            for x in -8i32..=8 {
                if x * x + y * y <= 66 && my + y < u {
                    let golge = (x - 3) * (x - 3) + (y + 2) * (y + 2) > 74;
                    let r = if golge || KRATER.contains(&(x, y)) { 0xcfc9b4 } else { 0xf6efd8 };
                    t.nokta(mx + x, my + y, r);
                }
            }
        }
    }
    if a.p > 0.93 {
        let k = (a.p - 0.93) / 0.07;
        let (gx, gy) = ((t.g as f32 * yol.gunes) as i32, u + 9 - (k * 15.0) as i32);
        for y in -40i32..=40 {
            for x in -64i32..=64 {
                let m = ((x * x) as f32 * 0.4 + (y * y) as f32).sqrt();
                let (px, py) = (gx + x, gy + y);
                if py >= u {
                    continue;
                }
                if x * x + y * y <= 82 {
                    t.nokta(px, py, 0xfff3c8);
                } else if (1.0 - m / 40.0) * k > bayer(px, py) {
                    t.harman(px, py, 0xffdf98, 0.45);
                }
            }
        }
    }
    if yol.bulut {
        bulutlar(t, a, u, kare);
    }
}

/// Altı düz, uzun bulutlar. Kenarları tek tek satır koşularından oluşur.
fn bulutlar(t: &mut Tuval, a: &An, u: i32, kare: u64) {
    for b in 0..6 {
        let en = 46 + (rast(b, 21) * 60.0) as i32;
        let hiz = 90 + b as u64 * 25;
        let alan = t.g + en * 2;
        let x0 = ((rast(b, 22) * alan as f32) as i32 + (kare / hiz) as i32).rem_euclid(alan) - en;
        let taban = u * (46 + b * 8) / 100;
        let boy = 9 - b;
        let k = ((taban as f32 / u as f32).powf(1.25) * 7.0) as usize;
        let govde = karistir(a.gok[k.min(7)], a.gok[(k + 3).min(7)], 0.62);
        let ust = karistir(govde, a.gok[7], 0.30);
        let alt = karistir(a.gok[k.min(7)], govde, 0.5);
        for x in 0..en {
            let m = x as f32 / en as f32;
            let kabar = (m * PI).sin() * (0.45 + 0.35 * (m * 9.0 + b as f32 * 2.0).sin().abs() + 0.3 * (m * 23.0 + b as f32).sin().abs());
            let h = (kabar * boy as f32).round() as i32;
            for y in 0..h {
                let isikli = y + 1 >= h || (y + 2 >= h && (x + b) % 3 != 0);
                t.nokta(x0 + x, taban - y, if y == 0 { alt } else if isikli && h > 3 { ust } else { govde });
            }
            if h > 2 && (x / 9 + b) % 4 != 0 {
                t.nokta(x0 + x - 6, taban + 2, alt);
            }
        }
    }
}


pub fn ay(p: f32, g: i32, u: i32, yol: &GokYolu) -> Option<(i32, i32)> {
    let k = (p - 0.06) / 0.80;
    (0.0..1.0).contains(&k).then(|| {
        let x = g as f32 * (yol.ay.0 + (yol.ay.1 - yol.ay.0) * k);
        (x as i32, u + 9 - ((k * PI).sin().powf(0.7) * (u as f32 * 0.72)) as i32)
    })
}


/// Yumuşak rastgelelik (0..1).
pub fn gurultu(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let y3 = |v: f32| v * v * (3.0 - 2.0 * v);
    let (fx, fy) = (y3(x - ix), y3(y - iy));
    let r = |a: i32, b: i32| rast(ix as i32 + a, iy as i32 + b);
    let (u, a) = (r(0, 0) + (r(1, 0) - r(0, 0)) * fx, r(0, 1) + (r(1, 1) - r(0, 1)) * fx);
    u + (a - u) * fy
}

/// Saydam katmanın boş pikseli.
pub const BOS: Renk = 0xff00_0000;

pub fn katman(g: i32, y: i32) -> Tuval {
    let mut k = Tuval::yeni(g, y);
    k.px.fill(BOS);
    k
}

/// Işığı `isik` yönünden alan yuvarlak kütle. Tonlar koyudan açığa.
pub fn elips(t: &mut Tuval, cx: f32, cy: f32, rx: f32, ry: f32, ton: &[Renk], isik: (f32, f32)) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let (a, b) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
            if a * a + b * b <= 1.0 {
                let s = 0.5 + 0.5 * (a * isik.0 + b * isik.1);
                t.nokta(x, y, ton[((s * ton.len() as f32) as usize).min(ton.len() - 1)]);
            }
        }
    }
}

/// Kalın çizgi: kol, bacak, dal. Üst kenarı açık, altı koyu ton alır.
pub fn uzuv(t: &mut Tuval, a: (f32, f32), b: (f32, f32), kalin: f32, ton: &[Renk; 3]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n2 = (dx * dx + dy * dy).max(0.001);
    let r = kalin / 2.0;
    for y in (a.1.min(b.1) - r).floor() as i32..=(a.1.max(b.1) + r).ceil() as i32 {
        for x in (a.0.min(b.0) - r).floor() as i32..=(a.0.max(b.0) + r).ceil() as i32 {
            let (px, py) = (x as f32 - a.0, y as f32 - a.1);
            let k = ((px * dx + py * dy) / n2).clamp(0.0, 1.0);
            let (ex, ey) = (px - k * dx, py - k * dy);
            if ex * ex + ey * ey <= r * r {
                let s = (ex + ey) / r.max(0.5);
                t.nokta(x, y, ton[if s < -0.45 { 2 } else if s < 0.5 { 1 } else { 0 }]);
            }
        }
    }
}

/// Yükselen alev; `guc` 0 kor, 1 harlı. Taban ortası (cx, taban).
pub fn alev(t: &mut Tuval, cx: i32, taban: i32, en: f32, boy: f32, kare: u64, guc: f32) {
    const TON: [Renk; 4] = [0xc33f22, 0xef7a29, 0xfbbd4a, 0xfff3bd];
    let z = kare as f32;
    let boy = boy * (0.25 + 0.75 * guc);
    for y in 0..(boy * 1.25) as i32 {
        let h = y as f32 / boy;
        for x in -(en as i32)..=en as i32 {
            let sal = (z * 0.21 + h * 3.0).sin() * 2.2 * h;
            // Taban odunların arasına daralarak oturur
            let u = ((x as f32 - sal) / en).abs() * (1.0 + (4 - y).max(0) as f32 * 0.16);
            let n = gurultu(x as f32 * 0.26 + 40.0, y as f32 * 0.17 - z * 0.42);
            let dil = gurultu(x as f32 * 0.45, y as f32 * 0.10 - z * 0.30 + 90.0);
            let v = 1.22 - h * 0.80 - h * h * 0.30 - u * u * (0.75 + h * 0.8) + (n - 0.5) * (0.35 + h * 0.75) + (dil - 0.5) * 0.35 * h;
            let i = ((v - 0.18) * 5.2) as i32;
            if v > 0.18 {
                t.nokta(cx + x, taban - y, TON[i.clamp(0, 3) as usize]);
            }
        }
    }
}

/// Kıvılcımlar: yükselir, salınır, söner.
pub fn kivilcim(t: &mut Tuval, cx: i32, taban: i32, adet: i32, boy: f32, kare: u64) {
    for i in 0..adet {
        let omur = 26 + (rast(i, 300) * 22.0) as u64;
        let (tur, yas) = ((kare + i as u64 * 11) / omur, (kare + i as u64 * 11) % omur);
        let m = yas as f32 / omur as f32;
        let x = (rast(i, tur as i32) - 0.5) * 16.0 + (m * 7.0 + i as f32).sin() * 3.5 + m * 5.0;
        if rast(i + 50, tur as i32) > 0.35 {
            t.nokta(cx + x as i32, taban - (m * boy) as i32, if m < 0.4 { 0xfbd06a } else if m < 0.75 { 0xe8762b } else { 0x9a3c2a });
        }
    }
}

/// İnce, kıvrılan buhar.
pub fn buhar(t: &mut Tuval, x: i32, y: i32, boy: i32, kare: u64, r: Renk, guc: f32) {
    for s in 0..boy {
        let m = s as f32 / boy as f32;
        let k = kare as f32 * 0.16 - s as f32 * 0.42;
        let sal = (k.sin() * (0.6 + 2.2 * m)).round() as i32;
        if gurultu(s as f32 * 0.3 - kare as f32 * 0.12, x as f32) > 0.25 + 0.3 * m {
            t.harman(x + sal, y - s, r, guc * (1.0 - m));
            if m > 0.3 {
                t.harman(x + sal + 1, y - s, r, guc * (1.0 - m) * 0.6);
            }
        }
    }
}

/// Kar: üç derinlik. `ruzgar` piksel/kare.
pub fn kar(t: &mut Tuval, kare: u64, yol: f32, ruzgar: f32, adet: i32, alt: i32) {
    for i in 0..adet {
        let d = i % 3;
        let hiz = 0.35 + d as f32 * 0.35 + rast(i, 401) * 0.2;
        let y = (rast(i, 402) * alt as f32 + kare as f32 * hiz).rem_euclid(alt as f32);
        let x = rast(i, 403) * t.g as f32 + (kare as f32 * 0.05 + i as f32).sin() * 3.0 + yol * (0.5 + d as f32 * 0.35) + kare as f32 * ruzgar;
        let x = x.rem_euclid(t.g as f32) as i32;
        t.harman(x, y as i32, 0xf3f6f8, 0.4 + d as f32 * 0.25);
        if d == 2 && i % 4 == 0 {
            t.harman(x + 1, y as i32, 0xf3f6f8, 0.6);
        }
    }
}

/// Yağmur çizgileri, verilen kutunun içinde.
pub fn yagmur(t: &mut Tuval, k: (i32, i32, i32, i32), kare: u64, adet: i32, r: Renk, guc: f32) {
    for i in 0..adet {
        let hiz = 5.0 + rast(i, 411) * 3.0;
        let boy = 3 + (rast(i, 412) * 5.0) as i32;
        let h = k.3 + 12;
        let y = ((rast(i, 413) * h as f32 + kare as f32 * hiz) as i32).rem_euclid(h) - 8;
        let x = (rast(i, 414) * k.2 as f32) as i32 - y / 4;
        for s in 0..boy {
            let (px, py) = ((x - s / 4).rem_euclid(k.2), y + s);
            if (0..k.3).contains(&py) {
                t.harman(k.0 + px, k.1 + py, r, guc * (0.35 + 0.65 * rast(i, 415)));
            }
        }
    }
}

