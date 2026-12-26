//! `calciom --taktik-lesen`: shows the live tactic of both sides of a running FL27 match and logs what changes, read only
//! (docs/LIVE-WECHSEL.md). The places and checks are in fl27taktik.rs.
use crate::fl27::Mem;
use crate::fl27taktik::{felder, seite, spiel, statistik, Art, Feld, Kopie};

impl Feld {
    pub fn name(&self) -> String {
        const REGLER: [&str; 5] = ["Abstand Mitspieler", "Regler 2 (unklar)", "Abwehrlinie", "Kompaktheit", "Regler 5 (unklar)"]; // roh
        const SCHALTER: [&str; 7] = ["Angriffsart", "Spielaufbau", "Angriffsraum", "Positionsspiel", "Abwehrart", "Eindämmung", "Pressing"]; // roh
        const AUTO: [&str; 3] = ["Automatik +0x1465", "Automatik +0x1466", "Automatik +0x1468"]; // roh
        match self.art {
            Art::Preset => "Aktives Preset".into(), Art::Stufe => "Angriffsstufe".into(), Art::Erlaubt => "Erlaubte Wechsel".into(), // roh
            Art::Regler => REGLER[self.i].into(), Art::Schalter => SCHALTER[self.i].into(), Art::Automatik => AUTO[self.i].into(),
            Art::Deckung => format!("Platz {}", self.i), // roh
            Art::Formation => format!("Satz {} Platz {}", self.i / 11, self.i % 11), // roh
            Art::Ort => format!("Satz {} Platz {} {}", self.i % 3, self.i % 30 / 3 + 1, if self.i < 30 { "Tiefe" } else { "Breite" }), // roh
            Art::Anweisung => format!("{} {}", if self.i < 2 { "Angriff" } else { "Abwehr" }, self.i % 2 + 1), // roh
        }
    }
    /// The value as FL27's menu names it. The words of the switches are those of Tactics.bin (fl27::schalter_schreiben).
    pub fn text(&self, v: u32) -> String {
        const WORTE: [[&str; 2]; 7] = [["konter", "ballbesitz"], ["lang", "kurz"], ["fluegel", "mitte"], ["halten", "flexibel"], ["vorne", "tief"], ["mitte", "fluegel"], ["aggressiv", "zurueck"]]; // roh
        match self.art {
            Art::Schalter => format!("{v} ({})", crate::inhalt::t(&format!("ui.t9.w.{}", WORTE[self.i][v as usize & 1]))),
            Art::Formation => crate::pesdb::POS[v as usize % 13].into(),
            Art::Deckung if v == 255 => "keine".into(), // roh
            Art::Anweisung if v == 0 => "0 (keine)".into(), // roh
            Art::Anweisung => format!("{v} ({})", crate::inhalt::t(&format!("ui.t9.anw.{}", crate::taktik9::anweisung_key(v as u8)))),
            _ => v.to_string(),
        }
    }
}
impl Kopie {
    fn text(&self, f: &Feld) -> String { self.wert(f).map(|v| f.text(v)).unwrap_or_else(|e| e) }
    pub fn wechsel_text(&self) -> String {
        match self.wechsel() {
            Ok(v) if v.is_empty() => "leer".into(), // roh
            Ok(v) => v.iter().map(|w| format!("Art {} geht {} kommt {}", w[0], w[1], w[2])).collect::<Vec<_>>().join(" | "), // roh
            Err(e) => e,
        }
    }
}

pub const SEITEN: [&str; 2] = ["Heim", "Gast"]; // roh
/// Every value as (name, text), both copies: what the log compares from one reading to the next.
fn werte(m: &mut dyn Mem) -> Vec<(String, String)> {
    let sp = match spiel(m) { Ok(p) => p, Err(e) => return vec![("Zustand".into(), e)] }; // roh
    let mut v = vec![("Zustand".to_string(), format!("Spiel offen, Objekt {sp:#x}"))]; // roh
    for (s, n) in SEITEN.iter().enumerate() {
        let x = match seite(m, sp, s) { Ok(x) => x, Err(e) => { v.push((format!("{n} · Zustand"), e)); continue } }; // roh
        v.push((format!("{n} · Zustand"), format!("Puffer {:#x}, {}", x.puffer, if x.direkt { "bei +0x1910 steht der Eintrag selbst" } else { "bei +0x1910 steht ein Zeiger auf den Eintrag" }))); // roh
        for (kn, k) in [("Lesekopie", &x.lese), ("Schreibkopie", &x.schreib)] { // roh
            for f in felder() {
                let gruppe = match f.art { Art::Preset | Art::Stufe | Art::Erlaubt | Art::Automatik => String::new(), Art::Formation | Art::Ort => format!("Preset {} · Formation ", f.p), Art::Deckung => format!("Preset {} · Manndeckung ", f.p), Art::Anweisung => format!("Preset {} · Anweisung ", f.p), _ => format!("Preset {} · ", f.p) }; // roh
                v.push((format!("{n} · {kn} · {gruppe}{}", f.name()), k.text(&f)));
            }
            v.push((format!("{n} · {kn} · Wechsel-Liste"), k.wechsel_text())); // roh
        }
    }
    v
}
/// The whole tactic for reading: one line per group, each with its comparison of the two copies.
pub fn bericht(m: &mut dyn Mem) -> String {
    let sp = match spiel(m) { Ok(p) => p, Err(e) => return e };
    let mut o = format!("Spiel offen, Objekt {sp:#x}\n"); // roh
    o += &match statistik(m, sp) { Ok(a) => format!("Statistik: erster Spieler bei {a:#x}\n"), Err(e) => format!("Statistik: {e}\n") }; // roh
    for (s, n) in SEITEN.iter().enumerate() {
        let x = match seite(m, sp, s) { Ok(x) => x, Err(e) => { o += &format!("\n== {n} ==\n{e}\n"); continue } };
        o += &format!("\n== {n} == Puffer {:#x}, {}\n", x.puffer, if x.direkt { "bei +0x1910 steht der Eintrag selbst" } else { "bei +0x1910 steht ein Zeiger auf den Eintrag" }); // roh
        let aktiv = x.lese.wert(&felder()[0]).ok();
        let gruppen: [(Art, &str); 5] = [(Art::Regler, "Regler"), (Art::Schalter, "Schalter"), (Art::Formation, "Formation"), (Art::Anweisung, "Anweisungen"), (Art::Deckung, "Manndeckung")]; // roh
        let zeile = |titel: &str, fs: &[Feld]| {
            let eins = |k: &Kopie| fs.iter().map(|f| if f.art == Art::Formation { k.text(f) } else { format!("{} {}", f.name(), k.text(f)) }).collect::<Vec<_>>().join(" · ");
            let (a, b) = (eins(&x.lese), eins(&x.schreib));
            if a == b { format!("{titel}: {a}  [Kopien gleich]\n") } else { format!("{titel}: {a}\n  ABWEICHUNG, Schreibkopie: {b}\n") } // roh
        };
        let alle = felder();
        o += &zeile("Allgemein", &alle.iter().copied().filter(|f| matches!(f.art, Art::Preset | Art::Stufe | Art::Erlaubt | Art::Automatik)).collect::<Vec<_>>()); // roh
        for p in 0..3 {
            o += &format!("- Preset {p}{}\n", if aktiv == Some(p as u32) { " (aktiv)" } else { "" }); // roh
            for (art, titel) in gruppen { o += &zeile(&format!("  {titel}"), &alle.iter().copied().filter(|f| f.art == art && f.p == p && (art != Art::Formation || f.i < 11)).collect::<Vec<_>>()); }
        }
        o += &format!("Wechsel-Liste: Schreibkopie {} · Lesekopie {}\n", x.schreib.wechsel_text(), x.lese.wechsel_text()); // roh
    }
    o
}
/// The lines for what changed between two readings.
fn aenderungen(alt: &[(String, String)], neu: &[(String, String)]) -> Vec<String> {
    let a: std::collections::HashMap<&str, &str> = alt.iter().map(|x| (x.0.as_str(), x.1.as_str())).collect();
    neu.iter().filter_map(|(k, v)| match a.get(k.as_str()) { Some(x) if x == v => None, Some(x) => Some(format!("{k}: {x} → {v}")), None if k.ends_with("Zustand") => Some(format!("{k}: {v}")), None => None }).collect() // roh
}

/// `calciom --taktik-lesen [<seconds>] [<log file>]`: the state once, then only changes, each with the time.
pub fn kommando(args: &[String]) -> Result<(), String> {
    crate::inhalt::sprache_setzen(crate::inhalt::Sprache::De);
    let sekunden: u64 = match args.first() { Some(a) => a.parse().map_err(|_| format!("Keine Sekundenzahl: {a}"))?, None => 0 }; // roh
    let mut log = match args.get(1) {
        Some(p) => Some(std::fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e| format!("{p}: {e}"))?),
        None => None,
    };
    let mut aus = |z: &str| -> Result<(), String> {
        use std::io::Write;
        println!("{z}");
        match log.as_mut() { Some(f) => writeln!(f, "{z}").map_err(|e| e.to_string()), None => Ok(()) }
    };
    let uhr = || crate::game::zeittext(std::time::SystemTime::now()).unwrap_or_default();
    let mut m = crate::fl27::finder()?.ok_or("FL27 läuft nicht. Erst FL27 starten und ein Spiel öffnen.")?; // roh
    let mut alt = werte(m.as_mut());
    aus(&format!("{} Stand\n{}", uhr(), bericht(m.as_mut())))?; // roh
    let stat = match spiel(m.as_mut()) { Ok(sp) => statistik(m.as_mut(), sp), Err(e) => Err(e) };
    if let Ok(a) = stat {
        let b = crate::fl27::bloecke(m.as_mut());
        aus(&format!("CalcioMs Suche findet {b:#x?}: {}", if b.contains(&a) { "gleiche Stelle" } else { "ANDERE Stelle" }))?; // roh
    }
    let ende = std::time::Instant::now() + std::time::Duration::from_secs(sekunden);
    while std::time::Instant::now() < ende {
        std::thread::sleep(std::time::Duration::from_millis(500));
        if !m.alive() { return aus(&format!("{} FL27 wurde beendet", uhr())); } // roh
        let neu = werte(m.as_mut());
        for z in aenderungen(&alt, &neu) { aus(&format!("{} {z}", uhr()))?; }
        alt = neu;
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::fl27taktik::*;
    /// A made-up FL27: pieces of memory at their addresses, everything else unreadable.
    #[derive(Clone)]
    pub struct Nachbau(pub Vec<(u64, Vec<u8>)>);
    impl Mem for Nachbau {
        fn regions(&mut self) -> Vec<(u64, u64)> { vec![] }
        fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> {
            self.0.iter().find_map(|(b, d)| { let o = adr.checked_sub(*b)? as usize; d.get(o..o.checked_add(n)?).map(<[u8]>::to_vec) })
        }
        fn alive(&mut self) -> bool { true }
    }
    impl Nachbau {
        pub fn setzen(&mut self, adr: u64, b: &[u8]) {
            let (basis, d) = self.0.iter_mut().find(|(x, d)| adr >= *x && adr + b.len() as u64 <= *x + d.len() as u64).expect("address"); // roh
            let o = (adr - *basis) as usize;
            d[o..o + b.len()].copy_from_slice(b);
        }
    }
    const SPIEL: u64 = 0x2000_0000;
    pub fn puffer_ab(s: usize) -> u64 { 0x3000_0000 + s as u64 * 0x100_0000 }
    fn ressource(s: usize) -> u64 { 0x2100_0000 + s as u64 * 0x1000 }
    /// Both sides set up with plausible values: slider i of preset p = 1 + p + i, switches 0/1 in turn, instruction 13 as first defence.
    pub fn gueltig() -> Nachbau {
        let mut m = Nachbau(vec![(PRUEF_CODE.0, PRUEF_CODE.1.to_vec()), (MATCH_ZEIGER, SPIEL.to_le_bytes().to_vec()), (SPIEL, vec![0; 0x2e58])]);
        for s in 0..2 {
            m.0.push((ressource(s), vec![0; 0x18]));
            m.0.push((puffer_ab(s), vec![0; SCHREIBKOPIE as usize + STUFE + 4]));
            let e = SPIEL + EINTRAG + s as u64 * EINTRAG_LEN;
            m.setzen(e, &0x1425_97500u64.to_le_bytes());
            m.setzen(e + 8, &[1]);
            m.setzen(e + 0x10, &ressource(s).to_le_bytes());
            m.setzen(ressource(s) + 0x10, &puffer_ab(s).to_le_bytes());
            for k in [LESEKOPIE, SCHREIBKOPIE] {
                for f in felder() {
                    let v: u32 = match f.art { Art::Regler => (1 + f.p + f.i) as u32, Art::Schalter => f.i as u32 % 2, Art::Formation => [0, 1, 1, 3, 2, 4, 5, 8, 10, 9, 12][f.i % 11], Art::Ort => [[10, 63], [10, 41], [15, 89], [15, 15], [20, 52], [25, 40], [30, 60], [40, 88], [40, 16], [43, 52]][f.i % 30 / 3][f.i / 30], Art::Deckung => 255, Art::Anweisung if f.i == 2 => 13, Art::Stufe => 2, _ => 0 };
                    m.setzen(puffer_ab(s) + k + f.ab as u64, &v.to_le_bytes()[..f.breite]);
                }
            }
        }
        m
    }
    fn feld(art: Art, p: usize, i: usize) -> Feld { felder().into_iter().find(|f| (f.art, f.p, f.i) == (art, p, i)).unwrap() }

    #[test]
    fn gueltiges_team() {
        let mut m = gueltig();
        let sp = spiel(&mut m).unwrap();
        let x = seite(&mut m, sp, 1).unwrap();
        assert!(x.direkt && x.lese == x.schreib);
        assert_eq!(x.puffer, puffer_ab(1));
        assert_eq!(x.lese.wert(&feld(Art::Regler, 2, 2)), Ok(5));
        assert!(felder().iter().all(|f| x.lese.wert(f).is_ok()));
        // no two values share a byte, and all lie in what is read
        let mut b: Vec<usize> = felder().iter().flat_map(|f| f.ab..f.ab + f.breite).collect();
        assert!(b.iter().all(|o| STUECKE.iter().any(|(a, n)| (*a..a + n).contains(o))));
        let n = b.len(); b.sort(); b.dedup();
        assert_eq!(n, b.len());
        crate::inhalt::sprache_setzen(crate::inhalt::Sprache::De);
        let t = bericht(&mut m);
        assert!(t.contains("Abwehrlinie 3") && t.contains("13 (Gegenpressing)") && t.contains("[Kopien gleich]") && !t.contains("ABWEICHUNG"), "{t}");
        // the other reading: a pointer to the entry
        let e = sp + EINTRAG;
        let eintrag = m.read(e, EINTRAG_LEN as usize).unwrap();
        m.0.push((0x2200_0000, eintrag));
        m.setzen(e, &[0; EINTRAG_LEN as usize]);
        m.setzen(e, &0x2200_0000u64.to_le_bytes());
        assert!(!seite(&mut m, sp, 0).unwrap().direkt);
    }
    #[test]
    fn falsche_zeiger() {
        let e = SPIEL + EINTRAG;
        for (adr, b, was) in [(e + 8, vec![0u8], "Byte +8 ist 0"), (e + 8, vec![2], "Byte +8 ist 2"), (e + 0x10, vec![0; 8], "Zeiger +0x10 = 0x0"), (e + 0x10, vec![0xff; 8], "Zeiger +0x10"), (e + 0x10, 0x5000_0000u64.to_le_bytes().to_vec(), "nicht lesbar"), (ressource(0) + 0x10, vec![0; 8], "Ressource"), (ressource(0) + 0x10, 0x5000_0000u64.to_le_bytes().to_vec(), "nicht lesbar")] {
            let mut m = gueltig();
            m.setzen(adr, &b);
            let f = seite(&mut m, SPIEL, 0).err().expect(was);
            assert!(f.contains(was), "{was}: {f}");
            assert!(seite(&mut m, SPIEL, 1).is_ok(), "the other side stays readable");
            assert!(bericht(&mut m).contains(was));
        }
        let mut m = gueltig();
        m.setzen(MATCH_ZEIGER, &[0; 8]);
        assert!(bericht(&mut m).starts_with("Kein Spiel offen"));
        m.setzen(MATCH_ZEIGER, &[1; 8]);
        assert!(bericht(&mut m).contains("Stelle passt nicht"));
        m.setzen(PRUEF_CODE.0, &[0x90]);
        assert!(bericht(&mut m).contains("andere FL27-Fassung"));
        assert!(bericht(&mut Nachbau(vec![])).contains("nicht lesbar"));
    }
    #[test]
    fn werte_ausserhalb() {
        for (art, v) in [(Art::Preset, 3u32), (Art::Regler, 0), (Art::Regler, 11), (Art::Schalter, 2), (Art::Formation, 13), (Art::Deckung, 11), (Art::Anweisung, 17), (Art::Stufe, 5)] {
            let (mut m, f) = (gueltig(), feld(art, 0, 0));
            m.setzen(puffer_ab(0) + LESEKOPIE + f.ab as u64, &v.to_le_bytes()[..f.breite]);
            let x = seite(&mut m, SPIEL, 0).unwrap();
            assert!(x.lese.wert(&f).unwrap_err().contains("Stelle passt nicht"), "{art:?} {v}");
            assert!(x.schreib.wert(&f).is_ok());
            assert!(bericht(&mut m).contains(&format!("[{}]", hex(&v.to_le_bytes()[..f.breite]))));
        }
        let mut m = gueltig();
        m.setzen(puffer_ab(0) + SCHREIBKOPIE + WECHSEL as u64, &7u32.to_le_bytes());
        assert!(seite(&mut m, SPIEL, 0).unwrap().schreib.wechsel().is_err());
    }
    #[test]
    fn kopien_und_aenderungen() {
        let mut m = gueltig();
        let alt = werte(&mut m);
        let f = feld(Art::Regler, 0, 2);
        m.setzen(puffer_ab(0) + SCHREIBKOPIE + f.ab as u64, &[8]);
        for (i, v) in [1u32, 0, 14, 9].iter().enumerate() { m.setzen(puffer_ab(1) + SCHREIBKOPIE + (WECHSEL + 4 * i) as u64, &v.to_le_bytes()); }
        assert!(bericht(&mut m).contains("ABWEICHUNG, Schreibkopie: Abstand Mitspieler 1 · Regler 2 (unklar) 2 · Abwehrlinie 8"));
        assert_eq!(aenderungen(&alt, &werte(&mut m)), ["Heim · Schreibkopie · Preset 0 · Abwehrlinie: 3 → 8", "Gast · Schreibkopie · Wechsel-Liste: leer → Art 0 geht 14 kommt 9"]);
        // the match ends: one line, not one per value
        m.setzen(MATCH_ZEIGER, &[0; 8]);
        assert_eq!(aenderungen(&alt, &werte(&mut m)).len(), 1);
    }
    /// The real addresses of the statistics block, as CalcioM's search finds it: the first home record.
    #[test]
    fn statistik_ueber_den_zeiger() {
        let mut m = gueltig();
        let (r, p) = (0x2300_0000u64, 0x4000_0000u64);
        m.0.push((r, vec![0; 0x18]));
        m.0.push((p, vec![0; 0x100000]));
        assert!(statistik(&mut m, SPIEL).is_err());
        m.setzen(SPIEL + EINTRAG_STATISTIK + 8, &[1]);
        m.setzen(SPIEL + EINTRAG_STATISTIK + 0x10, &r.to_le_bytes());
        m.setzen(r + 0x10, &p.to_le_bytes());
        assert!(statistik(&mut m, SPIEL).unwrap_err().contains("Stelle passt nicht"));
        let ab = p + 8 + 0x750d0 + 0x64d8;
        for s in 0..2 { m.setzen(ab + (s * crate::fl27::SEITE) as u64, &crate::fl27::KOPF[s].to_le_bytes()); }
        assert_eq!(statistik(&mut m, SPIEL), Ok(ab));
    }
}
