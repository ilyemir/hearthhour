//! Temaların ortam sesleri ve nöbet çanı. Ses aygıtı ancak gerekince açılır.
use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink};
use std::io::Cursor;

/// Tema sırasıyla: deniz, ateş, yağmur, tren, yağmur.
const ORTAM: [&[u8]; 5] = [
    include_bytes!("../assets/deniz.ogg"),
    include_bytes!("../assets/ates.ogg"),
    include_bytes!("../assets/yagmur.ogg"),
    include_bytes!("../assets/tren.ogg"),
    include_bytes!("../assets/yagmur.ogg"),
];

/// İnsan kulağına uygun yumuşak ses eğrisi: 0..1 kaydırıcı -> gerçek kazanç.
pub fn egri(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.001 { 0.0 } else { v.powf(2.6) * 0.65 }
}

pub struct Ses {
    cihaz: Option<(OutputStream, Sink)>,
    /// Çalmakta olan ortam sesinin teması.
    tema: Option<usize>,
    denendi: bool,
    seviye: f32,
    son_kazanc: f32,
}

impl Default for Ses {
    fn default() -> Self {
        Ses { cihaz: None, tema: None, denendi: false, seviye: 0.0, son_kazanc: -1.0 }
    }
}

impl Ses {
    fn ac(&mut self) {
        if self.denendi {
            return;
        }
        self.denendi = true;
        match OutputStreamBuilder::open_default_stream() {
            Ok(mut c) => {
                c.log_on_drop(false);
                let ortam = Sink::connect_new(c.mixer());
                ortam.set_volume(0.0);
                self.cihaz = Some((c, ortam));
            }
            Err(e) => eprintln!("No audio device, staying silent: {e}"),
        }
    }

    /// Her karede çağrılır; ses yumuşakça açılıp kapanır ve kaydırıcıyı anında izler.
    pub fn ilerle(&mut self, calsin: bool, tema: usize, ses_seviye: f32) {
        // Tema değiştiyse önce eskisi kısılır.
        let degisecek = self.tema != Some(tema);
        let acik = calsin && !(degisecek && self.seviye > 0.0);
        if calsin {
            self.ac();
        }
        let hedef = acik as u8 as f32;
        if let Some((c, ortam)) = &mut self.cihaz {
            if acik && degisecek {
                self.tema = Some(tema);
                *ortam = Sink::connect_new(c.mixer());
                ortam.set_volume(0.0);
                self.son_kazanc = 0.0;
                match Decoder::new_looped(Cursor::new(ORTAM[tema])) {
                    Ok(k) => ortam.append(k),
                    Err(e) => eprintln!("Could not decode ambience: {e}"),
                }
            }
            if self.seviye != hedef {
                self.seviye = (self.seviye + if acik { 0.03 } else { -0.08 }).clamp(0.0, 1.0);
            }
            let kazanc = self.seviye * self.seviye * egri(ses_seviye);
            if (kazanc - self.son_kazanc).abs() > 0.0004 || self.son_kazanc < 0.0 {
                self.son_kazanc = kazanc;
                ortam.set_volume(kazanc);
                if kazanc <= 0.0001 { ortam.pause() } else { ortam.play() }
            }
        }
    }

    pub fn can(&mut self, ses_seviye: f32) {
        self.ac();
        if let Some((c, _)) = &self.cihaz
            && let Ok(k) = Decoder::new(Cursor::new(&include_bytes!("../assets/can.ogg")[..]))
        {
            let s = Sink::connect_new(c.mixer());
            s.set_volume((egri(ses_seviye.max(0.28)) * 1.35).clamp(0.05, 0.72));
            s.append(k);
            s.detach();
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use rodio::Source;

    #[test]
    fn sesler_cozulur_ve_donguye_girer() {
        let can = Decoder::new(Cursor::new(&include_bytes!("../assets/can.ogg")[..])).unwrap();
        assert!(can.count() > 10_000);
        for o in ORTAM {
            let boy = Decoder::new(Cursor::new(o)).unwrap().count();
            let d = Decoder::new_looped(Cursor::new(o)).unwrap();
            assert!(boy > d.sample_rate() as usize * 5);
            assert_eq!(d.take(boy + 1000).count(), boy + 1000);
        }
    }

    #[test]
    fn ses_egrisi_yumusak_ve_artan() {
        assert_eq!(egri(0.0), 0.0);
        assert!(egri(0.25) > 0.0 && egri(0.25) < egri(0.50) && egri(0.50) < egri(1.0));
        assert!(egri(0.50) > 0.07 && egri(0.50) < 0.16);
    }

    /// Gerçek ses aygıtı ister: cargo test -- --ignored
    #[test]
    #[ignore]
    fn aygit_acilir() {
        let mut s = Ses::default();
        s.can(0.5);
        for tema in 0..ORTAM.len() {
            for _ in 0..24 {
                s.ilerle(true, tema, 0.5);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert!(s.cihaz.is_some() && s.tema == Some(tema) && s.seviye > 0.2);
        }
    }
}
