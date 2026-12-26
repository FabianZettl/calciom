//! Live writing of the career's pesdb (as in the Python version): after every day and every change that matters to
//! the game, CalcioM writes abilities, positions, age, club, shirt numbers and line-ups (everything fl27_vorbereiten
//! writes) into <Karriere>/pesdb and, once the career was loaded into FL27, into its livecpk copy. Changes in quick
//! succession are collected: one write after RUHE of calm. Only changed files are written, atomically, read back and
//! rolled back on a difference; the original world is never touched.
use crate::game::*;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// Calm before a write: ten changes within a second give one write.
pub const RUHE: Duration = Duration::from_secs(2);

/// The step a day in the background is at, for the ring (mysteini 02.12.: a few words what it is doing).
pub static SCHRITT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub const SCHRITT_TAG: u8 = 0;
pub const SCHRITT_SICHERN: u8 = 1;
pub const SCHRITT_DATENBANK: u8 = 2;
pub const SCHRITT_LIVEPATCH: u8 = 3;
/// The text key of a step.
pub fn schritt_text() -> &'static str {
    match SCHRITT.load(std::sync::atomic::Ordering::Relaxed) { SCHRITT_SICHERN => "ui.schritt.sichern", SCHRITT_DATENBANK => "ui.schritt.datenbank", SCHRITT_LIVEPATCH => "ui.schritt.livepatch", _ => "ui.schritt.tag" } // roh
}

impl Career {
    /// Fingerprint of everything the write covers: per player id, club, youth, shirt number, age, positions and
    /// abilities, and the own line-up.
    pub fn db_fingerabdruck(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for p in &self.world.players {
            (p.id, p.team, p.youth, p.no, p.age, &p.pp).hash(&mut h);
            for a in &p.attrs { a.to_bits().hash(&mut h); }
            (crate::mensch::pfeil(p.form), p.style, p.skills).hash(&mut h);
        }
        self.trikot_wahl().hash(&mut h);
        (&self.xi, self.formation).hash(&mut h);
        // the game plan (LivePatch 1.2): a changed switch or slider is a change for the running game too
        let t = &self.tactic;
        (t.angriff, t.aufbau, t.breite, t.stellung, t.abwehr, t.kontrolle, t.pressing, t.linie, t.kompakt, &self.t9.regler).hash(&mut h);
        // who is written weaker for today's match: also gone again when the match is over
        for (slot, p, ab) in self.fl27_abzuege() { (slot, p, ab.to_bits()).hash(&mut h); }
        h.finish()
    }
    /// Notice a change since the last look (called about once a second and after every day).
    pub fn db_beobachten(&mut self, jetzt: Instant) {
        if !self.db_live || self.fl27_welt.is_empty() { return; }
        let f = self.db_fingerabdruck();
        if f != self.db_abdruck { self.db_abdruck = f; self.db_unruhe = Some(jetzt); }
    }
    /// RUHE has passed since the last change: a write is due (the caller runs it, db_tick or in the background).
    pub fn db_faellig(&self, jetzt: Instant) -> bool { self.db_unruhe.is_some_and(|t| jetzt.duration_since(t) >= RUHE) }
    /// After RUHE without a new change: write (tests; the window runs the write in the background). Returns the text for the person when something was written.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn db_tick(&mut self, jetzt: Instant) -> Option<Result<String, String>> {
        let t = self.db_unruhe?;
        if jetzt.duration_since(t) < RUHE { return None; }
        self.db_unruhe = None;
        Some(self.db_schreiben())
    }
    /// One write now (also before the match start). Only changed files; the livecpk copy follows when it exists.
    pub fn db_schreiben(&mut self) -> Result<String, String> {
        // mysteini 02.12.: a rare long freeze after lineup changes; slow writes go into calciom.log with their steps
        let t0 = std::time::Instant::now();
        let r = self.db_schreiben_innen(t0);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 500.0 { crate::fl27::log(&format!("Datenbank schreiben: {ms:.0} ms gesamt ({})", self.db_zeiten)); } // roh
        r
    }
    fn db_schreiben_innen(&mut self, t0: std::time::Instant) -> Result<String, String> {
        SCHRITT.store(SCHRITT_DATENBANK, std::sync::atomic::Ordering::Relaxed);
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
        self.db_schreibvorgaenge += 1;
        let (n, dateien) = self.fl27_schreiben()?;
        self.db_zeiten = format!("pesdb {:.0} ms [{}], {} Dateien", ms(t0), self.db_zeiten, dateien.len()); // roh
        if !dateien.is_empty() && !self.fl27_cpk.is_empty() {
            let t = std::time::Instant::now();
            crate::fl27::spiegeln(&self.karriere_dir(), &crate::fl27::sider(), &self.fl27_cpk, &dateien)?;
            self.db_zeiten += &format!(", spiegeln {:.0} ms", ms(t)); // roh
        }
        let t_live = std::time::Instant::now();
        let live = crate::fl27::sider().join(crate::id("livecpk")).join(&self.fl27_cpk).join("common/etc/pesdb");
        if !self.fl27_cpk.is_empty() && live.is_dir() { SCHRITT.store(SCHRITT_LIVEPATCH, std::sync::atomic::Ordering::Relaxed); }
        let uhr = crate::fl27::uhrzeit();
        if !dateien.is_empty() { self.db_zuletzt = crate::tf!("ui.live.zuletzt_geschrieben_spieler_geaendert", uhr, n); }
        // LivePatch (livepatch.rs): the changes as patch files for the running game, F7 in the Sider overlay takes them in
        // no folder in the game: FL27 never loaded this career, so there is nothing running to patch (Fabian 14.12.: the
        // step compared with another career's squads and read the game's own archives instead, 4 s every day)
        if !dateien.is_empty() && !self.fl27_cpk.is_empty() && live.is_dir() {
            let (attr, teams, neustart) = std::mem::take(&mut self.live_aenderung);
            let n_spieler = crate::pesdb::PlayerBin::load(&live.join("Player.bin")).map(|pb| pb.n()).unwrap_or(0);
            let mut gepatcht = false;
            if n_spieler > 0 { gepatcht |= matches!(crate::livepatch::add_players(&live, &attr, n_spieler)?, Some(k) if k > 0); }
            gepatcht |= crate::livepatch::add_teams(&live, &teams).unwrap_or(false);
            // against the snapshot of what FL27 loaded the list is complete and replaces the mark; without it, it adds up
            if self.start_asg_datei().is_some_and(|p| p.exists()) { crate::livepatch::neustart_loeschen(&live); }
            if !neustart.is_empty() { crate::livepatch::neustart_merken(&live, &neustart)?; }
            self.db_zeiten += &format!(", livepatch {:.0} ms", ms(t_live)); // roh
            if crate::fl27::laeuft_gemerkt() {
                // new or moved players: PESMLivePatch takes them in while FL27 runs (Fabian 24.11.: no restart hint)
                if gepatcht && !self.db_hinweis { self.db_hinweis = true; return Ok(crate::inhalt::t("ui.live.livepatch_bereit").into()); }
            }
        }
        // FL27 reads its database at start: say so once while it runs
        if !dateien.is_empty() && crate::fl27::laeuft_gemerkt() && !self.db_hinweis {
            self.db_hinweis = true;
            return Ok(crate::inhalt::t("ui.live.aenderungen_gespeichert_fl27_uebernimmt_").into());
        }
        Ok(String::new())
    }
}

#[cfg(test)]
mod tests {
    use crate::fl27;
    use crate::game::*;
    use crate::world::*;
    use std::time::{Duration, Instant};

    /// A career on MyWorld in a temporary HOME, with the original backup and the career copy like after the start.
    fn karriere(tmp: &std::path::Path) -> Option<(Career, std::path::PathBuf)> {
        let welt = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26MyWorld");
        if !fl27::echte_welt(&welt) { return None; }
        std::env::set_var("CALCIOM_KARRIEREN", tmp.join("karrieren"));
        let w = World::from_pesdb(&welt.join("common/etc/pesdb"), 3).unwrap();
        let own = w.clubs.iter().position(|c| c.name == "FC Porto").unwrap();
        let mut c = Career::new(w, own, "Test");
        c.fl27_welt = welt.display().to_string();
        let k = c.karriere_dir();
        let orig = k.join("original").join(fl27::welt_name(&welt)).join("common/etc/pesdb");
        std::fs::create_dir_all(&orig).unwrap();
        for e in std::fs::read_dir(welt.join("common/etc/pesdb")).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), orig.join(e.file_name())).unwrap(); }
        Some((c, welt))
    }
    fn sha(p: &std::path::Path) -> String { fl27::sha256_hex(&std::fs::read(p).unwrap()) }

    #[test]
    fn testmodus_nur_ersatzprozess() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(fl27::fl27_pid(), None, "the real FL27 is never seen in tests");
        let mut kind = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        std::env::set_var("CALCIOM_FL27_ERSATZ_PID", kind.id().to_string());
        assert_eq!(fl27::fl27_pid(), Some(kind.id()));
        let t = fl27::fl27_beenden();
        let _ = kind.wait();
        std::env::remove_var("CALCIOM_FL27_ERSATZ_PID");
        assert!(t.unwrap().contains("Ersatzprozess"));
        let echt = std::path::Path::new(fl27::PREFIX).join("drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/PESMTest/x.bin");
        assert!(std::panic::catch_unwind(|| fl27::atomic_write(&echt, b"x")).is_err(), "the guard stops a write in the real livecpk");
        assert!(!echt.exists());
    }
    #[test]
    fn live_mitschreiben() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("calciom-live-{}", std::process::id()));
        let ordner = std::env::var_os("CALCIOM_KARRIEREN"); // put back: later tests would use the person's own folder
        let Some((mut c, welt)) = karriere(&tmp) else { return };
        let original = sha(&welt.join("common/etc/pesdb/Player.bin"));
        let pesdb = fl27::karriere_pesdb(&c.karriere_dir());
        let t0 = Instant::now();
        c.db_beobachten(t0);
        assert!(c.db_tick(t0 + Duration::from_secs(3)).unwrap().is_ok(), "first write makes the copy");
        // a player develops: after the day his new value is in the career's Player.bin
        let p = c.squad()[0];
        c.world.players[p].attrs[0] = (c.world.players[p].attrs[0] + 3.0).min(99.0);
        let soll = c.world.players[p].attrs[0].round() as u8;
        c.end_day().unwrap();
        c.db_beobachten(t0 + Duration::from_secs(10));
        assert!(c.db_tick(t0 + Duration::from_secs(13)).is_some());
        let pb = crate::pesdb::PlayerBin::load(&pesdb.join("Player.bin")).unwrap();
        assert_eq!(pb.attrs(pb.index[&c.world.players[p].id])[0], soll, "the new value is in the copy");
        // ten changes within one second are one write
        let vorher = c.db_schreibvorgaenge;
        for i in 0..10 { c.world.players[p].no = 50 + i; c.db_beobachten(t0 + Duration::from_millis(20_000 + i as u64 * 100)); assert!(c.db_tick(t0 + Duration::from_millis(20_000 + i as u64 * 100)).is_none()); }
        assert!(c.db_tick(t0 + Duration::from_millis(23_000)).is_some());
        assert_eq!(c.db_schreibvorgaenge, vorher + 1, "one write for ten changes");
        // a move to the second team is in PlayerAssignment.bin right after the calm
        let z = c.zweite_mannschaft().expect("FC Porto B");
        // the world's own day may have filled the B team to its cap: make one place
        while c.world.clubs[z].squad.iter().filter(|&&x| c.world.players[x].youth == 0).count() >= 30 { let x = c.world.clubs[z].squad.pop().unwrap(); c.world.players[x].team = -1; }
        let q = *c.world.clubs[c.own].squad.iter().filter(|&&q| c.world.players[q].age <= 22 && c.world.players[q].youth == 0).last().unwrap();
        c.mannschaft_wechseln(q).unwrap();
        c.db_beobachten(t0 + Duration::from_secs(30));
        assert!(c.db_tick(t0 + Duration::from_secs(33)).unwrap().is_ok());
        let (_, a) = fl27::asg_laden(&pesdb).unwrap();
        let id = c.world.players[q].id;
        assert_eq!(a.iter().filter(|x| x.pid == id).map(|x| x.team).collect::<Vec<_>>(), vec![c.world.clubs[z].id]);
        assert!(c.db_zuletzt.contains("Spieler geändert"));
        // nothing changed: nothing written
        c.db_beobachten(t0 + Duration::from_secs(40));
        assert!(c.db_tick(t0 + Duration::from_secs(43)).is_none());
        assert_eq!(sha(&welt.join("common/etc/pesdb/Player.bin")), original, "the original stays untouched");
        let _ = std::fs::remove_dir_all(&tmp);
        match ordner { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
    }
}
