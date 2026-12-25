//! Elle dizilmiş küçük resimler. Harflerin renk karşılığı sahne.rs içindeki `boya`da.
pub type Resim = &'static [&'static str];

// Bekçi: sarı yağmurluk, lacivert bere, ak sakal. Sola (denize) bakar.
pub const BEKCI_AYAKTA: [Resim; 2] = [
    &["...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwte...", "..wwyyy..", ".yyyyyyY.", ".yyyyyyY.", ".yyYyyyY.", ".yyYyyyY.", ".eyyyyYY.", "..yyyyY..", "..yyyyY..", "..pp.pp..", "..pp.pp..", ".kkk.kkk."],
    &[".........", "...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwteyy.", ".ywwyyyY.", ".yyyyyyY.", ".yyYyyyY.", ".yyYyyyY.", ".eyyyyYY.", "..yyyyY..", "..yyyyY..", "..pp.pp..", "..pp.pp..", ".kkk.kkk."],
];
pub const BEKCI_YURUR: [Resim; 4] = [
    &["...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwte...", "..wwyyy..", ".yyyyyyY.", ".yyyyyyY.", "eyyYyyyY.", "..yyyyYY.", "..yyyyYe.", "..yyyyY..", "..yyyyY..", ".ppp.pp..", ".pp...pp.", "kkk...kk."],
    &[".........", "...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwteyy.", "..wwyyyY.", ".yyyyyyY.", ".yyYyyyY.", ".yeyyyYY.", "..yyyyY..", "..yyyyY..", "..yyyyY..", "...ppp...", "...pppk..", "..kkk...."],
    &["...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwte...", "..wwyyy..", ".yyyyyyY.", ".yyyyyyY.", ".yyYyyYY.", "..yyYyYe.", "..yyyyY..", "..yyyyY..", "..yyyyY..", "..PP.pp..", ".PP...pp.", "kkk...kk."],
    &[".........", "...nnn...", "..nnnnn..", "..NNNNN..", ".ettee...", ".wwwteyy.", "..wwyyyY.", ".yyyyyyY.", ".yyYyyyY.", ".yyYeyYY.", "..yyyyY..", "..yyyyY..", "..yyyyY..", "...ppp...", "...pppk..", "..kkk...."],
];
// Duvarda oturur, elinde çay bardağı.
pub const BEKCI_OTURUR: [Resim; 3] = [
    &["....nnn...", "...nnnnn..", "...NNNNN..", "..ettee...", "..wwwte...", "...wwyyy..", "..yyyyyyY.", "..yyyyyyY.", ".ceeyyyyY.", ".cyyyyyYY.", "..yyyyyYY.", ".pppppyY..", ".ppPPP....", ".pp.......", ".pp.......", "kkk......."],
    &["..........", "....nnn...", "...nnnnn..", "...NNNNN..", "..ettee...", "..wwwteyy.", "..ywwyyyY.", "..yyyyyyY.", ".ceeyyyyY.", ".cyyyyyYY.", "..yyyyyYY.", ".pppppyY..", ".ppPPP....", ".pp.......", ".pp.......", "kkk......."],
    &["....nnn...", "...nnnnn..", "...NNNNN..", "..ettee...", ".cceete...", ".ccwyyyy..", "..eyyyyyY.", "..yyyyyyY.", "...yyyyyY.", "..yyyyyYY.", "..yyyyyYY.", ".pppppyY..", ".ppPPP....", ".pp.......", ".pp.......", "kkk......."],
];

// Tekir kedi.
pub const KEDI_UYUR: [Resim; 2] = [
    &["..............", ".....ooooo....", "...ooOooOooo..", "o.oOooOooooo..", "ooooooooooooO.", "omomooooooooO.", ".mmmoooOOOOo.."],
    &[".....oooo.....", "....oOooOoo...", "...ooOooOooo..", "o.ooOooOooooo.", "oooooooooooOo.", "omomooooooooO.", ".mmmoooOOOOo.."],
];
pub const KEDI_OTURUR: [Resim; 4] = [
    &["o..o.......", "oooo.......", "ogog.......", "mmoo.......", ".mooo......", ".mooOo.....", ".mmooOo....", ".mmoOoo....", ".moooooo..o", ".m.o.ooo..o", ".m.o.ooooo."],
    &["o..o.......", "oooo.......", "ogog.......", "mmoo.......", ".mooo......", ".mooOo.....", ".mmooOo....", ".mmoOoo..o.", ".moooooo..o", ".m.o.ooo..o", ".m.o.ooooo."],
    &["o..o.......", "oooo.......", "oOoO.......", "mmoo.......", ".mooo......", ".mooOo.....", ".mmooOo....", ".mmoOoo.oo.", ".moooooo..o", ".m.o.ooo..o", ".m.o.ooooo."],
    &["o..o.......", "oooo.......", "ogog.......", "mmoo.......", ".mooo......", ".mooOo.....", ".mmooOo..oo", ".mmoOoo..o.", ".moooooo.o.", ".m.o.ooo.o.", ".m.o.ooooo."],
];

pub const MARTI: [Resim; 4] = [
    &["w.....w", ".ww.ww.", "...w..."],
    &[".......", "www.www", "...w..."],
    &[".......", "..www..", "ww...ww"],
    &[".......", "www.www", "...w..."],
];

pub const YUK_GEMISI: Resim = &[
    "........................kk......",
    "........................rr......",
    "...k....................ww......",
    "...k..................wwwwww....",
    "...k..................wLwLwL....",
    "...k...rrr.bbb.rrr....wwwwww....",
    "...k...rrr.bbb.rrr.bbbwLwLwLw...",
    "L..k...bbb.rrr.bbb.rrrwwwwwww..L",
    "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk",
    ".kkkkkkkkkkkkkkkkkkkkkkkkkkkkkk.",
    "..RRRRRRRRRRRRRRRRRRRRRRRRRRRR..",
];
pub const BALIKCI: Resim = &[
    ".......k........",
    ".......kk.......",
    ".......k.k......",
    ".......k..k.....",
    "....wwwk...k....",
    "....wLwk....k...",
    "....wwwk.....kL.",
    "bb..wwwk.....bb.",
    "bbbbbbbbbbbbbbb.",
    ".wwwwwwwwwwwww..",
    "..bbbbbbbbbbb...",
];
pub const YELKENLI: Resim = &[
    ".......k......",
    "......wk......",
    "......wk.w....",
    ".....wwk.ww...",
    ".....wwk.ww...",
    "....wwwk.www..",
    "...wwwwk.www..",
    "...wwwwk.wwww.",
    "..wwwwwk.wwww.",
    ".......k......",
    "bbbbbbbbbbbbb.",
    ".wwwwwwwwwww..",
];

pub const BALINA: [Resim; 4] = [
    &["..............", "..............", "..............", "..............", "..............", ".....qqqq.....", "...qqqqqqqq..."],
    &["..............", "..............", "..............", ".qq........qq.", "..qqqq..qqqq..", ".....qqqq.....", "......qq......"],
    &["qq..........qq", ".qqqq....qqqq.", "..qqqqqqqqqq..", ".....qqqq.....", "......qq......", "......qq......", ".....qqqq....."],
    &["..............", "qqq........qqq", ".qqqqq..qqqqq.", "...qqqqqqqq...", "......qq......", "......qq......", ".....qqqq....."],
];

// Çalışan bekçi: pencerenin içinden görünür, masaya eğik. Zemin ışığı ayrıca çizilir.
pub const CALISAN: [Resim; 4] = [
    &["......nnnn....", ".....nnnnnn...", ".....eeennn...", "....weeee.....", "....wwwyyyy...", ".f...yyyyyyy..", "ff..eyyyyyyyy.", "f.pppyyyyyyyy."],
    &["......nnnn....", ".....nnnnnn...", ".....eeennn...", "....weeee.....", "....wwwyyyy...", "..f..yyyyyyy..", ".ff.eyyyyyyyy.", ".fpppyyyyyyyy."],
    &["......nnnn....", ".....nnnnnn...", ".....eeennn...", "....weeee.....", "....wwwyyyy...", "...f.yyyyyyy..", "..ffeyyyyyyyy.", "..fppyyyyyyyy."],
    // Başını kaldırıp denize bakar.
    &[".....nnnn.....", "....nnnnnn....", "....eeennn....", "...eeeeee.....", "....wwwyy.....", ".....yyyyyyy..", "...eeyyyyyyyy.", ".ppppyyyyyyyy."],
];

pub const KAYIK: Resim = &[
    "bb......................",
    "bbw..................wbb",
    ".bbwwwwwwwwwwwwwwwwwwbb.",
    ".bbbbbbbbbbbbbbbbbbbbbb.",
    "..RRRRRRRRRRRRRRRRRRRR..",
    "...kkkkkkkkkkkkkkkkkk...",
];
