//! Player types on the pitch: which CalcioM type (wertung.toml) and which role without the ball every player of the next
//! match has, in a small file beside the FL27 gameplay modules. The modules read it at kick-off and lean a player's habits
//! that way, never his abilities. Our own players follow what the manager chose, the others what their coach
//! gives them (gegner.toml [rollen]); the opponent report shows the same.
use crate::{game::Career, taktik9::Taktik9, world::Player};
use std::path::{Path, PathBuf};

const DATEI: &str = "CalcioM_PlayerTypes.txt"; // roh
/// The modules that read the file.
const MODULE: [&str; 2] = ["CalcioM_HumanAI.lua", "calciom_ki_mensch.lua"]; // roh

fn ordner(sider: &Path) -> PathBuf { sider.join("modules") } // roh
/// Is a module installed that reads the types? Asked once per start (the page draws every frame).
pub fn modul_da() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| MODULE.iter().any(|m| ordner(&crate::fl27::sider()).join(m).is_file()))
}
/// The role without the ball he plays best on `slot`.
fn beste_rolle(p: &Player, slot: &str) -> Option<&'static str> {
    crate::taktik9::rollen_ohne_ball(slot).into_iter().max_by(|a, b| crate::taktik9::rollen_sterne(p, slot, a).total_cmp(&crate::taktik9::rollen_sterne(p, slot, b)))
}
/// How many wishes of the plan the role `id` serves (`feld`: "typen" with the ball, "ohne" without it).
fn wuensche(k: &Taktik9, feld: &str, id: &str) -> f32 {
    let Some(m) = crate::regeln::wert("gegner", "rollen.wunsch").as_object() else { return 0.0 };
    m.values().filter(|w| {
        let (r, s) = (k.r(w["regler"].as_str().unwrap_or("")) as u64, &w["spanne"]);
        s[0].as_u64().is_some_and(|a| a <= r) && s[1].as_u64().is_some_and(|b| r <= b) && w[feld].as_array().is_some_and(|l| l.iter().any(|x| x.as_str() == Some(id)))
    }).count() as f32
}
/// What a coach with the plan `k` lets him play on his position, with the ball and without: of what he does nearly as well as his
/// best, the one the plan asks for most. Fixed by plan and player, so report and match agree.
fn trainer_rolle(k: &Taktik9, p: &Player) -> (Option<u8>, Option<&'static str>) {
    let g = |x: &str| crate::regeln::f("gegner", &format!("rollen.{x}"));
    // the first one wins a tie, and that is the one he does best
    fn waehle<T: Copy>(v: &[(T, f32)], raum: f32, plus: impl Fn(T) -> f32) -> Option<T> {
        let oben = v.first()?.1;
        v.iter().filter(|x| oben - x.1 <= raum).map(|x| (x.0, x.1 + plus(x.0))).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|x| x.0)
    }
    let typen = if p.attrs.len() == 25 { crate::wertung::typen_passung(p, &p.pos) } else { vec![] };
    let mut ohne: Vec<(&'static str, f32)> = crate::taktik9::rollen_ohne_ball(&p.pos).into_iter().map(|r| (r, crate::taktik9::rollen_sterne(p, &p.pos, r))).collect();
    ohne.sort_by(|a, b| b.1.total_cmp(&a.1));
    (waehle(&typen, g(crate::id("spielraum")), |t| g(crate::id("bonus")) * wuensche(k, crate::id("typen"), &crate::wertung::typen_liste()[t as usize].id)),
     waehle(&ohne, g("spielraum_ohne"), |r| g("bonus_ohne") * wuensche(k, crate::id("ohne"), r)))
}
impl Career {
    /// The type the manager gave him, while it is possible on this slot.
    pub fn typ_gewaehlt(&self, p: usize, slot: &str) -> Option<u8> { crate::wertung::gewaehlter_typ(&self.world.players[p], slot) }
    /// The type he plays as on this slot: the chosen one, else the one he fills best.
    pub fn typ_platz(&self, p: usize, slot: &str) -> Option<u8> { crate::wertung::gespielter_typ(&self.world.players[p], slot) }
    /// None: back to the one he fills best.
    pub fn typ_waehlen(&mut self, p: usize, typ: Option<u8>) { self.world.players[p].profil.typ = typ.map(|t| crate::wertung::typen_liste()[t as usize].id.clone()).unwrap_or_default(); }
    /// The manager's choice, from the line-up card or the profile: FL27's playing style goes along, whatever overall is shown.
    pub fn rolle_waehlen(&mut self, p: usize, slot: &str, typ: Option<u8>) {
        self.typ_waehlen(p, typ);
        crate::wertung::stil_mitziehen(&mut self.world.players[p], slot);
    }
    /// The plan a club's coach picks his roles by: against us what he sets up, else his style.
    fn trainer_plan(&self, club: usize) -> Taktik9 { self.gegner_plan(club).map_or_else(|| Taktik9::aus_idee(self.trainer_stil(club)), |g| g.k) }
    /// The position his role is named for: one of ours in the eleven plays it on his spot there, everyone else on his main position.
    pub fn rollen_slot(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        (pl.team == self.own as i32).then(|| self.current_xi().into_iter().find(|x| x.1 == p)).flatten().map_or_else(|| pl.pos.clone(), |x| x.0)
    }
    /// The type he plays as at his club: ours as chosen, everyone else as his coach wants him.
    pub fn rolle_beim_verein(&self, p: usize) -> Option<u8> {
        let pl = &self.world.players[p];
        if pl.team < 0 || pl.team == self.own as i32 { self.typ_platz(p, &self.rollen_slot(p)) } else { trainer_rolle(&self.trainer_plan(pl.team as usize), pl).0 }
    }
    /// One line per player of both clubs of the next match: his id, type and role without the ball ("-": none).
    fn spielertypen_text(&self) -> Option<String> {
        let f = self.next_match()?;
        let xi = self.current_xi();
        let mut z = String::from("# CalcioM: player id, player type, role without the ball\r\n"); // roh
        for club in [f.h, f.a] {
            let plan = (club != self.own).then(|| self.trainer_plan(club));
            for &p in &self.world.clubs[club].squad {
                let pl = &self.world.players[p];
                let k = xi.iter().position(|x| club == self.own && x.1 == p);
                let slot = k.map_or(pl.pos.as_str(), |k| xi[k].0.as_str());
                if let Some(plan) = &plan {
                    let (typ, rolle) = trainer_rolle(plan, pl);
                    z += &format!("{} {} {}\r\n", pl.id, typ.map_or("-", |t| &crate::wertung::typen_liste()[t as usize].id), rolle.unwrap_or("-")); // roh
                    continue;
                }
                let rolle = match k { Some(k) => self.rolle_platz(k, true), None => beste_rolle(pl, slot).map(str::to_string) };
                let typ = self.typ_platz(p, slot);
                z += &format!("{} {} {}\r\n", pl.id, typ.map_or("-", |t| &crate::wertung::typen_liste()[t as usize].id), rolle.as_deref().unwrap_or("-")); // roh
            }
        }
        Some(z)
    }
    /// Writes the file for the next match when a module is there to read it; an unchanged one stays.
    pub fn spielertypen_schreiben(&self, sider: &Path) -> Result<bool, String> {
        let o = ordner(sider);
        if !MODULE.iter().any(|m| o.join(m).is_file()) { return Ok(false); }
        let Some(z) = self.spielertypen_text() else { return Ok(false) };
        if std::fs::read(o.join(DATEI)).is_ok_and(|b| b == z.as_bytes()) { return Ok(true); }
        crate::fl27::atomic_write(&o.join(DATEI), z.as_bytes()).map(|_| true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// CALCIOM_SPIELSTAND=<save>: per position the types of the coaches' choice against the best ones, and how often one type
    /// stands three times or more in a club's first eleven.
    #[test]
    #[ignore]
    fn rollen_messen() {
        let c = crate::game::load(std::path::Path::new(&std::env::var("CALCIOM_SPIELSTAND").unwrap())).unwrap();
        let (mut n, mut anders, mut vereine) = (0, 0, 0);
        let mut mehrfach = [std::collections::BTreeMap::new(), std::collections::BTreeMap::new()];
        for g in (0..c.world.clubs.len()).filter(|&g| g != c.own && c.world.clubs[g].squad.len() > 15).take(400) {
            let plan = c.trainer_plan(g);
            let mut kader = c.world.clubs[g].squad.clone();
            kader.sort_by(|a, b| c.world.players[*b].ovr.total_cmp(&c.world.players[*a].ovr));
            let mut z = [std::collections::HashMap::new(), std::collections::HashMap::new()];
            for &p in kader.iter().take(11) {
                let pl = &c.world.players[p];
                let Some(b) = crate::wertung::typen_passung(pl, &pl.pos).first().map(|x| x.0) else { continue };
                let t = trainer_rolle(&plan, pl).0.unwrap();
                n += 1;
                anders += (t != b) as usize;
                for (z, t) in z.iter_mut().zip([b, t]) { *z.entry(t).or_insert(0) += 1; }
            }
            vereine += 1;
            for (m, z) in mehrfach.iter_mut().zip(z) { for (t, k) in z { if k >= 3 { *m.entry(crate::wertung::typen_liste()[t as usize].id.clone()).or_insert(0) += 1; } } }
        }
        eprintln!("{vereine} clubs, {n} players, {anders} not in their best role; three times or more, best: {:?}, coach: {:?}", mehrfach[0], mehrfach[1]);
    }
    /// A coach's plan turns a player towards it, never to something he does clearly worse; report and file say the same.
    #[test]
    fn ki_trainer_vergibt_rollen() {
        let mut c = Career::new(crate::world::testwelt(1), 0, "Test");
        let f = c.next_match().unwrap();
        let g = if f.h == c.own { f.a } else { f.h };
        let raum = crate::regeln::f("gegner", "rollen.spielraum");
        let (mut anders, mut n) = (0, 0);
        for (j, &p) in c.world.clubs[g].squad.clone().iter().enumerate() { c.world.players[p].attrs = (0..25).map(|i| 66.0 + ((i * 7 + j * 5) % 11) as f32).collect(); }
        for &p in &c.world.clubs[g].squad {
            let pl = &c.world.players[p];
            let l = crate::wertung::typen_passung(pl, &pl.pos);
            let mut je_idee = std::collections::HashSet::new();
            for idee in 0..crate::taktik9::FREI {
                let (typ, ohne) = trainer_rolle(&Taktik9::aus_idee(idee), pl);
                let wert = l.iter().find(|x| Some(x.0) == typ).unwrap().1;
                assert!(l[0].1 - wert <= raum, "{} {}", pl.pos, wert);
                assert!(ohne.is_some_and(|o| crate::taktik9::rollen_ohne_ball(&pl.pos).contains(&o)));
                je_idee.insert(typ);
            }
            n += 1;
            anders += (je_idee.len() > 1) as usize;
        }
        assert!(anders * 3 > n, "the plan changes the role of {anders} of {n} players");
        // the rules name only types and roles that exist
        for w in crate::regeln::wert("gegner", "rollen.wunsch").as_object().unwrap().values() {
            assert!(w["typen"].as_array().unwrap().iter().all(|t| crate::wertung::typen_liste().iter().any(|x| Some(x.id.as_str()) == t.as_str())), "{w}"); // roh
            let ohne: Vec<&str> = ["GK", "CB", "CMF", "CF"].iter().flat_map(|s| crate::taktik9::rollen_ohne_ball(s)).collect(); // roh
            assert!(w["ohne"].as_array().unwrap().iter().all(|r| ohne.contains(&r.as_str().unwrap())), "{w}"); // roh
            assert!(crate::taktik9::REGLER.contains(&w["regler"].as_str().unwrap()));
        }
        let t = c.spielertypen_text().unwrap();
        for &p in &c.world.clubs[g].squad {
            let id = format!("{} ", c.world.players[p].id);
            let z = t.lines().find(|l| l.starts_with(&id)).unwrap();
            assert_eq!(z.split(' ').nth(1), c.rolle_beim_verein(p).map(|t| crate::wertung::typen_liste()[t as usize].id.as_str()));
        }
    }
    /// The role chosen on a spot has the same name on the line-up card and in the profile, on another position than his own too.
    #[test]
    fn rolle_heisst_ueberall_gleich() {
        let mut c = Career::new(crate::world::testwelt(1), 0, "Test");
        let xi = c.current_xi();
        for (_, p, _) in &xi { c.world.players[*p].attrs = (0..25).map(|i| 66.0 + (i * 7 % 11) as f32).collect(); }
        let andere_pos = xi[9].0.clone();
        c.world.players[xi[9].1].pos = if andere_pos == "CB" { "CF" } else { "CB" }.into(); // roh
        for (slot, p, _) in c.current_xi() {
            for t in crate::wertung::moegliche(&c.world.players[p], &slot).collect::<Vec<_>>() {
                c.rolle_waehlen(p, &slot, Some(t));
                // his strength may move him to another spot when the eleven is filled up: compare with where he stands now
                let slot = c.rollen_slot(p);
                assert_eq!(c.rolle_beim_verein(p), c.typ_platz(p, &slot), "{slot}");
            }
            assert_eq!(c.rollen_slot(p), c.current_xi().into_iter().find(|x| x.1 == p).map_or(c.world.players[p].pos.clone(), |x| x.0));
        }
    }
    #[test]
    fn datei_fuer_das_naechste_spiel() {
        let mut c = Career::new(crate::world::testwelt(1), 0, "Test");
        let f = c.next_match().unwrap();
        let gegner = if f.h == c.own { f.a } else { f.h };
        // our striker: every type possible on his slot can be chosen, an impossible one is ignored
        let xi = c.current_xi();
        let (slot, p) = (xi[10].0.clone(), xi[10].1);
        c.world.players[p].attrs = vec![70.0; 25];
        let andere = crate::wertung::moegliche(&c.world.players[p], &slot).find(|&t| Some(t) != c.typ_platz(p, &slot)).unwrap();
        c.typ_waehlen(p, Some(andere));
        let zeile = |c: &Career, p: usize| { let id = c.world.players[p].id.to_string(); let t = c.spielertypen_text().unwrap(); let z: Vec<Vec<String>> = t.lines().map(|l| l.split(' ').map(str::to_string).collect::<Vec<_>>()).filter(|w| w[0] == id).collect(); assert_eq!(z.len(), 1); z[0].clone() };
        assert_eq!(zeile(&c, p)[1], crate::wertung::typen_liste()[andere as usize].id);
        c.world.players[p].profil.typ = "sweeper_keeper".into(); // roh
        let beste = crate::wertung::typen(&c.world.players[p], &slot)[0];
        assert_eq!(c.typ_platz(p, &slot), Some(beste), "a keeper's type on a striker counts for nothing");
        // back to the best one, nothing left behind
        c.typ_waehlen(p, None);
        assert!(c.world.players[p].profil.typ.is_empty());
        // each of the types 33 to 38, on a reserve in a position that has it, goes into the file by its id
        let r = c.world.clubs[c.own].squad.iter().copied().find(|p| xi.iter().all(|x| x.1 != *p)).unwrap();
        let vorher = c.world.players[r].clone();
        c.world.players[r].attrs = vec![40.0; 25];
        for (t, id) in (32..).zip(["ball_carrying_centre_back", "crossing_specialist", "half_back", "ball_carrying_midfielder", "wide_playmaker", "channel_forward"]) { // roh
            let pos = ["CB", "LB", "DMF", "CMF", "LMF", "LWF", "CF"].into_iter().find(|s| crate::wertung::moegliche(&c.world.players[r], s).any(|m| m == t)).unwrap(); // roh
            c.world.players[r].pos = pos.into();
            c.typ_waehlen(r, Some(t));
            assert_eq!(zeile(&c, r)[1], id);
        }
        c.world.players[r] = vorher;
        // the role chosen for the slot goes with him; every player of both clubs has a line with three words
        let rolle = crate::taktik9::rollen_ohne_ball(&slot)[0].to_string();
        c.std.rollen_ohne = vec![(10, rolle.clone())];
        assert_eq!(zeile(&c, p)[2], rolle);
        let t = c.spielertypen_text().unwrap();
        let n = c.world.clubs[c.own].squad.len() + c.world.clubs[gegner].squad.len();
        assert_eq!(t.lines().skip(1).count(), n);
        assert!(n > 21 && t.lines().skip(1).all(|l| l.split(' ').count() == 3));
        // only with a module, and it replaces the last match's file
        let d = std::env::temp_dir().join(format!("calciom_typen_{}", std::process::id())); // roh
        std::fs::create_dir_all(d.join("modules")).unwrap(); // roh
        assert_eq!(c.spielertypen_schreiben(&d), Ok(false));
        std::fs::write(d.join("modules").join(MODULE[0]), "").unwrap(); // roh
        for _ in 0..2 { assert_eq!(c.spielertypen_schreiben(&d), Ok(true)); }
        assert_eq!(std::fs::read_to_string(d.join("modules").join(DATEI)).unwrap(), t); // roh
        std::fs::remove_dir_all(&d).unwrap();
    }
}
