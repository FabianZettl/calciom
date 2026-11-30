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

/// The kit folder of a team, from map.txt; with several lines for one team the last counts, as in kits.lua.
fn team_ordner(kits: &Path, team: u32) -> Option<PathBuf> {
    let map = std::fs::read_to_string(kits.join("map.txt")).ok()?;
    let pfad = map.lines().filter_map(|z| {
        let (id, p) = z.split('#').next()?.split_once(',')?;
        (id.trim().parse::<u32>().ok()? == team).then(|| p.trim().trim_matches('"').to_string())
    }).last()?;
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

/// The kits of an FL27 team: the kitserver's in its order, else the game's own (standard teams, Cassual 27.11.:
/// "the game's default kits are stored in CPK files"); empty when neither has any.
pub fn trikots(sider: &Path, team: u32) -> Vec<Trikot> {
    let v = kitserver(sider, team);
    if v.is_empty() { standard(sider, team) } else { v }
}
const TEAM_DIR: &str = "common/character0/model/character/uniform/team";
const TEX_DIR: &str = "asset/model/character/uniform/texture/#windx11";
/// The game's kits without the kitserver: uniform/team/<id>/<id>_def_<1st..4th>_realuni.bin (120 bytes: colours as RGB
/// from 0x04, texture name at 0x28) and the texture <name>.ftex. Kit number n is the n-th of these that exists, goalkeeper
/// kits the game picks itself. Loose files in the active cpk.root folders come first, then Data/ and download/ (a later
/// archive wins, as in the game).
/// shortcut: the kit order 1st, 2nd, 3rd, 4th = kit 0, 1, 2, 3 is assumed (UniformParameter.bin not read); check in game.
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
            if (n.starts_with(TEAM_DIR) && n.ends_with("_realuni.bin")) || (n.starts_with(TEX_DIR) && n.ends_with(crate::id(".ftex"))) {
                idx.insert(n, Quelle::Cpk(a.clone(), (e.offset, e.size, e.extract_size)));
            }
        }
    }
    let i = std::sync::Arc::new(idx);
    *c = Some((sider.to_path_buf(), i.clone()));
    i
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

/// The same, read once per team (map.txt has thousands of lines) from the chosen game folder.
pub fn von_team(team: u32) -> Vec<Trikot> {
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<u32, Vec<Trikot>>>> = std::sync::Mutex::new(None);
    CACHE.lock().unwrap().get_or_insert_with(Default::default).entry(team).or_insert_with(|| trikots(&crate::fl27::sider(), team)).clone()
}
/// A Fox Engine texture (.ftex) as RGBA, the largest mip level not wider than `max`. Formats seen in the kits:
/// 0 = BGRA8, 3 = BC2, 4 = BC3, 11 = BC7 (checked by eye 26.11. on Arsenal, Liverpool, Dortmund).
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
        3 | 4 | 11 => {
            match fmt { 3 => texture2ddecoder::decode_bc2(&roh, wu, hu, &mut px), 4 => texture2ddecoder::decode_bc3(&roh, wu, hu, &mut px), _ => texture2ddecoder::decode_bc7(&roh, wu, hu, &mut px) }.ok()?;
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
        std::fs::remove_dir_all(&s).ok();
    }
    #[test]
    fn standardtrikots_aus_den_cpk() {
        let s = crate::fl27::sider();
        if !s.parent().unwrap().join("Data").is_dir() { return; }
        // 184 has no kitserver kits, only the game's own in dt34_g4.cpk; 101 (red home kit) read without the kitserver;
        // 1009's realuni names u1009p1, which no archive has: chosen all the same, shown in flat colours
        let v = trikots(&s, 184);
        assert!(v.len() >= 2 && v[0].name == "1st" && v[1].name == "2nd", "{v:?}");
        assert_eq!(standard(&s, 101)[0].farben[0], 0xc03031);
        assert!(trikots(&s, 1009).len() >= 2);
        let t = v[0].textur.as_ref().and_then(|q| q.lesen()).expect("u0184p1.ftex in the archive");
        assert!(ftex_rgba(&t, 256).is_some(), "the texture decodes");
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
