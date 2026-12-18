//! Names the running game is actually showing. Regen and Mod Studio modules rewrite them in memory only; Player.bin
//! keeps the old name. CalcioM-LivePatch writes the same 380-byte table with F8 (`spieler_live.bin`). A dump is used
//! only when its meta says `live=1`: the database copy still has the retired player's name.
use crate::world::Player;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const BLOCK: usize = 0x17C;
const MIN_TREFFER: usize = 500;

pub struct Live { pub id: u32, pub name: String, pub alter: u8 }
/// Age and name in the world database, before the career and before any module renamed him.
pub struct Basis { pub alter: u8, pub name: String }
pub struct Bericht { pub geaendert: usize, pub beispiele: Vec<(String, String)> }

/// Records of a player dump (380 bytes each): id at +0x30, name at +0x38 (46 bytes), age in the low 6 bits of +0x1C.
pub fn lesen(daten: &[u8]) -> Vec<Live> {
    daten.chunks_exact(BLOCK).filter_map(|b| {
        let id = u32::from_le_bytes(b[0x30..0x34].try_into().unwrap());
        let name = String::from_utf8_lossy(b[0x38..0x38 + 46].split(|x| *x == 0).next().unwrap_or(&[])).trim().to_string();
        let alter = b[0x1C] & 63;
        (id > 0 && id < 0xF000_0000 && name.chars().count() >= 2).then_some(Live { id, name, alter })
    }).collect()
}

/// A regen: the game made the same id young again. `basis` is the age in the world database.
pub fn regen(basis: u8, live: u8) -> bool {
    live > 0 && basis > live && ((live <= 17 && basis >= live.saturating_add(3)) || basis >= live.saturating_add(6))
}

/// The live name is a different person: its longest word is not part of the name CalcioM has.
pub fn anderer_spieler(live: &str, bei_uns: &str) -> bool {
    let g = crate::trainerbank::ohne_akzente(live);
    let worte: Vec<&str> = g.split(|c: char| !c.is_ascii_alphanumeric() && c != '\'').filter(|t| t.len() >= 3).collect();
    let a = crate::trainerbank::ohne_akzente(bei_uns);
    if worte.is_empty() || !a.chars().any(|c| c.is_ascii_alphabetic()) { return false; }
    let lang = worte.iter().max_by_key(|t| t.len()).copied().unwrap_or("");
    !a.contains(lang)
}

/// The live name replaces the career's. A regen takes the young name, and a later dump that still shows the database
/// name does not put it back. Any other clear rename (a face or an edit that kept the age) is taken too.
fn nehmen(alt: &str, live: &Live, basis: Option<&Basis>) -> bool {
    if live.name.is_empty() || live.name == alt { return false; }
    if let Some(b) = basis {
        if regen(b.alter, live.alter) { return !(live.name == b.name && alt != b.name); }
    }
    anderer_spieler(&live.name, alt)
}

/// `(id, old name, new name)` for players the live table renamed.
pub fn aenderungen(spieler: &[(u32, String)], basis: &HashMap<u32, Basis>, live: &[Live]) -> Vec<(u32, String, String)> {
    let mut bei: HashMap<u32, &str> = HashMap::new();
    for (id, name) in spieler { bei.insert(*id, name); }
    let mut aus = vec![];
    for l in live {
        let Some(alt) = bei.get(&l.id).copied() else { continue };
        if nehmen(alt, l, basis.get(&l.id)) { aus.push((l.id, alt.to_string(), l.name.clone())); }
    }
    aus
}

/// The dump belongs to this world: enough of its ids are players of the career.
pub fn passt(ids: &HashSet<u32>, live: &[Live]) -> bool {
    live.iter().filter(|l| ids.contains(&l.id)).count() >= MIN_TREFFER
}

fn meta_daneben(bin: &Path) -> Option<PathBuf> {
    (bin.file_name()?.to_str()? == crate::id("spieler_live.bin")).then(|| bin.with_file_name(crate::id("spieler_live.meta")))
}

/// `live=1` in the meta file next to the dump (the career table, not the database copy).
pub fn ist_live(bin: &Path) -> bool {
    meta_daneben(bin).and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|t| t.lines().any(|l| l.trim() == crate::id("live=1")))
}

/// CalcioM's own live dump: `content/pesm-livepatch/spieler_live.bin`, written by CalcioM-LivePatch with F8.
pub fn neuester(sider: &Path) -> Option<PathBuf> {
    let p = sider.join(crate::id("content")).join(crate::id("pesm-livepatch")).join(crate::id("spieler_live.bin"));
    (p.is_file() && ist_live(&p)).then_some(p)
}

/// Age and name of every player in a Player.bin (the world as it was before the career).
pub fn basis_aus(player_bin: &Path) -> HashMap<u32, Basis> {
    let Ok(pb) = crate::pesdb::PlayerBin::load(player_bin) else { return HashMap::new() };
    (0..pb.n()).map(|i| (pb.id(i), Basis { alter: pb.age(i), name: pb.name(i) })).collect()
}

fn hinweis_pfad() -> PathBuf { crate::fl27::datenordner().join(crate::id("sync_hinweis")) }
/// The home-page card stays available until the person hides it, or a sync succeeds. The page shows it only when a live dump exists.
pub fn hinweis_offen() -> bool { !hinweis_pfad().is_file() }
pub fn hinweis_gesehen() {
    let p = hinweis_pfad();
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(p, "");
}

/// Puts the live names onto the career. Errors when there is no live dump, or it is from another world.
pub fn uebernehmen(spieler: &mut [Player], player_bin: &Path, sider: &Path) -> Result<Bericht, String> {
    let dump = neuester(sider).ok_or_else(|| crate::inhalt::t("ui.fl27.sync_keine").to_string())?;
    let live = lesen(&std::fs::read(&dump).map_err(|e| e.to_string())?);
    let ids: HashSet<u32> = spieler.iter().map(|p| p.id).collect();
    if !passt(&ids, &live) { return Err(crate::inhalt::t("ui.fl27.sync_fremd").into()); }
    let liste: Vec<(u32, String)> = spieler.iter().map(|p| (p.id, p.name.clone())).collect();
    let aend = aenderungen(&liste, &basis_aus(player_bin), &live);
    let nach: HashMap<u32, String> = aend.iter().map(|(id, _, n)| (*id, n.clone())).collect();
    for p in spieler.iter_mut() { if let Some(n) = nach.get(&p.id) { p.name.clone_from(n); } }
    let beispiele = aend.iter().take(1).map(|(_, a, b)| (a.clone(), b.clone())).collect();
    Ok(Bericht { geaendert: aend.len(), beispiele })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: u32, alter: u8, name: &str) -> Vec<u8> {
        let mut b = vec![0u8; BLOCK];
        b[0x1C] = alter;
        b[0x30..0x34].copy_from_slice(&id.to_le_bytes());
        let n = name.as_bytes();
        b[0x38..0x38 + n.len()].copy_from_slice(n);
        b
    }

    #[test]
    fn dump_liest_namen_und_alter() {
        let mut roh = block(38845, 16, "Hassan Saelemaekers");
        roh.extend(block(1, 0, "x")); // too short, dropped
        let v = lesen(&roh);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].id, v[0].alter, v[0].name.as_str()), (38845, 16, "Hassan Saelemaekers"));
    }

    #[test]
    fn regen_bekommt_den_namen_aus_dem_spiel() {
        let spieler = [(38845u32, "Christian Benteke".into()), (7, "Erling Haaland".into())];
        let mut basis = HashMap::new();
        basis.insert(38845, Basis { alter: 34, name: "Christian Benteke".into() });
        basis.insert(7, Basis { alter: 25, name: "Erling Haaland".into() });
        let live = vec![
            Live { id: 38845, name: "Hassan Saelemaekers".into(), alter: 16 },
            Live { id: 7, name: "Erling Haaland".into(), alter: 25 },
        ];
        let a = aenderungen(&spieler, &basis, &live);
        assert_eq!(a, vec![(38845, "Christian Benteke".into(), "Hassan Saelemaekers".into())]);
    }

    #[test]
    fn kurzform_bleibt_und_alte_datenbankzeile_macht_den_regen_nicht_rueckgaengig() {
        let spieler = [(1u32, "Erling Haaland".into()), (38845, "Hassan Saelemaekers".into())];
        let mut basis = HashMap::new();
        basis.insert(1, Basis { alter: 25, name: "Erling Haaland".into() });
        basis.insert(38845, Basis { alter: 34, name: "Christian Benteke".into() });
        // a short form is the same player; a dump that still has the database name (age 16, file not reloaded) must not undo the regen
        let live = vec![
            Live { id: 1, name: "E. Haaland".into(), alter: 25 },
            Live { id: 38845, name: "Christian Benteke".into(), alter: 16 },
        ];
        assert!(aenderungen(&spieler, &basis, &live).is_empty(), "no change");
    }

    #[test]
    fn anderes_namensschild_wird_uebernommen() {
        let spieler = [(9u32, "Lucas Pino".into())];
        let live = vec![Live { id: 9, name: "D. Isasmendi".into(), alter: 24 }];
        let a = aenderungen(&spieler, &HashMap::new(), &live);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].2, "D. Isasmendi");
    }

    #[test]
    fn nur_der_eigene_dump_zaehlt() {
        let root = std::env::temp_dir().join(format!("calciom-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let live = root.join("content").join("pesm-livepatch");
        let other = root.join("content").join("ml-immersion").join("bridge");
        std::fs::create_dir_all(&live).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("players_dump.bin"), [0u8; 4]).unwrap();
        std::fs::write(other.join("players_dump.meta"), "live=1\n").unwrap();
        assert!(neuester(&root).is_none());
        std::fs::write(live.join("spieler_live.bin"), [0u8; 4]).unwrap();
        assert!(neuester(&root).is_none());
        std::fs::write(live.join("spieler_live.meta"), "live=1\ncount=1\n").unwrap();
        assert_eq!(neuester(&root), Some(live.join("spieler_live.bin")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
