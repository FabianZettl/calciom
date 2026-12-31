//! Where does FL27 keep an injury? A recording for research (feature verletzung_suche, off by default), read only: while a
//! match runs a thread keeps the last minute of the places nobody has explained yet, and on a click in the live view
//! ("Injury just happened", "Compare: no injury") and at every substitution it goes into a file. `calciom
//! --verletzung-auswerten` then lists the bytes that changed only at the injured player. All places hang on FL27's own
//! match pointer with the checks of fl27taktik.rs; without it nothing is read.
use crate::fl27::{Mem, KOPF, PLAETZE, REC, SEITE};
use crate::fl27taktik::{self as ft, hex};
use pesm_coaching_zone::live::{EventKind, MatchView, PlayerView};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// The unexplained bytes of a player's place in the statistics block: before and after his position grid.
const PLATZ_TEILE: [(usize, usize); 2] = [(0x18ec, 0x1938), (0x1b68, REC)];
/// Readings kept, one a second. A paused match changes nothing and adds none, so there is time to go to CalcioM.
const BILDER: usize = 60;
const HOECHSTENS: u64 = 200 << 20;

pub fn ordner() -> PathBuf { crate::fl27::datenordner().join(crate::id("fl27-verletzungssuche")) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Art { Verletzt, Gegenprobe, Wechsel }
impl Art {
    const ALLE: [Art; 3] = [Art::Verletzt, Art::Gegenprobe, Art::Wechsel];
    fn name(self) -> &'static str { match self { Art::Verletzt => "verletzung", Art::Gegenprobe => "gegenprobe", Art::Wechsel => "wechsel" } } // roh
}
/// What to write: `wer` = (side, squad place, player id, name), for a substitution the man who went off.
struct Auftrag { art: Art, minute: u32, wer: Option<(usize, usize, u32, String)> }

/// The areas of one reading by name: "kader/<side>", "team/<side>", "platz/<side>/<place>/<offset>".
type Bereiche = BTreeMap<String, Arc<Vec<u8>>>;
struct Bild { zeit: Instant, minute: u32, b: Bereiche }

#[derive(Default)]
struct Rekorder { spiel: u64, orte: HashMap<String, u64>, bilder: VecDeque<Bild>, spieler: Vec<(usize, usize, u32)> }
impl Rekorder {
    /// One reading; kept only when something changed. An area that cannot be read this time counts as unchanged.
    fn takt(&mut self, m: &mut dyn Mem, minute: u32) {
        let Ok(sp) = ft::spiel(m) else { return };
        let mut neu: Vec<(String, u64, Vec<u8>)> = vec![];
        let mut spieler = vec![];
        let stat = ft::statistik(m, sp).ok();
        for s in 0..2 {
            let kader = ft::puffer(m, sp + ft::EINTRAG_KADER + s as u64 * ft::EINTRAG_LEN).ok().map(|p| p + 8);
            // the whole copy the menus write: the tactic, and in it the list of substitutions
            let team = ft::seite(m, sp, s).ok().filter(|x| x.schreib.wechsel().is_ok()).map(|x| x.puffer + ft::SCHREIBKOPIE);
            for (n, ab, len) in [("kader", kader, ft::KADER_LEN), ("team", team, ft::STUFE + 4)] { // roh
                if let Some((ab, d)) = ab.and_then(|ab| Some((ab, m.read(ab, len)?))) { neu.push((format!("{n}/{s}"), ab, d)); }
            }
            for platz in 0..stat.map_or(0, |_| PLAETZE) {
                let ab = stat.unwrap_or(0) + (s * SEITE + platz * REC) as u64;
                let Some(k) = m.read(ab, 8) else { continue };
                let id = u32::from_le_bytes([k[4], k[5], k[6], k[7]]);
                if u32::from(u16::from_le_bytes([k[0], k[1]])) != KOPF[s] || id == 0 { continue; }
                spieler.push((s, platz, id));
                for (von, bis) in PLATZ_TEILE { if let Some(d) = m.read(ab + von as u64, bis - von) { neu.push((format!("platz/{s}/{platz}/{von}"), ab, d)); } } // roh
            }
        }
        // another match, or FL27 moved a buffer: the readings before do not compare with this one
        if sp != self.spiel || !spieler.is_empty() && spieler != self.spieler || neu.iter().any(|x| self.orte.get(&x.0).is_some_and(|o| *o != x.1)) { *self = Rekorder { spiel: sp, ..Default::default() }; }
        if !spieler.is_empty() { self.spieler = spieler; }
        let mut b = self.bilder.back().map(|x| x.b.clone()).unwrap_or_default();
        let mut anders = false;
        for (n, ab, d) in neu {
            if b.get(&n).is_some_and(|x| **x == d) { continue; }
            anders = true;
            self.orte.insert(n.clone(), ab);
            b.insert(n, Arc::new(d));
        }
        if !anders { return; }
        if self.bilder.len() == BILDER { self.bilder.pop_front(); }
        self.bilder.push_back(Bild { zeit: Instant::now(), minute, b });
    }
    /// The recording as a file: every area once, then only the bytes that changed. None: nothing read yet.
    fn json(&self, a: &Auftrag) -> Option<serde_json::Value> {
        let ende = self.bilder.back()?.zeit;
        let mut start: BTreeMap<&str, String> = BTreeMap::new();
        let mut stand: HashMap<&str, &Arc<Vec<u8>>> = HashMap::new();
        let mut verlauf = vec![];
        for x in &self.bilder {
            let mut neu: BTreeMap<&str, Vec<(usize, String)>> = BTreeMap::new();
            for (n, d) in &x.b {
                match stand.insert(n, d) {
                    None => { start.insert(n, hex(d)); }
                    Some(alt) if Arc::ptr_eq(alt, d) => {}
                    Some(alt) => {
                        let mut i = 0;
                        while i < d.len() {
                            let len = d[i..].iter().zip(&alt[i..]).take_while(|(x, y)| x != y).count();
                            if len > 0 { neu.entry(n).or_default().push((i, hex(&d[i..i + len]))); }
                            i += len + 1;
                        }
                    }
                }
            }
            verlauf.push(serde_json::json!({"vor_s": (ende - x.zeit).as_secs(), "minute": x.minute, "neu": neu})); // roh
        }
        let wer = a.wer.as_ref().map(|(s, platz, pid, name)| serde_json::json!({"seite": s, "platz": platz, "pid": pid, "name": name})); // roh
        Some(serde_json::json!({"fassung": 1, "art": a.art.name(), "minute": a.minute, "wer": wer, "spieler": self.spieler, "start": start, "verlauf": verlauf})) // roh
    }
    fn schreiben(&self, a: &Auftrag, ziel: &Path) -> Result<(), String> {
        let j = self.json(a).ok_or_else(|| crate::inhalt::t("live.vs.nichts").to_string())?;
        let fehler = |e: std::io::Error| crate::tf!("live.vs.fehler", e);
        std::fs::create_dir_all(ziel).map_err(fehler)?;
        let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::default());
        std::io::Write::write_all(&mut z, j.to_string().as_bytes()).map_err(fehler)?;
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        std::fs::write(ziel.join(format!("fl27-{ms:015}-{}.json.gz", a.art.name())), z.finish().map_err(fehler)?).map_err(fehler)?;
        begrenzen(ziel, HOECHSTENS);
        Ok(())
    }
}
/// Our recordings in a folder, oldest first (the time is in the name).
fn dateien(d: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(crate::id("fl27-")) && n.ends_with(crate::id(".json.gz")))).collect();
    v.sort();
    v
}
/// The oldest recordings go until the folder holds at most `max` bytes; the newest one always stays.
fn begrenzen(d: &Path, max: u64) {
    let v: Vec<(PathBuf, u64)> = dateien(d).into_iter().map(|p| { let n = p.metadata().map_or(0, |m| m.len()); (p, n) }).collect();
    let mut summe: u64 = v.iter().map(|x| x.1).sum();
    for (p, n) in v.iter().take(v.len().saturating_sub(1)) {
        if summe <= max { return; }
        if std::fs::remove_file(p).is_ok() { summe -= n; }
    }
}

/// The recording of one match; ends when dropped.
pub struct Suche { tag: u32, seq: u32, minute: Arc<AtomicU32>, tx: mpsc::Sender<Auftrag>, rx: mpsc::Receiver<Result<String, String>> }
impl Suche {
    fn start(tag: u32, seq: u32, mut finder: impl FnMut() -> Option<Box<dyn Mem>> + Send + 'static, ziel: PathBuf) -> Suche {
        let ((tx, auftraege), (antworten, rx), minute) = (mpsc::channel::<Auftrag>(), mpsc::channel(), Arc::new(AtomicU32::new(0)));
        let uhr = minute.clone();
        std::thread::spawn(move || {
            let (mut r, mut m): (Rekorder, Option<Box<dyn Mem>>) = Default::default();
            let mut suchen_ab = Instant::now();
            loop {
                let a = match auftraege.recv_timeout(Duration::from_secs(1)) { Ok(a) => Some(a), Err(mpsc::RecvTimeoutError::Timeout) => None, Err(mpsc::RecvTimeoutError::Disconnected) => return };
                if m.as_mut().is_none_or(|x| !x.alive()) {
                    m = None;
                    if Instant::now() >= suchen_ab { m = finder(); suchen_ab = Instant::now() + Duration::from_secs(10); }
                }
                if let Some(m) = m.as_mut() { r.takt(m.as_mut(), uhr.load(Relaxed)); }
                let Some(a) = a else { continue };
                let e = r.schreiben(&a, &ziel).map(|()| match &a.wer { Some(w) => crate::tf!("live.vs.gespeichert", w.3, a.minute), None => crate::tf!("live.vs.verglichen", a.minute) });
                // a substitution is recorded without a click, so it says nothing either
                if a.art != Art::Wechsel { let _ = antworten.send(e); }
            }
        });
        Suche { tag, seq, minute, tx, rx }
    }
    pub fn verletzt(&self, minute: u32, p: &PlayerView, name: String) { let _ = self.tx.send(Auftrag { art: Art::Verletzt, minute, wer: Some((p.side, p.slot, p.id, name)) }); }
    pub fn gegenprobe(&self, minute: u32) { let _ = self.tx.send(Auftrag { art: Art::Gegenprobe, minute, wer: None }); }
    /// What came of a click, for a short message.
    pub fn antwort(&self) -> Option<Result<String, String>> { self.rx.try_recv().ok() }
}
/// A new reading of the live view: starts the recording while the feature is on, and records each new substitution.
pub fn nach_ansicht(c: &crate::game::Career, h: usize, a: usize, m: &MatchView, st: &mut Option<Suche>) {
    if !c.feature("verletzung_suche") { *st = None; return; } // roh
    if st.as_ref().is_none_or(|s| s.tag != c.abs()) { *st = Some(Suche::start(c.abs(), m.last_seq, || crate::fl27::finder().ok().flatten(), ordner())); }
    let Some(s) = st.as_mut() else { return };
    s.minute.store(m.minute, Relaxed);
    let idx = crate::livespiel::index(c, h, a);
    for e in m.events.iter().filter(|e| e.seq > s.seq && e.kind == EventKind::Sub) {
        let Some(p) = m.players.iter().find(|p| p.side == e.side && p.slot == e.other.unwrap_or(e.slot)) else { continue };
        let name = idx.get(&p.id).map_or_else(|| p.name.clone(), |&q| c.world.players[q].name.clone());
        let _ = s.tx.send(Auftrag { art: Art::Wechsel, minute: e.minute, wer: Some((p.side, p.slot, p.id, name)) });
    }
    s.seq = s.seq.max(m.last_seq);
}

// ---------------------------------------------------------------- comparing the recordings
/// A player's place: (side, squad place).
type Wer = (usize, usize);
struct Aufnahme { art: Art, minute: u64, wer: Option<Wer>, name: String, spieler: Vec<(usize, usize, u32)>, start: HashMap<String, Vec<u8>>,
    /// Per area each byte that changed at some point, with its value at the end.
    neu: HashMap<String, BTreeMap<usize, u8>> }
fn bytes(s: &str) -> Vec<u8> { s.split(' ').filter_map(|x| u8::from_str_radix(x, 16).ok()).collect() }
fn lesen(p: &Path) -> Option<Aufnahme> {
    let j: serde_json::Value = serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(p).ok()?)).ok()?;
    let zahl = |v: &serde_json::Value| v.as_u64().map(|x| x as usize);
    let w = &j["wer"];
    let mut neu: HashMap<String, BTreeMap<usize, u8>> = HashMap::new();
    for x in j["verlauf"].as_array()? {
        for (n, l) in x["neu"].as_object()? {
            let l: Vec<(usize, String)> = serde_json::from_value(l.clone()).ok()?;
            for (ab, h) in l { neu.entry(n.clone()).or_default().extend(bytes(&h).into_iter().enumerate().map(|(i, b)| (ab + i, b))); }
        }
    }
    Some(Aufnahme { art: Art::ALLE.into_iter().find(|a| j["art"] == a.name())?, minute: j["minute"].as_u64()?, wer: zahl(&w["seite"]).zip(zahl(&w["platz"])), name: w["name"].as_str().unwrap_or_default().into(),
        spieler: serde_json::from_value(j["spieler"].clone()).ok()?, start: j["start"].as_object()?.iter().map(|(n, h)| (n.clone(), bytes(h.as_str().unwrap_or_default()))).collect(), neu })
}
/// A place in memory seen from a player, the same for every player and match.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Stelle {
    /// Offset in his place of the statistics block.
    Platz(usize),
    /// Distance from his player id in the live squad.
    Kader(i64),
    /// In an array over the squad places: area, start, bytes per place.
    Feld(String, usize, usize),
}
impl std::fmt::Display for Stelle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Stelle::Platz(o) => write!(f, "Spielerplatz +{o:#x}"), // roh
            Stelle::Kader(o) => write!(f, "Kader, Spieler-ID {}{:#x}", if *o < 0 { "-" } else { "+" }, o.unsigned_abs()), // roh
            Stelle::Feld(b, o, w) => write!(f, "{b} +{o:#x} + Platz × {w}"), // roh
        }
    }
}
/// Every changed byte as a place of each player it could belong to, with its value before and after.
fn stellen(a: &Aufnahme) -> HashMap<Stelle, Vec<(Wer, u8, u8)>> {
    let mut o: HashMap<Stelle, Vec<(Wer, u8, u8)>> = HashMap::new();
    for (n, neu) in &a.neu {
        let teile: Vec<&str> = n.split('/').collect();
        let (Some(start), Some(Ok(s))) = (a.start.get(n), teile.get(1).map(|x| x.parse::<usize>())) else { continue };
        if let (Some(Ok(platz)), Some(Ok(ab))) = (teile.get(2).map(|x| x.parse::<usize>()), teile.get(3).map(|x| x.parse::<usize>())) {
            for (i, b) in neu { o.entry(Stelle::Platz(ab + i)).or_default().push(((s, platz), start.get(*i).copied().unwrap_or(0), *b)); }
            continue;
        }
        let da: Vec<(usize, u32)> = a.spieler.iter().filter(|x| x.0 == s).map(|x| (x.1, x.2)).collect();
        // records with the player ids in them; else arrays by squad place
        let mut ids: Vec<(usize, usize)> = da.iter().filter_map(|(platz, id)| start.windows(4).position(|w| w == id.to_le_bytes()).map(|i| (i, *platz))).collect();
        ids.sort();
        let mut abstand: Vec<usize> = ids.windows(2).map(|w| w[1].0 - w[0].0).collect();
        abstand.sort();
        let satz = abstand.get(abstand.len() / 2).copied().filter(|x| *x > 4 && ids.len() >= 11);
        for (i, b) in neu {
            let mut dazu = |st: Stelle, platz: usize| o.entry(st).or_default().push(((s, platz), start.get(*i).copied().unwrap_or(0), *b));
            match satz {
                Some(satz) => for (q, platz) in &ids { if i.abs_diff(*q) < satz { dazu(Stelle::Kader(*i as i64 - *q as i64), *platz); } },
                None => for w in [1usize, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64] { for (platz, _) in &da { if let Some(ab) = i.checked_sub(platz * w) { dazu(Stelle::Feld(teile[0].into(), ab, w), *platz); } } },
            }
        }
    }
    o
}
/// `calciom --verletzung-auswerten`: the places that changed for the injured player and for nobody else in his recording,
/// without those that also change in a comparison; the ones seen in most recordings first.
pub fn auswerten(d: &Path) -> Result<String, String> {
    let alle = dateien(d);
    let v: Vec<Aufnahme> = alle.iter().filter_map(|p| lesen(p)).collect();
    let n = |a: Art| v.iter().filter(|x| x.art == a).count();
    let faelle = v.iter().filter(|x| x.art == Art::Verletzt && x.wer.is_some());
    let mut o = format!("{}: {} Verletzungen, {} Gegenproben, {} Wechsel", d.display(), n(Art::Verletzt), n(Art::Gegenprobe), n(Art::Wechsel)); // roh
    if v.len() < alle.len() { o += &format!(", {} Dateien nicht lesbar", alle.len() - v.len()); } // roh
    if n(Art::Verletzt) == 0 { return Err(format!("{o}\nKeine Verletzung aufgezeichnet, nichts zu vergleichen.")); } // roh
    let menge = |a: Art| -> HashSet<Stelle> { v.iter().filter(|x| x.art == a).flat_map(|x| stellen(x).into_keys()).collect() };
    let (probe, wechsel) = (menge(Art::Gegenprobe), menge(Art::Wechsel));
    let mut treffer: HashMap<Stelle, Vec<String>> = HashMap::new();
    for x in faelle {
        o += &format!("\n- Minute {}, {}, Platz {}", x.minute, x.name, x.wer.map_or(0, |w| w.1)); // roh
        for (st, l) in stellen(x) {
            if probe.contains(&st) || !l.iter().all(|y| Some(y.0) == x.wer) { continue; }
            treffer.entry(st).or_default().extend(l.iter().map(|y| format!("{:02x}→{:02x}", y.1, y.2)));
        }
    }
    let mut t: Vec<(Stelle, Vec<String>)> = treffer.into_iter().collect();
    t.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    o += &format!("\n\nNur beim Verletzten geändert: {} Stellen", t.len()); // roh
    for (st, w) in t.iter().take(60) { o += &format!("\n{}/{}  {st}  {}{}", w.len(), n(Art::Verletzt), w.join(", "), if wechsel.contains(st) { "  (ändert sich auch bei Wechseln)" } else { "" }); } // roh
    if t.len() > 60 { o += &format!("\n… {} weitere", t.len() - 60); } // roh
    if n(Art::Verletzt) < 2 { o += "\nMit nur einer Verletzung bleibt vieles Zufall: Aussagekräftig ist, was bei mehreren auftaucht."; } // roh
    if n(Art::Gegenprobe) == 0 { o += "\nOhne Gegenprobe steht hier auch, was sich in jedem Spiel ändert."; } // roh
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taktiklesen::tests::{gueltig, Nachbau};
    const SPIEL: u64 = 0x2000_0000;
    const KADER: u64 = 0x5000_0000;
    const STAT: u64 = 0x6000_0000;
    const SATZ: usize = 0x100;
    fn platz(s: usize, p: usize) -> u64 { STAT + 8 + 0x750d0 + 0x64d8 + (s * SEITE + p * REC) as u64 }
    /// The made-up FL27 with both squads (records of SATZ bytes, the id at +0x10) and the statistics block.
    fn fl27() -> Nachbau {
        let mut m = gueltig();
        let anlegen = |m: &mut Nachbau, e: u64, r: u64, p: u64, len: usize| {
            m.0.extend([(r, vec![0; 0x18]), (p, vec![0; len])]);
            m.setzen(SPIEL + e + 8, &[1]);
            m.setzen(SPIEL + e + 0x10, &r.to_le_bytes());
            m.setzen(r + 0x10, &p.to_le_bytes());
        };
        anlegen(&mut m, ft::EINTRAG_STATISTIK, 0x2300_0000, STAT, 8 + 0x750d0 + 0x64d8 + 2 * SEITE);
        for s in 0..2u64 { anlegen(&mut m, ft::EINTRAG_KADER + s * ft::EINTRAG_LEN, 0x2400_0000 + s * 0x1000, KADER + s * 0x10_0000, 8 + ft::KADER_LEN); }
        for s in 0..2 { for p in 0..18 {
            m.setzen(platz(s, p), &KOPF[s].to_le_bytes());
            let id = (1000 * (s + 1) + p) as u32;
            m.setzen(platz(s, p) + 4, &id.to_le_bytes());
            m.setzen(KADER + s as u64 * 0x10_0000 + 8 + (p * SATZ + 0x10) as u64, &id.to_le_bytes());
        } }
        m
    }
    fn verletzt(s: usize, p: usize) -> Auftrag { Auftrag { art: Art::Verletzt, minute: 30, wer: Some((s, p, 0, "Test".into())) } }
    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("calciom-vsuche-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); d }

    /// Three injuries, one comparison: only the bytes made to mean "injured" are left, in each kind of area.
    #[test]
    fn findet_die_stelle() {
        let d = temp("finden");
        for (s, p) in [(0, 4), (1, 9), (0, 13)] {
            let (mut m, mut r) = (fl27(), Rekorder::default());
            r.takt(&mut m, 29);
            for b in [1, 2] { for q in 0..18 { m.setzen(platz(s, q) + 0x1b68, &[b]); } r.takt(&mut m, 29); } // the clock runs for everyone
            m.setzen(platz(s, p) + 0x18f1, &[2]);
            m.setzen(KADER + s as u64 * 0x10_0000 + 8 + (p * SATZ + 0x22) as u64, &[1]);
            m.setzen(crate::taktiklesen::tests::puffer_ab(s) + ft::SCHREIBKOPIE + 0x7000 + 4 * p as u64, &[7]);
            m.setzen(platz(s, p) + 0x1b70, &[9]); // his, but it changes without an injury too
            r.takt(&mut m, 30);
            r.schreiben(&verletzt(s, p), &d).unwrap();
            std::thread::sleep(Duration::from_millis(3));
        }
        let (mut m, mut r) = (fl27(), Rekorder::default());
        r.takt(&mut m, 50);
        m.setzen(platz(0, 2) + 0x1b70, &[3]);
        r.takt(&mut m, 50);
        r.schreiben(&Auftrag { art: Art::Gegenprobe, minute: 50, wer: None }, &d).unwrap();
        let t = auswerten(&d).unwrap();
        assert!(t.contains("3 Verletzungen, 1 Gegenproben, 0 Wechsel"), "{t}");
        let alle: Vec<&str> = t.lines().filter(|z| z.starts_with("3/3")).collect();
        assert_eq!(alle, ["3/3  Spielerplatz +0x18f1  00→02, 00→02, 00→02", "3/3  Kader, Spieler-ID +0x12  00→01, 00→01, 00→01", "3/3  team +0x7000 + Platz × 4  00→07, 00→07, 00→07"], "{t}");
        assert!(!t.contains("0x1b68") && !t.contains("0x1b70"), "{t}");
        let _ = std::fs::remove_dir_all(&d);
    }
    /// A paused match adds nothing, at most a minute is kept, another match starts anew, no pointer: nothing at all.
    #[test]
    fn ring_und_zeiger() {
        let (mut m, mut r) = (fl27(), Rekorder::default());
        for _ in 0..5 { r.takt(&mut m, 1); }
        assert_eq!(r.bilder.len(), 1);
        for i in 0..80u8 { m.setzen(platz(0, 0) + 0x1b68, &[i + 1]); r.takt(&mut m, 2); }
        assert_eq!(r.bilder.len(), BILDER);
        // the unchanged areas are shared, not copied
        assert!(Arc::ptr_eq(&r.bilder[0].b["kader/0"], &r.bilder[BILDER - 1].b["kader/0"]));
        m.setzen(platz(0, 0) + 4, &7777u32.to_le_bytes());
        r.takt(&mut m, 0);
        assert_eq!(r.bilder.len(), 1, "another line-up is another match");
        for (adr, b) in [(ft::MATCH_ZEIGER, vec![0u8; 8]), (ft::PRUEF_CODE.0, vec![0x90])] {
            let (mut m, mut r) = (fl27(), Rekorder::default());
            m.setzen(adr, &b);
            r.takt(&mut m, 1);
            assert!(r.bilder.is_empty() && r.json(&verletzt(0, 1)).is_none());
        }
        // one wrong pointer leaves out its own area only
        let (mut m, mut r) = (fl27(), Rekorder::default());
        m.setzen(SPIEL + ft::EINTRAG_KADER + 8, &[0]);
        r.takt(&mut m, 1);
        assert!(!r.bilder[0].b.contains_key("kader/0") && r.bilder[0].b.contains_key("kader/1") && r.bilder[0].b.contains_key("team/0"));
    }
    /// Half-time as recorded on 26.12.: the live squad has the recovery, the statistics block still the value before it (53 -> 92,
    /// 22 -> 70). In play both are the same, whether he started at 100 or at 60. Who went off keeps the block's value, and so
    /// does everyone when the squad cannot be read, holds no percentage or belongs to another block.
    #[test]
    fn ausdauer_in_der_pause() {
        let kader = |s: usize, p: usize| KADER + s as u64 * 0x10_0000 + 8 + (ft::KADER_ID + p * ft::KADER_SCHRITT) as u64;
        let spiel = |block: [u8; 2], jetzt: [u8; 2]| {
            let mut m = fl27();
            for s in 0..2 { for p in 0..18 {
                let (auf, raus) = (p < 11, p == 5);
                for (o, b) in [(0x18ec, if auf { 0 } else { 0xff }), (0x18ed, if raus { 30 } else if auf { 45 } else { 0xff }), (0x18f8, if auf && !raus { p as u8 } else { 13 }), (0x1b88, block[p % 2])] { m.setzen(platz(s, p) + o, &[b]); }
                m.setzen(kader(s, p), &((1000 * (s + 1) + p) as u32).to_le_bytes());
                m.setzen(kader(s, p) + ft::KADER_KRAFT as u64, &[jetzt[p % 2]]);
            } }
            m
        };
        let kraft = |m: &mut Nachbau| { let e = crate::fl27::extra_lesen(m, platz(0, 0)); [(0, 1), (0, 2), (0, 5), (1, 1), (1, 10)].map(|(s, p)| e.platz(s, p).unwrap().kraft.unwrap()) };
        let mut m = spiel([22, 53], [70, 92]);
        assert_eq!(kraft(&mut m), [92, 70, 53, 92, 70], "the break");
        assert_eq!(kraft(&mut spiel([60, 100], [60, 100])), [100, 60, 100, 100, 60], "kick-off");
        assert_eq!(kraft(&mut spiel([31, 74], [31, 74])), [74, 31, 74, 74, 31], "in play");
        assert!(ft::ausdauer(&mut m, platz(0, 1), 0).is_none(), "another block");
        m.setzen(kader(1, 1) + ft::KADER_KRAFT as u64, &[255]);
        m.setzen(SPIEL + ft::EINTRAG_KADER + 8, &[0]);
        assert_eq!(kraft(&mut m), [53, 22, 53, 53, 70], "no squad at home, no percentage for one away");
        m.setzen(ft::MATCH_ZEIGER, &[0; 8]);
        assert_eq!(kraft(&mut m), [53, 22, 53, 53, 22], "no match pointer");
    }
    #[test]
    fn aelteste_zuerst_weg() {
        let d = temp("grenze");
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..5 { std::fs::write(d.join(format!("fl27-{i:015}-wechsel.json.gz")), [0; 100]).unwrap(); }
        std::fs::write(d.join("notes.txt"), [0; 900]).unwrap();
        begrenzen(&d, 250);
        assert_eq!(dateien(&d).iter().map(|p| p.file_name().unwrap().to_str().unwrap()[5..20].parse::<u32>().unwrap()).collect::<Vec<_>>(), [3, 4]);
        begrenzen(&d, 10);
        assert!(dateien(&d).len() == 1 && d.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
    /// Off by default: no thread, so nothing is read. On: the thread records and answers a click.
    #[test]
    fn schalter() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = c.world.leagues[c.league()].fixtures.iter().find(|f| f.h == c.own || f.a == c.own).unwrap().day;
        let m = crate::livespiel::beispiel(&c).expect("a match day");
        let mut st = None;
        nach_ansicht(&c, 0, 1, &m, &mut st);
        assert!(st.is_none() && !c.feature("verletzung_suche"));
        let d = temp("faden");
        let s = Suche::start(c.abs(), m.last_seq, || Some(Box::new(fl27()) as Box<dyn Mem>), d.clone());
        s.gegenprobe(12);
        assert!(s.rx.recv_timeout(Duration::from_secs(20)).unwrap().is_ok());
        assert_eq!(dateien(&d).len(), 1);
        // switched off in the match: it ends
        let mut st = Some(s);
        nach_ansicht(&c, 0, 1, &m, &mut st);
        assert!(st.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
