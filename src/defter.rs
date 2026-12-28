//! Diskteki kayıtlar. Hepsi düz metin: elle açılıp okunabilir, düzeltilebilir.
use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use std::{collections::HashMap, fs, io::Write, path::PathBuf};

const BICIM: &str = "%Y-%m-%d %H:%M";

#[derive(Clone, Debug, PartialEq)]
pub struct Kayit {
    pub bitis: NaiveDateTime,
    pub saniye: u32,
    pub ders: String,
}

impl Kayit {
    fn satir(&self) -> String {
        format!("{}\t{}\t{}\n", self.bitis.format(BICIM), self.saniye, self.ders)
    }
    fn oku(s: &str) -> Option<Kayit> {
        let mut p = s.splitn(3, '\t');
        Some(Kayit {
            bitis: NaiveDateTime::parse_from_str(p.next()?, BICIM).ok()?,
            saniye: p.next()?.parse().ok()?,
            ders: cevir(p.next()?.trim()).to_string(),
        })
    }
}

pub struct Defter {
    dizin: Option<PathBuf>,
    pub kayitlar: Vec<Kayit>,
    pub dersler: Vec<String>,
    pub ders: usize,
    pub duzen: usize,
    pub tema: usize,
    pub ses: bool,
    pub ses_seviye: f32,
}

fn veri_dizini() -> Option<PathBuf> {
    let ev = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    // Eski adla tutulan kayıtlar varsa orada kalınır, kimse çalışmasını kaybetmesin.
    if let Some(eski) = ev("HOME").map(|p| p.join(".local/share/nobet")).filter(|p| p.join("ayar.txt").exists() && ev("HEARTHHOUR_DIR").is_none()) {
        return Some(eski);
    }
    ev("HEARTHHOUR_DIR")
        .or_else(|| ev("XDG_DATA_HOME").map(|p| p.join("hearthhour")))
        .or_else(|| ev("LOCALAPPDATA").map(|p| p.join("hearthhour")))
        .or_else(|| ev("HOME").map(|p| p.join(".local/share/hearthhour")))
}

/// İlk sürümün hazır dersleri Türkçeydi; eski kayıtlar İngilizce adla sürer.
fn cevir(ad: &str) -> &str {
    match ad {
        "Matematik" => "Maths",
        "Fizik" => "Physics",
        "Kimya" => "Chemistry",
        "Türkçe" => "Turkish",
        _ => ad,
    }
}

impl Defter {
    /// Diske dokunmayan boş defter (test ve ekran görüntüsü için).
    pub fn bos() -> Self {
        let dersler = ["Maths", "Physics", "Reading", "Writing"].map(String::from).to_vec();
        Defter { dizin: None, kayitlar: vec![], dersler, ders: 0, duzen: 0, tema: 0, ses: true, ses_seviye: 0.45 }
    }

    pub fn ac() -> Self {
        Self::dizinden(veri_dizini())
    }

    fn dizinden(dizin: Option<PathBuf>) -> Self {
        let mut d = Defter { dizin, ..Self::bos() };
        let Some(yol) = d.dizin.clone() else { return d };
        if let Err(e) = fs::create_dir_all(&yol) {
            eprintln!("Cannot open data folder ({}): {e}", yol.display());
        }
        let oku = |ad: &str| fs::read_to_string(yol.join(ad)).unwrap_or_default();
        d.kayitlar = oku("defter.tsv").lines().filter_map(Kayit::oku).collect();
        let ayar = oku("ayar.txt");
        let ayar: HashMap<&str, &str> = ayar.lines().filter_map(|l| l.split_once('=')).collect();
        if let Some(l) = ayar.get("dersler") {
            let l: Vec<String> = l.split('\t').filter(|s| !s.is_empty()).map(String::from).collect();
            if !l.is_empty() {
                d.dersler = l.iter().map(|s| cevir(s).to_string()).collect();
            }
        }
        let sayi = |k: &str| ayar.get(k).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        d.ders = sayi("ders").min(d.dersler.len() - 1);
        d.duzen = sayi("duzen").min(2);
        d.tema = sayi("tema").min(crate::temalar::ADLAR.len() - 1);
        d.ses = ayar.get("ses") != Some(&"0");
        d.ses_seviye = ayar
            .get("ses_seviye")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(0.0, 1.0))
            .unwrap_or(0.45);
        // Program çalışma sürerken kapandıysa yarım kalan süreyi deftere geçir.
        if let Some(k) = oku("suren.tsv").lines().next().and_then(Kayit::oku) {
            d.ekle(k);
        }
        d.suren_sil();
        d
    }

    fn yaz(&self, ad: &str, icerik: &str) {
        let Some(yol) = &self.dizin else { return };
        let gecici = yol.join(format!("{ad}.yeni"));
        if let Err(e) = fs::write(&gecici, icerik).and_then(|_| fs::rename(&gecici, yol.join(ad))) {
            eprintln!("Cannot write {ad}: {e}");
        }
    }

    pub fn ayar_yaz(&self) {
        self.yaz(
            "ayar.txt",
            &format!(
                "ses={}\nses_seviye={:.3}\nduzen={}\ntema={}\nders={}\ndersler={}\n",
                self.ses as u8,
                self.ses_seviye.clamp(0.0, 1.0),
                self.duzen,
                self.tema,
                self.ders,
                self.dersler.join("\t")
            ),
        );
    }

    pub fn ders_adi(&self) -> &str {
        &self.dersler[self.ders]
    }

    fn simdiki(&self, saniye: f64) -> Kayit {
        Kayit { bitis: Local::now().naive_local(), saniye: saniye as u32, ders: self.ders_adi().into() }
    }

    /// Süren çalışmanın anlık yedeği.
    pub fn suren_yaz(&self, saniye: f64) {
        self.yaz("suren.tsv", &self.simdiki(saniye).satir());
    }

    pub fn suren_sil(&self) {
        if let Some(y) = &self.dizin {
            let _ = fs::remove_file(y.join("suren.tsv"));
        }
    }

    pub fn calisma_ekle(&mut self, saniye: f64) {
        if saniye >= crate::sayac::EN_KISA {
            self.ekle(self.simdiki(saniye));
        }
        self.suren_sil();
    }

    fn ekle(&mut self, k: Kayit) {
        if let Some(y) = &self.dizin {
            let sonuc = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(y.join("defter.tsv"))
                .and_then(|mut f| f.write_all(k.satir().as_bytes()));
            if let Err(e) = sonuc {
                eprintln!("Cannot save session: {e}");
            }
        }
        self.kayitlar.push(k);
    }

    /// Adı verilen dersi seçer, yoksa ekler.
    pub fn ders_sec(&mut self, ad: &str) {
        let ad = ad.replace(['\t', '\n'], " ").trim().to_string();
        if ad.is_empty() {
            return;
        }
        self.ders = self.dersler.iter().position(|d| *d == ad).unwrap_or_else(|| {
            self.dersler.push(ad);
            self.dersler.len() - 1
        });
        self.ayar_yaz();
    }

    pub fn ders_sil(&mut self, i: usize) {
        if self.dersler.len() > 1 && i < self.dersler.len() {
            self.dersler.remove(i);
            if self.ders > i || self.ders == self.dersler.len() {
                self.ders -= 1;
            }
            self.ayar_yaz();
        }
    }

    pub fn gun_toplami(&self, gun: NaiveDate) -> u32 {
        self.kayitlar.iter().filter(|k| k.bitis.date() == gun).map(|k| k.saniye).sum()
    }

    pub fn toplam(&self) -> u32 {
        self.kayitlar.iter().map(|k| k.saniye).sum()
    }

    pub fn bugun(&self) -> u32 {
        self.gun_toplami(Local::now().date_naive())
    }

    /// Bugün dahil son yedi gün, eskiden yeniye.
    pub fn hafta(&self) -> [(NaiveDate, u32); 7] {
        let bugun = Local::now().date_naive();
        std::array::from_fn(|i| {
            let g = bugun - Duration::days(6 - i as i64);
            (g, self.gun_toplami(g))
        })
    }
}

/// Toplam çalışmadan seviye ve bir sonrakine ilerleme (0..1).
/// Her seviye bir öncekinden bir saat uzun sürer: 1, 3, 6, 10... saatte atlanır.
pub fn seviye(saniye: u32) -> (u32, f32) {
    let (mut s, mut kalan) = (1, saniye);
    while kalan >= s * 3600 {
        kalan -= s * 3600;
        s += 1;
    }
    (s, kalan as f32 / (s * 3600) as f32)
}

/// 3900 -> "1 h 5 min"
pub fn sure_yaz(sn: u32) -> String {
    match (sn / 3600, sn / 60 % 60) {
        (0, d) => format!("{d} min"),
        (s, 0) => format!("{s} h"),
        (s, d) => format!("{s} h {d} min"),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nobet-test-{}-{ad}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn kayit_diske_gidip_gelir() {
        let y = gecici("kayit");
        let mut d = Defter::dizinden(Some(y.clone()));
        d.ders_sec("İngilizce çeviri");
        d.ses_seviye = 0.34;
        d.ayar_yaz();
        d.calisma_ekle(1500.0);
        d.calisma_ekle(20.0); // çok kısa, yazılmamalı
        let d2 = Defter::dizinden(Some(y.clone()));
        assert_eq!(d2.kayitlar.len(), 1);
        assert_eq!((d2.kayitlar[0].saniye, d2.ders_adi()), (1500, "İngilizce çeviri"));
        assert_eq!(d2.bugun(), 1500);
        assert!((d2.ses_seviye - 0.34).abs() < 0.002);
        fs::remove_dir_all(y).unwrap();
    }

    #[test]
    fn yarim_kalan_calisma_bir_kez_kurtarilir() {
        let y = gecici("suren");
        Defter::dizinden(Some(y.clone())).suren_yaz(700.0);
        assert_eq!(Defter::dizinden(Some(y.clone())).kayitlar.len(), 1);
        assert_eq!(Defter::dizinden(Some(y.clone())).kayitlar.len(), 1);
        fs::remove_dir_all(y).unwrap();
    }

    #[test]
    fn bozuk_satir_atlanir() {
        assert_eq!(Kayit::oku("çöp"), None);
        assert_eq!(Kayit::oku("2026-12-25 14:00\tabc\tFizik"), None);
        assert!(Kayit::oku("2026-12-25 14:00\t60\tFizik").is_some());
    }

    #[test]
    fn ders_silince_secim_kaymaz() {
        let mut d = Defter::bos();
        d.ders = 2;
        d.ders_sil(0);
        assert_eq!(d.ders_adi(), "Reading");
        d.ders = 2;
        d.ders_sil(2);
        assert_eq!(d.ders_adi(), "Reading");
    }

    #[test]
    fn seviye_artar() {
        assert_eq!(seviye(0), (1, 0.0));
        assert_eq!(seviye(3600), (2, 0.0));
        assert_eq!(seviye(2 * 3600), (2, 0.5));
        assert_eq!(seviye(3 * 3600), (3, 0.0));
    }

    #[test]
    fn sure_metni() {
        assert_eq!(sure_yaz(59), "0 min");
        assert_eq!(sure_yaz(3900), "1 h 5 min");
        assert_eq!(sure_yaz(7200), "2 h");
    }
}
