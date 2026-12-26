//! `calciom --live-taktik <pesdb> <team> …`: one deliberate change of the opponent's tactic in a running test match, by hand
//! (docs/LIVE-WECHSEL.md). `team` is the opponent's id; his squad in PlayerAssignment.bin decides which side that is.
//!   stand <file>          shows his line-up and saves the running preset's formation (never over an existing file)
//!   formation <file>      writes the formation of such a file (also the way back)
//!   wechsel <raus> <rein> enters a sub (squad places as `stand` shows them)
use crate::fl27taktik as ft;
use std::path::Path;

pub fn kommando(args: &[String]) -> Result<String, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let (Some(pesdb), Some(team)) = (a.first(), a.get(1).and_then(|t| t.parse::<u32>().ok())) else { return Err("--live-taktik <pesdb> <team> stand|formation <Datei> | wechsel <raus> <rein>".into()) }; // roh
    let kader: Vec<u32> = crate::fl27::asg_laden(Path::new(pesdb))?.1.iter().filter(|x| x.team == team).map(|x| x.pid).collect();
    let mut m = crate::fl27::finder()?.ok_or("FL27 läuft nicht")?; // roh
    let m = m.as_mut();
    let sp = ft::spiel(m)?;
    let (s, elf) = (0..2).find_map(|s| ft::gegner(m, sp, s, &kader).ok().map(|e| (s, e))).ok_or("keine Seite passt zu diesem Team")?; // roh
    let x = ft::seite(m, sp, s)?;
    let p = x.lese.wert(&ft::felder()[0])? as usize;
    match a[2..] {
        ["stand", datei] => {
            let f = ft::formation(&x.lese, p, &[])?;
            use std::io::Write;
            let json = serde_json::to_string(&f).map_err(|e| e.to_string())?;
            std::fs::File::create_new(datei).and_then(|mut d| d.write_all(json.as_bytes())).map_err(|e| format!("{datei}: {e}"))?;
            Ok(format!("Seite {} (Team {team}), Preset {p}\nElf {:?}\nBank {:?}\nSchlange {:?}\nListe {}\nFormation {json}", crate::taktiklesen::SEITEN[s], &elf.liste[s][..11], &elf.liste[s][11..], elf.schlange[s], x.lese.wechsel_text())) // roh
        }
        ["formation", datei] => {
            let ziel: ft::Saetze = serde_json::from_str(&std::fs::read_to_string(datei).map_err(|e| format!("{datei}: {e}"))?).map_err(|e| format!("{datei}: {e}"))?;
            let w = ft::formation_werte(&x.lese, p, &ziel)?;
            ft::schreiben(m, s, &kader, &w)?;
            Ok(format!("{} Werte in Preset {p} von {} geschrieben und zurückgelesen", w.len(), crate::taktiklesen::SEITEN[s])) // roh
        }
        ["wechsel", raus, rein] => {
            let z = |t: &str| t.parse::<u32>().map_err(|_| format!("Keine Platznummer: {t}")); // roh
            ft::wechsel_eintragen(m, s, &kader, z(raus)?, z(rein)?)?;
            Ok(format!("Wechsel bei {} eingetragen: Platz {raus} geht, Platz {rein} kommt", crate::taktiklesen::SEITEN[s])) // roh
        }
        _ => Err("stand <Datei> | formation <Datei> | wechsel <raus> <rein>".into()), // roh
    }
}
