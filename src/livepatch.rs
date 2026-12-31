//! CalcioM-LivePatch (Übergabe 23.11.2026, ~/Projects/pesm/pes-management/uebergabe/pesm-livepatch, ported from livepatch.py):
//! changes of Player.bin / PlayerAssignment / Tactics reach the RUNNING game without a restart. CalcioM writes small patch
//! files next to the game; the Sider module pesm-livepatch.lua writes them into the game's memory when the person presses
//! F7 in the Sider overlay. Live: the 25 attributes, squads (transfers), line-up, shirt numbers, both formations of a team.
//! New players go the same way (Fabian 26.12.: they work live; not measured in the game's memory). Not live (restart):
//! skills, styles, positions, names.
//!
//! Folder <Sider>/content/pesm-livepatch/:
//!   players.txt  "COUNT n" + per field "pid byte_offset bit_shift 7 new" (7-bit attribute fields of the 380-byte in-game block)
//!   teams.txt    "LOC rank hex" (a team NOT patched, its first formation: the module finds the team array with it), then per
//!                team "T rank pid …" (squad in line-up order), "N rank number …", "F rank 1|2 hex" (3 sets × (11 codes + 11 × depth, width)),
//!                "P rank 1|2 hex" (game plan: 7 switch bytes, support, line, compactness).
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const MAX_ZEILEN: usize = 400_000;

/// Attribute (index as pesdb::ATTRS) → (byte offset, bit shift) of its 7-bit field in the 380-byte block.
pub const F7: [(u32, u32); 25] = [(0x03, 0), (0x06, 5), (0x05, 6), (0x08, 0), (0x09, 6), (0x0A, 5), (0x08, 7), (0x0C, 0), (0x0E, 5), (0x10, 0), (0x14, 7), (0x18, 7), (0x18, 0),
    (0x19, 6), (0x15, 6), (0x16, 5), (0x1A, 5), (0x04, 0), (0x0C, 7), (0x0D, 6), (0x04, 7), (0x10, 7), (0x11, 6), (0x12, 5), (0x14, 0)];

/// <Sider>/content/pesm-livepatch for a database folder below <Sider>/livecpk/…, else None.
pub fn live_dir(pesdb: &Path) -> Option<PathBuf> {
    let mut p = pesdb;
    while p.file_name().map_or(true, |n| n != "livecpk") { p = p.parent()?; }
    Some(p.parent()?.join(crate::id("content")).join(crate::id("pesm-livepatch")))
}

fn zeilen(p: &Path) -> Vec<String> { std::fs::read_to_string(p).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default() }
fn speichern(p: &Path, z: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    crate::fl27::atomic_write(p, (z.join(crate::id("\n")) + crate::id("\n")).as_bytes())
}

/// Changed attributes {pid: [(attribute index, new value)]} into players.txt; `anzahl` = players in Player.bin.
/// Some(lines) written, None nothing to do, Some(0) too much (a restart is needed).
pub fn add_players(pesdb: &Path, aenderungen: &[(u32, Vec<(usize, u8)>)], anzahl: usize) -> Result<Option<usize>, String> {
    let Some(d) = live_dir(pesdb) else { return Ok(None) };
    let datei = d.join("players.txt");
    let mut behalten: Vec<((String, String, String), String)> = vec![];
    for z in zeilen(&datei) {
        let w: Vec<&str> = z.split_whitespace().collect();
        if w.len() == 5 { behalten.push(((w[0].into(), w[1].into(), w[2].into()), z.clone())); }
    }
    let neu = zeilen_mischen(&mut behalten, aenderungen);
    if neu == 0 { return Ok(None); }
    if behalten.len() > MAX_ZEILEN { return Ok(Some(0)); }
    let mut out = vec![format!("COUNT {anzahl}")];
    out.extend(behalten.into_iter().map(|x| x.1));
    speichern(&datei, &out)?;
    Ok(Some(out.len() - 1))
}

/// The changed attributes into the kept lines: an existing line (same player, offset, shift) gets the new value, a new
/// one goes to the end. Returns the number of changes. The lines are looked up by key (mysteini 02.12.: a linear search
/// per change took 15 s after a day with FL27 running, thousands of form changes against tens of thousands of lines);
/// order and result as before.
fn zeilen_mischen(behalten: &mut Vec<((String, String, String), String)>, aenderungen: &[(u32, Vec<(usize, u8)>)]) -> usize {
    let mut neu = 0;
    let mut stelle: HashMap<(String, String, String), usize> = HashMap::with_capacity(behalten.len());
    for (n, x) in behalten.iter().enumerate() { stelle.entry(x.0.clone()).or_insert(n); }
    for (pid, att) in aenderungen {
        for &(i, v) in att {
            let Some(&(off, sh)) = F7.get(i) else { continue };
            let k = (pid.to_string(), off.to_string(), sh.to_string());
            let z = format!("{pid} {off} {sh} 7 {v}");
            match stelle.get(&k) { Some(&n) => behalten[n].1 = z, None => { stelle.insert(k.clone(), behalten.len()); behalten.push((k, z)); } }
            neu += 1;
        }
    }
    neu
}

#[cfg(test)]
mod mischen_test {
    /// mysteini 02.12.: the indexed merge gives exactly the lines of the old linear one (with duplicate keys), and fast.
    #[test]
    fn wie_vorher_und_schnell() {
        let alt = |behalten: &mut Vec<((String, String, String), String)>, aenderungen: &[(u32, Vec<(usize, u8)>)]| {
            let mut neu = 0;
            for (pid, att) in aenderungen { for &(i, v) in att {
                let Some(&(off, sh)) = super::F7.get(i) else { continue };
                let k = (pid.to_string(), off.to_string(), sh.to_string());
                let z = format!("{pid} {off} {sh} 7 {v}");
                match behalten.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 = z, None => behalten.push((k, z)) }
                neu += 1;
            } }
            neu
        };
        let mut x: u64 = 7;
        let mut r = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        let mut zeilen: Vec<((String, String, String), String)> = vec![];
        for _ in 0..3000 { let (p, i) = (r() % 400, (r() % 25) as usize); if let Some(&(o, s)) = super::F7.get(i) { let k = (p.to_string(), o.to_string(), s.to_string()); zeilen.push((k, format!("{p} {o} {s} 7 1"))); } }
        let aend: Vec<(u32, Vec<(usize, u8)>)> = (0..600).map(|_| ((r() % 500) as u32, (0..4).map(|_| ((r() % 25) as usize, (r() % 99) as u8)).collect())).collect();
        let (mut a, mut b) = (zeilen.clone(), zeilen.clone());
        assert_eq!(alt(&mut a, &aend), super::zeilen_mischen(&mut b, &aend));
        assert_eq!(a, b, "the merged lines differ");
        // a day in a GigaPack world: tens of thousands of lines, thousands of changed players
        let mut gross: Vec<((String, String, String), String)> = vec![];
        for p in 0..40_000u32 { let (o, s) = super::F7[(p % 20) as usize]; gross.push(((p.to_string(), o.to_string(), s.to_string()), format!("{p} {o} {s} 7 1"))); }
        let viele: Vec<(u32, Vec<(usize, u8)>)> = (0..20_000u32).map(|p| (p * 3, (0..20).map(|i| (i, 5u8)).collect())).collect();
        let t = std::time::Instant::now();
        super::zeilen_mischen(&mut gross, &viele);
        assert!(t.elapsed().as_secs_f64() < 2.0, "merging took {:?}", t.elapsed());
    }
}

fn u32le(b: &[u8], o: usize) -> u32 { u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) }

/// rank of each team (order of Team.bin), the tactics keys per team, and the formation sets per key.
#[allow(clippy::type_complexity)]
fn team_tabellen(pesdb: &Path) -> Result<(HashMap<u32, usize>, HashMap<u32, Vec<u32>>, HashMap<u32, HashMap<u16, HashMap<u16, (u8, u8, u8)>>>), String> {
    let tm = crate::fl27::pesdb_datei(pesdb, "Team.bin")?;
    let rang: HashMap<u32, usize> = (0..tm.len() / 1532).map(|i| (u32le(&tm, i * 1532 + 8), i)).collect();
    let t = crate::fl27::pesdb_datei(pesdb, "Tactics.bin")?;
    let f = crate::fl27::pesdb_datei(pesdb, "TacticsFormation.bin")?;
    // Plan A (bit 24 of the value 0) first, as the team object in memory holds it (formation 1): GigaPack lists Plan B
    // first for 78 teams (Discord StephoSlash 20.12., see fl27::plan_orte)
    let mut kens_m: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
    let mut o = 0;
    while o + 12 <= t.len() { kens_m.entry(u32le(&t, o + 4)).or_default().push((u32le(&t, o + 8) >> 24 & 1, u32le(&t, o))); o += 12; }
    let kens: HashMap<u32, Vec<u32>> = kens_m.into_iter().map(|(team, mut v)| { v.sort_by_key(|x| x.0); (team, v.into_iter().map(|x| x.1).collect()) }).collect();
    let mut sets: HashMap<u32, HashMap<u16, HashMap<u16, (u8, u8, u8)>>> = HashMap::new();
    let mut o = 0;
    while o + 12 <= f.len() {
        let (k, c, d, q, pl) = (u32le(&f, o), u32le(&f, o + 4), f[o + 8], f[o + 9], u16::from_le_bytes([f[o + 10], f[o + 11]]));
        sets.entry(k).or_default().entry(pl >> 4).or_default().insert(pl & 15, (c as u8, d, q));
        o += 12;
    }
    Ok((rang, kens, sets))
}
fn block(sets: &HashMap<u32, HashMap<u16, HashMap<u16, (u8, u8, u8)>>>, k: u32) -> Option<Vec<u8>> {
    let s = sets.get(&k)?;
    if (0..3u16).any(|i| s.get(&i).map_or(true, |v| v.len() < 11)) { return None; }
    let mut out = vec![];
    for i in 0..3u16 {
        let v = &s[&i];
        for j in 0..11u16 { out.push(v[&j].0); }
        for j in 0..11u16 { out.push(v[&j].1); out.push(v[&j].2); }
    }
    Some(out)
}
/// The packed game plan value of every Tactics.bin record (kennung → u32).
fn plan_werte(pesdb: &Path) -> Result<HashMap<u32, u32>, String> {
    let t = crate::fl27::pesdb_datei(pesdb, "Tactics.bin")?;
    Ok(t.chunks_exact(12).map(|c| (u32le(c, 0), u32le(c, 8))).collect())
}
/// The game plan as the team object in memory holds it (read in game 29.11.): the seven team switches as bytes 0/1
/// (attack style, build-up, attacking area, positioning, defensive style, containment area, pressing; fl27::schalter_schreiben
/// has their bits), then support range, defensive line and compactness as shown in the game (half-byte + 1).
fn plan_bytes(v: u32) -> Vec<u8> {
    let mut b: Vec<u8> = [25u32, 30, 28, 23, 29, 27, 26].iter().map(|&x| ((v >> x) & 1) as u8).collect();
    b.extend([(v >> 4 & 15) as u8 + 1, (v >> 8 & 15) as u8 + 1, (v & 15) as u8 + 1]);
    b
}
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

/// Squad order, shirt numbers and formations of team `tid` as they are in the files now into teams.txt (a newer entry
/// replaces the team's older one). false when it cannot be patched (unknown team, no locator).
pub fn add_team(pesdb: &Path, tid: u32) -> Result<bool, String> { add_teams(pesdb, &[tid]) }
/// The same for many teams, with the database read once (Fabian 14.12.: 240 teams a day took 4 s, each read it anew).
pub fn add_teams(pesdb: &Path, tids: &[u32]) -> Result<bool, String> {
    let Some(d) = live_dir(pesdb) else { return Ok(false) };
    if tids.is_empty() { return Ok(false); }
    let (rang, kens, sets) = team_tabellen(pesdb)?;
    let pa = crate::fl27::asg_parse(&crate::fl27::pesdb_datei(pesdb, "PlayerAssignment.bin")?);
    let werte = plan_werte(pesdb)?;
    let mut kader: HashMap<u32, Vec<(u32, u32, u32)>> = tids.iter().filter(|t| rang.contains_key(t)).map(|&t| (t, vec![])).collect();
    for a in &pa { if let Some(v) = kader.get_mut(&a.team) { v.push(((a.k >> 10) & 63, a.pid, (a.k & 127) + 1)); } }
    let (mut mein, mut neu) = (vec![], std::collections::HashSet::new());
    for tid in tids {
        let Some(mut sq) = kader.remove(tid) else { continue };
        let r = rang[tid];
        neu.insert(r);
        sq.sort();
        sq.truncate(40);
        mein.push(format!("T {r} {}", sq.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(" ")));
        mein.push(format!("N {r} {}", sq.iter().map(|x| x.2.to_string()).collect::<Vec<_>>().join(" ")));
        for (i, &k) in kens.get(tid).map(|v| v.as_slice()).unwrap_or(&[]).iter().take(2).enumerate() {
            if let Some(b) = block(&sets, k) { mein.push(format!("F {r} {} {}", i + 1, hex(&b))); }
            if let Some(&v) = werte.get(&k) { mein.push(format!("P {r} {} {}", i + 1, hex(&plan_bytes(v)))); }
        }
    }
    if neu.is_empty() { return Ok(false); }
    let datei = d.join("teams.txt");
    let alt: Vec<String> = zeilen(&datei).into_iter().filter(|z| matches!(z.chars().next(), Some('T' | 'N' | 'F' | 'P')) && z.split_whitespace().nth(1).and_then(|x| x.parse().ok()).map_or(true, |x: usize| !neu.contains(&x))).collect();
    let mut raenge: std::collections::HashSet<usize> = alt.iter().filter_map(|z| z.split_whitespace().nth(1)?.parse().ok()).collect();
    raenge.extend(neu);
    let Some(loc) = locator(&rang, &kens, &sets, &raenge) else { return Ok(false) };
    let mut out = vec![loc];
    out.extend(alt);
    out.extend(mein);
    speichern(&datei, &out)?;
    Ok(true)
}

/// The locator: a team not patched whose first formation is unique among all formations.
#[allow(clippy::type_complexity)]
fn locator(rang: &HashMap<u32, usize>, kens: &HashMap<u32, Vec<u32>>, sets: &HashMap<u32, HashMap<u16, HashMap<u16, (u8, u8, u8)>>>, raenge: &std::collections::HashSet<usize>) -> Option<String> {
    let mut anzahl: HashMap<Vec<u8>, usize> = HashMap::new();
    for ks in kens.values() { for &k in ks { if let Some(b) = block(sets, k) { *anzahl.entry(b).or_default() += 1; } } }
    let mut teams: Vec<&u32> = kens.keys().collect();
    teams.sort();
    teams.into_iter().find_map(|t2| {
        let rr = *rang.get(t2)?;
        if raenge.contains(&rr) { return None; }
        let b = block(sets, kens[t2][0])?;
        (anzahl[&b] == 1).then(|| format!("LOC {rr} {}", hex(&b)))
    })
}

/// The opponent's half-time plan (Fabian 15.12.: by itself, without F7): halbzeit.txt with a stamp, the locator, his
/// squad (the module checks it is still the same team) and the game plan lines of team `tid` as they are in the files
/// now. The module applies only the plan, once per stamp, when the match clock stands still in the break.
pub fn halbzeit_plan(pesdb: &Path, tid: u32, stempel: &str) -> Result<bool, String> {
    let Some(d) = live_dir(pesdb) else { return Ok(false) };
    let (rang, kens, sets) = team_tabellen(pesdb)?;
    let Some(&r) = rang.get(&tid) else { return Ok(false) };
    let werte = plan_werte(pesdb)?;
    let mut sq: Vec<(u32, u32)> = crate::fl27::asg_parse(&crate::fl27::pesdb_datei(pesdb, "PlayerAssignment.bin")?).iter().filter(|a| a.team == tid).map(|a| ((a.k >> 10) & 63, a.pid)).collect();
    if sq.is_empty() { return Ok(false); }
    sq.sort();
    sq.truncate(40);
    let Some(loc) = locator(&rang, &kens, &sets, &[r].into_iter().collect()) else { return Ok(false) };
    let mut out = vec![format!("HZ {stempel}"), loc, format!("T {r} {}", sq.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(" "))];
    for (i, k) in kens.get(&tid).map(|v| v.as_slice()).unwrap_or(&[]).iter().take(2).enumerate() {
        if let Some(&v) = werte.get(k) { out.push(format!("P {r} {} {}", i + 1, hex(&plan_bytes(v)))); }
    }
    speichern(&d.join("halbzeit.txt"), &out)?;
    Ok(true)
}

/// fluid.txt: locator and squad of the own team `tid`. The module finds the team with it and switches "Fluid Formation" on
/// when its three formation sets differ, else off (Tactics.bin has no field for the switch, docs/LIVE-WECHSEL.md).
pub fn fluid_schreiben(pesdb: &Path, tid: u32) -> Result<bool, String> {
    let Some(d) = live_dir(pesdb) else { return Ok(false) };
    let (rang, kens, sets) = team_tabellen(pesdb)?;
    let Some(&r) = rang.get(&tid) else { return Ok(false) };
    let mut sq: Vec<(u32, u32)> = crate::fl27::asg_parse(&crate::fl27::pesdb_datei(pesdb, "PlayerAssignment.bin")?).iter().filter(|a| a.team == tid).map(|a| ((a.k >> 10) & 63, a.pid)).collect();
    if sq.is_empty() { return Ok(false); }
    sq.sort();
    sq.truncate(40);
    // not a team with a patch waiting: the game may still hold its old formation
    let mut raenge: std::collections::HashSet<usize> = zeilen(&d.join("teams.txt")).iter().filter_map(|z| z.strip_prefix("T ")?.split_whitespace().next()?.parse().ok()).collect(); // roh
    raenge.insert(r);
    let Some(loc) = locator(&rang, &kens, &sets, &raenge) else { return Ok(false) };
    speichern(&d.join("fluid.txt"), &[loc, format!("T {r} {}", sq.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(" "))])?;
    Ok(true)
}

/// Puts the module into <Sider>/modules and its line into sider.ini (once; the ini is backed up by the caller's routine).
pub fn modul_einrichten(sider: &Path, assets: &Path) -> Result<bool, String> {
    let quelle = assets.join(crate::id("livepatch")).join("pesm-livepatch.lua");
    let Ok(lua) = std::fs::read(&quelle) else { return Ok(false) };
    let ziel = sider.join(crate::id("modules")).join("pesm-livepatch.lua");
    if std::fs::read(&ziel).ok().as_deref() != Some(&lua[..]) { crate::fl27::atomic_write(&ziel, &lua)?; }
    Ok(true)
}
/// The sider.ini text with the module line (after the first lua.module line), unchanged when it is there.
pub fn ini_mit_modul(t: &str) -> String { ini_mit_lua(t, "pesm-livepatch.lua") }
/// The sider.ini text with `lua.module = "<name>"` (after the first lua.module line), unchanged when it is there.
/// A line switched off after an earlier match is switched on again in its place, and further switched-off copies of it
/// go (Fabian 02.12.: every match had added one more commented line).
pub fn ini_mit_lua(t: &str, name: &str) -> String {
    let modul = |z: &str| { let r = z.trim_start().trim_start_matches([';', '#']).trim_start(); r.starts_with("lua.module") && r.contains(&format!("\"{name}\"")) };
    let aus = |z: &str| z.trim_start().starts_with([';', '#']);
    if t.lines().any(|z| modul(z) && !aus(z)) { return t.to_string(); }
    let nl = if t.contains(crate::id("\r\n")) { crate::id("\r\n") } else { crate::id("\n") };
    let ende = if t.ends_with('\n') { nl } else { "" };
    if t.lines().any(|z| modul(z) && aus(z)) {
        let mut an = false;
        let out: Vec<String> = t.lines().filter_map(|z| {
            if !(modul(z) && aus(z)) { return Some(z.to_string()); }
            if an { return None; }
            an = true;
            let einzug: String = z.chars().take_while(|c| c.is_whitespace()).collect();
            Some(format!("{einzug}lua.module = \"{name}\""))
        }).collect();
        return out.join(nl) + ende;
    }
    let mut out = vec![];
    let mut drin = false;
    for z in t.lines() {
        out.push(z.to_string());
        if !drin && z.trim_start().starts_with("lua.module") {
            let einzug: String = z.chars().take_while(|c| c.is_whitespace()).collect();
            out.push(format!("{einzug}lua.module = \"{name}\""));
            drin = true;
        }
    }
    if !drin { out.push(format!("lua.module = \"{name}\"")); } // roh
    out.join(if t.contains(crate::id("\r\n")) { crate::id("\r\n") } else { crate::id("\n") }) + if t.ends_with('\n') { if t.contains(crate::id("\r\n")) { crate::id("\r\n") } else { crate::id("\n") } } else { "" }
}

/// Marker for "the running game cannot take this in": a new league or first Tactics.bin records. CalcioM deletes it
/// when it starts FL27 itself (the game then loads the files as they are).
/// shortcut: a game started outside CalcioM keeps an old marker (one restart too many), compare with the process start time if that bothers.
pub fn neustart_merken(pesdb: &Path, teams: &[u32]) -> Result<(), String> {
    let Some(d) = live_dir(pesdb) else { return Ok(()) };
    let mut z = zeilen(&d.join("neustart.txt"));
    for t in teams { if !z.contains(&t.to_string()) { z.push(t.to_string()); } }
    speichern(&d.join("neustart.txt"), &z)
}
pub fn neustart_loeschen(pesdb: &Path) { if let Some(d) = live_dir(pesdb) { let _ = std::fs::remove_file(d.join("neustart.txt")); } }
/// Does one of `teams` (the two of the match) need a restart? Changes at other clubs don't matter for this
/// match (Fabian 26.11.: the restart hint came although his match had no new players); an old mark without teams does.
pub fn neustart_noetig(pesdb: &Path, teams: &[u32]) -> bool {
    let Some(d) = live_dir(pesdb) else { return false };
    zeilen(&d.join("neustart.txt")).iter().any(|z| z.trim().parse::<u32>().map_or(!z.trim().is_empty(), |t| teams.contains(&t)))
}

/// Can the running game take the career's patches: the module is on in sider.ini and the career is the first active
/// CalcioM database (else the game runs another career or world and the patches would land in the wrong database).
pub fn ini_passt(t: &str, cpk: &str) -> bool {
    let aktiv = |z: &&str| { let z = z.trim_start(); !z.starts_with(';') && !z.starts_with('#') };
    let modul = t.lines().filter(aktiv).any(|z| z.trim_start().starts_with("lua.module") && z.contains("pesm-livepatch.lua"));
    let erste = t.lines().filter(aktiv).filter_map(|z| z.trim_start().strip_prefix("cpk.root")?.split(crate::id("\\livecpk\\")).nth(1).map(|r| r.trim_end().trim_end_matches('"').to_string()))
        .find(|n| crate::fl27::eigener_cpk(n) && n != crate::fl27::DIRECT_ROOT);
    modul && erste.as_deref() == Some(cpk)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wesys(p: &Path, d: &[u8]) {
        use std::io::Write;
        let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        e.write_all(d).unwrap();
        let z = e.finish().unwrap();
        let mut out = b"\x00\x00\x01WESYS".to_vec();
        out.extend((z.len() as u32).to_le_bytes());
        out.extend((d.len() as u32).to_le_bytes());
        out.extend(z);
        std::fs::write(p, out).unwrap();
    }
    #[test]
    fn wie_livepatch_py() {
        let root = std::env::temp_dir().join(format!("pesm-livepatch-{}", std::process::id()));
        let db = root.join("SiderAddons/livecpk/x/common/etc/pesdb");
        std::fs::create_dir_all(&db).unwrap();
        let tids = [10u32, 20, 30, 40];
        wesys(&db.join("Team.bin"), &tids.iter().flat_map(|&t| { let mut v = vec![0u8; 8]; v.extend(t.to_le_bytes()); v.extend(vec![0u8; 1532 - 12]); v }).collect::<Vec<_>>());
        let mut pa = vec![];
        for &t in &tids { for slot in 0..14u32 { for x in [0, t * 100 + slot, t, (slot << 10) | (slot + 5)] { pa.extend(x.to_le_bytes()); } } }
        wesys(&db.join("PlayerAssignment.bin"), &pa);
        let (mut tac, mut fm) = (vec![], vec![]);
        for (n, &t) in tids.iter().enumerate() {
            for j in 0..2u32 {
                let k = 1 + n as u32 * 2 + j;
                for x in [k, t, 0] { tac.extend(x.to_le_bytes()); }
                for s in 0..3u16 { for i in 0..11u16 {
                    fm.extend(k.to_le_bytes()); fm.extend((if i == 0 { 0u32 } else { 1 }).to_le_bytes());
                    fm.push((3 + i as u32 + k) as u8); fm.push(50 + s as u8); fm.extend((s * 16 + i).to_le_bytes());
                } }
            }
        }
        wesys(&db.join("Tactics.bin"), &tac);
        wesys(&db.join("TacticsFormation.bin"), &fm);
        assert_eq!(live_dir(&db), Some(root.join("SiderAddons/content/pesm-livepatch")));
        assert_eq!(live_dir(Path::new("/nowhere/pesdb")), None);
        assert!(add_team(&db, 20).unwrap());
        let teams = std::fs::read_to_string(live_dir(&db).unwrap().join("teams.txt")).unwrap();
        let z: Vec<&str> = teams.lines().collect();
        assert!(z[0].starts_with("LOC ") && !z[0].starts_with("LOC 1 "));
        let t: Vec<&str> = z.iter().find(|l| l.starts_with("T 1 ")).unwrap().split_whitespace().collect();
        assert_eq!(&t[2..4], &["2000", "2001"]);
        assert_eq!(t.len(), 16);
        let n: Vec<&str> = z.iter().find(|l| l.starts_with("N 1 ")).unwrap().split_whitespace().collect();
        assert_eq!(&n[2..4], &["6", "7"]);
        assert!(z.iter().filter(|l| l.starts_with("F ")).all(|l| l.split_whitespace().nth(3).unwrap().len() == 198));
        // the game plan next to each formation: seven switches, then the sliders (packed 0 → 1 each)
        assert!(z.iter().filter(|l| l.starts_with("P 1 ")).count() >= 1 && z.iter().filter(|l| l.starts_with("P ")).all(|l| l.split_whitespace().nth(3) == Some("00000000000000010101")));
        assert_eq!(plan_bytes(0x42a89725), vec![1, 1, 0, 1, 0, 0, 0, 3, 8, 6], "St. Pauli as seen in the game 29.11.");
        assert!(add_team(&db, 20).unwrap() && add_team(&db, 30).unwrap());
        let teams = std::fs::read_to_string(live_dir(&db).unwrap().join("teams.txt")).unwrap();
        assert_eq!(teams.lines().filter(|l| l.starts_with("T ")).count(), 2);
        // both at once (and an unknown team) give the same file as one after the other
        assert!(add_teams(&db, &[20, 99, 30]).unwrap() && !add_teams(&db, &[99]).unwrap() && !add_teams(&db, &[]).unwrap());
        assert_eq!(std::fs::read_to_string(live_dir(&db).unwrap().join("teams.txt")).unwrap(), teams);
        let loc: usize = teams.lines().next().unwrap().split_whitespace().nth(1).unwrap().parse().unwrap();
        assert!(loc != 1 && loc != 2);
        // the half-time plan: stamp, locator (another team), the squad and only plan lines, in its own file
        assert!(halbzeit_plan(&db, 30, "a1").unwrap() && !halbzeit_plan(&db, 99, "a2").unwrap());
        let hz = std::fs::read_to_string(live_dir(&db).unwrap().join("halbzeit.txt")).unwrap();
        let z: Vec<&str> = hz.lines().collect();
        assert_eq!(z[0], "HZ a1");
        assert!(z[1].starts_with("LOC ") && !z[1].starts_with("LOC 2 "));
        assert!(z[2].starts_with("T 2 3000 3001"));
        assert!(z[3..].iter().all(|l| l.starts_with("P 2 ")) && z.len() == 5, "{hz}");
        assert_eq!(std::fs::read_to_string(live_dir(&db).unwrap().join("teams.txt")).unwrap(), teams, "teams.txt untouched");
        // the fluid formation: own squad, and a locator that is neither his team nor one with a patch waiting (ranks 1 and 2)
        assert!(fluid_schreiben(&db, 40).unwrap() && !fluid_schreiben(&db, 99).unwrap());
        let fl = std::fs::read_to_string(live_dir(&db).unwrap().join("fluid.txt")).unwrap();
        let z: Vec<&str> = fl.lines().collect();
        assert!(z.len() == 2 && z[0].starts_with("LOC 0 ") && z[1].starts_with("T 3 4000 4001"), "{fl}");
        assert_eq!(add_players(&db, &[(7, vec![(10, 80), (16, 70)])], 1000).unwrap(), Some(2));
        assert_eq!(add_players(&db, &[(7, vec![(10, 81)]), (8, vec![(13, 60)])], 1000).unwrap(), Some(3));
        let p = std::fs::read_to_string(live_dir(&db).unwrap().join("players.txt")).unwrap();
        assert!(p.starts_with("COUNT 1000") && p.contains("7 20 7 7 81") && !p.contains("7 20 7 7 80"));
        assert_eq!(add_players(&db, &[], 1000).unwrap(), None);
        assert!(ini_mit_modul("[x]\n\tlua.module = \"a.lua\"\n").contains("\tlua.module = \"pesm-livepatch.lua\""));
        let alt = "[sider]\r\n\tlua.module = \"lib\\CommonLib.lua\"\r\n\t;lua.module = \"pesm-livepatch.lua\"\r\n\t;lua.module = \"calciom_direktmatch.lua\"\r\n\t;lua.module = \"pesm-livepatch.lua\"\r\n\tlua.module = \"matchset.lua\"\r\n";
        let neu = ini_mit_modul(alt);
        assert_eq!(neu, "[sider]\r\n\tlua.module = \"lib\\CommonLib.lua\"\r\n\tlua.module = \"pesm-livepatch.lua\"\r\n\t;lua.module = \"calciom_direktmatch.lua\"\r\n\tlua.module = \"matchset.lua\"\r\n");
        assert_eq!(ini_mit_modul(&neu), neu, "twice the same");
        assert_eq!(ini_mit_lua(&neu, "calciom_direktmatch.lua").matches("calciom_direktmatch.lua").count(), 1);
        let ini = "\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\n\t;cpk.root = \".\\livecpk\\PESMArsenal01\"\n\tcpk.root = \".\\livecpk\\PESMChelseaFC01\"\n\tlua.module = \"pesm-livepatch.lua\"\n";
        assert!(ini_passt(ini, "PESMChelseaFC01") && !ini_passt(ini, "PESMArsenal01") && !ini_passt(&ini.replace("\tlua", "\t;lua"), "PESMChelseaFC01"));
        // only the teams of the match count; an old mark without teams still does
        assert!(!neustart_noetig(&db, &[5, 6]));
        neustart_merken(&db, &[7]).unwrap();
        neustart_merken(&db, &[7, 9]).unwrap();
        assert!(!neustart_noetig(&db, &[5, 6]) && neustart_noetig(&db, &[5, 9]));
        neustart_loeschen(&db);
        assert!(!neustart_noetig(&db, &[7]));
        speichern(&live_dir(&db).unwrap().join("neustart.txt"), &["neu".into()]).unwrap();
        assert!(neustart_noetig(&db, &[5]));
        let _ = std::fs::remove_dir_all(&root);
    }
}
