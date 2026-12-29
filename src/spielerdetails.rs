//! A player's own details for FL27, chosen by the person on his profile (Fabian 23.12.): the name on his shirt and his
//! boots. They stand in the save (`Career::spieler_details`) and go into the career's own files at every write. What the
//! files held before is kept beside them (`ORIGINAL` in the career folder), not in the save: so an older save, Undo or the
//! switched-off feature brings the original back too.
use crate::fl27;
use crate::game::Career;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// None: as in FL27.
#[derive(Clone, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Details {
    #[serde(default)]
    pub trikot: Option<String>,
    #[serde(default)]
    pub schuh: Option<u32>,
}

const ORIGINAL: &str = crate::id("details-original.json");
/// The value each changed player had in the career's files before the first change (boots None: he had no entry).
/// Entries stay for good: writing an original twice does no harm, losing one would.
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Original { pub trikot: BTreeMap<u32, String>, pub schuh: BTreeMap<u32, Option<u32>> }
impl Original {
    pub fn lesen(karriere: &Path) -> Result<Original, String> {
        let p = karriere.join(ORIGINAL);
        if !p.exists() { return Ok(Default::default()); }
        serde_json::from_slice(&std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?).map_err(|e| format!("{}: {e}", p.display()))
    }
    pub fn schreiben(&self, karriere: &Path) -> Result<(), String> {
        std::fs::create_dir_all(karriere).map_err(|e| e.to_string())?;
        fl27::atomic_write(&karriere.join(ORIGINAL), serde_json::to_string(self).unwrap().as_bytes())
    }
}

/// Longest shirt name: all but a few hundred of the database's 135,000 are shorter; the record holds 60 bytes.
pub const TRIKOT_MAX: usize = 20;
/// Capitals as in the database, and only characters its shirt names use (Latin letters, space . - ').
pub fn trikot_zeichen(s: &str) -> String { s.to_uppercase().chars().filter(|c| c.is_alphabetic() && (*c as u32) < 0x250 || " .-'".contains(*c)).collect() } // roh

/// Boots with a model FL27 can load: the game's own and those of the active livecpk folders (boot packs).
pub fn schuh_modelle(sider: &Path) -> BTreeSet<u32> {
    let mut s: BTreeSet<u32> = crate::gesichter::SCHUH_IDS.into_iter().flatten().collect();
    for w in fl27::aktive_wurzeln(sider) {
        let Some(d) = fl27::ordner_ci(&w, &["Asset", "model", "character", "boots"]) else { continue }; // roh
        s.extend(std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.strip_prefix('k')?.parse::<u32>().ok()));
    }
    s
}
/// Names of a Boots.bin (unpacked): 304 bytes a record, u16 id, colours at 4, brand and model at 204.
fn boots_bin(d: &[u8]) -> Vec<(u32, String)> {
    let text = |b: &[u8]| String::from_utf8_lossy(b.split(|x| *x == 0).next().unwrap_or(&[])).trim().to_string();
    d.chunks_exact(304).map(|r| {
        let (farbe, name) = (text(&r[4..104]), text(&r[204..]));
        (u16::from_le_bytes([r[0], r[1]]) as u32, if farbe.is_empty() || farbe.starts_with("ID ") { name } else { format!("{name} · {farbe}") }) // roh
    }).filter(|x| !x.1.is_empty()).collect()
}
/// Every boot to choose from with its name, sorted by name: from the Boots.bin FL27 uses, else a boot pack's own list
/// (csv: id;name), else the game's Boots.bin, else only the number.
pub fn schuh_liste(sider: &Path, spiel: &Path) -> Vec<(u32, String)> {
    const BOOTS: &str = crate::id("common/etc/pesdb/Boots.bin");
    let namen = |b: Vec<u8>| fl27::unpack(&b).map(|x| boots_bin(&x.1)).unwrap_or_default();
    // the archive is named: searching all of them takes a second
    let im_spiel = pesm_coaching_zone::cpk::Cpk::open(&spiel.join("Data/dt10_x64.cpk")).and_then(|c| c.read(BOOTS)); // roh
    let mut n: HashMap<u32, String> = im_spiel.ok().map(namen).unwrap_or_default().into_iter().collect();
    let wurzeln = fl27::aktive_wurzeln(sider);
    for w in wurzeln.iter().rev() {
        let Ok(b) = std::fs::read(w.join(crate::id("csv + thumbnails/csv/HiddenBoots.csv"))) else { continue };
        n.extend(String::from_utf8_lossy(&b).lines().filter_map(|l| { let (i, t) = l.split_once(';')?; Some((i.trim().parse().ok()?, t.trim().to_string())) }).filter(|x: &(u32, String)| !x.1.is_empty()));
    }
    if let Some(b) = wurzeln.iter().find_map(|w| std::fs::read(w.join(BOOTS)).ok()) { n.extend(namen(b)); }
    let mut v: Vec<(u32, String)> = schuh_modelle(sider).into_iter().map(|i| (i, n.get(&i).map(|t| format!("{t} (#{i})")).unwrap_or_else(|| crate::tf!("ui.details.schuh_nr", i)))).collect(); // roh
    v.sort_by_cached_key(|x| (!n.contains_key(&x.0), x.1.to_lowercase()));
    v
}

impl Career {
    /// The chosen details that count now: none while the feature is off.
    fn details(&self) -> impl Iterator<Item = (u32, &Details)> { self.spieler_details.iter().filter(|_| self.feature("spieler_details")).map(|(i, d)| (*i, d)) } // roh
    /// The person's own shirt name for him, if there is one.
    pub fn trikot_eigen(&self, id: u32) -> Option<&str> { self.details().find(|x| x.0 == id)?.1.trikot.as_deref() }
    pub fn trikot_wahl(&self) -> BTreeMap<u32, &str> { self.details().filter_map(|(i, d)| Some((i, d.trikot.as_deref()?))).collect() }
    /// The chosen boots whose model is there (a boot pack may have been switched off since).
    pub fn schuh_wahl(&self, sider: &Path) -> BTreeMap<u32, u32> {
        let v: BTreeMap<u32, u32> = self.details().filter_map(|(i, d)| Some((i, d.schuh?))).collect();
        if v.is_empty() { return v; }
        let da = schuh_modelle(sider);
        v.into_iter().filter(|x| da.contains(&x.1)).collect()
    }
    /// Own shirt names into the career's Player.bin, the original back for those no longer chosen. The originals are on
    /// disk before the caller writes the file.
    pub fn trikotnamen_anwenden(&self, pb: &mut crate::pesdb::PlayerBin, karriere: &Path) -> Result<(), String> {
        let wahl = self.trikot_wahl();
        let mut o = Original::lesen(karriere)?;
        let vorher = o.clone();
        for &id in wahl.keys() { if let Some(&i) = pb.index.get(&id) { o.trikot.entry(id).or_insert_with(|| pb.trikotname(i)); } }
        if o != vorher { o.schreiben(karriere)?; }
        for (id, alt) in &o.trikot {
            let Some(&i) = pb.index.get(id) else { continue };
            let soll = wahl.get(id).copied().unwrap_or(alt);
            if pb.trikotname(i) != soll { pb.set_trikotname(i, soll); }
        }
        Ok(())
    }
    /// The name FL27 prints without an own choice.
    pub fn trikot_original(&self, p: usize) -> String {
        let (pl, k) = (&self.world.players[p], self.karriere_dir());
        if let Some(n) = Original::lesen(&k).ok().and_then(|o| o.trikot.get(&pl.id).cloned()) { return n; }
        let welt = self.welt().join(crate::id("common/etc/pesdb"));
        [fl27::karriere_pesdb(&k), welt].iter().find_map(|d| {
            let pb = crate::pesdb::PlayerBin::load(&d.join("Player.bin")).ok()?; // roh
            let &i = pb.index.get(&pl.id)?;
            Some(pb.trikotname(i)).filter(|n| *n != pb.name(i))
        }).unwrap_or_else(|| crate::pesdb::trikotname_kurz(&pl.name, pl.nat, false))
    }
    /// Keeps his details in the save. An own shirt name equal to `original`, or empty, is none. Err: too long.
    pub fn details_setzen(&mut self, id: u32, name: &str, original: &str, schuh: Option<u32>) -> Result<(), String> {
        let name = name.trim();
        let trikot = if name == original.trim() { None } else { Some(trikot_zeichen(name).trim().to_string()).filter(|n| n.chars().any(char::is_alphabetic)) };
        if trikot.as_ref().is_some_and(|n| n.chars().count() > TRIKOT_MAX) { return Err(crate::tf!("ui.details.zu_lang", TRIKOT_MAX)); }
        if trikot.is_none() && schuh.is_none() { self.spieler_details.remove(&id); } else { self.spieler_details.insert(id, Details { trikot, schuh }); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pesdb::{PlayerBin, REC};
    const KOPF: &[u8; 8] = b"\xff\x10\x81WESYS";
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    fn ordner(n: &str) -> std::path::PathBuf { let t = std::env::temp_dir().join(format!("calciom-details-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).unwrap(); t }
    fn legen(p: &Path, b: &[u8]) { std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, b).unwrap(); }

    #[test]
    fn trikotname_schreiben_und_zurueck() {
        let t = ordner("trikot");
        let mut d = vec![0u8; 3 * REC];
        for (r, id) in d.chunks_exact_mut(REC).zip([11u32, 12, 13]) { r[8..12].copy_from_slice(&id.to_le_bytes()); }
        legen(&t.join("Player.bin"), &fl27::pack(*KOPF, &d));
        let laden = || PlayerBin::load(&t.join("Player.bin")).unwrap();
        let mut pb = laden();
        for (i, n) in ["ADLER", "BÄR", "CRAMER"].iter().enumerate() { pb.set_trikotname(i, n); }
        legen(&t.join("Player.bin"), &pb.bytes());
        let anfang = pb.data.clone();
        let mut c = karriere();
        // nothing chosen: no file, no change
        c.trikotnamen_anwenden(&mut pb, &t).unwrap();
        assert!(pb.data == anfang && !t.join(ORIGINAL).exists());
        c.details_setzen(12, " Honey-Bär 9", "BÄR", None).unwrap();
        assert_eq!(c.trikot_eigen(12), Some("HONEY-BÄR"));
        // written twice (every write starts from the career's file): the original stays the first one
        for _ in 0..2 { let mut pb = laden(); c.trikotnamen_anwenden(&mut pb, &t).unwrap(); legen(&t.join("Player.bin"), &pb.bytes()); }
        let pb = laden();
        assert_eq!([0, 1, 2].map(|i| pb.trikotname(i)), ["ADLER", "HONEY-BÄR", "CRAMER"]);
        assert!(pb.data[..REC] == anfang[..REC] && pb.data[2 * REC..] == anfang[2 * REC..], "the others byte for byte");
        // switched off, reset, or an older save without the choice: the original is back, the file as at the start
        c.set_feature("spieler_details", false);
        let mut pb = laden();
        c.trikotnamen_anwenden(&mut pb, &t).unwrap();
        assert!(pb.data == anfang && c.trikot_eigen(12).is_none());
        c.set_feature("spieler_details", true);
        c.details_setzen(12, "BÄR", "BÄR", None).unwrap();
        assert!(c.spieler_details.is_empty());
        let mut pb = laden();
        c.trikotnamen_anwenden(&mut pb, &t).unwrap();
        assert!(pb.data == anfang);
        std::fs::remove_dir_all(&t).unwrap();
    }
    #[test]
    fn trikotname_pruefen() {
        assert_eq!(trikot_zeichen("o'Neil Jr. 7 Ωmega ß🙂"), "O'NEIL JR.  MEGA SS");
        let mut c = karriere();
        assert!(c.details_setzen(1, &"A".repeat(TRIKOT_MAX + 1), "X", None).is_err() && c.spieler_details.is_empty());
        c.details_setzen(1, &"Ő".repeat(TRIKOT_MAX), "X", Some(1010)).unwrap();
        for leer in ["", " . ", "X"] { c.details_setzen(1, leer, "X", Some(1010)).unwrap(); assert_eq!(c.spieler_details[&1], Details { trikot: None, schuh: Some(1010) }); }
        // a long name of the database stays allowed as long as it is the original
        let lang = "GONÇALVES MORAES LEITÃO";
        c.details_setzen(1, lang, lang, None).unwrap();
        assert!(c.spieler_details.is_empty());
    }
    #[test]
    fn alter_spielstand_laedt() {
        let mut c = karriere();
        c.details_setzen(5, "FABI", "X", Some(2020)).unwrap();
        let mut j = serde_json::to_value(&c).unwrap();
        let neu: Career = serde_json::from_value(j.clone()).unwrap();
        assert_eq!(neu.spieler_details, c.spieler_details);
        j.as_object_mut().unwrap().remove("spieler_details").unwrap();
        let alt: Career = serde_json::from_value(j).unwrap();
        assert!(alt.spieler_details.is_empty() && alt.feature("spieler_details"));
        // a changed shirt name makes the live write due
        assert_ne!(alt.db_fingerabdruck(), c.db_fingerabdruck());
    }
    #[test]
    fn schuhe_waehlen_ersetzen_und_zurueck() {
        let t = ordner("schuhe");
        const LISTE: &str = "common/character0/model/character/boots/BootsList.bin";
        let liste = |v: &[(u32, u32)]| fl27::pack(*KOPF, &v.iter().flat_map(|x| [x.0.to_le_bytes(), x.1.to_le_bytes()].concat()).collect::<Vec<u8>>());
        let lesen = |p: &Path| -> Vec<(u32, u32)> { fl27::unpack(&std::fs::read(p).unwrap()).unwrap().1.chunks_exact(8).map(|r| (u32::from_le_bytes(r[..4].try_into().unwrap()), u32::from_le_bytes(r[4..].try_into().unwrap()))).collect() };
        let mut c = karriere();
        let ids: Vec<u32> = c.world.players.iter().map(|p| p.id).collect();
        let mut d = vec![0u8; ids.len() * REC];
        for (r, id) in d.chunks_exact_mut(REC).zip(&ids) { r[8..12].copy_from_slice(&id.to_le_bytes()); }
        let (welt, eigen, paket) = (t.join("livecpk/Welt"), t.join("livecpk/CalcioMTest01"), t.join("livecpk/boots"));
        legen(&welt.join("common/etc/pesdb/Player.bin"), &fl27::pack(*KOPF, &d));
        legen(&t.join("sider.ini"), b"cpk.root = \".\\livecpk\\CalcioMTest01\"\ncpk.root = \".\\livecpk\\boots\"\ncpk.root = \".\\livecpk\\Welt\"\n;cpk.root = \".\\livecpk\\aus\"\n");
        for m in ["boots/asset/Model/character/boots/k8064", "aus/Asset/model/character/boots/k7000"] { std::fs::create_dir_all(t.join("livecpk").join(m)).unwrap(); }
        legen(&t.join("livecpk/boots/csv + thumbnails/csv/HiddenBoots.csv"), b"BootsID;Boots Name\r\n8064;TEST KING\r\n1010;TEST TEN\r\n");
        c.fl27_welt = welt.display().to_string();
        c.fl27_cpk = "CalcioMTest01".into();
        // the list: the game's own boots and the active pack's, named, not the switched-off pack's
        let l = schuh_liste(&t, &t);
        assert_eq!(l.len(), crate::gesichter::SCHUH_IDS.into_iter().flatten().count() + 1);
        assert_eq!((l[0].clone(), l[1].clone()), ((8064, "TEST KING (#8064)".into()), (1010, "TEST TEN (#1010)".into())));
        // both kinds of base: the list of a boot pack, and the career's copy of the world's
        let (a, b, neu) = (7, 8, 9);
        let alt = [(a, 2020), (b, 3010)];
        for mit_welt in [false, true] {
            for d in [&eigen, &c.karriere_dir()] { let _ = std::fs::remove_dir_all(d); }
            legen(&paket.join(LISTE), &liste(&alt));
            if mit_welt { legen(&welt.join(LISTE), &liste(&alt)); }
            assert_eq!(c.schuhe_schreiben(&t, &t), Ok(false), "nothing chosen, nothing written");
            c.details_setzen(a, "", "", Some(8064)).unwrap();
            c.details_setzen(neu, "", "", Some(1010)).unwrap();
            assert_eq!(c.schuhe_schreiben(&t, &t), Ok(true));
            assert_eq!(lesen(&eigen.join(LISTE)), [(a, 8064), (b, 3010), (neu, 1010)]);
            assert_eq!(c.schuhe_schreiben(&t, &t), Ok(false));
            assert_eq!([c.schuh_original(a, &t, &t), c.schuh_original(b, &t, &t), c.schuh_original(neu, &t, &t)], [Some(2020), Some(3010), None]);
            // a boot whose pack is off is not written: the original instead
            c.details_setzen(a, "", "", Some(7000)).unwrap();
            assert_eq!(c.schuhe_schreiben(&t, &t), Ok(true));
            assert_eq!(lesen(&eigen.join(LISTE)), [(a, 2020), (b, 3010), (neu, 1010)]);
            for id in [a, neu] { c.details_setzen(id, "", "", None).unwrap(); }
            assert_eq!(c.schuhe_schreiben(&t, &t), Ok(true));
            assert_eq!(lesen(&eigen.join(LISTE)), alt);
            assert_eq!(lesen(&paket.join(LISTE)), alt, "the pack itself is never touched");
        }
        assert_eq!(lesen(&welt.join(LISTE)), alt, "nor the world");
        std::fs::remove_dir_all(&t).unwrap();
    }
    #[test]
    fn schuhe_im_echten_spiel() {
        // read only: names of the installed boot packs
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let spiel = fl27::spielordner();
        if !spiel.join(crate::id("Data")).is_dir() { return; }
        let t0 = std::time::Instant::now();
        let l = schuh_liste(&spiel.join(crate::id("SiderAddons")), &spiel);
        eprintln!("{} boots in {:?}: {:?}", l.len(), t0.elapsed(), &l[..5]);
        assert!(l.len() >= 99 && l.iter().any(|x| x.0 == 1010 && !x.1.is_empty()));
    }
}
