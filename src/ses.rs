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

#[derive(Default)]
pub struct Ses {
    cihaz: Option<(OutputStream, Sink)>,
    /// Çalmakta olan ortam sesinin teması.
    tema: Option<usize>,
    denendi: bool,
    seviye: f32,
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

    /// Her karede çağrılır; ses yumuşakça açılıp kapanır.
    pub fn ilerle(&mut self, calsin: bool, tema: usize) {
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
                match Decoder::new_looped(Cursor::new(ORTAM[tema])) {
                    Ok(k) => ortam.append(k),
                    Err(e) => eprintln!("Could not decode ambience: {e}"),
                }
            }
            if self.seviye == hedef {
                return;
            }
            self.seviye = (self.seviye + if acik { 0.03 } else { -0.08 }).clamp(0.0, 1.0);
            ortam.set_volume(self.seviye * self.seviye * 0.7);
            if self.seviye == 0.0 { ortam.pause() } else { ortam.play() }
        }
    }

    pub fn can(&mut self) {
        self.ac();
        if let Some((c, _)) = &self.cihaz
            && let Ok(k) = Decoder::new(Cursor::new(&include_bytes!("../assets/can.ogg")[..]))
        {
            let s = Sink::connect_new(c.mixer());
            s.set_volume(0.6);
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

    /// Gerçek ses aygıtı ister: cargo test -- --ignored
    #[test]
    #[ignore]
    fn aygit_acilir() {
        let mut s = Ses::default();
        s.can();
        for tema in 0..ORTAM.len() {
            for _ in 0..24 {
                s.ilerle(true, tema);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert!(s.cihaz.is_some() && s.tema == Some(tema) && s.seviye > 0.2);
        }
    }
}
