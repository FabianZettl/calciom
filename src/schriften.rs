//! A font per competition (Fabian 29.12.2026): club names, headings and big numbers on a competition's page, card or TV
//! picture in a font of its own, everything else stays Barlow. Which one: `schrift` in assets/regeln/wettbewerbslook.toml,
//! the name of a font file: the person's (folder "schriften" beside "regeln"), a pack's ("schriften/…") or a built-in one.
use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const EINGEBAUT: [(&str, &[u8]); 12] = [
    ("Outfit-Bold.ttf", include_bytes!("../assets/fonts/Outfit-Bold.ttf")), // roh
    ("SairaSemiCondensed-Bold.ttf", include_bytes!("../assets/fonts/SairaSemiCondensed-Bold.ttf")), // roh
    ("RedHatDisplay-ExtraBold.ttf", include_bytes!("../assets/fonts/RedHatDisplay-ExtraBold.ttf")), // roh
    ("FamiljenGrotesk-Bold.ttf", include_bytes!("../assets/fonts/FamiljenGrotesk-Bold.ttf")), // roh
    ("EncodeSansCondensed-Bold.ttf", include_bytes!("../assets/fonts/EncodeSansCondensed-Bold.ttf")), // roh
    ("BigShouldersDisplay-ExtraBold.ttf", include_bytes!("../assets/fonts/BigShouldersDisplay-ExtraBold.ttf")), // roh
    ("TitilliumWeb-Bold.ttf", include_bytes!("../assets/fonts/TitilliumWeb-Bold.ttf")), // roh
    ("ArchivoNarrow-Bold.ttf", include_bytes!("../assets/fonts/ArchivoNarrow-Bold.ttf")), // roh
    (SOFIA[0], include_bytes!("../assets/fonts/SofiaSansCondensed-Bold.ttf")), // roh
    (SOFIA[1], include_bytes!("../assets/fonts/SofiaSansCondensed-ExtraBoldItalic.ttf")), // roh
    (SOFIA[2], include_bytes!("../assets/fonts/SofiaSansCondensed-Medium.ttf")), // roh
    (SOFIA[3], include_bytes!("../assets/fonts/SofiaSansCondensed-SemiBold.ttf")), // roh
];
/// The app's four cuts, in the order of the Barlow ones in Ui::setzen.
pub const KOPF: usize = 0;
pub const KURSIV: usize = 1;
pub const TEXT: usize = 2;
pub const HALB: usize = 3;
const SOFIA: [&str; 4] = ["SofiaSansCondensed-Bold.ttf", "SofiaSansCondensed-ExtraBoldItalic.ttf", "SofiaSansCondensed-Medium.ttf", "SofiaSansCondensed-SemiBold.ttf"]; // roh
static SOFIA_AN: AtomicBool = AtomicBool::new(false);
/// Settings › Display › "Font": Sofia Sans Condensed in place of Barlow.
pub fn sofia() -> bool { SOFIA_AN.load(Relaxed) }
pub fn sofia_setzen(an: bool) { SOFIA_AN.store(an, Relaxed); }
/// The font files to try for a text in this cut, before Barlow: headings and stage names in the competition's, then the app's.
pub fn wahl(schnitt: usize) -> [Option<&'static str>; 2] { [jetzt().filter(|_| schnitt <= KURSIV), sofia().then(|| SOFIA[schnitt])] }

static AN: AtomicBool = AtomicBool::new(true);
/// Settings › Display › "Font per competition".
pub fn an() -> bool { AN.load(Relaxed) }
pub fn setzen(an: bool) { AN.store(an, Relaxed); }

thread_local! { static FEST: Cell<Option<Option<&'static str>>> = const { Cell::new(None) }; }
/// Draws `f` in this font whatever page it is on (None: Barlow).
pub fn mit<R>(schrift: Option<&'static str>, f: impl FnOnce() -> R) -> R {
    let vorher = FEST.replace(Some(schrift));
    let r = f();
    FEST.set(vorher);
    r
}
/// The font file for what is drawn now: the one of `mit`, else of the competition's page; None: Barlow.
pub fn jetzt() -> Option<&'static str> {
    if !an() { return None; }
    FEST.get().unwrap_or_else(|| crate::ui::seite_stil().and_then(|s| s.schrift))
}

/// The person's own font files.
pub fn ordner() -> PathBuf { crate::game::save_dir().join("../schriften") } // roh

pub struct Schrift { pub bytes: Cow<'static, [u8]>, umriss: fontdue::Font, gross: OnceCell<fontdue::Font>, /** Size against Barlow Condensed, one for the whole font. */ pub groesse: f32 }
impl Schrift {
    /// Every character is there; else the whole text is drawn in the next font (`wahl`), at last Barlow.
    pub fn hat(&self, s: &str) -> bool { s.chars().all(|c| self.umriss.has_glyph(c)) }
    /// What macroquad moves letter pairs by when it draws but leaves out when it measures (fonts with a "kern" table).
    pub fn kerning(&self, s: &str, px: f32) -> f32 { s.chars().zip(s.chars().skip(1)).filter_map(|(a, b)| self.umriss.horizontal_kern(a, b, px)).sum() }
    /// The outlines fine enough for giant words (Ui::kursiv_riesig).
    pub fn gross(&self) -> &fontdue::Font {
        self.gross.get_or_init(|| fontdue::Font::from_bytes(&self.bytes[..], fontdue::FontSettings { scale: 400.0, ..Default::default() }).expect("read once already"))
    }
}
/// Reads a font by its file name; the person's folder comes first, then the packs, then the built-in ones.
pub fn lesen(name: &str, eigene: &Path) -> Result<Schrift, String> {
    // a plain file name only: rule files of packs must not reach outside the font folders
    if name.contains(['/', '\\', ':']) || !name.to_ascii_lowercase().ends_with(".ttf") { return Err("no .ttf file name".into()); } // roh
    let datei = Some(eigene.join(name)).filter(|p| p.is_file()).or_else(|| crate::pakete::datei(&format!("schriften/{name}"))); // roh
    let bytes = match datei {
        Some(p) => Cow::Owned(std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?),
        None => Cow::Borrowed(EINGEBAUT.iter().find(|x| x.0 == name).ok_or("no such font")?.1), // roh
    };
    let umriss = fontdue::Font::from_bytes(&bytes[..], fontdue::FontSettings::default())?;
    let groesse = crate::regeln::wert_oder("wettbewerbslook", "schriften").and_then(|s| s.get(name)).and_then(|x| x.as_f64()).map_or(1.0, |x| x.clamp(0.5, 1.5) as f32); // roh
    Ok(Schrift { bytes, umriss, gross: OnceCell::new(), groesse })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Career, Wo};
    fn leer() -> PathBuf { std::env::temp_dir().join("calciom-keine-schriften") } // roh

    /// Every font named in the rule file is there, has the letters of the clubs' names and a size of its own.
    #[test]
    fn jede_genannte_schrift_laedt() {
        let mut namen = std::collections::BTreeSet::new();
        for a in ["art", "liga", "pokal"] { for w in crate::regeln::wert("wettbewerbslook", a).as_object().unwrap().values() { namen.extend(w["schrift"].as_str()); } } // roh
        assert_eq!(namen.len(), 8, "{namen:?}");
        for n in namen {
            let s = lesen(n, &leer()).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(s.hat("1. FC KÖLN Beşiktaş ŁÓDŹ ČŘŽŠ Đ ÑÇÃ ȘȚ 0123456789 –:…»−'"), "{n}"); // roh
            assert!(s.groesse < 1.0 && s.kerning("AVATAR", 40.0) == 0.0, "{n}"); // roh
            assert!(s.gross().has_glyph('A'), "{n}");
        }
    }
    #[test]
    fn sofia_laedt_und_kennt_ihre_luecken() {
        for n in SOFIA {
            let s = lesen(n, &leer()).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(s.hat("Übersicht ŁÓDŹ Beşiktaş ΟΛΥΜΠΙΑΚΟΣ ήχος 45:48 √ –…»−€£$") && !s.hat("Ŝ") && !s.hat("Trần"), "{n}"); // roh
        }
        for z in ["Ŝ", "Trần"] { assert_eq!(crate::ui::zeichen(z), z); } // roh
    }
    #[test]
    fn fehlendes_zeichen_nimmt_barlow() {
        let s = lesen("Outfit-Bold.ttf", &leer()).unwrap(); // roh
        assert!(s.hat("Arsenal") && !s.hat("ΟΛΥΜΠΙΑΚΟΣ") && !s.hat("Arsenal ΟΛ")); // roh
    }
    #[test]
    fn eigene_fehlende_und_kaputte_datei() {
        let d = std::env::temp_dir().join(format!("calciom-schriften-{}", std::process::id())); // roh
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Eigene.ttf"), include_bytes!("../assets/fonts/BarlowCondensed-Bold.ttf")).unwrap(); // roh
        std::fs::write(d.join("Kaputt.ttf"), b"no font").unwrap(); // roh
        assert_eq!(lesen("Eigene.ttf", &d).unwrap().groesse, 1.0); // roh
        for n in ["Kaputt.ttf", "Fehlt.ttf", "", "../Eigene.ttf", "Outfit-Bold"] { assert!(lesen(n, &d).is_err(), "{n}"); } // roh
        std::fs::remove_dir_all(&d).unwrap();
    }
    /// The page's font, a fixed one over it, and none with the switch off (then everything is drawn as before).
    #[test]
    fn schalter_und_seite() {
        let mut c = Career::new(crate::world::testwelt(2), 0, "Test"); // roh
        let schrift = |c: &Career, key: &str, kind: u8, land: &str| crate::pages::wettbewerb_look(c, key, kind, land).schrift;
        assert_eq!(schrift(&c, "ENGLAND_D1_LEAGUE", 9, "England"), Some("Outfit-Bold.ttf")); // roh
        assert_eq!(schrift(&c, "", 1, ""), Some("RedHatDisplay-ExtraBold.ttf")); // roh
        assert_eq!(schrift(&c, "NT_wm", 9, ""), None); // roh
        // a cup without an own entry wears its country's first league's font, one without a country none
        c.world.leagues[0].key = "GERMANY_D1_LEAGUE".into(); // roh
        c.world.leagues[0].land = "Testland".into(); // roh
        c.world.leagues[0].stufe = 0;
        assert_eq!(schrift(&c, "x", 0, "Testland"), Some("SairaSemiCondensed-Bold.ttf")); // roh
        assert_eq!(schrift(&c, "x", 0, ""), None); // roh

        let vorher = crate::pages::look_an(&crate::pages::wo_look(&c, Wo::Liga(0)));
        assert_eq!(jetzt(), Some("SairaSemiCondensed-Bold.ttf")); // roh
        assert_eq!(mit(None, jetzt), None);
        assert_eq!(mit(Some("Eigene.ttf"), jetzt), Some("Eigene.ttf")); // roh
        setzen(false);
        let aus = (jetzt(), mit(Some("Eigene.ttf"), jetzt)); // roh
        setzen(true);
        assert_eq!(aus, (None, None));
        // the app's own font comes after the competition's, and only Barlow has the last characters
        assert_eq!(wahl(KOPF), [Some("SairaSemiCondensed-Bold.ttf"), None]); // roh
        sofia_setzen(true);
        let (kopf, text) = (wahl(KOPF), wahl(TEXT));
        sofia_setzen(false);
        assert_eq!((kopf, text), ([Some("SairaSemiCondensed-Bold.ttf"), Some(SOFIA[0])], [None, Some(SOFIA[2])])); // roh
        crate::ui::seite_setzen(vorher);
        assert_eq!(jetzt(), None);
    }
}
