//! The person's own folder of player photos (Fabian 24.12.), Settings › Display: `<FM ID>.png`, also in subfolders. Only
//! read and only shown in CalcioM: nothing is copied, nothing goes into the game. The IDs come from the player values
//! pack (spielerwerte.rs), which knows name, club, age, nation and height of every ID; whoever is not clearly one of
//! them, and every player the game made up, keeps the picture he had. The person's own upload (eigenfoto.rs) stays first.
//! Reading the folder, matching and decoding run in threads, the page never waits for a file.
use crate::game::Career;
use crate::spielerwerte::Quelle;
use crate::world::World;
use image::RgbaImage;
use crate::ui::{Foto, Inhalt};
use macroquad::prelude::{FilterMode, Texture2D};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

/// Folders below the picked one that are read; links to folders are not followed (no loops).
const TIEFE: usize = 4;
/// Longest edge of a photo in memory, and how many are kept (together at most about 80 MB).
const KANTE: u32 = 256;
const BEHALTEN: usize = 300;
/// Photos asked for and not decoded yet: the rows of a fast scroll do not pile up.
const OFFEN: usize = 64;

/// What the settings show below the buttons.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Stand { #[default] Aus, Liest, OrdnerFehlt, PaketFehlt, Da { fotos: usize, spieler: usize } }
static STAND: Mutex<Stand> = Mutex::new(Stand::Aus);
pub fn stand() -> Stand { *STAND.lock().unwrap() }

// ---------------------------------------------------------------- the setting
static ORDNER: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);
fn datei() -> PathBuf { crate::game::save_dir().join("../fotoordner.txt") } // roh
/// The picked folder; CALCIOM_FOTOORDNER for previews.
pub fn ordner() -> Option<PathBuf> {
    ORDNER.lock().unwrap().get_or_insert_with(|| std::env::var("CALCIOM_FOTOORDNER").ok().or_else(|| std::fs::read_to_string(datei()).ok()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).map(PathBuf::from)).clone()
}
pub fn setzen(p: Option<PathBuf>) {
    let _ = std::fs::create_dir_all(crate::game::save_dir());
    let _ = match &p { Some(p) => std::fs::write(datei(), p.display().to_string()), None => std::fs::remove_file(datei()) };
    *ORDNER.lock().unwrap() = Some(p);
}

// ---------------------------------------------------------------- which player has which ID
/// What the match needs of a player, copied for the thread.
struct Kopf { id: u32, name: String, verein: String, alter: Option<u8>, groesse: Option<u16>, nat: String, pos: usize, koerper: [u8; 5], live: bool }
/// A player the game made up (youth, regen): his body is the one `koerper_erzeugen` gives his id, whatever position he
/// has learned since. The players a live start adds are real. Slow (hashes), so only asked in the thread.
fn erfunden(k: &Kopf) -> bool { !k.live && k.koerper[0] > 0 && crate::pesdb::POS.iter().any(|x| crate::world::koerper_erzeugen(k.id, x) == k.koerper) }
/// The players as they were when the list was made (24.11.2026, in the first season): younger by the seasons since,
/// at the club of their first season.
fn koepfe(w: &World) -> Vec<Kopf> {
    let mut nat: HashMap<u16, String> = HashMap::new();
    w.players.iter().map(|p| Kopf {
        id: p.id, name: p.name.clone(),
        verein: p.profil.laufbahn.iter().find(|l| l.0 == 0).map(|l| l.1.clone()).or_else(|| Some(w.clubs.get(usize::try_from(p.team).ok()?)?.name.clone())).unwrap_or_default(),
        alter: (p.age as u32).checked_sub(w.season).map(|a| a as u8), groesse: (p.profil.koerper[0] > 0).then_some(p.profil.koerper[0] as u16),
        nat: nat.entry(p.nat).or_insert_with(|| crate::nationen::englisch(&crate::nationen::name(w, p.nat))).clone(),
        pos: crate::pesdb::pos_index(&p.pos) as usize, koerper: p.profil.koerper, live: p.profil.espn > 0,
    }).collect()
}
/// Player id → FM ID, only where it is certain; an ID that fits two players belongs to neither.
fn zuordnen(q: &Quelle, koepfe: &[Kopf]) -> HashMap<u32, u32> {
    let m: HashMap<u32, u32> = koepfe.iter().filter_map(|k| Some((k, q.uid(&k.name, &k.verein, k.alter?, k.groesse, &k.nat, k.pos)?))).filter(|x| !erfunden(x.0)).map(|(k, u)| (k.id, u)).collect();
    let mut zahl: HashMap<u32, u32> = HashMap::new();
    for u in m.values() { *zahl.entry(*u).or_default() += 1; }
    m.into_iter().filter(|x| zahl[&x.1] == 1).collect()
}

// ---------------------------------------------------------------- the folder
/// How many photos (`<number>.png`) lie in the folder, and the files of the wanted IDs; of two with the same ID the one
/// further up. Only names are read. `weiter` false: another folder or career has taken over.
fn lesen(ordner: &Path, gesucht: &HashSet<u32>, weiter: &dyn Fn() -> bool) -> (usize, HashMap<u32, PathBuf>) {
    let (mut n, mut m) = (0, HashMap::new());
    let mut ebene = vec![ordner.to_path_buf()];
    for _ in 0..=TIEFE {
        let mut naechste = vec![];
        for d in &ebene {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                if !weiter() { return (n, m); }
                if e.file_type().is_ok_and(|t| t.is_dir()) { naechste.push(e.path()); continue; }
                let p = PathBuf::from(e.file_name());
                if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) { continue; } // roh
                let Some(id) = p.file_stem().and_then(|s| s.to_str()).filter(|s| s.bytes().all(|b| b.is_ascii_digit())).and_then(|s| s.parse::<u32>().ok()) else { continue };
                n += 1;
                if gesucht.contains(&id) { m.entry(id).or_insert_with(|| e.path()); }
            }
        }
        naechste.sort();
        ebene = naechste;
    }
    (n, m)
}
fn suchen(ordner: &Path, liste: Option<String>, koepfe: &[Kopf], weiter: &dyn Fn() -> bool) -> (Stand, HashMap<u32, PathBuf>) {
    if !ordner.is_dir() { return (Stand::OrdnerFehlt, HashMap::new()); }
    let Some(liste) = liste else { return (Stand::PaketFehlt, HashMap::new()) };
    let ids = zuordnen(&Quelle::neu("FMInside", crate::spielerwerte::fm_lesen(&liste).1), koepfe); // roh
    let (fotos, dateien) = lesen(ordner, &ids.values().copied().collect(), weiter);
    let m: HashMap<u32, PathBuf> = ids.into_iter().filter_map(|(p, u)| Some((p, dateien.get(&u)?.clone()))).collect();
    (Stand::Da { fotos, spieler: m.len() }, m)
}

/// Career, folder and state of the packs a search was made for.
type Fuer = (String, Option<PathBuf>, u32);
thread_local! { static LAUF: RefCell<Option<(Fuer, Receiver<(Stand, HashMap<u32, PathBuf>)>)>> = const { RefCell::new(None) }; }
static NUMMER: AtomicU32 = AtomicU32::new(0);
/// Once per frame: the photos of the open career when they changed. Another career, folder or pack: none at first (ids
/// mean other players there), then those of the new search.
pub fn takt(c: &Career) -> Option<HashMap<u32, PathBuf>> {
    let fuer = (c.save_name.clone(), ordner(), crate::pakete::STAND.load(Ordering::SeqCst));
    LAUF.with(|l| {
        let mut l = l.borrow_mut();
        if let Some((_, rx)) = l.as_ref().filter(|x| x.0 == fuer) {
            let (s, m) = rx.try_recv().ok()?;
            *STAND.lock().unwrap() = s;
            return Some(m);
        }
        let (tx, rx) = channel();
        let nr = NUMMER.fetch_add(1, Ordering::SeqCst) + 1;
        *STAND.lock().unwrap() = if fuer.1.is_some() { Stand::Liest } else { Stand::Aus };
        if let Some(o) = fuer.1.clone() {
            let k = koepfe(&c.world);
            std::thread::spawn(move || { let _ = tx.send(suchen(&o, crate::pakete::echt(crate::spielerwerte::FM_DATEI), &k, &|| NUMMER.load(Ordering::SeqCst) == nr)); });
        }
        *l = Some((fuer, rx));
        Some(HashMap::new())
    })
}

// ---------------------------------------------------------------- the pictures
/// A photo ready to show (its visible part: a wide empty edge would make the face small) and what it shows as
/// `ui::foto_aus` gives it. None: broken, far too large, tiny or empty (the limits of eigenfoto.rs).
fn bild(p: &Path) -> Option<(RgbaImage, Inhalt)> {
    let z = crate::eigenfoto::ganz(&crate::eigenfoto::laden(p).ok()?, KANTE);
    let i = crate::ui::foto_inhalt(z.width() as usize, z.height() as usize, &z);
    Some((z, i))
}
/// The folder's photos of the open career: files by player id, and the textures of those shown lately.
pub struct Fotos { dateien: HashMap<u32, PathBuf>, tex: RefCell<HashMap<u32, Option<Foto>>>, reihe: VecDeque<u32>, offen: Cell<usize>, auftrag: Sender<(u32, PathBuf)>, fertig: Receiver<(u32, PathBuf, Option<(RgbaImage, Inhalt)>)> }
impl Default for Fotos {
    fn default() -> Self {
        let (auftrag, rx) = channel::<(u32, PathBuf)>();
        let (tx, fertig) = channel();
        std::thread::spawn(move || for (id, p) in rx { let b = bild(&p); if tx.send((id, p, b)).is_err() { return; } });
        Fotos { dateien: HashMap::new(), tex: Default::default(), reihe: VecDeque::new(), offen: Cell::new(0), auftrag, fertig }
    }
}
impl Fotos {
    pub fn setzen(&mut self, m: HashMap<u32, PathBuf>) { self.dateien = m; self.tex.borrow_mut().clear(); self.reihe.clear(); }
    /// Outer None: no photo in the folder; inner None: it is being read.
    pub fn foto(&self, id: u32) -> Option<Option<Foto>> {
        let p = self.dateien.get(&id)?;
        if let Some(t) = self.tex.borrow().get(&id) { return Some(t.clone()); }
        if self.offen.get() < OFFEN && self.auftrag.send((id, p.clone())).is_ok() { self.offen.set(self.offen.get() + 1); self.tex.borrow_mut().insert(id, None); }
        Some(None)
    }
    /// Once per frame: a few decoded photos become textures; a broken file is forgotten, so the usual photo shows.
    pub fn abholen(&mut self) {
        for (id, p, b) in self.fertig.try_iter().take(6).collect::<Vec<_>>() {
            self.offen.set(self.offen.get() - 1);
            if self.dateien.get(&id) != Some(&p) || !matches!(self.tex.borrow().get(&id), Some(None)) { continue; }
            let Some((b, inhalt)) = b else { self.dateien.remove(&id); self.tex.borrow_mut().remove(&id); continue };
            let t = Texture2D::from_rgba8(b.width() as u16, b.height() as u16, &b);
            t.set_filter(FilterMode::Linear);
            self.tex.borrow_mut().insert(id, Some((t, inhalt)));
            self.reihe.push_back(id);
            if self.reihe.len() > BEHALTEN { if let Some(alt) = self.reihe.pop_front() { self.tex.borrow_mut().remove(&alt); } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    /// An invented list: a plain player, two namesakes alike in everything, one listed once whom two of our players fit.
    const LISTE: &str = "UID;Name;Full name;Nationality;Club;Positions;Ability (0-99);Age;Height;Pace\n\
        9001;Max Muster;Max Muster;Germany;FC Testdorf;ST;70;24;180 CM;15\n\
        9002;Tim Doppel;Tim Doppel;Germany;SV Probe;MC;60;22;178 CM;12\n\
        9003;Tim Doppel;Tim Doppel;Germany;SV Probe;MC;60;22;178 CM;12\n\
        9005;Vito;Vito;Germany;SV Probe;MC;60;22;178 CM;12\n\
        9004;Udo Einmal;Udo Einmal;Germany;SV Probe;DC;60;30;190 CM;9\n"; // roh
    fn kopf(id: u32, name: &str, verein: &str, alter: u8, groesse: u16, pos: usize) -> Kopf { Kopf { id, name: name.into(), verein: verein.into(), alter: Some(alter), groesse: Some(groesse), nat: "Germany".into(), pos, koerper: [0; 5], live: false } }
    fn quelle() -> Quelle { Quelle::neu("FMInside", crate::spielerwerte::fm_lesen(LISTE).1) } // roh
    struct Temp(PathBuf);
    impl Temp { fn neu(n: &str) -> Temp { let t = std::env::temp_dir().join(format!("calciom-fotoordner-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).unwrap(); Temp(t) } }
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    /// A drawn bust in the middle of a picture with a wide transparent edge, black under the transparent pixels.
    fn figur(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| {
            let (dx, y) = ((x as f32 / w as f32 - 0.5).abs(), y as f32 / h as f32);
            if (y > 0.65 && dx < 0.3) || (dx * dx + (y - 0.5) * (y - 0.5)).sqrt() < 0.18 { Rgba([200, 40, 40, 255]) } else { Rgba([0; 4]) }
        })
    }

    #[test]
    fn zuordnung_nur_wenn_sicher() {
        let q = quelle();
        let m = |k: &[Kopf]| { let mut v: Vec<_> = zuordnen(&q, k).into_iter().collect(); v.sort(); v };
        assert_eq!(m(&[kopf(1, "Max Muster", "Testdorf", 24, 180, 12)]), vec![(1, 9001)]);
        assert_eq!(m(&[kopf(1, "Max Muster", "Anderswo", 24, 181, 12)]), vec![(1, 9001)], "moved: age, height and nation are enough");
        assert_eq!(m(&[kopf(1, "Max Muster", "Anderswo", 33, 170, 12)]), vec![], "a namesake");
        assert_eq!(m(&[kopf(1, "Vito", "Anderswo", 22, 178, 5)]), vec![], "one word is no full name");
        assert_eq!(m(&[kopf(1, "Vito", "Probe", 22, 178, 5)]), vec![(1, 9005)]);
        assert_eq!(m(&[kopf(1, "Max Muster", "Testdorf", 24, 180, 0)]), vec![], "a keeper is no striker");
        assert_eq!(m(&[kopf(2, "Tim Doppel", "Probe", 22, 178, 5)]), vec![], "two in the list fit alike");
        assert_eq!(m(&[kopf(3, "Udo Einmal", "Probe", 30, 190, 1), kopf(4, "Udo Einmal", "Probe", 30, 190, 1), kopf(1, "Max Muster", "Testdorf", 24, 180, 12)]), vec![(1, 9001)], "one ID for two players: neither");
        let mut jung = kopf(1, "Max Muster", "Testdorf", 24, 180, 12);
        jung.koerper = crate::world::koerper_erzeugen(1, "CF");
        assert_eq!(m(&[jung, kopf(5, "Max Muster", "Testdorf", 24, 180, 12)]), vec![(5, 9001)], "a made-up namesake gets nothing and takes nothing");
    }
    /// Seasons later the same players match by the age and club of then; made-up players never take part.
    #[test]
    fn spaetere_saison_und_erfundene() {
        let mut w = crate::world::testwelt(3);
        let (a, b) = (0, 1);
        let alter = w.players[a].age;
        let club = w.clubs[w.players[a].team as usize].name.clone();
        w.season = 3;
        for p in w.players.iter_mut() { p.age += 3; }
        w.players[a].profil.laufbahn = vec![(0, club.clone(), 30, 5, 6.5), (1, "Anderswo".into(), 30, 5, 6.5)]; // roh
        w.players[a].team = -1;
        // a youth player who learned another position since
        w.players[b].profil.koerper = crate::world::koerper_erzeugen(w.players[b].id, "CB");
        w.players[b].pos = "DMF".into();
        let k = koepfe(&w);
        assert!(erfunden(&k[b]) && !erfunden(&k[a]));
        let x = k.iter().find(|k| k.id == w.players[a].id).unwrap();
        assert_eq!((x.alter, x.verein.as_str()), (Some(alter), club.as_str()));
        // the same body from a live start is a real player
        w.players[b].profil.espn = 77;
        assert!(!erfunden(&koepfe(&w)[b]));
    }
    /// Subfolders, other names, missing pack, missing folder; nothing in the folder changes.
    #[test]
    fn ordner_lesen() {
        let t = Temp::neu("lesen");
        for f in ["9001.png", "a/9004.PNG", "a/b/9001.png", "a/b/c/d/9002.png", "a/b/c/d/e/9003.png", "9001.jpg", "x9001.png", "9001 (1).png", "+5.png", "99999999999.png", ".png"] {
            let p = t.0.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"").unwrap();
        }
        let (n, m) = lesen(&t.0, &HashSet::from([9001, 9002, 9003]), &|| true);
        assert_eq!((n, m.len()), (4, 2), "{m:?}");
        assert_eq!(m[&9001], t.0.join("9001.png"), "the one further up");
        assert_eq!(lesen(&t.0, &HashSet::new(), &|| false).0, 0, "stops when told");
        let k = [kopf(1, "Max Muster", "Testdorf", 24, 180, 12)];
        assert_eq!(suchen(&t.0, None, &k, &|| true), (Stand::PaketFehlt, HashMap::new()));
        assert_eq!(suchen(&t.0.join("weg"), Some(LISTE.into()), &k, &|| true).0, Stand::OrdnerFehlt);
        assert_eq!(suchen(&t.0, Some(LISTE.into()), &k, &|| true), (Stand::Da { fotos: 4, spieler: 1 }, HashMap::from([(1, t.0.join("9001.png"))])));
    }
    /// Broken files give nothing; a picture with an empty edge is cut to the figure, stays red at its edge and small.
    #[test]
    fn bilder_pruefen() {
        let t = Temp::neu("bilder");
        let p = t.0.join("1.png");
        for b in [&b"no picture"[..], b"", b"\x89PNG\r\n\x1a\n\0\0"] { std::fs::write(&p, b).unwrap(); assert!(bild(&p).is_none()); }
        assert!(bild(&t.0.join("2.png")).is_none(), "gone meanwhile");
        for (w, h) in [(260, 310), (1200, 1400), (400, 200)] {
            figur(w, h).save(&p).unwrap();
            let (b, oben) = bild(&p).unwrap();
            assert!(b.width().max(b.height()) <= KANTE && b.width() < b.height() * 3, "{:?}", b.dimensions());
            assert!((0.01..0.12).contains(&oben.y), "{oben:?}");
            let unten = b.height() - 1;
            assert!(b.get_pixel(1, unten).0[3] > 200 && b.get_pixel(b.width() - 2, unten).0[3] > 200, "shoulders reach both sides");
            assert!(b.pixels().filter(|p| p.0[3] > 8).all(|p| p.0[0] > 180), "dark seam");
        }
        RgbaImage::from_pixel(260, 310, Rgba([90, 90, 90, 255])).save(&p).unwrap();
        let (b, oben) = bild(&p).unwrap();
        assert_eq!((b.height(), oben), (256, crate::ui::GANZ), "without transparency the whole picture");
    }
    /// The upload in the career goes before the folder, every other picture behind it (Ui::foto_tex).
    #[test]
    fn vorrang() {
        let d = |p: &str| crate::fl27::Quelle::Datei(PathBuf::from(p));
        assert!(crate::eigenfoto::ist_eigenes(&d("/k/eigene_fotos/5.dds")));
        assert!(!crate::eigenfoto::ist_eigenes(&d("/k/passfotos/5.dds")) && !crate::eigenfoto::ist_eigenes(&d("/w/common/render/symbol/player/5.dds")));
        let k = Temp::neu("vorrang");
        for o in ["passfotos", "eigene_fotos"] { std::fs::create_dir_all(k.0.join(o)).unwrap(); std::fs::write(k.0.join(o).join("5.dds"), b"x").unwrap(); }
        assert!(crate::kifoto::fotos(&k.0).into_iter().all(|(_, p)| crate::eigenfoto::ist_eigenes(&crate::fl27::Quelle::Datei(p))));
    }
    /// 200,000 invented file names: `cargo test --release fotoordner -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn grosser_ordner() {
        let t = Temp::neu("gross");
        for i in 0..200_000u32 { let d = t.0.join(format!("{}", i % 8)); if i < 8 { std::fs::create_dir_all(&d).unwrap(); } std::fs::File::create(d.join(format!("{}.png", 10_000_000 + i))).unwrap(); }
        let gesucht: HashSet<u32> = (0..200_000).step_by(9).map(|i| 10_000_000 + i).collect();
        let t0 = std::time::Instant::now();
        let (n, m) = lesen(&t.0, &gesucht, &|| true);
        println!("{n} files, {} wanted found in {} ms", m.len(), t0.elapsed().as_millis());
        assert_eq!((n, m.len()), (200_000, gesucht.len()));
    }
    /// Probe on a real world (CALCIOM_WELT, read only) with the installed list: how many players of the big leagues get
    /// an ID, and 30 of them side by side. CALCIOM_PROBEBILDER=<folder>: drawn pictures for the matched players there.
    #[test]
    #[ignore]
    fn zuordnung_messen() {
        let w = World::from_pesdb(Path::new(&std::env::var("CALCIOM_WELT").unwrap()), 7).unwrap(); // roh
        let t0 = std::time::Instant::now();
        let k = koepfe(&w);
        let t1 = t0.elapsed();
        let text = crate::pakete::echt(crate::spielerwerte::FM_DATEI).unwrap();
        let q = Quelle::neu("FMInside", crate::spielerwerte::fm_lesen(&text).1); // roh
        let m = zuordnen(&q, &k);
        println!("{} players, copied in {} ms, list and match {} ms: {} with an ID", w.players.len(), t1.as_millis(), (t0.elapsed() - t1).as_millis(), m.len());
        let nach: HashMap<u32, &Kopf> = k.iter().map(|k| (k.id, k)).collect();
        for (i, l) in w.leagues.iter().enumerate().filter(|(_, l)| l.stufe <= 2) {
            let s: Vec<u32> = w.players.iter().filter(|p| p.team >= 0 && w.clubs[p.team as usize].league == i).map(|p| p.id).collect();
            println!("LIGA {} | {} | tier {} | {} of {}", l.land, l.name, l.stufe, s.iter().filter(|x| m.contains_key(x)).count(), s.len());
        }
        let zeilen: HashMap<u32, Vec<String>> = text.lines().skip(1).map(crate::sofifa::felder).filter_map(|f| Some((f[0].parse().ok()?, f))).collect();
        let mut ids: Vec<u32> = m.keys().copied().collect();
        ids.sort_by_key(|i| i.wrapping_mul(2654435761));
        for i in ids.iter().take(30) { let (k, z) = (nach[i], &zeilen[&m[i]]); println!("PAAR {} | {} | {:?} | {:?} cm  =  {} | {} | {} | {} | {}", k.name, k.verein, k.alter, k.groesse, m[i], z[1], z[4], z[8], z[10]); }
        for i in ids.iter().filter(|i| { let (k, z) = (nach[*i], &zeilen[&m[*i]]); z[8].parse::<u8>().ok().zip(k.alter).is_some_and(|(a, b)| a.abs_diff(b) > 1) }).take(10) { let (k, z) = (nach[i], &zeilen[&m[i]]); println!("ALTER {} | {} | {:?}  =  {} | {} | {}", k.name, k.verein, k.alter, z[1], z[4], z[8]); }
        if let Ok(d) = std::env::var("CALCIOM_PROBEBILDER") {
            for (i, &u) in m.values().enumerate() {
                let f = [(i * 67 % 160 + 60) as u8, (i * 41 % 160 + 60) as u8, (i * 97 % 160 + 60) as u8];
                let mut b = figur(260, 310);
                for p in b.pixels_mut().filter(|p| p.0[3] > 0) { p.0[..3].copy_from_slice(&f); }
                b.save(Path::new(&d).join(format!("{u}.png"))).unwrap();
            }
        }
    }
}
