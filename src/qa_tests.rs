//! QA regression tests. A test marked `#[ignore = "QA-n …"]` shows a known, still open bug from
//! ~/Sicherungen/fehlerliste.md (section QA); whoever fixes it removes the ignore. Run them all: `cargo test qa_tests -- --include-ignored`.
use crate::fl27;
use std::path::{Path, PathBuf};

fn tmp(name: &str) -> PathBuf {
    let t = std::env::temp_dir().join(format!("calciom-qa-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    std::fs::create_dir_all(&t).unwrap();
    t
}

/// QA-1: the test guard must also protect the game folder that really exists on this computer
/// (Fabian's prefix is sp-football-life-2027, fl27::PREFIX still says -2026). Only checks, writes nothing.
#[test]
#[ignore = "QA-1 offen: Testschutz kennt nur den alten Ordnernamen"]
fn wache_schuetzt_echten_spielordner() {
    let echt = Path::new(crate::id("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/QA/x.bin"));
    assert!(std::panic::catch_unwind(|| fl27::wache(echt)).is_err(), "guard lets a test write into the real -2027 game folder");
}

/// QA-2: when writing the career database fails before the backup of this write was made,
/// pesdb_schreiben must leave Player.bin and PlayerAssignment.bin as they were, not put an older backup back.
#[test]
#[ignore = "QA-2 offen: Rückrollen nimmt eine ältere Sicherung"]
fn pesdb_schreiben_rollt_nicht_auf_alte_sicherung_zurueck() {
    let k = tmp(crate::id("rueckrollen"));
    let pesdb = fl27::karriere_pesdb(&k);
    std::fs::create_dir_all(&pesdb).unwrap();
    std::fs::write(pesdb.join("Player.bin"), b"aktuell").unwrap();
    std::fs::write(pesdb.join("PlayerAssignment.bin"), b"aktuell").unwrap();
    // an older backup from an earlier write
    let alt = k.join("pesdb-sicherungen/20000101-000000");
    std::fs::create_dir_all(&alt).unwrap();
    std::fs::write(alt.join("Player.bin"), b"alt").unwrap();
    std::fs::write(alt.join("PlayerAssignment.bin"), b"alt").unwrap();
    // the first step (Player.bin.neu) fails: a folder with a file sits where the new file should go
    std::fs::create_dir_all(pesdb.join("Player.bin.neu")).unwrap();
    std::fs::write(pesdb.join("Player.bin.neu/x"), b"x").unwrap();
    assert!(fl27::pesdb_schreiben(&k, Some(b"neu"), [0; 8], None).is_err());
    let nachher = std::fs::read(pesdb.join("Player.bin")).unwrap();
    let _ = std::fs::remove_dir_all(&k);
    assert_eq!(nachher, b"aktuell", "a failed write put an older backup back: the last changes are lost");
}
