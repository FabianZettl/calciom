//! The live tactic of a running FL27 match: where it is, reading it (taktiklesen.rs shows it) and the checked writing of
//! single values for the computer's side (`schreiben`; the memory helper contains this file too).
//! Layout, checked in the code of FL_2027.exe 1.00 and read in a running match (25.12.): a fixed pointer to the match object, in it
//! two entries of 0x28 bytes (byte +8 = 1 when set up, +0x10 resource, resource + 0x10 = buffer). The buffer holds the tactic
//! twice: the copy the engine reads (+4) and the one the menus write (+0xC148). Every pointer and value is checked; what
//! does not fit is reported with its raw bytes, never guessed.
//! Match object and tactic data: located with the help of community hints.
use crate::fl27::Mem;

pub const MATCH_ZEIGER: u64 = 0x1436f3dc8;
/// The game's own check "is there a match" (`cmp qword [match], 0; setne al; ret`): fits only when the pointer is where we think.
pub const PRUEF_CODE: (u64, [u8; 12]) = (0x140a48a50, [0x48, 0x83, 0x3d, 0x70, 0xb3, 0xca, 0x02, 0x00, 0x0f, 0x95, 0xc0, 0xc3]);
pub const EINTRAG: u64 = 0x1910;
pub const EINTRAG_STATISTIK: u64 = 0x2a18;
pub const EINTRAG_LEN: u64 = 0x28;
/// The live squad of each side: entries like those of the tactic; its data starts 8 bytes into the buffer.
pub const EINTRAG_KADER: u64 = 0x1960;
pub const KADER_LEN: usize = 0x2eec;
/// A player in the live squad: the first id, the step to the next player, his stamina in per cent behind his id.
pub const KADER_ID: usize = 0xdc;
pub const KADER_SCHRITT: usize = 0x128;
pub const KADER_KRAFT: usize = 0x59;
pub const LESEKOPIE: u64 = 4;
pub const SCHREIBKOPIE: u64 = 0xc148;
/// The pieces read of each copy (offset, length): permission and substitution list, tactic, attack level.
pub const STUECKE: [(usize, usize); 3] = [(0x8c, 0x4c), (TAKTIK, 0x146c), (STUFE, 4)];
const TAKTIK: usize = 0x8e08;
pub const STUFE: usize = 0xb8a4;
const ERLAUBT: usize = 0x8d;
pub const WECHSEL: usize = 0x90;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Preset, Regler, Schalter,
    /// Position code of place `i % 11` in set `i / 11` (three sets per preset).
    Formation,
    /// Where outfield place `i % 30 / 3 + 1` stands in set `i % 3`: depth for i < 30, else width.
    Ort, Deckung, Anweisung, Automatik, Stufe, Erlaubt }
/// One value of the tactic: `p` its preset, `i` its place in the group, `ab` the offset in a copy, `breite` 1 or 4 bytes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Feld { pub art: Art, pub p: usize, pub i: usize, pub ab: usize, pub breite: usize }
impl Feld {
    fn erlaubt(&self, v: u32) -> bool {
        match self.art {
            Art::Preset => v <= 2, Art::Regler => (1..=10).contains(&v), Art::Schalter | Art::Automatik => v <= 1, Art::Formation => v <= 12,
            Art::Ort => v <= if self.i < 30 { 47 } else { 104 },
            Art::Deckung => v <= 10 || v == 255, Art::Anweisung => v <= 16, Art::Stufe => v <= 4, Art::Erlaubt => true,
        }
    }
}
/// All values of a copy, in the order they are shown.
pub fn felder() -> Vec<Feld> {
    let f = |art, p, i, ab, breite| Feld { art, p, i, ab, breite };
    let mut v = vec![f(Art::Preset, 0, 0, TAKTIK, 4), f(Art::Stufe, 0, 0, STUFE, 4), f(Art::Erlaubt, 0, 0, ERLAUBT, 1)];
    v.extend([0x1465, 0x1466, 0x1468].iter().enumerate().map(|(i, o)| f(Art::Automatik, 0, i, TAKTIK + o, 1)));
    for p in 0..3 {
        v.extend((0..5).map(|i| f(Art::Regler, p, i, TAKTIK + 4 + p * 5 + i, 1)));
        v.extend((0..7).map(|i| f(Art::Schalter, p, i, TAKTIK + 0x13 + p * 7 + i, 1)));
        v.extend((0..33).map(|i| f(Art::Formation, p, i, TAKTIK + 0x28 + p * 132 + i % 11 * 12 + i / 11 * 4, 4)));
        v.extend((0..60).map(|i| f(Art::Ort, p, i, TAKTIK + if i < 30 { 0x1b4 } else { 0x268 } + p * 60 + i % 30 * 2, 1)));
        v.extend((0..4).map(|i| f(Art::Anweisung, p, i, TAKTIK + 0xef8 + (p * 4 + i) * 0x70, 4)));
        v.extend((0..11).map(|i| f(Art::Deckung, p, i, TAKTIK + 0x844 + (p * 11 + i) * 4, 4)));
    }
    v
}

pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ") }
fn u32_at(b: &[u8], i: usize) -> u32 { u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) }
fn u64_at(b: &[u8], i: usize) -> u64 { u64::from_le_bytes(b[i..i + 8].try_into().unwrap()) }
/// A pointer the game can have: user space, not the first pages, aligned.
fn zeiger_ok(p: u64) -> bool { (0x10000..0x7fff_ffff_0000).contains(&p) && p % 8 == 0 }

/// One copy of the tactic: the three pieces at their offsets, the rest zero.
#[derive(Clone, PartialEq)]
pub struct Kopie(Vec<u8>);
impl Kopie {
    fn lesen(m: &mut dyn Mem, ab: u64) -> Option<Kopie> {
        let mut v = vec![0u8; STUFE + 4];
        for (o, n) in STUECKE { v[o..o + n].copy_from_slice(&m.read(ab + o as u64, n)?); }
        Some(Kopie(v))
    }
    /// The checked value, else the raw bytes.
    pub fn wert(&self, f: &Feld) -> Result<u32, String> {
        let b = &self.0[f.ab..f.ab + f.breite];
        let v = if f.breite == 1 { b[0] as u32 } else { u32_at(b, 0) };
        if f.erlaubt(v) { Ok(v) } else { Err(format!("Stelle passt nicht [{}]", hex(b))) } // roh
    }
    /// The substitution list: up to six of (kind, going off, coming on), squad places; FL27's menu puts kind 1 (seen 25.12.).
    pub fn wechsel(&self) -> Result<Vec<[u32; 3]>, String> {
        let n = u32_at(&self.0, WECHSEL) as usize;
        if n > 6 { return Err(format!("Stelle passt nicht [{}]", hex(&self.0[WECHSEL..WECHSEL + 16]))); } // roh
        Ok((0..n).map(|i| std::array::from_fn(|k| u32_at(&self.0, WECHSEL + 4 + i * 12 + k * 4))).collect())
    }
}

/// Buffer behind an entry at `e`, with every step checked.
pub fn puffer(m: &mut dyn Mem, e: u64) -> Result<u64, String> {
    let b = m.read(e, EINTRAG_LEN as usize).ok_or_else(|| format!("Eintrag {e:#x} nicht lesbar"))?; // roh
    let falsch = |was: &str, roh: &[u8]| format!("Stelle passt nicht: {was} [{}]", hex(roh)); // roh
    if b[8] != 1 { return Err(falsch(&format!("Eintrag {e:#x}, Byte +8 ist {} statt 1", b[8]), &b)); } // roh
    let r = u64_at(&b, 0x10);
    if !zeiger_ok(r) { return Err(falsch(&format!("Eintrag {e:#x}, Zeiger +0x10 = {r:#x}"), &b)); } // roh
    let rb = m.read(r, 0x18).ok_or_else(|| falsch(&format!("Ressource {r:#x} nicht lesbar"), &b))?; // roh
    let p = u64_at(&rb, 0x10);
    if !zeiger_ok(p) { return Err(falsch(&format!("Ressource {r:#x}, Zeiger +0x10 = {p:#x}"), &rb)); } // roh
    Ok(p)
}

pub struct Seite { pub puffer: u64, pub lese: Kopie, pub schreib: Kopie,
    /// Which reading of the entry fits: the entry itself or a pointer to it.
    pub direkt: bool }

/// The match object; a plain message when there is none or this is another FL27.
pub fn spiel(m: &mut dyn Mem) -> Result<u64, String> {
    let c = m.read(PRUEF_CODE.0, 12).ok_or("Speicher von FL27 nicht lesbar")?; // roh
    if c != PRUEF_CODE.1 { return Err(format!("Stelle passt nicht: andere FL27-Fassung, Code bei {:#x} [{}]", PRUEF_CODE.0, hex(&c))); } // roh
    let b = m.read(MATCH_ZEIGER, 8).ok_or("Zeiger auf das Spiel nicht lesbar")?; // roh
    match u64_at(&b, 0) {
        0 => Err("Kein Spiel offen: Zeiger auf das Spiel ist 0".into()), // roh
        p if zeiger_ok(p) => Ok(p),
        p => Err(format!("Stelle passt nicht: Zeiger auf das Spiel {p:#x} [{}]", hex(&b))), // roh
    }
}
/// The tactic of side `s` (0 home, 1 away) of the match `spiel`.
pub fn seite(m: &mut dyn Mem, spiel: u64, s: usize) -> Result<Seite, String> {
    let e = spiel + EINTRAG + s as u64 * EINTRAG_LEN;
    let (p, direkt) = match puffer(m, e) {
        Ok(p) => (p, true),
        Err(f) => {
            let z = m.read(e, 8).map(|b| u64_at(&b, 0)).filter(|z| zeiger_ok(*z));
            match z.and_then(|z| puffer(m, z).ok()) { Some(p) => (p, false), None => return Err(f) }
        }
    };
    let mut kopie = |ab| Kopie::lesen(m, p + ab).ok_or_else(|| format!("Taktik bei {:#x} nicht lesbar", p + ab)); // roh
    Ok(Seite { puffer: p, lese: kopie(LESEKOPIE)?, schreib: kopie(SCHREIBKOPIE)?, direkt })
}
/// First player record of the home side in the statistics block, through the match object; checked by both record heads.
pub fn statistik(m: &mut dyn Mem, spiel: u64) -> Result<u64, String> {
    let ab = puffer(m, spiel + EINTRAG_STATISTIK)? + 8 + 0x750d0 + 0x64d8;
    for s in 0..2 {
        let a = ab + (s * crate::fl27::SEITE) as u64;
        let b = m.read(a, 8).ok_or_else(|| format!("Statistik bei {a:#x} nicht lesbar"))?; // roh
        if u32_at(&b, 0) & 0xffff != crate::fl27::KOPF[s] { return Err(format!("Stelle passt nicht: Statistik bei {a:#x} [{}]", hex(&b))); } // roh
    }
    Ok(ab)
}

/// The stamina FL27's own bar shows, by player id, of the match whose statistics block is at `basis`. The block gets a player's
/// stamina only while play runs, so through half-time it still holds the value from before the recovery.
pub fn ausdauer(m: &mut dyn Mem, basis: u64, s: usize) -> Option<Vec<(u32, u8)>> {
    let sp = spiel(m).ok()?;
    if statistik(m, sp).ok()? != basis { return None; }
    let ab = puffer(m, sp + EINTRAG_KADER + s as u64 * EINTRAG_LEN).ok()? + 8;
    let k = m.read(ab, KADER_LEN)?;
    Some((KADER_ID..k.len() - KADER_KRAFT).step_by(KADER_SCHRITT).map(|i| (u32_at(&k, i), k[i + KADER_KRAFT])).filter(|x| x.0 != 0 && x.1 <= 100).collect())
}

/// The line-ups of the running match, only when side `s` is the team with these player ids (the opponent's squad) and the
/// other side is not: who plays for the computer cannot be seen in memory (the queue heads are alike, 25.12.).
pub fn gegner(m: &mut dyn Mem, sp: u64, s: usize, kader: &[u32]) -> Result<crate::fl27::LiveElf, String> {
    if s > 1 { return Err("keine Seite".into()); } // roh
    let ab = statistik(m, sp)?;
    let e = crate::fl27::live_elf(m)?;
    for t in 0..2 {
        for platz in &e.liste[t][..11] {
            let a = ab + (t * crate::fl27::SEITE + *platz as usize * crate::fl27::REC) as u64 + 4;
            let id = m.read(a, 4).map(|b| u32_at(&b, 0)).ok_or("Spieler nicht lesbar")?; // roh
            if kader.contains(&id) != (t == s) { return Err(format!("Seite {t}, Platz {platz}: Spieler {id} passt nicht zum Gegner")); } // roh
        }
    }
    Ok(e)
}
/// Everything that must be right before a write to side `s`: the opponent's side, both copies where the engine has them,
/// every value plausible and alike in both.
fn geprueft(m: &mut dyn Mem, s: usize, kader: &[u32]) -> Result<(u64, Seite, crate::fl27::LiveElf), String> {
    let sp = spiel(m)?;
    let elf = gegner(m, sp, s, kader)?;
    let x = seite(m, sp, s)?;
    if !x.direkt { return Err("Eintrag nur über einen Zeiger gefunden".into()); } // roh
    // the engine keeps the addresses of both copies beside the entry once it has used them
    let e = m.read(sp + EINTRAG + s as u64 * EINTRAG_LEN + 0x18, 16).ok_or("Eintrag nicht lesbar")?; // roh
    for (i, k) in [LESEKOPIE, SCHREIBKOPIE].into_iter().enumerate() {
        let z = u64_at(&e, i * 8);
        if z != 0 && z != x.puffer + k { return Err(format!("Stelle passt nicht: Kopie bei {z:#x} statt {:#x}", x.puffer + k)); } // roh
    }
    for f in &felder() {
        let (a, b) = (x.lese.wert(f)?, x.schreib.wert(f)?);
        if a != b { return Err(format!("Kopien verschieden bei +{:#x}: {a} und {b}", f.ab)); } // roh
    }
    Ok((sp, x, elf))
}
/// How the error of a write begins that was made and did not hold; every other error means nothing was written.
pub const HALB: &str = "beim Zurücklesen"; // roh
/// Puts the old bytes back, last write first; only while the same buffer is still there.
fn zurueck(m: &mut dyn Mem, sp: u64, s: usize, puffer_alt: u64, getan: &[(u64, Vec<u8>)]) -> String {
    let gleich = spiel(m) == Ok(sp) && puffer(m, sp + EINTRAG + s as u64 * EINTRAG_LEN) == Ok(puffer_alt);
    // every value is tried, also after one that failed
    let gut = gleich && getan.iter().rev().filter(|(a, b)| !(m.schreiben(*a, b) && m.read(*a, b.len()).as_ref() == Some(b))).count() == 0;
    format!("{HALB} stand etwas anderes; {}", if gut { "die alten Werte stehen wieder" } else { "die alten Werte konnten NICHT zurückgesetzt werden" }) // roh
}

/// Writes values (place, value now, new value) of the running preset into both copies of side `s`, or nothing at all: only
/// the opponent (`kader`: his player ids), everything plausible, both copies alike and the values as the caller saw them
/// (another writer, like the menu or the LivePatch, may have been there). Then it reads back; when anything is different the
/// old values go back, unless the match object has moved meanwhile.
pub fn schreiben(m: &mut dyn Mem, s: usize, kader: &[u32], was: &[(Feld, u32, u32)]) -> Result<(), String> {
    if let Some(r) = m.taktik_dienst(s, kader, &was.iter().map(|(f, alt, neu)| (f.ab, *alt, *neu)).collect::<Vec<_>>(), None) { return r; }
    if was.is_empty() { return Err("keine Werte".into()); } // roh
    let (sp, x, _) = geprueft(m, s, kader)?;
    let alle = felder();
    let preset = x.lese.wert(&alle[0])? as usize;
    for (f, alt, neu) in was {
        let gehoert = alle.contains(f) && (f.art == Art::Preset || f.p == preset && (matches!(f.art, Art::Regler | Art::Schalter | Art::Anweisung | Art::Ort) || f.art == Art::Formation && f.i % 11 != 0));
        if !gehoert || !f.erlaubt(*neu) { return Err(format!("Wert {neu} bei +{:#x} nicht erlaubt", f.ab)); } // roh
        if x.lese.wert(f) != Ok(*alt) { return Err(format!("Wert bei +{:#x} inzwischen von anderer Seite geändert", f.ab)); } // roh
    }
    // a formation as it would be afterwards: no second keeper, every place inside its code's zone
    if was.iter().any(|w| matches!(w.0.art, Art::Formation | Art::Ort)) {
        for (satz, plaetze) in formation(&x.lese, preset, was)?.iter().enumerate() {
            for (i, p) in plaetze.iter().enumerate() { if p.0 == 0 || crate::fl27::in_zone(*p) != *p { return Err(format!("Satz {satz}, Platz {}: {p:?} außerhalb der Zone", i + 1)); } } // roh
        }
    }
    m.schreibrecht()?;
    let mut getan: Vec<(u64, Vec<u8>)> = vec![];
    let mut ok = true;
    for k in [SCHREIBKOPIE, LESEKOPIE] {
        for (f, alt, neu) in was {
            let adr = x.puffer + k + f.ab as u64;
            getan.push((adr, alt.to_le_bytes()[..f.breite].to_vec()));
            ok = ok && m.schreiben(adr, &neu.to_le_bytes()[..f.breite]);
        }
    }
    ok = ok && seite(m, sp, s).is_ok_and(|y| y.puffer == x.puffer && was.iter().all(|(f, _, neu)| y.lese.wert(f) == Ok(*neu) && y.schreib.wert(f) == Ok(*neu)));
    if ok { Ok(()) } else { Err(zurueck(m, sp, s, x.puffer, &getan)) }
}
/// The ten outfield places (code, depth, width) of a preset's three sets, with `neu` already in.
pub type Saetze = [[(u8, u8, u8); 10]; 3];
pub fn formation(k: &Kopie, p: usize, neu: &[(Feld, u32, u32)]) -> Result<Saetze, String> {
    let mut o = Saetze::default();
    for f in felder().iter().filter(|f| f.p == p && (f.art == Art::Ort || f.art == Art::Formation && f.i % 11 != 0)) {
        let v = match neu.iter().find(|n| n.0 == *f) { Some(n) => n.2, None => k.wert(f)? } as u8;
        match f.art { Art::Formation => o[f.i / 11][f.i % 11 - 1].0 = v, _ if f.i < 30 => o[f.i % 3][f.i / 3].1 = v, _ => o[f.i % 3][(f.i - 30) / 3].2 = v }
    }
    Ok(o)
}
/// What has to change for this formation, for `schreiben`.
pub fn formation_werte(k: &Kopie, p: usize, ziel: &Saetze) -> Result<Vec<(Feld, u32, u32)>, String> {
    Ok(formation_alle(k, p, ziel)?.into_iter().filter(|w| w.1 != w.2).collect())
}
/// The same with the values that stay.
pub fn formation_alle(k: &Kopie, p: usize, ziel: &Saetze) -> Result<Vec<(Feld, u32, u32)>, String> {
    let mut o = vec![];
    for f in felder().into_iter().filter(|f| f.p == p && (f.art == Art::Ort || f.art == Art::Formation && f.i % 11 != 0)) {
        let neu = match f.art { Art::Formation => ziel[f.i / 11][f.i % 11 - 1].0, _ if f.i < 30 => ziel[f.i % 3][f.i / 3].1, _ => ziel[f.i % 3][(f.i - 30) / 3].2 } as u32;
        let alt = k.wert(&f)?;
        o.push((f, alt, neu));
    }
    Ok(o)
}

/// Enters one substitution for the opponent as FL27's own menu does (seen 25.12.: (1, going off, coming on), then the
/// number, in both copies; FL27 made it at the next stoppage). Only into an empty list, for a man of the eleven who is not
/// the keeper and one from the bench who has not played, with subs left. `raus`/`rein`: squad places.
pub fn wechsel_eintragen(m: &mut dyn Mem, s: usize, kader: &[u32], raus: u32, rein: u32) -> Result<(), String> {
    if let Some(r) = m.taktik_dienst(s, kader, &[], Some((raus, rein))) { return r; }
    let (sp, x, elf) = geprueft(m, s, kader)?;
    let leer: Vec<u8> = [0u32, 0, 255, 255].iter().flat_map(|v| v.to_le_bytes()).collect();
    for k in [&x.lese, &x.schreib] {
        if k.0[WECHSEL..WECHSEL + 16] != leer[..] { return Err(format!("Wechsel-Liste nicht leer [{}]", hex(&k.0[WECHSEL..WECHSEL + 16]))); } // roh
    }
    let rest = x.lese.0[ERLAUBT];
    if rest == 0 || rest > 6 { return Err(format!("keine Wechsel mehr ({rest})")); } // roh
    let (auf, bank) = elf.liste[s].split_at(11);
    if raus == 0 || raus as u8 == auf[0] || raus > 39 || !auf.contains(&(raus as u8)) { return Err(format!("Platz {raus} steht nicht als Feldspieler auf dem Platz")); } // roh
    if rein > 39 || !bank.contains(&(rein as u8)) { return Err(format!("Platz {rein} sitzt nicht auf der Bank")); } // roh
    if elf.schlange[s].iter().any(|q| q.2 != 0 && (q.2 != 0x101 || q.0 == rein || q.1 == rein)) { return Err("FL27 hat noch einen offenen Wechsel, oder der Spieler war schon dabei".into()); } // roh
    let ab = statistik(m, sp)?;
    let id = m.read(ab + (s * crate::fl27::SEITE + rein as usize * crate::fl27::REC) as u64 + 4, 4).map(|b| u32_at(&b, 0)).ok_or("Spieler nicht lesbar")?; // roh
    if !kader.contains(&id) { return Err(format!("Platz {rein}: Spieler {id} gehört nicht zum Gegner")); } // roh
    m.schreibrecht()?;
    let eintrag: Vec<u8> = [1, raus, rein].iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut getan: Vec<(u64, Vec<u8>)> = vec![];
    let mut ok = true;
    for k in [SCHREIBKOPIE, LESEKOPIE] {
        let adr = x.puffer + k + WECHSEL as u64;
        // the entry first, then the number that makes it count
        for (a, neu, alt) in [(adr + 4, &eintrag[..], &leer[4..]), (adr, &1u32.to_le_bytes()[..], &leer[..4])] {
            getan.push((a, alt.to_vec()));
            ok = ok && m.schreiben(a, neu);
        }
    }
    let soll = vec![[1, raus, rein]];
    ok = ok && seite(m, sp, s).is_ok_and(|y| y.lese.wechsel().as_ref() == Ok(&soll) && y.schreib.wechsel().as_ref() == Ok(&soll));
    if ok { Ok(()) } else { Err(zurueck(m, sp, s, x.puffer, &getan)) }
}
