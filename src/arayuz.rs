//! Sahnenin üstündeki yazılar, düğme ve iki panel (defter, dersler).
use crate::defter::{Defter, seviye, sure_yaz};
use crate::sayac::{DUZENLER, Duzen, Evre, Sayac};
use crate::tuval::*;
use chrono::Datelike;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Eylem {
    Dugme,
    Mola,
    Bitir,
    DuzenSec(usize),
    Ses,
    /// Ses kaydırıcısı: `(iz_x, iz_gen)`.
    SesCubugu(i32, i32),
    Tema,
    DefterAc,
    DersAc,
    DersSec(usize),
    DersSil(usize),
    Kedi,
    Kapat,
    /// Panelin boş yerine tıklandı.
    Hicbiri,
}

#[derive(Clone, PartialEq)]
pub enum Panel {
    Yok,
    Defter,
    Dersler { yazilan: String, secili: usize },
}

type Kutu = (i32, i32, i32, i32);
pub type Alanlar = Vec<(Kutu, Eylem)>;

/// Her temanın arayüz kılığı: çerçevesi sahnedeki malzemeden yapılmış gibidir.
struct Kilif {
    yazi: Renk,
    golge: Renk,
    vurgu: Renk,
    /// Menü ve pano zemini.
    ic: Renk,
    /// Seviye çubuğu: dolu, parlak, koyu.
    cubuk: [Renk; 3],
    kagit: Renk,
    cizgi: Renk,
    kenar: Renk,
    murekkep: Renk,
    soluk: Renk,
    kirmizi: Renk,
    secili: Renk,
    cerceve: Cerceve,
    tip: u8,
    /// Tema açılırken görünen alt yazı.
    alt: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum Cerceve {
    /// Halat sarılı pirinç
    Halat,
    /// Köşesi taşlı altın
    Altin,
    /// Çivili tahta
    Tahta,
    /// Emaye istasyon levhası
    Emaye,
    /// Neon tüp
    Tup,
}

const KILIFLAR: [Kilif; 5] = [
    Kilif { yazi: 0xf6eedb, golge: 0x0b1326, vurgu: 0xf9cf6a, ic: 0x16284a, cubuk: [0xf0b04a, 0xffe7a4, 0xa8702c], kagit: 0xd3ddd0, cizgi: 0xb4c6c0, kenar: 0xcf8f80, murekkep: 0x1d2f4d, soluk: 0x4a6072, kirmizi: 0xb0402f, secili: 0xf0cf7c, cerceve: Cerceve::Halat, tip: KALIN, alt: "Night watch by the sea" },
    Kilif { yazi: 0xf3e6c4, golge: 0x120f12, vurgu: 0xffc95c, ic: 0x231a2b, cubuk: [0xb5342c, 0xf08a5c, 0x6e2026], kagit: 0xe2cd9c, cizgi: 0xd0b680, kenar: 0xb48a4a, murekkep: 0x3b2418, soluk: 0x785838, kirmizi: 0x9c2b26, secili: 0xf5e2b0, cerceve: Cerceve::Altin, tip: GOTIK, alt: "A fire in the old ruins" },
    Kilif { yazi: 0xfdeccb, golge: 0x23120f, vurgu: 0xffd27c, ic: 0x6b412c, cubuk: [0xe58a62, 0xffc9a0, 0x9a4a36], kagit: 0xeadcc0, cizgi: 0xd6c3a2, kenar: 0x7fa598, murekkep: 0x40302f, soluk: 0x7b6560, kirmizi: 0xb8503c, secili: 0xf3c890, cerceve: Cerceve::Tahta, tip: KALIN, alt: "Rain outside, lamp inside" },
    Kilif { yazi: 0xf6faf4, golge: 0x080c16, vurgu: 0xffd880, ic: 0x1a3658, cubuk: [0xd65a48, 0xf6a084, 0x7a282c], kagit: 0xe8e6d4, cizgi: 0xcccdb8, kenar: 0xc9473c, murekkep: 0x1d3a58, soluk: 0x5c7480, kirmizi: 0xb93a32, secili: 0xf0cf8a, cerceve: Cerceve::Emaye, tip: KALIN, alt: "The last train is in no hurry" },
    Kilif { yazi: 0xd8f4e6, golge: 0x060b0e, vurgu: 0xffb48a, ic: 0x0c181c, cubuk: [0x5fe0b0, 0xd8fff0, 0x2c7a62], kagit: 0x14262b, cizgi: 0x1e363b, kenar: 0xff6a4d, murekkep: 0xc9f5e2, soluk: 0x7fa8a0, kirmizi: 0xff8264, secili: 0x28514f, cerceve: Cerceve::Tup, tip: DAKTILO, alt: "Last delivery of the night" },
];

/// Yazılana uyan dersler: (sıra, ad).
pub fn eslesen<'a>(d: &'a Defter, yazilan: &str) -> Vec<(usize, &'a str)> {
    let y = yazilan.trim().to_lowercase();
    d.dersler.iter().enumerate().filter(|(_, a)| a.to_lowercase().contains(&y)).map(|(i, a)| (i, a.as_str())).collect()
}

struct Cizer<'a> {
    k: &'static Kilif,
    t: &'a mut Tuval,
    fare: (i32, i32),
    alanlar: Alanlar,
}

impl Cizer<'_> {
    fn ustunde(&self, k: Kutu) -> bool {
        let (x, y) = self.fare;
        x >= k.0 && y >= k.1 && x < k.0 + k.2 && y < k.1 + k.3
    }
    fn metin(&mut self, x: i32, y: i32, s: &str, r: Renk) -> i32 {
        self.t.yazi_tipi(x, y, s, r, Some(self.k.golge), self.k.tip)
    }
    fn cerceve(&mut self, x: i32, y: i32, g: i32, h: i32, ic: Renk) {
        let golge = self.k.golge;
        let t = &mut *self.t;
        t.kutu(x + 2, y + 2, g, h, golge);
        match self.k.cerceve {
            Cerceve::Altin => {
                t.kutu(x, y, g, h, 0x3d2614);
                t.kutu(x + 1, y + 1, g - 2, h - 2, 0xd9a748);
                t.kutu(x + 1, y + h - 2, g - 2, 1, 0x94682a);
                t.kutu(x + g - 2, y + 1, 1, h - 2, 0x94682a);
                t.kutu(x + 2, y + 2, g - 4, h - 4, 0x3d2614);
                t.kutu(x + 3, y + 3, g - 6, h - 6, ic);
                for (kx, ky) in [(x, y), (x + g - 5, y), (x, y + h - 5), (x + g - 5, y + h - 5)] {
                    t.kutu(kx - 1, ky - 1, 7, 7, 0x3d2614);
                    t.kutu(kx, ky, 5, 5, 0xd9a748);
                    t.kutu(kx + 1, ky + 1, 3, 3, 0xffe7a0);
                    t.kutu(kx + 2, ky + 2, 2, 2, 0x9c2b26);
                }
            }
            Cerceve::Tahta => {
                t.kutu(x, y, g, h, 0x2a1714);
                t.kutu(x + 1, y + 1, g - 2, h - 2, 0xb0774a);
                t.kutu(x + 1, y + h - 3, g - 2, 2, 0x7a4a30);
                for j in 3..h - 3 {
                    for i in 3..g - 3 {
                        // Damarlar ve tahta araları
                        let n = crate::cizim::gurultu(i as f32 * 0.05 + (j / 15) as f32 * 7.0, j as f32 * 0.8);
                        let ek = j % 15 == 2 && h > 24;
                        let r = if ek { 0.55 } else if n > 0.72 { 0.18 } else { 0.0 };
                        t.nokta(x + i, y + j, karistir(ic, 0x2a1714, if ic == 0x6b412c { r } else { 0.0 }));
                    }
                }
                for (kx, ky) in [(x + 1, y + 1), (x + g - 3, y + 1), (x + 1, y + h - 3), (x + g - 3, y + h - 3)] {
                    t.kutu(kx, ky, 2, 2, 0x2a1714);
                    t.nokta(kx, ky, 0xe8d8c0);
                }
            }
            Cerceve::Emaye => {
                t.kutu(x + 1, y, g - 2, h, 0x080c16);
                t.kutu(x, y + 1, g, h - 2, 0x080c16);
                t.kutu(x + 1, y + 1, g - 2, h - 2, ic);
                // İçeride ince beyaz çerçeve, sol kenarda kırmızı şerit
                t.kutu(x + 3, y + 2, g - 6, 1, 0xe8f0ec);
                t.kutu(x + 3, y + h - 3, g - 6, 1, 0xe8f0ec);
                t.kutu(x + 2, y + 3, 1, h - 6, 0xe8f0ec);
                t.kutu(x + g - 3, y + 3, 1, h - 6, 0xe8f0ec);
                t.kutu(x + 1, y + 1, g - 2, 1, karistir(ic, 0xffffff, 0.35));
                // Çatlamış emaye ve pas
                t.kutu(x + g - 5, y + h - 2, 3, 1, 0x8a4a30);
                t.nokta(x + g - 3, y + h - 3, 0x8a4a30);
                t.nokta(x + 1, y + 1, 0x8a4a30);
            }
            Cerceve::Tup => {
                for j in 0..h {
                    for i in 0..g {
                        t.harman(x + i, y + j, ic, 0.90);
                    }
                }
                // İki tüp: üstte yeşim, altta mercan; uçları açık
                for (r, parlak, ust) in [(0x3f9f80, 0xc8ffe8, true), (0xc8503c, 0xffc8a8, false)] {
                    let (y0, x0, x1) = if ust { (y, x, x + g - 9) } else { (y + h - 1, x + 9, x + g) };
                    for i in x0..x1 {
                        t.nokta(i, y0, parlak);
                        t.harman(i, y0 + 1, r, 0.8);
                        t.harman(i, y0 - 1, r, 0.8);
                        if (i + y0) % 2 == 0 {
                            t.harman(i, y0 + if ust { 2 } else { -2 }, r, 0.5);
                        }
                    }
                    let (dx, d0, d1) = if ust { (x, y, y + h - 7) } else { (x + g - 1, y + 7, y + h) };
                    for j in d0..d1 {
                        t.nokta(dx, j, parlak);
                        t.harman(dx + 1, j, r, 0.8);
                        t.harman(dx - 1, j, r, 0.8);
                    }
                }
            }
            Cerceve::Halat => {
                t.kutu(x, y, g, h, 0x0b1326);
                t.kutu(x + 3, y + 3, g - 6, h - 6, ic);
                // Burgulu halat
                let mut boyar = |x: i32, y: i32, i: i32| {
                    t.nokta(x, y, [0xe8cf98, 0xc9a566, 0x8a6a3c][(i.rem_euclid(4)).min(2) as usize]);
                };
                for i in 1..g - 1 {
                    boyar(x + i, y, i);
                    boyar(x + i, y + 1, i + 1);
                    boyar(x + i, y + h - 1, i);
                    boyar(x + i, y + h - 2, i - 1);
                }
                for j in 1..h - 1 {
                    boyar(x, y + j, j);
                    boyar(x + 1, y + j, j + 1);
                    boyar(x + g - 1, y + j, j);
                    boyar(x + g - 2, y + j, j - 1);
                }
                for (kx, ky) in [(x, y), (x + g - 4, y), (x, y + h - 4), (x + g - 4, y + h - 4)] {
                    t.kutu(kx - 1, ky, 6, 4, 0x8a6a3c);
                    t.kutu(kx, ky - 1, 4, 6, 0x8a6a3c);
                    t.kutu(kx, ky, 3, 3, 0xe8cf98);
                }
            }
        }
    }

    /// Menü: seçili satırı temanın imleci gösterir.
    fn menu(&mut self, x: i32, y: i32, satirlar: &[(String, Eylem)], imlec: usize, kare: u64) {
        let g = 34 + satirlar.iter().map(|s| yazi_gen(&s.0, self.k.tip)).max().unwrap_or(0);
        let h = satirlar.len() as i32 * 15 + 9;
        self.cerceve(x, y, g, h, self.k.ic);
        for (i, (ad, e)) in satirlar.iter().enumerate() {
            let k = (x + 3, y + 4 + i as i32 * 15, g - 6, 15);
            let secili = i == imlec;
            let r = if secili { self.k.vurgu } else { self.k.yazi };
            self.metin(x + 24, k.1 - if self.k.tip == GOTIK { 2 } else { 1 }, ad, r);
            if secili {
                self.imlec(x + 6, k.1 + 3, kare);
            }
            self.alanlar.push((k, *e));
        }
    }

    fn imlec(&mut self, x: i32, y: i32, kare: u64) {
        let sal = (kare / 5 % 2) as i32;
        let resim = match self.k.cerceve {
            Cerceve::Altin => EL,
            Cerceve::Tahta => PATI,
            Cerceve::Emaye => BILET,
            Cerceve::Tup => OK,
            Cerceve::Halat => FENER,
        };
        let kirp = self.k.cerceve == Cerceve::Tup && kare % 11 == 0;
        self.t.resim(x + if self.k.cerceve == Cerceve::Tahta { 0 } else { sal }, y - if self.k.cerceve == Cerceve::Tahta { sal } else { 0 }, resim, false, |c| match c {
            _ if kirp => None,
            // El fenerinin gövdesi lacivertte kaybolmasın
            b'k' if self.k.cerceve == Cerceve::Halat => Some(0xc9a566),
            b'k' => Some(0x120f12),
            b'b' => Some(0xf6f0e2),
            b'g' => Some(0xb9b0a6),
            b'r' => Some(0xc0392f),
            b'p' => Some(0xf0a08c),
            b's' => Some(0xffd880),
            b'm' => Some(0xff8264),
            _ => None,
        });
    }

    /// Seviye yazısı ve tecrübe çubuğu.
    fn seviye(&mut self, x: i32, y: i32, saniye: u32) -> i32 {
        let (sv, m) = seviye(saniye);
        let bx = self.metin(x, y, &format!("Level {sv}"), self.k.yazi) + 6;
        const EN: i32 = 50;
        let [dolu, parlak, koyu] = self.k.cubuk;
        self.t.kutu(bx - 2, y + 4, EN + 4, 9, self.k.golge);
        self.t.kutu(bx - 1, y + 5, EN + 2, 7, karistir(self.k.vurgu, self.k.golge, 0.25));
        self.t.kutu(bx, y + 6, EN, 5, karistir(self.k.golge, self.k.ic, 0.4));
        let en = (m * EN as f32).round() as i32;
        self.t.kutu(bx, y + 6, en, 5, dolu);
        self.t.kutu(bx, y + 6, en, 1, parlak);
        self.t.kutu(bx, y + 10, en, 1, koyu);
        for i in 1..5 {
            self.t.kutu(bx + i * EN / 5, y + 6, 1, 5, self.k.golge);
        }
        self.alanlar.push(((x - 3, y, bx + EN + 5 - x, 17), Eylem::DefterAc));
        bx + EN
    }

    /// Küçük etiket düğme.
    fn etiket(&mut self, sag: i32, y: i32, s: &str, e: Eylem) -> i32 {
        let g = yazi_gen(s, self.k.tip) + 13;
        let k = (sag - g, y, g, 20);
        self.cerceve(k.0, k.1, g, 20, self.k.ic);
        let r = if self.ustunde(k) { self.k.vurgu } else { self.k.yazi };
        self.metin(k.0 + 7, y + if self.k.tip == GOTIK { 0 } else { 2 }, s, r);
        self.alanlar.push((k, e));
        k.0 - 4
    }

    /// Tema çerçeveli piksel ses kaydırıcısı (tıkla, sürükle veya tekerlekle çevir).
    fn ses_cubugu(&mut self, sag: i32, y: i32, acik: bool, seviye: f32) -> i32 {
        const G: i32 = 88;
        const IZ_G: i32 = 48;
        let k = (sag - G, y, G, 20);
        self.cerceve(k.0, k.1, G, 20, self.k.ic);
        let ust = self.ustunde(k);
        let (iz_x, iz_y) = (k.0 + 7, y + 8);
        let s = seviye.clamp(0.0, 1.0);
        let dolu_g = (s * IZ_G as f32).round() as i32;

        // Oyulmuş ray
        self.t.kutu(iz_x - 1, iz_y - 1, IZ_G + 2, 6, self.k.golge);
        self.t.kutu(iz_x, iz_y, IZ_G, 4, karistir(self.k.golge, self.k.ic, 0.45));
        let [dolu, parlak, koyu] = self.k.cubuk;
        if dolu_g > 0 {
            if acik {
                self.t.kutu(iz_x, iz_y, dolu_g, 4, dolu);
                self.t.kutu(iz_x, iz_y, dolu_g, 1, parlak);
                self.t.kutu(iz_x, iz_y + 3, dolu_g, 1, koyu);
            } else {
                self.t.kutu(iz_x, iz_y, dolu_g, 4, karistir(self.k.ic, self.k.golge, 0.35));
            }
        }
        // Çeyrek çentikleri
        for i in 1..4 {
            self.t.kutu(iz_x + i * IZ_G / 4, iz_y, 1, 4, self.k.golge);
        }
        // Sürükleme topuzu
        let tx = (iz_x + dolu_g - 2).clamp(iz_x - 1, iz_x + IZ_G - 4);
        self.t.kutu(tx - 1, y + 4, 7, 12, self.k.golge);
        let topuz = if !acik {
            karistir(self.k.yazi, self.k.ic, 0.55)
        } else if ust {
            self.k.vurgu
        } else {
            self.k.yazi
        };
        self.t.kutu(tx, y + 5, 5, 10, topuz);
        self.t.kutu(tx, y + 5, 5, 1, karistir(topuz, 0xffffff, 0.35));

        let pct = format!("{}%", (s * 100.0).round() as u32);
        let yazi_r = if !acik {
            karistir(self.k.yazi, self.k.ic, 0.50)
        } else if ust {
            self.k.vurgu
        } else {
            self.k.yazi
        };
        let pw = yazi_gen(&pct, NORMAL);
        self.t.yazi(k.0 + G - 5 - pw, y + 3, &pct, yazi_r, Some(self.k.golge));
        self.alanlar.push((k, Eylem::SesCubugu(iz_x, IZ_G)));
        k.0 - 4
    }
}

/// Menü imleçleri: eldiven, pati, bilet, ok, el feneri.
const EL: &[&str] = &[
    "...kkkk.......",
    ".kkbbbbkkkkkk.",
    "krkbbbbbbbbbbk",
    "krkbbbbbkkkkk.",
    "krkgbbbbbk....",
    "krkgbbbbk.....",
    ".kkggbbbk.....",
    "...kkkkk......",
];
const PATI: &[&str] = &[
    "...kk..kk....",
    "..kppkkppk...",
    ".kkppkkppkk..",
    "kppkkbbkkppk.",
    "kppkbbbbkppk.",
    ".kkbppppbkk..",
    ".kbppppppbk..",
    ".kbbppppbbk..",
    "..kkkkkkkk...",
];
const BILET: &[&str] = &[
    "kkkkkkkkkkkk..",
    "kssssksssssk..",
    "ksrrsssrrrsk..",
    ".kssskssssssk.",
    ".ksrssrrrrssk.",
    "kssssksssssk..",
    "ksrrssrrrssk..",
    "kkkkkkkkkkkk..",
];
const OK: &[&str] = &[
    "mm............",
    ".mmm..........",
    "...mmm........",
    ".....mm.......",
    "...mmm........",
    ".mmm..........",
    "mm......mmmmm.",
];
const FENER: &[&str] = &[
    "...kkkk.......",
    "..k....k......",
    "..kkkkkk......",
    "..ksbbsk......",
    ".ksbbbbsk.....",
    ".ksbbbbsk.....",
    "..ksbbsk......",
    ".kkkkkkkk.....",
];

/// Sahne üstündeki saat panosu ve menü. Menüde sırayla ne olduğu da döner.
/// `gorunur` değilken yalnızca saat kalır; sahne açılır.
#[allow(clippy::too_many_arguments)]
pub fn ciz(t: &mut Tuval, s: &Sayac, d: &Defter, p: &Panel, fare: (i32, i32), kedi: Kutu, kare: u64, imlec: usize, gorunur: f32) -> (Alanlar, Vec<Eylem>) {
    let (g, y) = (t.g, t.y);
    let k = &KILIFLAR[d.tema];
    let mut c = Cizer { k, t, fare, alanlar: vec![(kedi, Eylem::Kedi)] };
    if *p != Panel::Yok {
        // Panel açıkken arkadakiler tıklanmaz; dışarı tıklamak kapatır.
        c.alanlar = vec![((0, 0, g, y), Eylem::Kapat)];
        match p {
            Panel::Defter => defter_paneli(&mut c, d),
            Panel::Dersler { yazilan, secili } => ders_paneli(&mut c, d, yazilan, *secili),
            Panel::Yok => {}
        }
        return (c.alanlar, vec![]);
    }

    // Saat panosu
    let canli = if s.evre == Evre::Calisma { s.gecen as u32 } else { 0 };
    let ust = match s.evre {
        Evre::Mola => match d.tema {
            1 => "Break, sit by the fire",
            2 => "Break, the cat is up",
            3 => "Break, train is in",
            4 => "Break, rain stopped",
            _ => "Break, sun is up",
        }
        .to_string(),
        Evre::Calisma if !s.akiyor => "Paused".into(),
        Evre::Calisma if s.duzen == Duzen::Serbest => format!("{}, {} min earned", kisalt_tip(d.ders_adi(), 80, k.tip), s.birikmis_mola() / 60),
        _ => kisalt_tip(d.ders_adi(), 130, k.tip),
    };
    const X: i32 = 16;
    let uzun = if s.gosterge() >= 3600 { 112 } else { 74 };
    let seviye_gen = yazi_gen(&format!("Level {}", seviye(d.toplam() + canli).0), k.tip) + 58;
    let en = uzun.max(yazi_gen(&ust, k.tip)).max(seviye_gen) + 17;
    c.cerceve(8, 8, en, 64, k.ic);
    sure_ciz(c.t, X, 15, s.gosterge(), if s.evre == Evre::Calisma && !s.akiyor { karistir(k.yazi, k.ic, 0.55) } else { k.yazi }, k);
    c.metin(X, 37, &ust, if s.evre == Evre::Mola { k.vurgu } else { k.yazi });
    c.seviye(X, 52, d.toplam() + canli);
    if s.evre == Evre::Bekliyor {
        c.alanlar.push(((X - 4, 37, en - 8, 15), Eylem::DersAc));
    }

    // Menü ve etiketler, fare durunca noktalanarak kaybolur
    if gorunur <= 0.0 {
        return (c.alanlar, vec![]);
    }
    let temiz = (gorunur < 1.0).then(|| c.t.clone());
    let ana = if s.akiyor { "Pause" } else { "Resume" };
    let duzen = match s.duzen {
        Duzen::Blok(a, b) => format!("Timer {a}/{b}"),
        Duzen::Serbest => "Timer open".into(),
    };
    let sonraki = (DUZENLER.iter().position(|z| *z == s.duzen).unwrap_or(0) + 1) % DUZENLER.len();
    let gotik = k.tip == GOTIK;
    let satir: Vec<(String, Eylem)> = match s.evre {
        Evre::Bekliyor => vec![
            ("Start".into(), Eylem::Dugme),
            (duzen, Eylem::DuzenSec(sonraki)),
            (if gotik { "Pick quest" } else { "Subject" }.into(), Eylem::DersAc),
            (if gotik { "Journal" } else { "Log" }.into(), Eylem::DefterAc),
        ],
        Evre::Calisma if s.gecen >= crate::sayac::EN_KISA => vec![(ana.into(), Eylem::Dugme), ("Take break".into(), Eylem::Mola), ("Finish".into(), Eylem::Bitir)],
        Evre::Calisma => vec![(ana.into(), Eylem::Dugme), ("Finish".into(), Eylem::Bitir)],
        Evre::Mola => vec![(ana.into(), Eylem::Dugme), ("End break".into(), Eylem::Bitir)],
    };
    // Menü, sahnede bir şeyin durmadığı köşeye açılır; etiketler öteki köşeye
    let ses = if d.ses { "Sound" } else { "Muted" };
    let ad = crate::temalar::ADLAR[d.tema];
    let my = y - 17 - satir.len() as i32 * 15;
    if matches!(d.tema, 1..=3) {
        let en = 34 + satir.iter().map(|s| yazi_gen(&s.0, k.tip)).max().unwrap_or(0);
        c.menu(g - 8 - en, my, &satir, imlec.min(satir.len() - 1), kare);
        let en = |s: &str| yazi_gen(s, k.tip) + 13;
        let x = 8 + en(ad);
        c.etiket(x, y - 28, ad, Eylem::Tema);
        let sx = x + 4 + en(ses);
        c.etiket(sx, y - 28, ses, Eylem::Ses);
        c.ses_cubugu(sx + 4 + 88, y - 28, d.ses, d.ses_seviye);
    } else {
        c.menu(8, my, &satir, imlec.min(satir.len() - 1), kare);
        let x = c.etiket(g - 8, y - 28, ad, Eylem::Tema);
        let sx = c.etiket(x, y - 28, ses, Eylem::Ses);
        c.ses_cubugu(sx, y - 28, d.ses, d.ses_seviye);
    }
    if let Some(e) = temiz {
        for j in 0..y {
            for i in 0..g {
                if gorunur < bayer(i / 2, j / 2) {
                    c.t.nokta(i, j, e.al(i, j));
                }
            }
        }
    }
    (c.alanlar, satir.into_iter().map(|s| s.1).collect())
}

/// Tema açılırken ortada beliren ad levhası. `guc` 0..1.
pub fn unvan(t: &mut Tuval, tema: usize, guc: f32) {
    let k = &KILIFLAR[tema];
    let (ad, eski) = (crate::temalar::ADLAR[tema], t.clone());
    let en = (yazi_gen(ad, k.tip) * 2).max(yazi_gen(k.alt, k.tip)) + 30;
    let (g, y) = (t.g, t.y);
    let (x, uy) = ((g - en) / 2, y / 2 - 30);
    let mut c = Cizer { k, t, fare: (-1, -1), alanlar: vec![] };
    c.cerceve(x, uy, en, 54, k.ic);
    // Ad iki kat büyük basılır
    let mut buyuk = Tuval::yeni(yazi_gen(ad, k.tip) + 2, 17);
    buyuk.yazi_tipi(0, 0, ad, 1, None, k.tip);
    let bx = (g - buyuk.g * 2) / 2;
    for (kay, r) in [(1, k.golge), (0, k.vurgu)] {
        for j in 0..buyuk.y {
            for i in 0..buyuk.g {
                if buyuk.al(i, j) == 1 {
                    c.t.kutu(bx + i * 2 + kay, uy + 1 + j * 2 + kay, 2, 2, r);
                }
            }
        }
    }
    let ax = (g - yazi_gen(k.alt, k.tip)) / 2;
    c.metin(ax, uy + 33, k.alt, k.yazi);
    for j in 0..y {
        for i in 0..g {
            if guc < bayer(i / 2, j / 2) {
                t.nokta(i, j, eski.al(i, j));
            }
        }
    }
}

/// Seyir defteri sayfası: soluk yeşil çizgili kâğıt, kırmızı kenar çizgisi.
fn sayfa(c: &mut Cizer, g: i32, h: i32) -> (i32, i32) {
    let (x, y) = ((c.t.g - g) / 2, (c.t.y - h) / 2);
    for j in 0..c.t.y {
        for i in 0..c.t.g {
            if (i + j) % 2 == 0 {
                c.t.harman(i, j, c.k.golge, 0.6);
            }
        }
    }
    c.cerceve(x - 4, y - 4, g + 8, h + 8, c.k.kagit);
    for j in (22..h - 2).step_by(16) {
        c.t.kutu(x, y + j, g, 1, c.k.cizgi);
    }
    c.t.kutu(x + 14, y, 1, h, c.k.kenar);
    for j in [h / 4, h * 3 / 4] {
        c.t.kutu(x + 5, y + j, 4, 4, c.k.golge);
    }
    c.alanlar.push(((x, y, g, h), Eylem::Hicbiri));
    (x + 22, y + 6)
}

fn sagda(t: &mut Tuval, x: i32, y: i32, s: &str, r: Renk) {
    t.yazi(x - yazi_gen(s, NORMAL), y, s, r, None);
}

fn defter_paneli(c: &mut Cizer, d: &Defter) {
    const GUN: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];
    const G: i32 = 292;
    let (x, y) = sayfa(c, G, 152);
    let sag = x - 22 + G - 10;
    let ad = if c.k.tip == GOTIK { "Quest journal" } else { "Study log" };
    c.t.yazi_tipi(x, y, ad, c.k.murekkep, None, c.k.tip);
    let hafta = d.hafta();
    sagda(c.t, sag, y, &format!("{} in 7 days", sure_yaz(hafta.iter().map(|h| h.1).sum())), c.k.murekkep);

    // Haftalık çubuklar
    let tavan = hafta.iter().map(|h| h.1).max().unwrap_or(0).max(3600);
    let taban = y + 16 * 7 + 8;
    for (i, (gun, sn)) in hafta.iter().enumerate() {
        let bx = x + i as i32 * 12;
        let h = (*sn as f32 / tavan as f32 * 78.0).ceil() as i32;
        let renk = if i == 6 { c.k.kirmizi } else { c.k.murekkep };
        c.t.kutu(bx + 1, taban - h, 9, h, renk);
        if h == 0 {
            c.t.kutu(bx + 1, taban - 1, 9, 1, c.k.soluk);
        }
        let ad = GUN[gun.weekday().num_days_from_monday() as usize];
        c.t.yazi(bx + 6 - yazi_gen(ad, NORMAL) / 2, taban + 2, ad, if i == 6 { c.k.kirmizi } else { c.k.soluk }, None);
    }

    // Son çalışmalar, satır çizgilerine oturur
    let lx = x + 94;
    if d.kayitlar.is_empty() {
        for (i, s) in ["Nothing here yet.", "Any session over one", "minute lands here."].iter().enumerate() {
            c.t.yazi(lx, y + 16 * (i as i32 + 1), s, c.k.soluk, None);
        }
    }
    let bugun = chrono::Local::now().date_naive();
    for (i, k) in d.kayitlar.iter().rev().take(7).enumerate() {
        let ly = y + 16 * (i as i32 + 1);
        let zaman = if k.bitis.date() == bugun { k.bitis.format("%H:%M") } else { k.bitis.format("%d %b") };
        c.t.yazi(lx, ly, &zaman.to_string(), c.k.soluk, None);
        let sure = sure_yaz(k.saniye);
        let ad = kisalt(&k.ders, sag - lx - 44 - yazi_gen(&sure, NORMAL) - 6);
        c.t.yazi(lx + 44, ly, &ad, c.k.murekkep, None);
        sagda(c.t, sag, ly, &sure, c.k.murekkep);
    }
}

fn kisalt(s: &str, en: i32) -> String {
    kisalt_tip(s, en, NORMAL)
}

fn kisalt_tip(s: &str, en: i32, tip: u8) -> String {
    if yazi_gen(s, tip) <= en {
        return s.into();
    }
    let mut k = s.to_string();
    while !k.is_empty() && yazi_gen(&k, tip) + yazi_gen("…", tip) > en {
        k.pop();
    }
    k.trim_end().to_string() + "…"
}

fn ders_paneli(c: &mut Cizer, d: &Defter, yazilan: &str, secili: usize) {
    const G: i32 = 220;
    let (x, y) = sayfa(c, G, 152);
    let sag = x - 22 + G - 10;
    let ad = if c.k.tip == GOTIK { "What is your quest?" } else { "What are you studying?" };
    c.t.yazi_tipi(x, y, ad, c.k.murekkep, None, c.k.tip);
    let yazi = kisalt(yazilan, sag - x - 10);
    if yazilan.is_empty() {
        c.t.yazi(x + 4, y + 16, "Pick one or type a new one", c.k.soluk, None);
        c.t.kutu(x, y + 18, 1, 11, c.k.kirmizi);
    } else {
        let son = c.t.yazi(x, y + 16, &yazi, c.k.kirmizi, None);
        c.t.kutu(son + 1, y + 18, 1, 11, c.k.kirmizi);
    }
    let l = eslesen(d, yazilan);
    if l.is_empty() {
        c.t.yazi(x, y + 32, "Press Enter to add it", c.k.soluk, None);
    }
    let bas = secili.saturating_sub(5);
    for (satir, (n, (i, ad))) in l.iter().enumerate().skip(bas).take(6).enumerate() {
        let ly = y + 32 + satir as i32 * 16;
        let k = (x - 5, ly + 1, sag - x + 8, 15);
        let vurgu = n == secili || c.ustunde(k);
        if vurgu {
            c.t.kutu(k.0, k.1, k.2, k.3, c.k.secili);
        }
        c.t.yazi(x, ly, &kisalt(ad, sag - x - 34), c.k.murekkep, None);
        c.alanlar.push((k, Eylem::DersSec(*i)));
        if vurgu && d.dersler.len() > 1 {
            let w = yazi_gen("Del", NORMAL);
            sagda(c.t, sag, ly, "Del", c.k.kirmizi);
            c.alanlar.push(((sag - w - 3, ly + 1, w + 6, 15), Eylem::DersSil(*i)));
        }
    }
}

/// Saat rakamları: 12x20, kalın dikey, ince yatay, kırık köşe.
fn sure_ciz(t: &mut Tuval, x: i32, y: i32, sn: u32, r: Renk, k: &Kilif) {
    let s = if sn >= 3600 {
        format!("{}:{:02}:{:02}", sn / 3600, sn / 60 % 60, sn % 60)
    } else {
        format!("{:02}:{:02}", sn / 60, sn % 60)
    };
    for (kay, renk) in [(1, k.golge), (0, r)] {
        let mut x = x + kay;
        for h in s.bytes() {
            if h == b':' {
                t.kutu(x, y + kay + 5, 3, 3, renk);
                t.kutu(x, y + kay + 13, 3, 3, renk);
                x += 6;
            } else {
                rakam(t, x, y + kay, h - b'0', renk, k.tip == GOTIK);
                match k.cerceve {
                    // Yapraklı gösterge: ortadan bölünür
                    Cerceve::Emaye if kay == 0 => t.kutu(x - 1, y + 10, 14, 1, k.ic),
                    // Tüp rakamlar: içi açık, araları kesik
                    Cerceve::Tup if kay == 0 => {
                        for j in (1..20).step_by(2) {
                            for i in 0..12 {
                                if t.al(x + i, y + j) == renk {
                                    t.nokta(x + i, y + j, karistir(renk, 0x5fe0b0, 0.65));
                                }
                            }
                        }
                    }
                    _ => {}
                }
                x += 15;
            }
        }
    }
}

fn rakam(t: &mut Tuval, x: i32, y: i32, n: u8, r: Renk, gotik: bool) {
    const SOL_U: Kutu = (0, 0, 4, 11);
    const SOL_A: Kutu = (0, 9, 4, 11);
    const SAG_U: Kutu = (8, 0, 4, 11);
    const SAG_A: Kutu = (8, 9, 4, 11);
    const UST: Kutu = (0, 0, 12, 3);
    const ORTA: Kutu = (1, 9, 10, 2);
    const ALT: Kutu = (0, 17, 12, 3);
    let parca: &[Kutu] = match n {
        0 => &[SOL_U, SOL_A, SAG_U, SAG_A, UST, ALT],
        1 => &[(5, 0, 4, 20), (3, 2, 2, 3), (2, 3, 1, 2), (2, 17, 10, 3)],
        2 => &[UST, SAG_U, ORTA, SOL_A, ALT, (0, 3, 3, 3)],
        3 => &[UST, SAG_U, (4, 9, 7, 2), SAG_A, ALT, (0, 3, 3, 2), (0, 15, 3, 2)],
        4 => &[(0, 0, 4, 12), (0, 11, 12, 3), (7, 5, 4, 15)],
        5 => &[UST, SOL_U, ORTA, SAG_A, ALT, (0, 15, 3, 2)],
        6 => &[UST, SOL_U, SOL_A, ORTA, SAG_A, ALT],
        7 => &[UST, (8, 3, 4, 4), (7, 6, 4, 4), (6, 9, 4, 4), (5, 12, 4, 8)],
        8 => &[SOL_U, SOL_A, SAG_U, SAG_A, UST, ORTA, ALT],
        _ => &[UST, SOL_U, SAG_U, ORTA, SAG_A, ALT, (0, 15, 3, 2)],
    };
    // Yuvarlatılacak köşeler: sol üst, sağ üst, sol alt, sağ alt
    let kose = match n {
        1 | 4 => [false; 4],
        2 => [true, true, false, false],
        5 => [false, false, true, true],
        7 => [false; 4],
        _ => [true; 4],
    };
    // 3 ve 8'in beli, 5 ve 6'nın omzu
    let bel = |i: i32, j: i32| match n {
        3 | 8 => (i == 11 || (i == 0 && n == 8)) && (9..11).contains(&j),
        2 => (i == 11 && j == 10) || (i == 0 && j == 9),
        5 => (i == 11 && j == 9) || (i == 0 && j == 10),
        6 => i == 11 && j == 9,
        9 => i == 0 && j == 10,
        _ => false,
    };
    for &(kx, ky, g, h) in parca {
        for j in ky..ky + h {
            for i in kx..kx + g {
                let u = (i.min(11 - i), j.min(19 - j));
                let q = (i > 5) as usize + 2 * (j > 9) as usize;
                if !(kose[q] && u.0 + u.1 < if gotik { 4 } else { 2 }) && !bel(i, j) {
                    t.nokta(x + i, y + j, r);
                }
            }
        }
    }
    if gotik {
        // Dikeylerin ortasında baklava çıkıntılar, uçlarda sivri kıymıklar
        let yanlar: &[(i32, i32)] = match n {
            0 => &[(-1, 9), (12, 9)],
            1 => &[(4, 9), (9, 9)],
            2 => &[(12, 5), (-1, 14)],
            3 => &[(12, 5), (12, 14)],
            4 => &[(-1, 6), (11, 17)],
            5 => &[(-1, 6), (12, 14)],
            6 => &[(-1, 9), (12, 14)],
            7 => &[(12, 4), (4, 15)],
            8 => &[(-1, 5), (12, 5), (-1, 14), (12, 14)],
            _ => &[(-1, 5), (12, 9)],
        };
        for &(i, j) in yanlar {
            t.kutu(x + i, y + j, 1, 2, r);
        }
    }
}
