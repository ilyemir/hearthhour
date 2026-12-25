//! Zaman mantığı. Saat okumaz; geçen süreyi dışarıdan alır, bu yüzden test edilebilir.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Duzen {
    /// Sabit çalışma ve mola (dakika).
    Blok(u32, u32),
    /// İleri sayar; çalışılan sürenin beşte biri mola olur.
    Serbest,
}

pub const DUZENLER: [Duzen; 3] = [Duzen::Blok(25, 5), Duzen::Blok(50, 10), Duzen::Serbest];
/// Serbest düzende gecenin bitip günün doğduğu süre.
const SERBEST_GECE: f64 = 90.0 * 60.0;
/// Bundan kısa çalışmalar deftere yazılmaz.
pub const EN_KISA: f64 = 60.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Evre {
    Bekliyor,
    Calisma,
    Mola,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Olay {
    /// Çalışma süresi doldu; saniye cinsinden süresi.
    CalismaBitti(f64),
    MolaBitti,
}

pub struct Sayac {
    pub duzen: Duzen,
    pub evre: Evre,
    pub akiyor: bool,
    pub gecen: f64,
    mola: f64,
}

impl Sayac {
    pub fn yeni(duzen: Duzen) -> Self {
        Sayac { duzen, evre: Evre::Bekliyor, akiyor: false, gecen: 0.0, mola: 0.0 }
    }

    /// Başlat, duraklat, sürdür.
    pub fn dugme(&mut self) {
        match self.evre {
            Evre::Bekliyor => {
                self.evre = Evre::Calisma;
                self.gecen = 0.0;
                self.akiyor = true;
            }
            _ => self.akiyor = !self.akiyor,
        }
    }

    pub fn ilerle(&mut self, dt: f64) -> Option<Olay> {
        if !self.akiyor {
            return None;
        }
        self.gecen += dt.max(0.0);
        match (self.evre, self.duzen) {
            (Evre::Calisma, Duzen::Blok(is, _)) if self.gecen >= is as f64 * 60.0 => {
                let sure = is as f64 * 60.0;
                self.molaya_gec(sure);
                Some(Olay::CalismaBitti(sure))
            }
            (Evre::Mola, _) if self.gecen >= self.mola => {
                self.sifirla();
                Some(Olay::MolaBitti)
            }
            _ => None,
        }
    }

    fn molaya_gec(&mut self, calisilan: f64) {
        self.mola = match self.duzen {
            Duzen::Blok(is, mola) => (mola as f64 * 60.0) * (calisilan / (is as f64 * 60.0)).min(1.0),
            Duzen::Serbest => calisilan / 5.0,
        };
        self.evre = Evre::Mola;
        self.gecen = 0.0;
        self.akiyor = true;
    }

    fn sifirla(&mut self) {
        self.evre = Evre::Bekliyor;
        self.akiyor = false;
        self.gecen = 0.0;
    }

    /// Çalışmayı kesip hak edilen kadar mola başlatır; çalışılan saniyeyi döndürür.
    pub fn mola_ver(&mut self) -> Option<f64> {
        if self.evre != Evre::Calisma || self.gecen < EN_KISA {
            return None;
        }
        let g = self.gecen;
        self.molaya_gec(g);
        Some(g)
    }

    /// Her şeyi durdurur; çalışma evresindeyse çalışılan saniyeyi döndürür.
    pub fn bitir(&mut self) -> Option<f64> {
        let sonuc = (self.evre == Evre::Calisma).then_some(self.gecen);
        self.sifirla();
        sonuc
    }

    /// Ekranda gösterilecek saniye.
    pub fn gosterge(&self) -> u32 {
        let kalan = |hedef: f64| (hedef - self.gecen).max(0.0).ceil() as u32;
        match (self.evre, self.duzen) {
            (Evre::Mola, _) => kalan(self.mola),
            (_, Duzen::Blok(is, _)) => kalan(is as f64 * 60.0),
            (_, Duzen::Serbest) => self.gecen as u32,
        }
    }

    /// Gecenin neresindeyiz: 0 akşam, 1 gün doğumu.
    pub fn gece(&self) -> f32 {
        match (self.evre, self.duzen) {
            (Evre::Bekliyor, _) => 0.0,
            (Evre::Mola, _) => 1.0,
            (_, Duzen::Blok(is, _)) => (self.gecen / (is as f64 * 60.0)).min(1.0) as f32,
            (_, Duzen::Serbest) => (self.gecen / SERBEST_GECE).min(1.0) as f32,
        }
    }

    pub fn birikmis_mola(&self) -> u32 {
        (self.gecen / 5.0) as u32
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn blok_dolunca_molaya_sonra_beklemeye_gecer() {
        let mut s = Sayac::yeni(Duzen::Blok(25, 5));
        assert_eq!(s.gosterge(), 1500);
        s.dugme();
        assert_eq!(s.ilerle(1499.0), None);
        assert_eq!(s.gosterge(), 1);
        assert_eq!(s.ilerle(5.0), Some(Olay::CalismaBitti(1500.0)));
        assert_eq!((s.evre, s.gosterge()), (Evre::Mola, 300));
        assert_eq!(s.ilerle(300.0), Some(Olay::MolaBitti));
        assert_eq!((s.evre, s.akiyor), (Evre::Bekliyor, false));
    }

    #[test]
    fn duraklayinca_sure_islemez() {
        let mut s = Sayac::yeni(Duzen::Serbest);
        s.dugme();
        s.ilerle(100.0);
        s.dugme();
        s.ilerle(1000.0);
        assert_eq!(s.gosterge(), 100);
        s.dugme();
        s.ilerle(1.0);
        assert_eq!(s.gosterge(), 101);
    }

    #[test]
    fn serbest_molasi_beste_bir() {
        let mut s = Sayac::yeni(Duzen::Serbest);
        s.dugme();
        s.ilerle(3000.0);
        assert_eq!(s.mola_ver(), Some(3000.0));
        assert_eq!(s.gosterge(), 600);
    }

    #[test]
    fn yarida_kesilen_blok_orantili_mola_verir() {
        let mut s = Sayac::yeni(Duzen::Blok(50, 10));
        s.dugme();
        s.ilerle(1500.0);
        assert_eq!(s.mola_ver(), Some(1500.0));
        assert_eq!(s.gosterge(), 300);
    }

    #[test]
    fn bir_dakikadan_once_mola_yok() {
        let mut s = Sayac::yeni(Duzen::Serbest);
        s.dugme();
        s.ilerle(59.0);
        assert_eq!(s.mola_ver(), None);
        assert_eq!(s.evre, Evre::Calisma);
    }

    #[test]
    fn molada_bitirmek_calisma_yazmaz() {
        let mut s = Sayac::yeni(Duzen::Blok(25, 5));
        s.dugme();
        s.ilerle(1500.0);
        assert_eq!(s.bitir(), None);
        assert_eq!(s.evre, Evre::Bekliyor);
    }

    #[test]
    fn gece_ilerler() {
        let mut s = Sayac::yeni(Duzen::Blok(50, 10));
        assert_eq!(s.gece(), 0.0);
        s.dugme();
        s.ilerle(1500.0);
        assert!((s.gece() - 0.5).abs() < 1e-6);
    }
}
