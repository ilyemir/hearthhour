mod fener;
mod kedi;
mod neon;
mod palettes;
mod sovalye;
mod tren;

use crate::cizim::Sahne;

pub const ADLAR: [&str; 5] = ["Lighthouse", "Knight", "Cat", "Station", "City"];

pub fn kur(i: usize) -> Box<dyn Sahne> {
    match i {
        1 => Box::new(sovalye::Sovalye::yeni()),
        2 => Box::new(kedi::Kedi::yeni()),
        3 => Box::new(tren::Tren::yeni()),
        4 => Box::new(neon::Neon::yeni()),
        _ => Box::new(fener::Fener::yeni()),
    }
}
