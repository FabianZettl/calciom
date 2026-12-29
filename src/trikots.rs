//! Kits from the FL27 kitserver (SiderAddons/modules/common/kits.lua 1.9), read only, for the kit choice before the
//! match (Fabian 26.11.). Nothing of the kits is ever copied into CalcioM or its repo; they are read where they are.
//!
//! content/kits/map.txt: "team id, \"folder\"". The team folder's order.ini lists the kit folders; in a friendly
//! (tournament 65535, which the direct start is) the kitserver loads every [section], skips folders without a
//! config.txt, and kit number n in flw/direktmatch.txt is the n-th loaded entry. Goalkeepers it picks itself.
use crate::fl27::Quelle;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Trikot {
    /// The line of order.ini ("p1", "uefa\\p1-uefa").
    pub name: String,
    /// ShirtColor1, ShirtColor2, ShortsColor, SocksColor as 0xRRGGBB.
    pub farben: [u32; 4],
    /// The kit texture (KitFile=… + .ftex in the kit folder, or the game's own in a CPK archive), when it is there.
    pub textur: Option<Quelle>,
}

/// The kit folder of a team, from map.txt as Kit Studio reads it (a BOM or letters that are no UTF-8 hide no club).
fn team_ordner(kits: &Path, team: u32) -> Option<PathBuf> {
    let map = crate::kitstudio::text_lesen(&crate::fl27::datei_ci(kits, "map.txt")?)?;
    let (_, pfad) = crate::kitstudio::karte_finden(&map, team)?;
    teil_pfad(kits, &pfad)
}
/// "a\\b" under `base`, each part found regardless of case (the files come from Windows).
fn teil_pfad(base: &Path, p: &str) -> Option<PathBuf> {
    p.split(['\\', '/']).filter(|s| !s.is_empty()).try_fold(base.to_path_buf(), |b, s| crate::fl27::datei_ci(&b, s))
}
fn farbe(cfg: &str, key: &str) -> Option<u32> {
    cfg.lines().find_map(|z| {
        let (k, v) = z.split(';').next()?.split_once('=')?;
        (k.trim() == key).then(|| u32::from_str_radix(v.trim().trim_start_matches('#'), 16).ok())?
    })
}

/// The kits of an FL27 team. The kitserver replaces the game's slots in order (kits.lua `ctx.kits.set` only while
/// `ctx.kits.get` still has that slot). A shirt the folder does not list, and the game's uniform list still has, stays:
/// the game's own fourth kit after a folder that only has p1, p2, p3. Goalkeepers the game picks itself.
pub fn trikots(sider: &Path, team: u32) -> Vec<Trikot> {
    let server = kitserver(sider, team);
    let spiel = spiel(sider, team);
    let mut v = if server.is_empty() { spiel } else {
        let mut v = server;
        if spiel.len() > v.len() { v.extend(spiel.into_iter().skip(v.len())); }
        v
    };
    // a fourth shirt made in the game editor is not a p4 folder: the system save marks the club, the EDIT save has the colours
    if v.len() == 3 && crate::mlimport::eigenes_trikot(team) {
        let farben = crate::mlimport::eigenes_trikot_farben(team).unwrap_or([0xf4f4f4, 0x1a1a1a, 0x1a1a1a, 0x1a1a1a]);
        v.push(Trikot { name: crate::id("4th").into(), farben, textur: None });
    }
    v
}
const TEAM_DIR: &str = "common/character0/model/character/uniform/team";
const TEX_DIR: &str = "asset/model/character/uniform/texture/#windx11";
/// The game's own outfield kits: UniformParameter.bin (the list the game walks, one 120-byte realuni per shirt, texture
/// name at 0x28), and where that file has no row for the team the loose `*_def_<1st..4th>_realuni.bin` files. Goalkeeper
/// rows (`u0235g1`) are not shirts the player picks. Loose files in the active cpk.root folders come first, then Data/
/// and download/ (a later archive wins, as in the game); a loose UniformParameter.bin replaces the rows it contains.
fn spiel(sider: &Path, team: u32) -> Vec<Trikot> {
    parameter(sider).get(&team).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| standard(sider, team))
}
/// uniform/team/<id>/<id>_def_<1st..4th>_realuni.bin (120 bytes: colours as RGB from 0x04, texture name at 0x28).
/// Kit number n is the n-th of these that exists.
fn standard(sider: &Path, team: u32) -> Vec<Trikot> {
    let idx = cpk_index(sider);
    let wurzeln = crate::fl27::aktive_wurzeln(sider);
    let lose = |rel: &str| wurzeln.iter().find_map(|w| teil_pfad(w, rel)).map(Quelle::Datei);
    let finden = |rel: String| lose(&rel).or_else(|| idx.get(&rel).cloned());
    [crate::id("1st"), crate::id("2nd"), crate::id("3rd"), crate::id("4th")].iter().filter_map(|n| {
        let b = finden(format!("{TEAM_DIR}/{team}/{team}_def_{n}_realuni.bin"))?.lesen()?;
        let rgb = |o: usize| b.get(o..o + 3).map(|x| u32::from_be_bytes([0, x[0], x[1], x[2]]));
        let name: String = b.get(0x28..0x38)?.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
        let s1 = rgb(0x04)?;
        let textur = (!name.is_empty()).then(|| finden(format!("{TEX_DIR}/{}.ftex", name.to_ascii_lowercase()))).flatten();
        Some(Trikot { name: n.to_string(), farben: [s1, rgb(0x07).unwrap_or(s1), rgb(0x0d).unwrap_or(s1), rgb(0x10).unwrap_or(s1)], textur })
    }).collect()
}
/// Kit entries (realuni.bin and textures, lower-case paths) of the game's archives, read once per game folder.
fn cpk_index(sider: &Path) -> std::sync::Arc<HashMap<String, Quelle>> {
    static CACHE: std::sync::Mutex<Option<(PathBuf, std::sync::Arc<HashMap<String, Quelle>>)>> = std::sync::Mutex::new(None);
    let mut c = CACHE.lock().unwrap();
    if let Some((p, i)) = c.as_ref() { if p == sider { return i.clone(); } }
    let spiel = sider.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut archive: Vec<PathBuf> = vec![];
    for sub in [crate::id("Data"), crate::id("download")] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(spiel.join(sub)).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case(crate::id("cpk")))).collect()).unwrap_or_default();
        v.sort();
        archive.extend(v);
    }
    let mut idx = HashMap::new();
    for a in &archive {
        let Ok(k) = pesm_coaching_zone::cpk::Cpk::open(a) else { continue };
        for (n, e) in k.files {
            let nl = n.to_ascii_lowercase();
            if (nl.starts_with(TEAM_DIR) && nl.ends_with("_realuni.bin")) || (nl.starts_with(TEX_DIR) && nl.ends_with(crate::id(".ftex"))) || nl.ends_with("/uniformparameter.bin") {
                idx.insert(nl, Quelle::Cpk(a.clone(), (e.offset, e.size, e.extract_size)));
            }
        }
    }
    let i = std::sync::Arc::new(idx);
    *c = Some((sider.to_path_buf(), i.clone()));
    i
}
const PARAMETER: &str = "common/character0/model/character/uniform/team/UniformParameter.bin";
/// Outfield rows of one UniformParameter.bin. A row is the same 120 bytes as a realuni.bin; the rows share one alignment
/// (the file starts with a header). `u0235p1` is a shirt, `u0235g1` is the goalkeeper and is left out.
fn parameter_lesen(daten: &[u8]) -> HashMap<u32, Vec<Trikot>> {
    let mut aus = None;
    let mut i = 0x28;
    while i + 16 <= daten.len() {
        if daten[i - 0x28] == 1 && trikot_name(&daten[i..i + 16]).is_some() {
            let start = i - 0x28;
            let treffer = (0..4).filter(|k| start + 120 * k + 0x38 <= daten.len() && daten[start + 120 * k] == 1 && trikot_name(&daten[start + 120 * k + 0x28..start + 120 * k + 0x38]).is_some()).count();
            if treffer >= 2 { aus = Some(start % 120); break; }
        }
        i += 1;
    }
    let Some(aus) = aus else { return HashMap::new() };
    let mut map: HashMap<u32, Vec<Trikot>> = HashMap::new();
    let mut start = aus;
    while start + 0x38 <= daten.len() {
        if daten[start] == 1 {
            if let Some((team, name)) = trikot_name(&daten[start + 0x28..start + 0x38]).filter(|(_, n)| n.starts_with('p')) {
                let rgb = |o: usize| daten.get(start + o..start + o + 3).map(|x| u32::from_be_bytes([0, x[0], x[1], x[2]]));
                if let Some(s1) = rgb(0x04) {
                    let textur_name: String = daten[start + 0x28..start + 0x38].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
                    map.entry(team).or_default().push(Trikot { name, farben: [s1, rgb(0x07).unwrap_or(s1), rgb(0x0d).unwrap_or(s1), rgb(0x10).unwrap_or(s1)], textur: Some(Quelle::Datei(PathBuf::from(textur_name))) });
                }
            }
        }
        start += 120;
    }
    map
}
/// "u0235p1" → (235, "p1"), "u0124g1" → (124, "g1"). A suffix (`u0235p1_back`) is not a kit row.
fn trikot_name(raw: &[u8]) -> Option<(u32, String)> {
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    let s = std::str::from_utf8(raw.get(..end)?).ok()?;
    let rest = s.strip_prefix('u')?;
    let i = rest.find(|c: char| !c.is_ascii_digit())?;
    let art = *rest.as_bytes().get(i)?;
    if art != b'p' && art != b'g' { return None; }
    let n = &rest[i + 1..];
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) { return None; }
    Some((rest[..i].parse().ok()?, format!("{}{n}", art as char)))
}
fn entpacken(b: Vec<u8>) -> Vec<u8> {
    if b.len() > 16 && &b[3..8] == b"WESYS" { crate::fl27::unpack(&b).map(|x| x.1).unwrap_or(b) } else { b }
}
/// Every team's outfield kits from UniformParameter.bin, read once per game folder. The texture name is kept in
/// `textur` as a stand-in path until `anwenden` resolves the .ftex.
fn parameter_roh(sider: &Path) -> HashMap<u32, Vec<Trikot>> {
    let mut map = cpk_index(sider).iter().find(|(k, _)| k.ends_with("/uniformparameter.bin")).and_then(|(_, q)| q.lesen()).map(entpacken).map(|b| parameter_lesen(&b)).unwrap_or_default();
    let lose = crate::fl27::aktive_wurzeln(sider).into_iter().find_map(|w| teil_pfad(&w, PARAMETER).and_then(|p| std::fs::read(p).ok()));
    if let Some(b) = lose { for (id, v) in parameter_lesen(&entpacken(b)) { map.insert(id, v); } }
    map
}
fn parameter(sider: &Path) -> std::sync::Arc<HashMap<u32, Vec<Trikot>>> {
    static CACHE: std::sync::Mutex<Option<(PathBuf, std::sync::Arc<HashMap<u32, Vec<Trikot>>>)>> = std::sync::Mutex::new(None);
    let mut c = CACHE.lock().unwrap();
    if let Some((p, m)) = c.as_ref() { if p == sider { return m.clone(); } }
    let idx = cpk_index(sider);
    let wurzeln = crate::fl27::aktive_wurzeln(sider);
    let mut map = parameter_roh(sider);
    for kits in map.values_mut() {
        for k in kits.iter_mut() {
            let datei = match k.textur.take() { Some(Quelle::Datei(p)) => p.to_string_lossy().to_string(), _ => String::new() };
            k.textur = (!datei.is_empty()).then(|| {
                let rel = format!("{TEX_DIR}/{}.ftex", datei.to_ascii_lowercase());
                wurzeln.iter().find_map(|w| teil_pfad(w, &rel)).map(Quelle::Datei).or_else(|| idx.get(&rel).cloned())
            }).flatten();
        }
    }
    let m = std::sync::Arc::new(map);
    *c = Some((sider.to_path_buf(), m.clone()));
    m
}
/// The kitserver's kits of a team in its order; empty when it has none for it.
fn kitserver(sider: &Path, team: u32) -> Vec<Trikot> {
    let kits = sider.join(crate::id("content")).join(crate::id("kits"));
    let Some(ordner) = team_ordner(&kits, team) else { return vec![] };
    let Some(order) = crate::fl27::datei_ci(&ordner, "order.ini").and_then(|p| std::fs::read(p).ok()) else { return vec![] };
    String::from_utf8_lossy(&order).trim_start_matches('\u{feff}').lines().filter_map(|z| {
        let z = z.split([';', '#']).next()?.split_whitespace().next()?;
        if z.starts_with('[') { return None; }
        let d = teil_pfad(&ordner, z)?;
        let cfg = String::from_utf8_lossy(&std::fs::read(crate::fl27::datei_ci(&d, "config.txt")?).ok()?).into_owned();
        let f = |k, alt| farbe(&cfg, k).unwrap_or(alt);
        let s1 = f("ShirtColor1", 0x808080);
        let textur = cfg.lines().find_map(|l| l.split(';').next()?.trim().strip_prefix(crate::id("KitFile=")).map(|v| v.trim().to_string()))
            .filter(|v| !v.is_empty()).and_then(|v| crate::fl27::datei_ci(&d, &format!("{v}.ftex"))).map(Quelle::Datei);
        Some(Trikot { name: z.to_string(), farben: [s1, f("ShirtColor2", s1), f("ShortsColor", s1), f("SocksColor", s1)], textur })
    }).collect()
}

static TEAMS: std::sync::Mutex<Option<HashMap<u32, Vec<Trikot>>>> = std::sync::Mutex::new(None);
type Stoff = Option<(Option<std::sync::Arc<Muster>>, u32)>;
static STOFFE: std::sync::Mutex<Option<HashMap<u32, Stoff>>> = std::sync::Mutex::new(None);
/// Counts up with every `vergessen`: pictures made from the kit files belong to one state.
pub static STAND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Kit files changed (Kit Studio saved or read again): the kits and their pictures are read anew.
pub fn vergessen() {
    *TEAMS.lock().unwrap() = None;
    *STOFFE.lock().unwrap() = None;
    STAND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
/// The same, read once per team (map.txt has thousands of lines) from the chosen game folder, until `vergessen`.
pub fn von_team(team: u32) -> Vec<Trikot> {
    TEAMS.lock().unwrap().get_or_insert_with(Default::default).entry(team).or_insert_with(|| trikots(&crate::fl27::sider(), team)).clone()
}
/// The front of a shirt with stripes, halves, a centre block, hoops or a sash: bands from 0 to 1 in 0xRRGGBB, across or
/// from top to bottom (`quer`), and the sleeve colour. A sash's bands are its places halfway down; `schraeg` is how far
/// they move from the upper edge to the hem (0 for everything else); the first band is the shirt itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Muster { pub quer: bool, pub baender: Vec<(f32, f32, u32)>, pub aermel: u32, pub schraeg: f32 }
/// The pattern (None: a plain shirt) and the sleeve colour of a team's home shirt, read once from its kit texture; None
/// without a texture.
pub fn stoff_von(team: u32) -> Stoff {
    if let Some(m) = STOFFE.lock().unwrap().get_or_insert_with(Default::default).get(&team) { return m.clone(); }
    let m = von_team(team).first().and_then(|k| { let (w, h, px) = ftex_rgba(&k.textur.as_ref()?.lesen()?, 256)?; let (w, h) = (w as usize, h as usize); let m = muster(w, h, &px, k.farben[0]).map(|mut m| { for b in &mut m.baender { b.2 = weiss(b.2); } std::sync::Arc::new(m) }); Some((m, aermel(w, h, &px, k.farben[0]))) });
    STOFFE.lock().unwrap().get_or_insert_with(Default::default).insert(team, m.clone());
    m
}
fn abstand(a: [u8; 3], b: [u8; 3]) -> i32 { (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).sum() }
/// The texture's colour at a place (0 to 1); see-through parts show the shirt colour `grund`.
fn farbe_bei(w: usize, h: usize, px: &[u8], grund: u32, x: f32, y: f32) -> [u8; 3] {
    let [_, r0, g0, b0] = grund.to_be_bytes();
    let o = 4 * ((y * h as f32) as usize * w + (x * w as f32) as usize);
    let a = px[o + 3] as u32;
    [(px[o], r0), (px[o + 1], g0), (px[o + 2], b0)].map(|(c, f)| ((c as u32 * a + f as u32 * (255 - a)) / 255) as u8)
}
/// The most frequent colour of some pixels: the middle of the fullest group of like ones.
fn haeufigste(v: impl Iterator<Item = [u8; 3]>) -> Option<[u8; 3]> {
    let mut zahl: HashMap<[u8; 3], Vec<[u8; 3]>> = HashMap::new();
    for p in v { zahl.entry(p.map(|c| c / 40)).or_default().push(p); }
    zahl.into_values().max_by_key(|g| (g.len(), g[0])).map(|g| mitte(&g))
}
fn mitte(v: &[[u8; 3]]) -> [u8; 3] { [0, 1, 2].map(|i| { let mut k: Vec<u8> = v.iter().map(|c| c[i]).collect(); k.sort_unstable(); k[k.len() / 2] }) }
fn rgb([r, g, b]: [u8; 3]) -> u32 { u32::from_be_bytes([0, r, g, b]) }
/// The sleeve's most frequent colour.
fn aermel(w: usize, h: usize, px: &[u8], grund: u32) -> u32 {
    haeufigste((0..400).map(|i| farbe_bei(w, h, px, grund, 0.06 + 0.21 * (i % 20) as f32 / 19.0, 0.10 + 0.11 * (i / 20) as f32 / 19.0))).map_or(grund, rgb)
}
/// A slanted band from one shoulder to the other hip, or a shirt parted along such a line: of all positions the one with
/// the most of the other colour inside and the least outside (badge and sponsor lie in both).
fn schaerpe(w: usize, h: usize, px: &[u8], grund: u32) -> Option<(Vec<(f32, f32, u32)>, f32)> {
    const N: usize = 30;
    let t = |i: usize| (i as f32 + 0.5) / N as f32;
    let feld: Vec<[u8; 3]> = (0..N * N).map(|i| farbe_bei(w, h, px, grund, 0.335 + 0.33 * t(i % N), 0.505 + 0.45 * t(i / N))).collect();
    let basis = haeufigste(feld.iter().copied())?;
    let anders: Vec<bool> = feld.iter().map(|p| abstand(*p, basis) > 110).collect();
    if anders.iter().filter(|x| **x).count() * 100 < N * N * 8 { return None; }
    let mut best = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for s in (-14..=14i32).filter(|s| *s == 0 || s.abs() >= 7).map(|s| s as f32 * 0.1) {
        for m in (0..=20).map(|m| m as f32 * 0.05) {
            for (a, b) in [0.12, 0.18, 0.24, 0.32].map(|b| (m - b / 2.0, m + b / 2.0)).into_iter().chain([(-9.0, m), (m, 9.0)]) {
                let (mut n, mut treffer) = ([0u32; 2], [0u32; 2]);
                for (i, x) in anders.iter().enumerate() {
                    let u = t(i % N) - s * (t(i / N) - 0.5);
                    let innen = (u >= a && u < b) as usize;
                    n[innen] += 1;
                    treffer[innen] += *x as u32;
                }
                if n[1] < (N * N / 20) as u32 || n[0] < (N * N / 10) as u32 { continue; }
                let guete = treffer[1] as f32 / n[1] as f32 - treffer[0] as f32 / n[0] as f32;
                if guete > best.0 { best = (guete, s, a, b); }
            }
        }
    }
    let (guete, s, a, b) = best;
    // upright: halves or a block, lesen() has them
    // (a parted shirt has to fit better: an edge alone is found more easily than a band)
    if guete < if b - a > 1.0 { 0.6 } else { 0.55 } || s == 0.0 { return None; }
    // a sash in two colours: each half in its own
    let farbe = |a: f32, b: f32| haeufigste((0..N * N).filter(|&i| { let u = t(i % N) - s * (t(i / N) - 0.5); anders[i] && u >= a && u < b }).map(|i| feld[i])).map(rgb);
    let m = (a + b) / 2.0;
    let mut baender = vec![(-9.0, 9.0, rgb(basis))];
    match (farbe(a, m), farbe(m, b)) {
        (Some(l), Some(r)) if b - a < 1.0 && abstand(rgb_teile(l), rgb_teile(r)) > 120 => baender.extend([(a, m, l), (m, b, r)]),
        _ => baender.push((a, b, farbe(a, b)?)),
    }
    Some((baender, s))
}
/// The kits note a white shirt as its shaded grey (0xb8b8b8 to 0xe6e6e6): white again.
pub fn weiss(f: u32) -> u32 {
    let t = rgb_teile(f);
    let (mx, mn) = (t[0].max(t[1]).max(t[2]), t[0].min(t[1]).min(t[2]));
    if mn > 173 && mx - mn < 21 { 0xf7f7f7 } else { f }
}
fn rgb_teile(f: u32) -> [u8; 3] { let [_, r, g, b] = f.to_be_bytes(); [r, g, b] }
/// Two colours in the columns below the sponsor (stripes, halves, a centre block), else in the rows beside it (hoops).
/// The front lies bottom centre in the kit layout, the sleeves top left (as `Ui::trikot` cuts them).
fn muster(w: usize, h: usize, px: &[u8], grund: u32) -> Option<Muster> {
    let punkt = |x: f32, y: f32| farbe_bei(w, h, px, grund, x, y);
    if let Some((baender, schraeg)) = schaerpe(w, h, px, grund) { return Some(Muster { quer: false, baender, aermel: aermel(w, h, px, grund), schraeg }); }
    let lesen = |quer: bool| -> Option<Vec<(f32, f32, u32)>> {
        const N: usize = 60;
        let linien: Vec<Vec<[u8; 3]>> = (0..N).map(|i| { let t = (i as f32 + 0.5) / N as f32; (0..12).map(|j| { let s = j as f32 / 11.0; if quer { punkt(0.36 + 0.05 * s, 0.55 + 0.38 * t) } else { punkt(0.35 + 0.3 * t, 0.72 + 0.19 * s) } }).collect() }).collect();
        let farben: Vec<[u8; 3]> = linien.iter().map(|l| mitte(l)).collect();
        // a pattern runs straight through: nearly every pixel of a line has the line's colour (a print does not)
        let treu = linien.iter().zip(&farben).map(|(l, f)| l.iter().filter(|p| abstand(**p, *f) < 90).count()).sum::<usize>();
        if treu * 100 < N * 12 * 80 { return None; }
        // the two colours furthest apart, of those with a tenth of the shirt: a white wedge at the hem is none of them
        let oft: Vec<usize> = (0..N).filter(|&i| farben.iter().filter(|f| abstand(**f, farben[i]) < 60).count() * 10 >= N).collect();
        let (a, b) = oft.iter().flat_map(|&i| oft.iter().map(move |&j| (i, j))).max_by_key(|&(i, j)| abstand(farben[i], farben[j]))?;
        let (a, b) = (farben[a], farben[b]);
        if abstand(a, b) < 120 { return None; }
        let zu_a: Vec<bool> = farben.iter().map(|f| abstand(*f, a) <= abstand(*f, b)).collect();
        // each side in the middle colour of its lines, and at least a tenth of the shirt: a seam or a trim is no pattern
        let seite = |s: bool| -> Vec<[u8; 3]> { farben.iter().zip(&zu_a).filter(|(_, z)| **z == s).map(|(f, _)| *f).collect() };
        if seite(true).len().min(seite(false).len()) * 10 < N { return None; }
        let (fa, fb) = (rgb(mitte(&seite(true))), rgb(mitte(&seite(false))));
        if abstand(rgb_teile(fa), rgb_teile(fb)) < 130 { return None; }
        let mut baender: Vec<(f32, f32, u32)> = vec![];
        for (i, z) in zu_a.iter().enumerate() {
            let (f, bis) = (if *z { fa } else { fb }, (i + 1) as f32 / N as f32);
            match baender.last_mut() { Some(l) if l.2 == f => l.1 = bis, _ => baender.push((i as f32 / N as f32, bis, f)) }
        }
        // one or two slanted edges are a sash; stripes may taper a little (Atlético)
        if baender.len() < 5 && treu * 100 < N * 12 * 88 { return None; }
        Some(baender)
    };
    let (quer, baender) = lesen(false).map(|b| (false, b)).or_else(|| lesen(true).map(|b| (true, b)))?;
    Some(Muster { quer, baender, aermel: aermel(w, h, px, grund), schraeg: 0.0 })
}
/// A Fox Engine texture (.ftex) as RGBA, the largest mip level not wider than `max`. Formats seen in the kits:
/// 0 = BGRA8, 2 = BC1, 3 = BC2, 4 = BC3, 9 = BC5, 11 = BC7 (checked by eye 26.11. on Arsenal, Liverpool, Dortmund).
/// Mip table at 0x40, 16 bytes each: offset, size, packed size, index, file, chunk count; each chunk 8 bytes
/// (packed size u16, size u16, offset u32 with the top bit = stored raw), else zlib.
pub fn ftex_rgba(d: &[u8], max: u32) -> Option<(u32, u32, Vec<u8>)> {
    let u16_ = |o: usize| d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_ = |o: usize| d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if d.get(0..4)? != b"FTEX" { return None; }
    let (fmt, w0, h0, mips) = (u16_(8)?, u16_(10)? as u32, u16_(12)? as u32, *d.get(16)? as usize);
    let i = (0..mips.max(1)).find(|&i| (w0 >> i).max(1) <= max || i + 1 == mips.max(1))?;
    let (w, h) = ((w0 >> i).max(1), (h0 >> i).max(1));
    let e = 0x40 + 16 * i;
    let (off, n) = (u32_(e)? as usize, u16_(e + 14)? as usize);
    let mut roh = vec![];
    for c in 0..n {
        let k = off + 8 * c;
        let (gr, o) = (u16_(k)? as usize, u32_(k + 4)?);
        let a = off + (o & 0x7fff_ffff) as usize;
        let teil = d.get(a..a + gr)?;
        if o & 0x8000_0000 != 0 { roh.extend_from_slice(teil); } else { std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(teil), &mut roh).ok()?; }
    }
    let (wu, hu) = (w as usize, h as usize);
    let mut px = vec![0u32; wu * hu];
    let rgba = match fmt {
        0 => roh.get(..wu * hu * 4)?.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect(),
        2 | 3 | 4 | 9 | 11 => {
            match fmt { 2 => texture2ddecoder::decode_bc1(&roh, wu, hu, &mut px), 9 => texture2ddecoder::decode_bc5(&roh, wu, hu, &mut px), 3 => texture2ddecoder::decode_bc2(&roh, wu, hu, &mut px), 4 => texture2ddecoder::decode_bc3(&roh, wu, hu, &mut px), _ => texture2ddecoder::decode_bc7(&roh, wu, hu, &mut px) }.ok()?;
            px.iter().flat_map(|p| { let [b, g, r, a] = p.to_le_bytes(); [r, g, b, a] }).collect()
        }
        _ => return None,
    };
    Some((w, h, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trikotliste_wie_der_kitserver() {
        let s = std::env::temp_dir().join(format!("calciom-trikots-{}", std::process::id()));
        let k = s.join("content/kits");
        let t = k.join("Liga/Verein");
        for (d, farbe) in [("p1", "#ff0000"), ("P2", "#00ff00"), ("uefa/p1-uefa", "#0000ff")] {
            std::fs::create_dir_all(t.join(d)).unwrap();
            std::fs::write(t.join(d).join("config.txt"), format!("KitFile=k1\nShirtColor1={farbe}   ; Hemd\nShortsColor=#ffffff\n")).unwrap();
        }
        std::fs::write(t.join("p1/k1.ftex"), b"FTEX").unwrap();
        std::fs::write(k.join("map.txt"), "# Karte\n7, \"Alt\\Verein\"\n7, \"Liga\\Verein\"\n").unwrap();
        // BOM, CRLF, comments, a folder that is missing, a section
        std::fs::write(t.join("order.ini"), "\u{feff}p1\r\np2 ; zweites\r\np9\r\n\r\n[uefa]\r\nuefa\\p1-uefa\r\n").unwrap();
        let v = trikots(&s, 7);
        assert_eq!(v.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["p1", "p2", "uefa\\p1-uefa"]);
        assert_eq!(v[0].farben, [0xff0000, 0xff0000, 0xffffff, 0xff0000]);
        assert!(v[0].textur.is_some() && v[1].textur.is_none());
        assert!(trikots(&s, 8).is_empty());
        for karte in [&b"\xef\xbb\xbf7, \"Liga\\Verein\"\r\n"[..], b"7, \"Liga\\Verein\"\r\n9, \"Liga\\K\xf6ln\"\r\n"] {
            std::fs::write(k.join("map.txt"), karte).unwrap();
            assert_eq!(trikots(&s, 7).len(), 3, "a BOM, or another club's Latin-1 name");
        }
        std::fs::remove_dir_all(&s).ok();
    }
    /// Discord 26.12. (kuka205): P1 saved in Kit Studio and seen before the match, then P2 and P3 saved: still "1/1".
    #[test]
    fn neu_gelesene_trikots_in_der_wahl() {
        const TEAM: u32 = 999_983; // no club has it
        let alt = vec![Trikot { name: "p1".into(), farben: [0; 4], textur: None }];
        TEAMS.lock().unwrap().get_or_insert_with(Default::default).insert(TEAM, alt.clone());
        assert_eq!(von_team(TEAM), alt);
        let stand = STAND.load(std::sync::atomic::Ordering::Relaxed);
        crate::kitstudio::scan(TEAM, true);
        assert!(von_team(TEAM).is_empty(), "read anew after Kit Studio has read the kits");
        assert!(STAND.load(std::sync::atomic::Ordering::Relaxed) > stand, "and the shirt's picture too");
    }
    #[test]
    fn viertes_aus_der_uniformliste() {
        let s = std::env::temp_dir().join(format!("calciom-trikots-uni-{}", std::process::id()));
        let k = s.join("content/kits/Liga/Verein");
        for (d, farbe) in [("p1", "#ff0000"), ("p2", "#00ff00"), ("p3", "#0000ff")] {
            std::fs::create_dir_all(k.join(d)).unwrap();
            std::fs::write(k.join(d).join("config.txt"), format!("ShirtColor1={farbe}\n")).unwrap();
        }
        std::fs::write(s.join("content/kits/map.txt"), "7, \"Liga\\Verein\"\n").unwrap();
        std::fs::write(k.join("order.ini"), "p1\np2\np3\n").unwrap();
        std::fs::write(s.join("sider.ini"), "cpk.root = \".\\livecpk\\welt\"\n").unwrap();
        let mut bin = vec![0u8; 72];
        let zeile = |tex: &str, shirt: [u8; 3]| { let mut r = [0u8; 120]; r[0] = 1; r[4..7].copy_from_slice(&shirt); r[0x28..0x28 + tex.len()].copy_from_slice(tex.as_bytes()); r };
        for r in [zeile("u0007p1", [1, 0, 0]), zeile("u0007p2", [2, 0, 0]), zeile("u0007p3", [3, 0, 0]), zeile("u0007g1", [9, 9, 9]), zeile("u0007p4", [4, 0, 0]), zeile("u0009p1", [5, 0, 0]), zeile("u0009g1", [8, 8, 8]), zeile("u0009p2", [6, 0, 0])] {
            bin.extend(r);
        }
        let p = s.join("livecpk/welt").join(PARAMETER);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, &bin).unwrap();
        let v = trikots(&s, 7);
        assert_eq!(v.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["p1", "p2", "p3", "p4"]);
        assert_eq!(v[0].farben[0], 0xff0000, "the folder's shirt stays");
        assert_eq!(v[3].farben[0], 0x040000, "the game's fourth shirt is appended");
        assert!(v.iter().all(|t| !t.name.starts_with('g')));
        assert_eq!(trikots(&s, 9).iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["p1", "p2"]);
        std::fs::remove_dir_all(&s).ok();
    }
    #[test]
    fn standardtrikots_aus_den_cpk() {
        let s = crate::fl27::sider();
        if !s.parent().unwrap().join("Data").is_dir() { return; }
        // 184 has no kitserver kits, only the game's own in dt34_g4.cpk; 101 (red home kit) read without the kitserver;
        // 1009's realuni names u1009p1, which no archive has: chosen all the same, shown in flat colours
        let v = trikots(&s, 184);
        assert!(v.len() >= 2 && (v[0].name == "p1" || v[0].name == "1st") && (v[1].name == "p2" || v[1].name == "2nd"), "{v:?}");
        assert_eq!(standard(&s, 101)[0].farben[0], 0xc03031);
        // 124 is one of the few clubs whose uniform list has a fourth outfield shirt
        let vier = trikots(&s, 124);
        assert!(vier.len() >= 4 && vier.iter().any(|t| t.name == "p4" || t.name == "4th"), "{vier:?}");
        // 235 (Empoli): the longer of folder and uniform list, whatever is installed here, plus a fourth one from the editor
        let n = kitserver(&s, 235).len().max(spiel(&s, 235).len());
        assert_eq!(trikots(&s, 235).len(), n + (n == 3 && crate::mlimport::eigenes_trikot(235)) as usize, "{:?}", trikots(&s, 235));
        assert!(trikots(&s, 1009).len() >= 2);
        let t = v[0].textur.as_ref().and_then(|q| q.lesen()).expect("u0184p1.ftex in the archive");
        assert!(ftex_rgba(&t, 256).is_some(), "the texture decodes");
    }
    #[test]
    fn muster_aus_der_textur() {
        let bild = |f: &dyn Fn(usize, usize) -> [u8; 3]| -> Vec<u8> { (0..200 * 200).flat_map(|i| { let [r, g, b] = f(i % 200, i / 200); [r, g, b, 255] }).collect() };
        let (rot, weiss, blau) = ([200, 20, 30], [240, 240, 240], [20, 60, 160]);
        let m = |f: &dyn Fn(usize, usize) -> [u8; 3]| muster(200, 200, &bild(f), 0);
        assert_eq!(m(&|_, _| rot), None, "plain");
        // a red band running down to the left, then a shirt parted along such a line
        let s = m(&|x, y| if (x as i32 - 100 - (146 - y as i32) / 2).abs() < 8 { rot } else { [0, 0, 0] }).unwrap();
        assert!(s.schraeg < -0.4 && s.baender.len() == 2 && s.baender[1].2 == 0xc8141e && s.baender[1].1 - s.baender[1].0 < 0.35, "a sash: {s:?}");
        let s = m(&|x, y| if (x as i32) < 100 + (146 - y as i32) / 2 { weiss } else { [0, 0, 0] }).unwrap();
        assert!(s.schraeg < -0.4 && s.baender.len() == 2 && s.baender[1].1 - s.baender[1].0 > 1.0, "parted: {s:?}");
        assert_eq!(m(&|x, _| if x == 100 { weiss } else { rot }), None, "a seam");
        let streifen = m(&|x, y| if y < 60 { blau } else if x / 10 % 2 == 0 { rot } else { weiss }).unwrap();
        assert!(!streifen.quer && streifen.baender.len() >= 6 && streifen.aermel == 0x143ca0, "{streifen:?}");
        let halb = m(&|x, _| if x < 100 { blau } else { weiss }).unwrap();
        assert!(!halb.quer && halb.baender.len() == 2 && (halb.baender[0].1 - 0.5).abs() < 0.03, "{halb:?}");
        let ringe = m(&|_, y| if y / 10 % 2 == 0 { rot } else { weiss }).unwrap();
        assert!(ringe.quer && ringe.baender.len() >= 5, "{ringe:?}");
    }
    #[test]
    fn ftex_roh_und_gepackt() {
        // 4×4 BGRA8, two mips: the 4×4 level stored raw, the 2×2 level zlib-packed
        let mut d = b"FTEX".to_vec();
        d.extend([0u8; 4]);
        d.extend(0u16.to_le_bytes()); d.extend(4u16.to_le_bytes()); d.extend(4u16.to_le_bytes()); d.extend(1u16.to_le_bytes());
        d.push(2);
        d.resize(0x60, 0);
        let gross: Vec<u8> = (0..16).flat_map(|_| [1u8, 2, 3, 255]).collect();
        let klein: Vec<u8> = (0..4).flat_map(|_| [9u8, 8, 7, 255]).collect();
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        std::io::Write::write_all(&mut z, &klein).unwrap();
        let z = z.finish().unwrap();
        for (i, (daten, roh)) in [(&gross, true), (&z, false)].into_iter().enumerate() {
            let off = d.len() as u32;
            let e = 0x40 + 16 * i;
            d[e..e + 4].copy_from_slice(&off.to_le_bytes());
            d[e + 14..e + 16].copy_from_slice(&1u16.to_le_bytes());
            d.extend((daten.len() as u16).to_le_bytes()); d.extend(0u16.to_le_bytes());
            d.extend((8u32 | if roh { 0x8000_0000 } else { 0 }).to_le_bytes());
            d.extend(daten.iter());
        }
        assert_eq!(ftex_rgba(&d, 4).map(|x| (x.0, x.2[..4].to_vec())), Some((4, vec![3, 2, 1, 255])));
        assert_eq!(ftex_rgba(&d, 2).map(|x| (x.0, x.2[..4].to_vec())), Some((2, vec![7, 8, 9, 255])));
    }
}
