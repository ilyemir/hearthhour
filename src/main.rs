mod arayuz;
mod cizim;
mod defter;
mod gecis;
mod resimler;
mod sayac;
mod ses;
mod tablo;
mod temalar;
mod tuval;

use arayuz::{Alanlar, Eylem, Panel};
use defter::Defter;
use cizim::{Durum, Hal, KARE, Sahne};
use sayac::{DUZENLER, Evre, Olay, Sayac};
use std::{num::NonZeroU32, rc::Rc, time::Duration, time::Instant};
use tuval::Tuval;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    keyboard::{Key, NamedKey},
    window::{CursorIcon, Fullscreen, UserAttentionType, Window, WindowId},
};

/// Tema adının ekranda kaldığı kare sayısı.
const UNVAN: i32 = 34;
/// Çalışırken fare bu kadar kare durursa menü çekilir.
const CEKILME: u64 = 4 * KARE;
const ARALIK: Duration = Duration::from_nanos(1_000_000_000 / KARE);

/// Pencereden bağımsız uygulama durumu.
struct Nobet {
    sayac: Sayac,
    defter: Defter,
    sahne: Box<dyn Sahne>,
    panel: Panel,
    alanlar: Alanlar,
    fare: (i32, i32),
    ses: ses::Ses,
    son_yedek: f64,
    dikkat: bool,
    kare: u64,
    son_kare: Tuval,
    gecis: Option<gecis::Gecis>,
    unvan: i32,
    /// Menüde seçili satır ve satırların işi.
    imlec: usize,
    menu: Vec<Eylem>,
    son_hareket: u64,
    /// Menünün görünürlüğü, 0..1.
    gorunur: f32,
    /// Tuvalin bir pikseli ekranda kaç piksel?
    olcek: i32,
    /// Ses kaydırıcısı sürüklenirken `(iz_x, iz_gen)`.
    ses_surukle: Option<(i32, i32)>,
}

impl Nobet {
    fn yeni(defter: Defter) -> Self {
        Nobet {
            sayac: Sayac::yeni(DUZENLER[defter.duzen]),
            sahne: {
                let mut s = temalar::kur(defter.tema);
                s.yerles(&Durum { gece: 0.0, fener: false, hal: Hal::Bekliyor, on_dakika: 0 });
                s
            },
            defter,
            panel: Panel::Yok,
            alanlar: vec![],
            fare: (-1, -1),
            ses: Default::default(),
            son_yedek: 0.0,
            dikkat: false,
            kare: 0,
            son_kare: Tuval::yeni(1, 1),
            gecis: None,
            unvan: 0,
            imlec: 0,
            menu: vec![],
            son_hareket: 0,
            gorunur: 1.0,
            olcek: 1,
            ses_surukle: None,
        }
    }

    fn durum(&self) -> Durum {
        let s = &self.sayac;
        let calisan = if s.evre == Evre::Calisma { s.gecen as u32 } else { 0 };
        Durum {
            gece: s.gece(),
            fener: s.evre == Evre::Calisma && s.akiyor,
            hal: match s.evre {
                Evre::Bekliyor => Hal::Bekliyor,
                Evre::Calisma => Hal::Calisiyor,
                Evre::Mola => Hal::Molada,
            },
            on_dakika: (self.defter.bugun() + calisan) / 600,
        }
    }

    fn zaman(&mut self, dt: f64) {
        let once = self.sayac.evre;
        match self.sayac.ilerle(dt) {
            Some(Olay::CalismaBitti(sn)) => {
                self.defter.calisma_ekle(sn);
                self.haber("Watch complete", "The sun is up. Your break has started.");
            }
            Some(Olay::MolaBitti) => self.haber("Break over", "Ready for another watch?"),
            None => {}
        }
        self.evre_gecisi(once);
        if self.sayac.evre == Evre::Calisma && self.sayac.gecen - self.son_yedek >= 30.0 {
            self.son_yedek = self.sayac.gecen;
            self.defter.suren_yaz(self.sayac.gecen);
        }
    }

    fn haber(&mut self, baslik: &str, metin: &str) {
        self.dikkat = true;
        if self.defter.ses {
            self.ses.can(self.defter.ses_seviye);
        }
        #[cfg(target_os = "linux")]
        if let Ok(mut c) = std::process::Command::new("notify-send").args(["-a", "Hearthhour", baslik, metin]).spawn() {
            std::thread::spawn(move || c.wait());
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (baslik, metin);
    }

    fn kare_ciz(&mut self, t: &mut Tuval) {
        self.sahne.olcek_kur(self.olcek);
        self.sahne.ciz(t, &self.durum());
        let kedi = self.sahne.dokunma(t);
        (self.alanlar, self.menu) = arayuz::ciz(t, &self.sayac, &self.defter, &self.panel, self.fare, kedi, self.kare, self.imlec, self.gorunur);
        if self.unvan > 0 {
            let u = self.unvan.min(UNVAN - self.unvan + 1) as f32 / 6.0;
            arayuz::unvan(t, self.defter.tema, u);
        }
        if let Some(g) = &self.gecis {
            g.uygula(t);
        }
        self.son_kare.clone_from(t);
    }

    /// Bir kare ilerler: sahne, geçiş, menünün çekilmesi.
    fn ilerle(&mut self) {
        let d = self.durum();
        self.sahne.ilerle(&d);
        self.kare += 1;
        self.unvan = (self.unvan - 1).max(0);
        if let Some(g) = &mut self.gecis {
            g.adim += 1;
            if g.bitti() {
                self.gecis = None;
            }
        }
        let gerek = !d.fener || self.ses_surukle.is_some() || self.kare < self.son_hareket + CEKILME;
        self.gorunur = (self.gorunur + if gerek { 0.25 } else { -0.12 }).clamp(0.0, 1.0);
    }

    /// Fare ya da tuş: menü geri gelir. Üstüne gelinen satır seçilir.
    fn hareket(&mut self) {
        self.son_hareket = self.kare;
        if let Some(e) = self.altindaki()
            && let Some(i) = self.menu.iter().position(|m| *m == e)
        {
            self.imlec = i;
        }
    }

    fn altindaki(&self) -> Option<Eylem> {
        let (x, y) = self.fare;
        self.alanlar.iter().rev().find(|((a, b, g, h), _)| x >= *a && y >= *b && x < a + g && y < b + h).map(|a| a.1)
    }

    fn yap(&mut self, e: Eylem) {
        let once = self.sayac.evre;
        self.yap_ic(e);
        self.evre_gecisi(once);
    }

    /// Evre değişince figürler yer değiştirir; kısa bir noktalı eriyiş bunu yumuşatır.
    fn evre_gecisi(&mut self, once: Evre) {
        if self.sayac.evre != once {
            self.imlec = 0;
            self.gecis = Some(gecis::Gecis::yeni(&self.son_kare, None));
        }
    }

    fn ses_ayarla(&mut self, yeni: f32, kaydet: bool) {
        let v = yeni.clamp(0.0, 1.0);
        self.defter.ses_seviye = v;
        if v > 0.005 && !self.defter.ses {
            self.defter.ses = true;
        }
        if kaydet {
            self.defter.ayar_yaz();
        }
    }

    fn yap_ic(&mut self, e: Eylem) {
        match e {
            Eylem::Dugme => {
                if self.sayac.evre == Evre::Bekliyor {
                    self.son_yedek = 0.0;
                }
                self.sayac.dugme();
            }
            Eylem::Mola => {
                if let Some(sn) = self.sayac.mola_ver() {
                    self.defter.calisma_ekle(sn);
                }
            }
            Eylem::Bitir => {
                if let Some(sn) = self.sayac.bitir() {
                    self.defter.calisma_ekle(sn);
                }
            }
            Eylem::DuzenSec(i) => {
                if self.sayac.evre == Evre::Bekliyor {
                    self.sayac.duzen = DUZENLER[i];
                    self.defter.duzen = i;
                    self.defter.ayar_yaz();
                }
            }
            Eylem::Ses => {
                self.defter.ses ^= true;
                self.defter.ayar_yaz();
            }
            Eylem::SesCubugu(iz_x, iz_g) => {
                let v = (self.fare.0 - iz_x) as f32 / iz_g.max(1) as f32;
                self.ses_ayarla(v, false);
            }
            Eylem::Tema => {
                self.defter.tema = (self.defter.tema + 1) % temalar::ADLAR.len();
                self.defter.ayar_yaz();
                self.sahne = temalar::kur(self.defter.tema);
                self.sahne.kare_kur(self.kare);
                self.sahne.yerles(&self.durum());
                self.gecis = Some(gecis::Gecis::yeni(&self.son_kare, Some(self.defter.tema)));
                self.unvan = UNVAN;
            }
            Eylem::DefterAc => self.panel = Panel::Defter,
            Eylem::DersAc => self.panel = Panel::Dersler { yazilan: String::new(), secili: self.defter.ders },
            Eylem::DersSec(i) => {
                let ad = self.defter.dersler[i].clone();
                self.defter.ders_sec(&ad);
                self.panel = Panel::Yok;
            }
            Eylem::DersSil(i) => {
                self.defter.ders_sil(i);
                self.panel = Panel::Dersler { yazilan: String::new(), secili: self.defter.ders };
            }
            Eylem::Kedi => self.sahne.dokun(),
            Eylem::Kapat => self.panel = Panel::Yok,
            Eylem::Hicbiri => {}
        }
    }

    fn tus(&mut self, k: &Key, metin: Option<&str>) {
        if let Panel::Dersler { yazilan, secili } = &mut self.panel {
            let l: Vec<usize> = arayuz::eslesen(&self.defter, yazilan).iter().map(|e| e.0).collect();
            match k {
                Key::Named(NamedKey::Escape) => self.panel = Panel::Yok,
                Key::Named(NamedKey::ArrowDown) => *secili = (*secili + 1).min(l.len().saturating_sub(1)),
                Key::Named(NamedKey::ArrowUp) => *secili = secili.saturating_sub(1),
                Key::Named(NamedKey::Backspace) => {
                    yazilan.pop();
                    *secili = 0;
                }
                Key::Named(NamedKey::Enter) => match l.get(*secili) {
                    Some(&i) => self.yap(Eylem::DersSec(i)),
                    None => {
                        let ad = yazilan.clone();
                        self.defter.ders_sec(&ad);
                        self.panel = Panel::Yok;
                    }
                },
                _ => {
                    for c in metin.unwrap_or("").chars().filter(|c| !c.is_control()) {
                        if yazilan.chars().count() < 40 {
                            yazilan.push(c);
                            *secili = 0;
                        }
                    }
                }
            }
            return;
        }
        let e = match k {
            Key::Named(NamedKey::Escape) => Eylem::Kapat,
            Key::Named(NamedKey::Tab) if self.panel == Panel::Defter => Eylem::Kapat,
            Key::Named(NamedKey::Tab) => Eylem::DefterAc,
            _ if self.panel != Panel::Yok => return,
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                let n = self.menu.len().max(1);
                let kay = if *k == Key::Named(NamedKey::ArrowDown) { 1 } else { n - 1 };
                self.imlec = (self.imlec.min(n - 1) + kay) % n;
                return;
            }
            Key::Named(NamedKey::Enter) => match self.menu.get(self.imlec.min(self.menu.len().saturating_sub(1))) {
                Some(&e) => e,
                None => return,
            },
            Key::Named(NamedKey::Space) => Eylem::Dugme,
            Key::Character(c) => match c.to_lowercase().as_str() {
                "m" => Eylem::Mola,
                "b" => Eylem::Bitir,
                "d" => Eylem::DersAc,
                "s" => Eylem::Ses,
                "t" => Eylem::Tema,
                "-" | "_" => {
                    self.ses_ayarla(self.defter.ses_seviye - 0.05, true);
                    return;
                }
                "+" | "=" => {
                    self.ses_ayarla(self.defter.ses_seviye + 0.05, true);
                    return;
                }
                "1" => Eylem::DuzenSec(0),
                "2" => Eylem::DuzenSec(1),
                "3" => Eylem::DuzenSec(2),
                _ => return,
            },
            _ => return,
        };
        if e == Eylem::DersAc && self.sayac.evre == Evre::Mola {
            return;
        }
        self.yap(e);
    }
}

/// Tam sayı ölçek: sahne en az 426x240 sığacak kadar büyütülür, kalan yer manzaraya eklenir.
fn olcek(g: u32, y: u32) -> u32 {
    (g / 426).min(y / 240).max(1)
}

type Yuzey = softbuffer::Surface<OwnedDisplayHandle, Rc<Window>>;

struct Uygulama {
    n: Nobet,
    pencere: Option<(Rc<Window>, Yuzey)>,
    tuval: Tuval,
    baglam: softbuffer::Context<OwnedDisplayHandle>,
    son: Instant,
    sonraki: Instant,
    gizli: bool,
    fiziksel: (f64, f64),
}

impl Uygulama {
    fn fare_guncelle(&mut self) {
        let Some((p, _)) = &self.pencere else { return };
        let b = p.inner_size();
        let k = olcek(b.width, b.height) as f64;
        self.n.fare = ((self.fiziksel.0 / k) as i32, (self.fiziksel.1 / k) as i32);
        let el = !matches!(self.n.altindaki(), None | Some(Eylem::Hicbiri | Eylem::Kapat));
        p.set_cursor(if el { CursorIcon::Pointer } else { CursorIcon::Default });
    }

    fn ciz(&mut self) -> Result<(), softbuffer::SoftBufferError> {
        let Some((p, yuzey)) = &mut self.pencere else { return Ok(()) };
        let b = p.inner_size();
        let (Some(g), Some(y)) = (NonZeroU32::new(b.width), NonZeroU32::new(b.height)) else { return Ok(()) };
        let k = olcek(b.width, b.height);
        let (tg, ty) = (b.width.div_ceil(k) as i32, b.height.div_ceil(k) as i32);
        if (self.tuval.g, self.tuval.y) != (tg, ty) {
            self.tuval = Tuval::yeni(tg, ty);
        }
        self.n.olcek = k as i32;
        self.n.kare_ciz(&mut self.tuval);
        yuzey.resize(g, y)?;
        let mut h = yuzey.buffer_mut()?;
        let (gw, k) = (b.width as usize, k as usize);
        let ince = self.n.sahne.ince();
        for (j, satir) in h.chunks_exact_mut(gw).enumerate() {
            satir_buyut(&self.tuval, ince.as_deref(), j, k, satir);
        }
        drop(ince);
        p.pre_present_notify();
        h.present()
    }
}

/// Ekranın `j`inci satırı: tuval büyütülür, işaretli pikseller sahnenin ince karesinden gelir.
fn satir_buyut(t: &Tuval, ince: Option<&Tuval>, j: usize, k: usize, hedef: &mut [u32]) {
    let y = j / k;
    let kaynak = &t.px[y * t.g as usize..(y + 1) * t.g as usize];
    let ince = ince.filter(|i| i.g == t.g * k as i32 && i.y == t.y * k as i32).map(|i| &i.px[j * i.g as usize..(j + 1) * i.g as usize]);
    for (x, (parca, r)) in hedef.chunks_mut(k).zip(kaynak).enumerate() {
        match ince {
            Some(i) if r & tuval::INCE != 0 => parca.copy_from_slice(&i[x * k..x * k + parca.len()]),
            _ => parca.fill(r & 0xff_ffff),
        }
    }
}

impl ApplicationHandler for Uygulama {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.pencere.is_some() {
            return;
        }
        #[allow(unused_mut)]
        let mut o = Window::default_attributes()
            .with_title("Hearthhour")
            .with_inner_size(LogicalSize::new(960, 540))
            .with_min_inner_size(LogicalSize::new(480, 270));
        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            o = o.with_name("hearthhour", "hearthhour");
        }
        let p = Rc::new(el.create_window(o).expect("could not open a window"));
        let y = softbuffer::Surface::new(&self.baglam, p.clone()).expect("could not create a drawing surface");
        self.pencere = Some((p, y));
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, o: WindowEvent) {
        match o {
            WindowEvent::CloseRequested => {
                // Süren çalışma kaybolmasın.
                self.n.yap(Eylem::Bitir);
                el.exit();
            }
            WindowEvent::Occluded(g) => self.gizli = g,
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.ciz() {
                    eprintln!("Draw error: {e}");
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.fiziksel = (position.x, position.y);
                self.fare_guncelle();
                if let Some((iz_x, iz_g)) = self.n.ses_surukle {
                    let v = (self.n.fare.0 - iz_x) as f32 / iz_g.max(1) as f32;
                    self.n.ses_ayarla(v, false);
                }
                self.n.hareket();
            }
            WindowEvent::CursorLeft { .. } => self.n.fare = (-1, -1),
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                if let Some(e) = self.n.altindaki() {
                    if let Eylem::SesCubugu(iz_x, iz_g) = e {
                        self.n.ses_surukle = Some((iz_x, iz_g));
                    }
                    self.n.yap(e);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                if self.n.ses_surukle.take().is_some() {
                    self.n.defter.ayar_yaz();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 24.0,
                };
                if dy.abs() > 0.01 && self.n.panel == Panel::Yok {
                    let adim = if dy > 0.0 { 0.03 } else { -0.03 };
                    self.n.ses_ayarla(self.n.defter.ses_seviye + adim, true);
                    self.n.son_hareket = self.n.kare;
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let tam_ekran = event.logical_key == Key::Named(NamedKey::F11);
                let ses_tusu = matches!(&event.logical_key, Key::Character(c) if matches!(c.as_str(), "-" | "_" | "+" | "="));
                if tam_ekran && let Some((p, _)) = &self.pencere {
                    let ac = p.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                    p.set_fullscreen(ac);
                } else if !event.repeat || ses_tusu || matches!(self.n.panel, Panel::Dersler { .. }) {
                    self.n.son_hareket = self.n.kare;
                    self.n.tus(&event.logical_key, event.text.as_deref());
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let simdi = Instant::now();
        if simdi >= self.sonraki {
            self.n.zaman((simdi - self.son).as_secs_f64());
            self.son = simdi;
            self.sonraki = (self.sonraki + ARALIK).max(simdi);
            self.n.ilerle();
            self.n.ses.ilerle(self.n.defter.ses && self.n.sayac.akiyor, self.n.defter.tema, self.n.defter.ses_seviye);
            if let Some((p, _)) = &self.pencere {
                if std::mem::take(&mut self.n.dikkat) {
                    p.request_user_attention(Some(UserAttentionType::Informational));
                }
                if !self.gizli {
                    p.request_redraw();
                }
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.sonraki));
    }
}

/// `hearthhour --shot <theme 0-4> out.png <idle|focus|clean|paused|break|log|subject|switch> <0..1> <frame> <width> <height> [scale]`
/// Pencere açmadan tek kare çizer; görsel denetim için.
fn goruntu(a: &[String]) -> Option<()> {
    // Sondaki isteğe bağlı sayı ölçektir: pencerede göründüğü gibi büyütür
    let (a, k) = if a.len() == 8 { (&a[..7], a[7].parse().ok().filter(|k| (1..=8).contains(k))?) } else { (a, 1) };
    let [tema, dosya, hal, gece, kare, g, y] = a else { return None };
    let gece: f64 = gece.parse().ok()?;
    let tema = tema.parse().ok().filter(|i| *i < temalar::ADLAR.len())?;
    let mut bos = Defter::bos();
    bos.tema = tema;
    let mut n = Nobet::yeni(bos);
    let gun = chrono::Local::now().date_naive();
    for (geri, saat, sn, ders) in [
        (6, 19, 3000, 0), (5, 20, 6900, 1), (4, 18, 1500, 3), (2, 21, 5400, 2), (2, 22, 3000, 0),
        (1, 17, 4500, 1), (0, 9, 3000, 0), (0, 11, 2820, 2), (0, 14, 1500, 1),
    ] {
        n.defter.kayitlar.push(defter::Kayit {
            bitis: (gun - chrono::Duration::days(geri)).and_hms_opt(saat, 12, 0)?,
            saniye: sn,
            ders: n.defter.dersler[ders].clone(),
        });
    }
    n.sayac.duzen = DUZENLER[1];
    n.olcek = k;
    if hal != "idle" {
        n.sayac.dugme();
        n.sayac.ilerle(gece * 3000.0);
    }
    match hal.as_str() {
        "paused" => n.sayac.dugme(),
        // Temiz görüntü: menü çekilmiş
        "clean" => n.gorunur = 0.0,
        "log" => n.panel = Panel::Defter,
        "subject" => n.panel = Panel::Dersler { yazilan: String::new(), secili: 1 },
        _ => {}
    }
    n.sahne.yerles(&n.durum());
    n.sahne.kare_kur(kare.parse().ok()?);
    let mut t = Tuval::yeni(g.parse().ok()?, y.parse().ok()?);
    n.kare_ciz(&mut t);
    if hal == "switch" {
        // Bu temadan sonrakine geçişin `kare`inci adımı
        n.yap(Eylem::Tema);
        for _ in 0..kare.parse().ok()? {
            n.ilerle();
        }
        n.kare_ciz(&mut t);
    }
    let mut buyuk = vec![0; (t.g * t.y * k * k) as usize];
    for (j, satir) in buyuk.chunks_exact_mut((t.g * k) as usize).enumerate() {
        satir_buyut(&t, n.sahne.ince().as_deref(), j, k as usize, satir);
    }
    let mut e = png::Encoder::new(std::fs::File::create(dosya).ok()?, (t.g * k) as u32, (t.y * k) as u32);
    e.set_color(png::ColorType::Rgb);
    let v: Vec<u8> = buyuk.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect();
    e.write_header().ok()?.write_image_data(&v).ok()
}

/// Her temanın kare başına çizim süresi; pencereye aktarma dahil değil.
fn olcum() {
    for (tema, ad) in temalar::ADLAR.iter().enumerate() {
        for calisiyor in [false, true] {
            let mut bos = Defter::bos();
            bos.tema = tema;
            let mut n = Nobet::yeni(bos);
            if calisiyor {
                n.yap(Eylem::Dugme);
                n.sayac.ilerle(700.0);
            }
            n.sahne.yerles(&n.durum());
            n.olcek = 4;
            let mut t = Tuval::yeni(480, 270);
            n.kare_ciz(&mut t);
            let bas = Instant::now();
            for _ in 0..240 {
                let d = n.durum();
                n.sahne.ilerle(&d);
                n.kare_ciz(&mut t);
            }
            let ms = bas.elapsed().as_secs_f64() * 1000.0 / 240.0;
            println!("{ad}, {}: {ms:.1} ms per frame, {:.1}% of one core", if calisiyor { "focusing" } else { "idle" }, ms * KARE as f64 / 10.0);
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().is_some_and(|k| k == "--bench") {
        return olcum();
    }
    if a.first().is_some_and(|k| k == "--shot") {
        if goruntu(&a[1..]).is_none() {
            eprintln!("Usage: hearthhour --shot <theme 0-4> out.png <idle|focus|clean|paused|break|log|subject|switch> <0..1> <frame> <width> <height> [scale]");
            std::process::exit(2);
        }
        return;
    }
    let el = EventLoop::new().expect("no window system found");
    let baglam = softbuffer::Context::new(el.owned_display_handle()).expect("could not start drawing");
    let simdi = Instant::now();
    let mut u = Uygulama {
        n: Nobet::yeni(Defter::ac()),
        pencere: None,
        tuval: Tuval::yeni(320, 180),
        baglam,
        son: simdi,
        sonraki: simdi,
        gizli: false,
        fiziksel: (-1.0, -1.0),
    };
    el.run_app(&mut u).expect("event loop stopped");
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn sahne_her_boyutta_ve_anda_cizilir() {
        for (i, (g, y)) in [(480, 270), (427, 240), (320, 180), (639, 180), (320, 700), (120, 90)].into_iter().enumerate() {
            for hal in 0..15 {
                let (tema, hal) = (hal / 3, hal % 3);
                let mut bos = Defter::bos();
                bos.tema = tema;
                let mut n = Nobet::yeni(bos);
                n.sayac.duzen = DUZENLER[0];
                if hal > 0 {
                    n.yap(Eylem::Dugme);
                    n.sayac.ilerle(if hal == 1 { 700.0 } else { 1500.0 });
                }
                n.sahne.yerles(&n.durum());
                n.sahne.kare_kur(9 * 60 * KARE + i as u64);
                n.kare_ciz(&mut Tuval::yeni(g, y));
            }
        }
    }

    /// Her temada tam bir tur: başla, çalış, molaya geç, bitir. Aradaki geçiş kareleri de çizilir.
    #[test]
    fn temalar_tam_tur_atar() {
        for tema in 0..temalar::ADLAR.len() {
            let mut bos = Defter::bos();
            bos.tema = tema;
            let mut n = Nobet::yeni(bos);
            let mut t = Tuval::yeni(200, 120);
            for e in [Eylem::Kedi, Eylem::Dugme, Eylem::Mola, Eylem::Bitir, Eylem::Tema] {
                if e == Eylem::Mola {
                    n.sayac.ilerle(700.0);
                }
                n.yap(e);
                for i in 0..90 {
                    n.ilerle();
                    if i < 24 || i % 18 == 0 {
                        n.kare_ciz(&mut t);
                    }
                }
            }
            assert_eq!(n.defter.tema, (tema + 1) % temalar::ADLAR.len());
            assert_eq!(n.defter.bugun(), 700);
        }
    }

    #[test]
    fn klavyeyle_yeni_ders_eklenir() {
        let mut n = Nobet::yeni(Defter::bos());
        n.tus(&Key::Character("d".into()), Some("d"));
        for c in ["Ç", "i", "z", "i", "m"] {
            n.tus(&Key::Character(c.into()), Some(c));
        }
        n.tus(&Key::Named(NamedKey::Enter), None);
        assert_eq!(n.defter.ders_adi(), "Çizim");
        assert!(n.panel == Panel::Yok);
    }

    #[test]
    fn tiklama_dugmeyi_bulur() {
        let mut n = Nobet::yeni(Defter::bos());
        n.kare_ciz(&mut Tuval::yeni(320, 180));
        n.fare = (30, 112);
        assert_eq!(n.altindaki(), Some(Eylem::Dugme));
        n.yap(Eylem::DefterAc);
        n.kare_ciz(&mut Tuval::yeni(320, 180));
        assert_eq!(n.altindaki(), Some(Eylem::Hicbiri));
        n.fare = (2, 2);
        assert_eq!(n.altindaki(), Some(Eylem::Kapat));
    }

    #[test]
    fn oklar_ve_enter_menuyu_gezer() {
        let mut n = Nobet::yeni(Defter::bos());
        n.kare_ciz(&mut Tuval::yeni(320, 180));
        n.tus(&Key::Named(NamedKey::ArrowDown), None);
        n.tus(&Key::Named(NamedKey::Enter), None);
        assert!(n.sayac.duzen == DUZENLER[1]);
        n.tus(&Key::Named(NamedKey::ArrowUp), None);
        n.tus(&Key::Named(NamedKey::Enter), None);
        assert!(n.sayac.evre == Evre::Calisma);
    }

    #[test]
    fn calisirken_menu_cekilir_fareyle_doner() {
        let mut n = Nobet::yeni(Defter::bos());
        let mut t = Tuval::yeni(320, 180);
        n.yap(Eylem::Dugme);
        for _ in 0..CEKILME + 20 {
            n.ilerle();
        }
        n.kare_ciz(&mut t);
        assert!(n.gorunur == 0.0 && n.menu.is_empty());
        n.hareket();
        n.ilerle();
        n.kare_ciz(&mut t);
        assert!(!n.menu.is_empty());
    }
}
