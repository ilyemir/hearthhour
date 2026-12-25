//! Fenerin olduğu burun, deniz ve karşı kıyı. Her kare sıfırdan çizilir.
use crate::cizim::*;
use crate::resimler::*;
use crate::tuval::*;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

const ANLAR: [An; 5] = [
    An { p: 0.0, gok: [0x1d2b4f, 0x28375c, 0x3a4668, 0x5a5672, 0x86697a, 0xb57f78, 0xd99c78, 0xf0bf86], deniz: 0x1b2f4a, isik: [0.74, 0.62, 0.66], yildiz: 0.35 },
    An { p: 0.18, gok: [0x0b1530, 0x0f1c3c, 0x142649, 0x1b3157, 0x243e64, 0x304c70, 0x43597a, 0x5c6880], deniz: 0x0b1a30, isik: [0.36, 0.42, 0.60], yildiz: 1.0 },
    An { p: 0.6, gok: [0x070e22, 0x0a132b, 0x0d1a36, 0x122342, 0x182d4f, 0x1f385c, 0x284469, 0x335175], deniz: 0x071326, isik: [0.28, 0.35, 0.54], yildiz: 1.0 },
    An { p: 0.86, gok: [0x15244a, 0x1d3058, 0x2a4068, 0x405478, 0x606a86, 0x887f90, 0xb39a97, 0xdab59b], deniz: 0x14294a, isik: [0.50, 0.50, 0.64], yildiz: 0.5 },
    An { p: 1.0, gok: [0x3b6a94, 0x4c7da2, 0x6492ae, 0x83a8b6, 0xa8bdb9, 0xcccdb4, 0xe8d3a4, 0xf8d08c], deniz: 0x245070, isik: [1.0, 0.92, 0.82], yildiz: 0.0 },
];

const YOL: GokYolu = GokYolu { ay: (0.47, 0.50), gunes: 0.45, bulut: true };
const LAMBA: Renk = 0xffe6a3;
const SICAK: Renk = 0xf7b955;

/// Resim harflerinin gün ışığındaki rengi. `true` ise kendi ışığı var.
fn harf_rengi(c: u8) -> Option<(Renk, bool)> {
    Some(match c {
        b'n' => (0x34507c, false),
        b'N' => (0x223657, false),
        b'e' => (0xe0a884, false),
        b't' => (0x3a2a2c, false),
        b'w' => (0xe9e6da, false),
        b'y' => (0xeeb42c, false),
        b'Y' => (0xb97b22, false),
        b'p' => (0x4a4f63, false),
        b'P' => (0x33374a, false),
        b'k' => (0x23232f, false),
        b'c' => (0xc8543a, false),
        b'o' => (0xc98444, false),
        b'O' => (0x8a5230, false),
        b'm' => (0xf0dfc4, false),
        b'g' => (0x9fd06a, true),
        b'r' => (0xb5473a, false),
        b'R' => (0x7c2f30, false),
        b'b' => (0x3f6f93, false),
        b'f' => (0xf4f0e2, false),
        b'q' => (0x2c4258, false),
        b'L' => (0xffd98a, true),
        _ => return None,
    })
}

/// Boy ve her piksel için renk sırası (255: kaya yok).
type KayaOrtusu = ((i32, i32), Vec<u8>);

pub struct Fener {
    pub kare: u64,
    /// Fener ışığının gücü (0..1), yavaşça yanıp söner.
    lamba: f32,
    pub bekci: Hal,
    bx: f32,
    kedi_uyanik: u64,
    /// Bekçi sağa (eve) doğru mu yürüyor?
    saga: bool,
    /// Kaya dokusu yalnızca tuval boyu değişince hesaplanır.
    kaya: RefCell<KayaOrtusu>,
    /// Çizilen gecenin konumu; hedefe yumuşakça yaklaşır.
    gece: f32,
}

/// Burnun üst sınırı: (sağ kenardan uzaklık, ufuktan aşağı).
const BURUN: [(i32, i32); 11] =
    [(0, -9), (30, -5), (62, -2), (90, 0), (118, 2), (138, 4), (145, 13), (151, 17), (157, 33), (168, 38), (178, 50)];

fn burun_ust(uzak: i32) -> Option<i32> {
    BURUN.windows(2).find(|w| uzak >= w[0].0 && uzak < w[1].0).map(|w| {
        let ((a, ya), (b, yb)) = (w[0], w[1]);
        ya + (yb - ya) * (uzak - a) / (b - a)
    })
}

const KAPI: f32 = 112.0;
const DUVAR: f32 = 134.0;

impl Fener {
    pub fn yeni() -> Self {
        Fener { kare: 0, lamba: 0.0, bekci: Hal::Bekliyor, bx: KAPI, kedi_uyanik: 0, saga: false, kaya: Default::default(), gece: 0.0 }
    }

}

impl Sahne for Fener {
    fn kare_kur(&mut self, k: u64) {
        self.kare = k;
    }
    fn yerles(&mut self, d: &Durum) {
        self.gece = d.gece;
        self.lamba = d.fener as u8 as f32;
        self.bekci = d.hal;
        self.bx = if d.hal == Hal::Molada { DUVAR } else { KAPI };
    }

    fn ilerle(&mut self, d: &Durum) {
        self.kare += 1;
        self.lamba = (self.lamba + if d.fener { 0.06 } else { -0.06 }).clamp(0.0, 1.0);
        let fark = d.gece - self.gece;
        self.gece += fark.clamp(-0.012, 0.012);
        if self.bekci != d.hal {
            let hedef = if d.hal == Hal::Molada { DUVAR } else { KAPI };
            if self.bekci == Hal::Calisiyor {
                self.bekci = Hal::Bekliyor;
            } else if (self.bx - hedef).abs() < 0.6 {
                self.bx = hedef;
                self.bekci = d.hal;
            } else {
                self.saga = hedef < self.bx;
                self.bx += (hedef - self.bx).signum() * 0.5;
            }
        }
    }

    fn dokunma(&self, t: &Tuval) -> (i32, i32, i32, i32) {
        (t.g - 160 + 9, ufuk(t) - 9, 17, 14)
    }
    fn dokun(&mut self) {
        self.kedi_uyanik = self.kare + 6 * KARE;
    }

    fn ciz(&self, t: &mut Tuval, d: &Durum) {
        let a = an(&ANLAR, self.gece);
        let u = ufuk(t);
        gok(t, &a, u, self.kare, &YOL);
        self.karsi_kiyi(t, &a, u, d.on_dakika);
        self.deniz(t, &a, u, d.on_dakika);
        self.deniz_trafigi(t, &a, u);
        let fx = t.g - 46;
        let lamba_y = u - 82;
        self.huzme(t, fx, lamba_y);
        self.burun(t, &a, u);
        self.fener(t, &a, fx, u - 3, lamba_y);
        self.ev(t, &a, t.g - 108, u - 1);
        self.canlilar(t, &a, u);
        self.martilar(t, &a, u);
    }
}

impl Fener {
    fn boya<'a>(&self, a: &'a An) -> impl Fn(u8) -> Option<Renk> + 'a {
        |c| harf_rengi(c).map(|(r, parlak)| if parlak { r } else { isikla(r, a.isik) })
    }

    fn karsi_kiyi(&self, t: &mut Tuval, a: &An, u: i32, pencere: u32) {
        let sis = a.gok[6];
        let uzak = karistir(isikla(0x5f7f8c, a.isik), sis, 0.45);
        let yakin = karistir(isikla(0x3f5f5c, a.isik), sis, 0.16);
        for x in 0..t.g {
            let f = x as f32;
            let h1 = 9.0 + 7.0 * (f * 0.021 + 1.0).sin() + 3.0 * (f * 0.057).sin() + 1.5 * (f * 0.16).sin();
            let h2 = (15.0 - f * 0.085) + 3.0 * (f * 0.05 + 2.0).sin() + 1.2 * (f * 0.21).sin();
            for y in 0..h1.max(0.0) as i32 {
                t.nokta(x, u - 1 - y, uzak);
            }
            for y in 0..h2.max(0.0) as i32 {
                t.nokta(x, u - 1 - y, yakin);
            }
        }
        let duvar = [0xc9b8a0, 0xb7a493, 0xd3c6b4].map(|r| karistir(isikla(r, a.isik), sis, 0.10));
        let cati = karistir(isikla(0xa3523c, a.isik), sis, 0.10);
        for (i, (x, y, g, h)) in evler().enumerate() {
            t.kutu(x, u - y - h, g, h, duvar[i % 3]);
            t.kutu(x, u - y - h - 1, g, 1, cati);
            t.kutu(x + 1, u - y - h - 2, g - 2, 1, cati);
        }
        // Cami: kubbe ve tek minare.
        let tas = karistir(isikla(0xd8d4c6, a.isik), sis, 0.08);
        let kursun = karistir(isikla(0x71808a, a.isik), sis, 0.08);
        let cx = 71;
        t.kutu(cx - 5, u - 15, 11, 6, tas);
        t.kutu(cx - 4, u - 17, 9, 2, kursun);
        t.kutu(cx - 3, u - 18, 7, 1, kursun);
        t.kutu(cx - 1, u - 19, 3, 1, kursun);
        t.nokta(cx, u - 20, kursun);
        t.kutu(cx + 8, u - 26, 2, 17, tas);
        t.kutu(cx + 7, u - 21, 4, 1, tas);
        t.kutu(cx + 8, u - 28, 2, 2, kursun);
        t.nokta(cx + 8, u - 29, kursun);
        let sonuk = karistir(isikla(0x4a4650, a.isik), sis, 0.10);
        for (i, (x, y)) in pencereler().into_iter().enumerate() {
            t.kutu(x, u - y, 1, 2, if (i as u32) < pencere { SICAK } else { sonuk });
        }
    }

    fn deniz(&self, t: &mut Tuval, a: &An, u: i32, pencere: u32) {
        let boy = t.y - u;
        let z = self.kare as f32;
        for y in 0..boy {
            let m = y as f32 / boy as f32;
            let k = (1.0 - m.powf(0.6)) * 6.0;
            for x in 0..t.g {
                let i = (k as usize + (k.fract() > bayer(x, y)) as usize).min(7);
                t.nokta(x, u + y, karistir(a.gok[i], a.deniz, 0.42 + 0.30 * m));
            }
        }
        // Uzayıp kısalan dalga çizgileri: uzakta sık ve ince, yakında uzun ve seyrek.
        let mut y = 1;
        while y < boy {
            let m = y as f32 / boy as f32;
            let hucre = 7 + (m * 34.0) as i32;
            let kay = (z * (0.04 + 0.10 * m)) as i32 + (rast(y, 9) * 40.0) as i32;
            for h in -1..=t.g / hucre + 1 {
                let r = rast(h, y);
                let s = (z * (0.05 + 0.03 * rast(h, y + 500)) + r * TAU).sin();
                if s <= 0.1 || r > 0.72 {
                    continue;
                }
                let en = (s * hucre as f32 * 0.62) as i32;
                let x0 = h * hucre + (kay % hucre) + (r * 5.0) as i32 - en / 2;
                let acik = rast(h, y + 90) > 0.42;
                for x in x0..x0 + en {
                    let altta = t.al(x, u + y);
                    let r = if acik { karistir(altta, a.gok[6], 0.30) } else { karistir(altta, a.deniz, 0.55) };
                    t.nokta(x, u + y, r);
                }
            }
            y += 1 + (m * 2.6) as i32;
        }
        // Parıltı yolu: ay ya da güneşin altında.
        let isik = if a.p > 0.93 { Some((t.g * 45 / 100, 0xffe9ae, 1.0)) } else { ay(a.p, t.g, u, &YOL).map(|(x, _)| (x, 0xe9e6d2, 0.75)) };
        if let Some((cx, renk, guc)) = isik {
            for y in 0..boy {
                let m = y as f32 / boy as f32;
                let en = 4.0 + 20.0 * m;
                for s in 0..4 {
                    let r = rast(y * 7 + s, (self.kare / 3) as i32 / 3 + s);
                    let x = cx + ((rast(y, s + 40) - 0.5) * 2.0 * en + (z * 0.12 + y as f32).sin() * 1.5) as i32;
                    if r > 0.45 + 0.35 * m {
                        for i in 0..1 + (r * (2.0 + 6.0 * m)) as i32 {
                            t.harman(x + i, u + y, renk, 0.62 * guc);
                        }
                    }
                }
            }
        }
        // Yanan pencerelerin sudaki izi.
        for (i, (x, h)) in pencereler().into_iter().take(pencere as usize).enumerate() {
            for s in 0..3 + (rast(i as i32, 61) * 9.0) as i32 {
                let y = 1 + h / 5 + s * 2;
                let sal = ((z * 0.11 + s as f32 * 1.3 + i as f32).sin() * (0.6 + s as f32 * 0.16)).round() as i32;
                t.harman(x + sal, u + y, SICAK, (0.62 - s as f32 * 0.045) * (0.25 + 0.75 * a.yildiz));
            }
        }
    }

    fn deniz_trafigi(&self, t: &mut Tuval, a: &An, u: i32) {
        // Sırayla geçen gemiler; her biri kendi hızında, burnun arkasında kaybolur.
        const TUR: u64 = 150 * KARE;
        let (tur, an_) = (self.kare / TUR, self.kare % TUR);
        let (resim, hiz, derin): (Resim, u64, i32) = match tur % 3 {
            0 => (BALIKCI, 5, 9),
            1 => (YUK_GEMISI, 6, 4),
            _ => (YELKENLI, 5, 12),
        };
        let x = (an_ / hiz) as i32 - 34;
        let sal = if (self.kare / 14) % 2 == 0 { 0 } else { 1 };
        let y = u + derin - resim.len() as i32 + sal;
        if x < t.g {
            let sis = a.gok[6];
            let boya = self.boya(a);
            t.resim(x, y, resim, tur % 3 != 0, |c| boya(c).map(|r| if c == b'L' { r } else { karistir(r, sis, 0.12) }));
            let g = resim[0].len() as i32;
            for i in 0..g + 6 {
                if rast(i, (self.kare / 4) as i32) > 0.55 {
                    t.harman(x + i - 5, u + derin + sal, 0xdfe8ea, 0.35);
                }
            }
        }
        // Çok seyrek bir konuk.
        let an_ = (self.kare + 9 * 60 * KARE) % (13 * 60 * KARE);
        if an_ < 54 {
            let i = [0, 1, 2, 2, 3, 3, 2, 1, 0][(an_ / 6) as usize];
            let (bx, by) = (t.g * 38 / 100, u + 20);
            let boya = self.boya(a);
            t.resim(bx, by, BALINA[i], false, &boya);
            for s in 0..18 {
                if rast(s, (an_ / 3) as i32) > 0.4 {
                    t.harman(bx - 2 + s, by + 7, 0xe6eef0, 0.7);
                }
            }
        }
    }

    /// Dönen iki kollu ışık. Yandan geçerken uzar, bize dönünce kısalıp açılır.
    fn huzme(&self, t: &mut Tuval, fx: i32, fy: i32) {
        if self.lamba <= 0.0 {
            return;
        }
        let aci = self.kare as f32 / (14.0 * KARE as f32) * TAU;
        for yon in [0.0, PI] {
            let (s, c) = (aci + yon).sin_cos();
            let boy = 40.0 + 330.0 * c.abs();
            let (dx, dy) = (c, s * 0.13);
            let n = (dx * dx + dy * dy).sqrt().max(0.13);
            let (dx, dy) = (dx / n, dy / n);
            let acik = 0.055 + 0.16 * s.max(0.0).powi(2);
            let guc = self.lamba * (0.35 + 0.65 * c.abs()) * if s < 0.0 { 0.75 } else { 1.0 };
            // Işık yandayken yalnızca o yandaki pikseller taranır.
            let sutun = if dx > 0.4 { fx..t.g } else if dx < -0.4 { 0..fx } else { 0..t.g };
            for y in 0..t.y {
                for x in sutun.clone() {
                    let (px, py) = ((x - fx) as f32, (y - fy) as f32);
                    let ileri = px * dx + py * dy;
                    if ileri <= 3.0 || ileri > boy {
                        continue;
                    }
                    let yan = (px * dy - py * dx).abs() / (2.0 + ileri * acik);
                    if yan < 1.0 {
                        let i = guc * (1.0 - ileri / boy) * (1.0 - yan * yan) * 3.6;
                        let kat = i as i32 + (i.fract() > bayer(x, y)) as i32;
                        if kat > 0 {
                            t.harman(x, y, LAMBA, kat as f32 * 0.115);
                        }
                    }
                }
            }
        }
    }

    fn burun(&self, t: &mut Tuval, a: &An, u: i32) {
        let kaya = [0x2b2d3a, 0x3d3f4c, 0x54545e, 0x716c6e, 0x958b82].map(|r| isikla(r, a.isik));
        let cim = [0x2c4a3c, 0x47693f, 0x75894a].map(|r| isikla(r, a.isik));
        let sol = t.g - 178;
        {
            let mut onbellek = self.kaya.borrow_mut();
            if onbellek.0 != (t.g, t.y) {
                *onbellek = ((t.g, t.y), kaya_ortusu(t, u));
            }
            let renk = [kaya[0], kaya[1], kaya[2], kaya[3], kaya[4], cim[0], cim[1]];
            for (p, &i) in t.px.iter_mut().zip(&onbellek.1) {
                if i != 255 {
                    *p = renk[i as usize];
                }
            }
        }
        for x in sol.max(0)..t.g {
            let uzak = t.g - 1 - x;
            let Some(ust) = burun_ust(uzak) else { continue };
            // Çim örtüsü
            if uzak < 146 {
                let kalin = 3 + (rast(x - t.g, 3) * 3.0) as i32 + ((uzak as f32 * 0.3).sin() * 1.4) as i32;
                for y in 0..kalin {
                    t.nokta(x, u + ust + y, cim[if y == 0 { 2 } else if y < kalin - 1 { 1 } else { 0 }]);
                }
                if rast(x - t.g, 5) > 0.72 {
                    let ruzgar = ((self.kare as f32 * 0.09 + uzak as f32 * 0.12).sin() > 0.35) as i32;
                    t.nokta(x, u + ust - 1, cim[1]);
                    t.nokta(x + ruzgar, u + ust - 2, cim[2]);
                }
            }
        }
        self.merdiven(t, a, u);
        // Kıyıya vuran köpük
        for y in u + 34..t.y {
            // Bu satırda kayanın en soldaki pikseli
            let Some(x0) = (sol..t.g).find(|&x| burun_ust(t.g - 1 - x).is_some_and(|h| u + h <= y)) else { continue };
            let vur = (self.kare as f32 * 0.10 + y as f32 * 0.45).sin();
            let en = (3.0 + 3.5 * vur + 2.0 * rast(y, 31)) as i32;
            for x in x0 - en..x0 + 2 {
                if rast(x, y * 3 + (self.kare / 5) as i32) > 0.22 {
                    t.harman(x, y, isikla(0xf2f4ee, a.isik.map(|v| v * 1.15)), 0.82);
                }
            }
        }
    }

    /// Kapının önünden kayığa inen basamaklar ve iskele.
    fn merdiven(&self, t: &mut Tuval, a: &An, u: i32) {
        let [ust, on, golge] = [0xb0a595, 0x6f6868, 0x24252f].map(|r| isikla(r, a.isik));
        let ahsap = [0x4b3630, 0x7d5a45, 0xa57c5a].map(|r| isikla(r, a.isik));
        let (mut x, mut y) = (t.g - 106, u + 8);
        let iskele = t.y - 15;
        let mut yon = -1;
        let mut adim = 0;
        while y < iskele {
            t.kutu(x, y, 7, 1, ust);
            t.kutu(x, y + 1, 7, 2, on);
            t.kutu(x, y + 3, 7, 1, golge);
            t.nokta(x - 1, y + 1, golge);
            if adim % 3 == 0 {
                let kx = if yon < 0 { x + 7 } else { x - 1 };
                t.kutu(kx, y - 5, 1, 6, ahsap[1]);
                t.nokta(kx, y - 5, ahsap[2]);
            }
            x += yon * 4;
            y += 3;
            adim += 1;
            if adim == 8 {
                yon = 1;
                t.kutu(x, y, 11, 1, ust);
                t.kutu(x, y + 1, 11, 2, on);
                t.kutu(x, y + 3, 11, 1, golge);
            }
            if adim == 11 {
                yon = -1;
            }
        }
        // İskele, suyun üstüne uzanır
        let sol = t.g - 204;
        for i in 0..5 {
            t.kutu(sol + 3 + i * 14, iskele + 3, 2, t.y - iskele - 3, ahsap[0]);
        }
        t.kutu(sol, iskele, x + 8 - sol, 1, ahsap[2]);
        t.kutu(sol, iskele + 1, x + 8 - sol, 2, ahsap[1]);
        t.kutu(sol, iskele + 3, x + 8 - sol, 1, ahsap[0]);
        for i in (sol..x + 8).step_by(6) {
            t.nokta(i, iskele, ahsap[1]);
            t.nokta(i, iskele + 1, ahsap[0]);
        }
        // İskele feneri
        t.kutu(sol + 3, iskele - 9, 1, 9, ahsap[0]);
        t.kutu(sol + 2, iskele - 12, 3, 4, if self.lamba > 0.5 { SICAK } else { isikla(0x6d8799, a.isik) });
        t.kutu(sol + 2, iskele - 13, 3, 1, ahsap[0]);
        if t.g < 360 {
            return; // dar pencerede kayık yazıların altına girer
        }
        // Bağlı kayık, dalgayla iner kalkar
        let sal = ((self.kare as f32 * 0.09).sin() * 1.4).round() as i32;
        let boya = self.boya(a);
        t.resim(sol - 27, t.y - 12 + sal, KAYIK, false, &boya);
        for i in 0..8 {
            t.nokta(sol - 4 + i, t.y - 11 + sal + (i * (8 - i)) / 6 - i * (sal + 3) / 8, ahsap[2]);
        }
        for i in 0..30 {
            if rast(i, (self.kare / 6) as i32) > 0.45 {
                t.harman(sol - 29 + i, t.y - 5 + sal, 0xdfe8ea, 0.35);
            }
        }
    }

    /// `ust`: lambanın orta satırı.
    fn fener(&self, t: &mut Tuval, a: &An, cx: i32, taban: i32, ust: i32) {
        let ak = [0x8d93a3, 0xc3c3c0, 0xefe9da, 0xd9d3c6, 0x9c98a0, 0x74727f].map(|r| isikla(r, a.isik));
        let al = [0x7d2f35, 0xa93f38, 0xcb5641, 0xb84a3b, 0x84323a, 0x612833].map(|r| isikla(r, a.isik));
        let koyu = isikla(0x2b2e3d, a.isik);
        let demir = isikla(0x4b5063, a.isik);
        let govde_ust = ust + 9;
        for y in govde_ust..taban {
            let m = (y - govde_ust) as f32 / (taban - govde_ust) as f32;
            let yari = 5.0 + 3.6 * m + 1.4 * (m - 0.9).max(0.0) * 10.0;
            let r = yari.round() as i32;
            let serit = ((m * 5.0) as i32) % 2 == 1;
            for x in -r..=r {
                let f = (x as f32 / yari + 1.0) / 2.0;
                let i = ((f * 5.6 + (bayer(x + cx, y) - 0.5) * 0.7) as i32).clamp(0, 5) as usize;
                t.nokta(cx + x, y, if serit { al[i] } else { ak[i] });
            }
        }
        // Kule pencereleri ve kapısı
        let ic = if self.lamba > 0.3 { SICAK } else { koyu };
        for y in [govde_ust + 13, govde_ust + 39] {
            t.kutu(cx - 1, y, 3, 5, koyu);
            t.kutu(cx, y + 1, 1, 3, ic);
        }
        t.kutu(cx - 3, taban - 11, 6, 11, koyu);
        t.kutu(cx - 2, taban - 10, 4, 10, isikla(0x7a4a36, a.isik));
        t.nokta(cx + 1, taban - 5, isikla(0xd8b25a, a.isik));
        // Balkon
        t.kutu(cx - 9, govde_ust - 1, 19, 2, demir);
        t.kutu(cx - 7, govde_ust + 1, 15, 1, koyu);
        t.kutu(cx - 9, govde_ust - 6, 19, 1, demir);
        for i in 0..7 {
            t.kutu(cx - 9 + i * 3, govde_ust - 5, 1, 4, demir);
        }
        // Lamba odası
        let cam = karistir(isikla(0x6d8799, a.isik), LAMBA, self.lamba);
        t.kutu(cx - 5, ust - 6, 11, 14, koyu);
        for i in [-4, -1, 2] {
            t.kutu(cx + i, ust - 5, 3, 10, cam);
        }
        t.kutu(cx - 2, ust - 6, 1, 12, koyu);
        t.kutu(cx + 2, ust - 6, 1, 12, koyu);
        let aci = self.kare as f32 / (14.0 * KARE as f32) * TAU;
        let bize = aci.sin().abs().powi(4) * self.lamba;
        if self.lamba > 0.1 {
            t.kutu(cx - 1, ust - 3, 3, 6, 0xfffaf0);
        }
        // Kubbe ve alem
        for (i, g) in [15, 13, 11, 9, 5, 3].into_iter().enumerate() {
            let y = ust - 7 - i as i32;
            for x in 0..g {
                let k = (x * 6 / g).clamp(0, 5) as usize;
                t.nokta(cx - g / 2 + x, y, al[k]);
            }
        }
        t.kutu(cx, ust - 17, 1, 5, demir);
        // Işık bize dönünce parlayan hale
        if bize > 0.02 {
            for y in -26i32..=26 {
                for x in -26i32..=26 {
                    let m = ((x * x + y * y) as f32).sqrt() / 26.0;
                    let i = bize * (1.0 - m) * 3.4;
                    let kat = i as i32 + (i.fract() > bayer(cx + x, ust + y)) as i32;
                    if i > 0.0 && kat > 0 {
                        t.harman(cx + x, ust + y, LAMBA, kat as f32 * 0.16);
                    }
                }
            }
        }
    }

    fn ev(&self, t: &mut Tuval, a: &An, x: i32, taban: i32) {
        let duvar = [0xd9cdb6, 0xbfb09b].map(|r| isikla(r, a.isik));
        let tas = isikla(0x7f7a7c, a.isik);
        let kiremit = [0x7a3a33, 0xa5503d, 0xc26a4b].map(|r| isikla(r, a.isik));
        let koyu = isikla(0x3a2c33, a.isik);
        let mavi = isikla(0x3f7390, a.isik);
        let (g, h) = (43, 19);
        let ust = taban - h;
        t.kutu(x, ust, g, h + 3, duvar[0]);
        for j in 0..h {
            for i in 0..g {
                if rast(i / 3 + j * 9, j / 2 + 70) > 0.86 {
                    t.nokta(x + i, ust + j, duvar[1]);
                }
            }
        }
        t.kutu(x + g - 4, ust, 4, h, duvar[1]);
        for i in 0..g {
            let yk = 2 + (rast(i / 4, 71) * 2.0) as i32;
            t.kutu(x + i, taban - yk + 1, 1, yk + 2, if i % 5 == 0 { koyu } else { tas });
        }
        // Baca, dumanı ve çatı
        t.kutu(x + 31, ust - 17, 5, 10, tas);
        t.kutu(x + 30, ust - 18, 7, 2, koyu);
        if self.bekci == Hal::Calisiyor {
            for i in 0..7u64 {
                let yas = ((self.kare + i * 13) % 91) as f32 / 91.0;
                let (dx, dy) = ((yas * 15.0 + (yas * 9.0 + i as f32).sin() * 2.0) as i32, (yas * 27.0) as i32);
                let b = 1 + (yas * 3.4) as i32;
                for j in 0..b {
                    for k in 0..b {
                        let (px, py) = (x + 33 + dx + k, ust - 20 - dy - j);
                        let kose = b > 2 && (j == 0 || j == b - 1) && (k == 0 || k == b - 1);
                        if !kose && (1.0 - yas) * 1.3 > bayer(px, py) {
                            t.harman(px, py, isikla(0xc9ced6, a.isik), 0.55);
                        }
                    }
                }
            }
        }
        for j in 0..11 {
            let ic = (10 - j) * 6 / 10;
            for i in ic - 2..g + 2 - ic {
                let r = if j == 0 { 2 } else if j % 3 == 2 || (i + (j / 3) * 2) % 5 == 0 { 0 } else if i > g - 9 { 0 } else { 1 };
                t.nokta(x + i, ust - 10 + j, kiremit[r]);
            }
        }
        t.kutu(x - 2, ust + 1, g + 4, 1, koyu);
        // Kapı
        t.kutu(x + 2, taban - 14, 8, 15, koyu);
        t.kutu(x + 3, taban - 13, 6, 14, mavi);
        t.nokta(x + 7, taban - 6, isikla(0xe2c16b, a.isik));
        // Geniş çalışma penceresi
        let (px, py, pg, ph) = (x + 14, ust + 4, 22, 11);
        t.kutu(px - 1, py - 1, pg + 2, ph + 2, koyu);
        t.kutu(px - 2, py + ph + 1, pg + 4, 1, isikla(0xe8dcc6, a.isik));
        if self.bekci == Hal::Calisiyor {
            let isik = [0xf9d98c, 0xf3c069, 0xe0a052];
            for j in 0..ph {
                for i in 0..pg {
                    let m = (((i - 3) * (i - 3) + (j - 4) * (j - 4) * 2) as f32).sqrt() / 9.0 + bayer(i, j) - 0.5;
                    t.nokta(px + i, py + j, isik[(m.max(0.0) as usize).min(2)]);
                }
            }
            // Raf ve kitaplar
            t.kutu(px + 14, py + 3, 8, 1, 0x7b4a35);
            for (i, r) in [0x9a3f3a, 0x3f6f7d, 0xb98a3c, 0x55683f, 0x9a3f3a, 0x3e4a6e].into_iter().enumerate() {
                let h = 2 + (i % 2) as i32;
                t.kutu(px + 15 + i as i32, py + 3 - h, 1, h, r);
            }
            // Yazar, sayfa çevirir, arada başını kaldırır.
            let z = self.kare % (17 * KARE);
            let i = if z > 15 * KARE { 3 } else { [0, 1, 2, 1][(z / 3 % 4) as usize] };
            t.resim(px + 4, py + 3, CALISAN[i], false, |c| harf_rengi(c).map(|(r, _)| isikla(r, [0.95, 0.84, 0.74])));
            // Masa lambası
            t.kutu(px, py + ph - 2, pg, 2, 0x7b4a35);
            t.kutu(px + 1, py + 3, 4, 2, 0x4f7a55);
            t.kutu(px + 2, py + 5, 2, 1, 0xfffbe6);
            t.kutu(px + 1, py + 6, 1, 3, 0x4a3a35);
            // Önündeki çime düşen ışık
            for j in 0..6 {
                for i in -2..pg + 2 {
                    if bayer(px + i, taban + j) > 0.25 + j as f32 * 0.12 {
                        t.harman(px + i - j / 2, taban + 3 + j, SICAK, 0.30);
                    }
                }
            }
        } else {
            t.kutu(px, py, pg, ph, isikla(0x4d6478, a.isik));
            for i in 0..pg {
                if (i + 4) % 9 < 2 {
                    for j in 0..ph {
                        t.nokta(px + i - j / 3, py + j, isikla(0x7d95a3, a.isik));
                    }
                }
            }
        }
        t.kutu(px + if self.bekci == Hal::Calisiyor { 18 } else { pg / 2 }, py, 1, ph, koyu);
    }

    fn canlilar(&self, t: &mut Tuval, a: &An, u: i32) {
        // Taş duvar
        let tas = [0x4e4c57, 0x7c7675, 0xa1978c].map(|r| isikla(r, a.isik));
        let (dx, dy) = (t.g - 153, u + 4);
        for j in 0..6 {
            for i in 0..25 {
                let k = if (i + (j / 3) * 3) % 7 == 0 || j % 3 == 2 { 0 } else if j == 0 { 2 } else { 1 };
                if !(i == 0 && j == 0) {
                    t.nokta(dx + i, dy + j, tas[k]);
                }
            }
        }
        let boya = self.boya(a);
        let uyur = self.bekci == Hal::Calisiyor && self.kare > self.kedi_uyanik;
        if uyur {
            t.resim(dx, dy - 7, KEDI_UYUR[(self.kare / 14 % 2) as usize], false, &boya);
        } else {
            let z = self.kare % 60;
            let i = if z < 4 { 2 } else { [0, 1, 3, 1][(z / 7 % 4) as usize] };
            t.resim(dx + 1, dy - 11, KEDI_OTURUR[i], false, &boya);
        }
        let x = t.g - self.bx as i32;
        let yer = u + 3 + ((self.bx - KAPI) / 14.0) as i32;
        let nefes = (self.kare / 11 % 2) as usize;
        match self.bekci {
            Hal::Calisiyor => {}
            Hal::Molada => {
                let i = if self.kare % (8 * KARE) < 14 { 2 } else { nefes };
                t.resim(x - 3, dy - 12, BEKCI_OTURUR[i], false, &boya);
                // Çayın buğusu
                if i != 2 {
                    for s in 0..4 {
                        let sal = ((self.kare as f32 * 0.2 + s as f32 * 1.4).sin() * 1.2).round() as i32;
                        t.harman(x - 2 + sal, dy - 6 - s, 0xf4f4ee, 0.5 - s as f32 * 0.1);
                    }
                }
            }
            Hal::Bekliyor => {
                let evde = (self.bx - KAPI).abs() < 0.6;
                let yuruyor = !evde && (self.bx - DUVAR).abs() > 0.6;
                let r = if yuruyor { BEKCI_YURUR[(self.kare / 2 % 4) as usize] } else { BEKCI_AYAKTA[nefes] };
                t.resim(x - 4, yer - 16, r, yuruyor && self.saga, &boya);
            }
        }
    }

    fn martilar(&self, t: &mut Tuval, a: &An, u: i32) {
        if a.p > 0.14 && a.p < 0.9 {
            return;
        }
        let r = isikla(0xf4f2ea, a.isik.map(|v| v * 1.1));
        for m in 0..3 {
            let f = self.kare as f32 * (0.012 + m as f32 * 0.002) + m as f32 * 2.1;
            let x = t.g as f32 * 0.53 + f.cos() * (46.0 + m as f32 * 13.0);
            let y = u as f32 * 0.55 + (f * 1.7).sin() * 11.0 + m as f32 * 6.0;
            let suzul = (self.kare / 40 + m) % 3 == 0;
            let i = if suzul { 1 } else { ((self.kare + m * 5) / 2 % 4) as usize };
            t.resim(x as i32, y as i32, MARTI[i], false, |c| (c == b'w').then_some(r));
        }
    }
}

fn kaya_ortusu(t: &Tuval, u: i32) -> Vec<u8> {
    let mut ortu = vec![255; t.px.len()];
    for x in (t.g - 178).max(0)..t.g {
        let uzak = t.g - 1 - x;
        let Some(ust) = burun_ust(uzak) else { continue };
        for y in (u + ust).max(0)..t.y {
            // Kayaları çarpık bir ızgaranın en yakın merkezine göre yüzlere ayır.
            let (kx, ky) = {
                let egri = (y as f32 * 0.11).sin() * 2.0;
                ((x as f32 + egri + y as f32 * 0.35) / 23.0, (y as f32 - uzak as f32 * 0.16) / 12.0)
            };
            let (mut en, mut iki, mut hangi) = (9.0f32, 9.0f32, (0, 0, 0.0, 0.0));
            for j in -1..=1 {
                for i in -1..=1 {
                    let (gx, gy) = (kx.floor() as i32 + i, ky.floor() as i32 + j);
                    let (ox, oy) = (kx - gx as f32 - rast(gx - t.g, gy), ky - gy as f32 - rast(gx - t.g + 77, gy));
                    let m = ox * ox + oy * oy;
                    if m < en {
                        iki = en;
                        en = m;
                        hangi = (gx - t.g, gy, ox, oy);
                    } else if m < iki {
                        iki = m;
                    }
                }
            }
            let (hx, hy, ox, oy) = hangi;
            let derin = (y - u - ust) as f32;
            // Yüzün üstü ışık alır, altı gölgede kalır; arada keskin bir kırılma var.
            let kirik = oy + ox * 0.5 + (rast(hx, hy + 40) - 0.5) * 0.4;
            let yuz = if kirik < -0.12 { 3.0 } else if kirik < 0.30 { 2.0 } else { 1.0 };
            let mut s = yuz + (rast(hx, hy + 9) - 0.5) * 1.1 - ox * 0.5 - derin * 0.016;
            let aralik = iki.sqrt() - en.sqrt();
            if aralik < 0.05 || (aralik < 0.11 && oy > 0.1) {
                s = 0.0;
            }
            let i = (s + (bayer(x, y) - 0.5) * 0.45).round().clamp(0.0, 4.0) as usize;
            // Düz çıkıntılarda yosun ve ot
            let yosun = kirik < -0.30 && rast(hx, hy + 60) > 0.55 && uzak < 150;
            ortu[(y * t.g + x) as usize] = if yosun && i > 1 { 5 + (i as u8 - 2).min(1) } else { i as u8 };
        }
    }
    ortu
}

pub fn ufuk(t: &Tuval) -> i32 {
    t.y - 72
}

/// Karşı kıyıdaki evler: x, sudan yükseklik, en, boy.
fn evler() -> impl Iterator<Item = (i32, i32, i32, i32)> {
    let arka = (0..11).map(|i| (4 + i * 11 + (rast(i, 80) * 4.0) as i32, 7, 7 + (rast(i, 81) * 3.0) as i32, 3 + (rast(i, 82) * 3.0) as i32));
    let on = (0..13).map(|i| (1 + i * 10 + (rast(i, 83) * 3.0) as i32, 0, 7 + (rast(i, 84) * 3.0) as i32, 4 + (rast(i, 85) * 4.0) as i32));
    arka.filter(|e| !(58..80).contains(&(e.0 + 4))).chain(on)
}

/// Pencerelerin sabit ama karışık yanma sırası: x, sudan yükseklik.
fn pencereler() -> Vec<(i32, i32)> {
    let mut l: Vec<(i32, i32)> = evler()
        .flat_map(|(x, y, g, h)| (0..(g - 2 + 1) / 3).map(move |i| (x + 1 + i * 3, y + h - 1)))
        .collect();
    l.sort_by(|a, b| rast(a.0, a.1).total_cmp(&rast(b.0, b.1)));
    l
}
