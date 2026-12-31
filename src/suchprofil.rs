//! Search profiles (pesm/core/scouting/suchprofil.py): criteria for finding players, at once from the market or as a scout's
//! assignment. A criterion at 0 (or empty) does not restrict. Presets: talent under 22, free soon, set-piece specialist,
//! cover for the weakest position of the own squad.
use crate::game::*;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Abilities a minimum can be set for (index into the 25 values, names as in entwicklung.rs NAMEN).
/// Saves hold the place in this list: new ones only at the end.
pub const ATTRIBUTE: [usize; 25] = [10, 11, 12, 6, 2, 1, 4, 5, 7, 13, 18, 16, 14, 8, 0, 3, 9, 15, 17, 19, 20, 21, 22, 23, 24];
/// So many profiles can be saved.
pub const PROFILE_MAX: usize = 12;
pub const POSITIONEN: [&str; 13] = [crate::id("GK"), crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("DMF"), crate::id("CMF"), crate::id("LMF"), crate::id("RMF"), crate::id("AMF"), crate::id("LWF"), crate::id("RWF"), crate::id("SS"), crate::id("CF")];

#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Suchprofil {
    pub name: String,
    pub pos: Vec<String>,
    pub alter_min: u8,
    pub alter_max: u8,
    pub staerke_min: u8,
    pub pot_min: u8,
    /// Contract left at most so many months (free agents always pass).
    pub vertrag_monate: u8,
    /// Market value and yearly wage at most (Mio. €, 0: any).
    pub wert_max: u32,
    pub gehalt_max: u32,
    /// 0 any, 1 right, 2 left.
    pub fuss: u8,
    /// (index into ATTRIBUTE, minimum).
    pub attr: Vec<(u8, u8)>,
    /// This season, all competitions (public, no scouting needed): matches, goals, assists, average rating in tenths.
    pub einsaetze: u8,
    pub tore: u8,
    pub vorlagen: u8,
    pub note: u8,
    /// Player DNA (spieler_dna.rs): the kind of player (id of a type), and a player he should play like (his id; 0: nobody).
    pub typ: String,
    pub wie: u32,
    /// Fee at most (Mio. €, 0: any), and where he plays: a country (as `preise::liga_land` names it) or one league.
    pub abloese_max: u32,
    pub land: String,
    pub liga: Option<usize>,
}
impl Suchprofil {
    pub fn mit_zahlen(&self) -> bool { self.einsaetze > 0 || self.tore > 0 || self.vorlagen > 0 || self.note > 0 }
    /// How many criteria restrict.
    pub fn aktiv(&self) -> usize {
        let z = [self.alter_min, self.alter_max, self.staerke_min, self.pot_min, self.vertrag_monate, self.fuss, self.einsaetze, self.tore, self.vorlagen, self.note];
        z.iter().filter(|&&x| x > 0).count() + [self.wert_max, self.gehalt_max].iter().filter(|&&x| x > 0).count() + !self.pos.is_empty() as usize + self.attr.len()
            + !self.typ.is_empty() as usize + (self.wie > 0) as usize + (self.abloese_max > 0) as usize + (self.liga.is_some() || !self.land.is_empty()) as usize
    }
    /// The profile narrowed by the simple filters of the transfer market (0: any; all positions: any).
    pub fn mit(mut self, pos: &[&str], alter_max: u8, wert_max: u32) -> Self {
        if pos.len() < POSITIONEN.len() { if self.pos.is_empty() { self.pos = pos.iter().map(|x| x.to_string()).collect(); } else { self.pos.retain(|x| pos.contains(&x.as_str())); } }
        let enger = |a: u32, b: u32| if a == 0 || b == 0 { a.max(b) } else { a.min(b) };
        (self.alter_max, self.wert_max) = (enger(self.alter_max as u32, alter_max as u32) as u8, enger(self.wert_max, wert_max));
        self
    }
}

impl Career {
    /// Does player `p` fit `k`? `geschaetzt`: rating and potential as the market sees them (our knowledge), else the truth (a scout on site); both on
    /// the scale shown, because the person typed the limits from it.
    pub fn profil_passt(&self, p: usize, k: &Suchprofil, geschaetzt: bool) -> bool {
        let pl = &self.world.players[p];
        if !k.pos.is_empty() && !k.pos.iter().any(|x| *x == pl.pos) { return false; }
        if (k.alter_min > 0 && pl.age < k.alter_min) || (k.alter_max > 0 && pl.age > k.alter_max) { return false; }
        if k.fuss > 0 && pl.profil.koerper[2] != k.fuss - 1 && pl.profil.koerper[0] > 0 { return false; }
        if k.vertrag_monate > 0 && pl.team >= 0 && self.monate_rest(p) > k.vertrag_monate as f32 { return false; }
        if k.liga.is_some() || !k.land.is_empty() {
            let Some(l) = (pl.team >= 0).then(|| self.world.clubs[pl.team as usize].league).filter(|&l| l < self.world.leagues.len()) else { return false };
            if k.liga.is_some_and(|x| x != l) || (!k.land.is_empty() && crate::preise::liga_land(&self.world, l) != k.land) { return false; }
        }
        // his value and wage as shown too: the exact limit would tell what the range hides
        let geld = |x: f64, art: &str| if geschaetzt { self.geld_schluessel(p, x, art) } else { x };
        if k.wert_max > 0 && geld(pl.value, crate::id("wert")) > k.wert_max as f64 * 1e6 { return false; }
        if k.gehalt_max > 0 && geld(pl.wage, crate::id("lohn")) > k.gehalt_max as f64 * 1e6 { return false; }
        if k.abloese_max > 0 && pl.team >= 0 && geld(self.ask_price(p), crate::id("abloese")) > k.abloese_max as f64 * 1e6 { return false; }
        if pl.apps < k.einsaetze as u16 || pl.goals < k.tore as u16 || pl.assists < k.vorlagen as u16 || (k.note > 0 && (pl.avg_rating() * 10.0).round() < k.note as f32) { return false; }
        // the estimates cost the most: each only when asked for, after everything cheap
        let mitte = |(a, b): (f32, f32)| (a + b) / 2.0;
        if k.staerke_min > 0 && (if geschaetzt { mitte(self.anzeige_range(p)) } else { self.gesamt(p).wert }) < k.staerke_min as f32 { return false; }
        if k.pot_min > 0 && (if geschaetzt { mitte(self.anzeige_pot_range(p)) } else { crate::wertung::potenzial(pl) }) < k.pot_min as f32 { return false; }
        // on the market an ability we do not know does not reach the minimum
        let kennt = if geschaetzt && !k.attr.is_empty() { crate::pages::bekannte_werte(self, p) } else { vec![true; 25] };
        if pl.attrs.len() == 25 { for &(i, m) in &k.attr { if !kennt[ATTRIBUTE[i as usize % ATTRIBUTE.len()]] || pl.attrs[ATTRIBUTE[i as usize % ATTRIBUTE.len()]] < m as f32 { return false; } } } else if !k.attr.is_empty() { return false; }
        self.dna_passt(p, k, geschaetzt)
    }
    /// Saves a profile and returns its name; the same name replaces the saved one in its place.
    pub fn profil_speichern(&mut self, mut p: Suchprofil) -> Result<String, String> {
        p.name = p.name.trim().to_string();
        if p.name.is_empty() || self.profil_vorlagen().iter().any(|x| x.name == p.name) { p.name = (self.suchprofile.len() + 1..).map(|n| crate::tf!("sup.name_vorgabe", n)).find(|n| self.suchprofile.iter().all(|x| x.name != *n)).unwrap(); }
        let n = p.name.clone();
        match self.suchprofile.iter().position(|x| x.name == n) {
            Some(i) => self.suchprofile[i] = p,
            None if self.suchprofile.len() >= PROFILE_MAX => return Err(crate::tf!("ui.sup.voll", PROFILE_MAX)),
            None => self.suchprofile.push(p),
        }
        Ok(n)
    }
    /// Why nobody fits: in the first weeks of the own season (nobody of ours with five matches yet) its numbers rule out almost everyone.
    pub fn profil_leer(&self, k: &Suchprofil) -> &'static str {
        crate::inhalt::t(if k.mit_zahlen() && self.squad().iter().all(|&p| self.world.players[p].apps < 5) { "ui.sup.noch_keine_spiele" } else { "sup.keine_treffer" })
    }
    /// The presets: talent under 22, free soon, set-piece specialist, cover for the weakest position of the own squad.
    pub fn profil_vorlagen(&self) -> Vec<Suchprofil> {
        let t = crate::inhalt::t;
        let mut v = vec![
            Suchprofil { name: t("sup.vorlage.talent_u21").into(), alter_max: 21, pot_min: 75, ..Default::default() },
            Suchprofil { name: t("sup.vorlage.abloesefrei").into(), vertrag_monate: 6, staerke_min: 65, ..Default::default() },
            Suchprofil { name: t("sup.vorlage.standardspezialist").into(), pos: vec![crate::id("AMF").into(), crate::id("CMF").into()], attr: vec![(13, 75)], ..Default::default() },
        ];
        // the weakest position by its best player (only positions the squad fills at all)
        let sq = self.squad();
        if let Some((pos, best)) = POSITIONEN.iter().filter_map(|&ps| sq.iter().filter(|&&p| self.world.players[p].pos == ps).map(|&p| self.gesamt(p).wert).fold(None, |m: Option<f32>, x| Some(m.map_or(x, |m| m.max(x)))).map(|b| (ps, b))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
            v.push(Suchprofil { name: crate::tf!("sup.ersatz", pos_de(pos)), pos: vec![pos.into()], staerke_min: (best + 2.0).round() as u8, ..Default::default() });
        }
        v
    }
    /// Hits of a profile on the market (not own players, not youth), best first by estimated rating.
    pub fn profil_treffer(&self, k: &Suchprofil, max: usize) -> Vec<usize> {
        let mut l: Vec<usize> = (0..self.world.players.len()).filter(|&p| { let pl = &self.world.players[p]; pl.team != self.own as i32 && pl.team != -2 && pl.youth == 0 && (pl.team >= 0 || pl.team == -1) && self.profil_passt(p, k, true) }).collect();
        // each strength once: thousands of players, and the page waits for it
        l.sort_by_cached_key(|&p| { let (a, b) = self.anzeige_range(p); -((a + b) * 100.0) as i32 });
        l.truncate(max);
        l
    }
    /// Sends the first free scout with the profile (an assignment of `dauer` days).
    pub fn profil_beauftragen(&mut self, k: &Suchprofil, dauer: u32) -> Result<String, String> {
        let abs = self.abs();
        let s = (0..self.scouts.len()).find(|&s| self.scouts[s].p.as_ref().map_or(true, |p| p.auftrag_bis <= abs)).ok_or_else(|| crate::inhalt::t("sup.kein_scout").to_string())?;
        self.auftrag(s, dauer, k.alter_min, if k.alter_max > 0 { k.alter_max } else { 99 })?;
        self.person(s).profil = Some(k.clone());
        Ok(crate::tf!("sup.ok.beauftragt", self.scouts[s].name.clone(), k.name.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_filtern() {
        let w = crate::world::testwelt(7);
        let c = Career::new(w, 0, "Test");
        let v = c.profil_vorlagen();
        assert!(v.len() >= 3);
        let jung = c.profil_treffer(&v[0], 50);
        assert!(jung.iter().all(|&p| c.world.players[p].age <= 21));
        let alle = c.profil_treffer(&Suchprofil::default(), 100_000).len();
        // several minimums at once, all of them; what we have not scouted never passes, whatever its value
        let q = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0).unwrap();
        let mut c = c;
        c.world.players[q].attrs = vec![60.0; 25];
        let k = Suchprofil { attr: vec![(0, 70), (1, 70), (20, 60)], ..Default::default() };
        for (i, m) in &k.attr { c.world.players[q].attrs[ATTRIBUTE[*i as usize]] = *m as f32; }
        c.world.players[q].know = 1.0;
        assert!(c.profil_passt(q, &k, true));
        c.world.players[q].attrs[ATTRIBUTE[1]] = 69.0;
        assert!(!c.profil_passt(q, &k, true), "one of them missed");
        c.world.players[q].attrs[ATTRIBUTE[1]] = 99.0;
        c.world.players[q].know = 0.0;
        assert!(!c.profil_passt(q, &k, true), "not scouted");
        // the numbers of the season
        let z = Suchprofil { einsaetze: 10, tore: 5, vorlagen: 3, note: 70, ..Default::default() };
        let pl = &mut c.world.players[q];
        (pl.apps, pl.goals, pl.assists, pl.rn, pl.rsum) = (10, 5, 3, 10, 69.6);
        assert!(z.mit_zahlen() && c.profil_passt(q, &z, true));
        c.world.players[q].assists = 2;
        assert!(!c.profil_passt(q, &z, true));
        // the value filter follows the range shown, not the true value
        c.world.players[q].value = 50e6;
        let mitte = c.geld_schluessel(q, 50e6, "wert"); // roh
        assert_ne!(mitte, 50e6);
        for m in 40..60 { assert_eq!(c.profil_passt(q, &Suchprofil { wert_max: m, ..Default::default() }, true), mitte <= m as f64 * 1e6); }
        // an older save
        let alt: Suchprofil = serde_json::from_str(r#"{"name":"x","attr":[[13,75]]}"#).unwrap();
        assert!(!alt.mit_zahlen() && ATTRIBUTE[alt.attr[0].0 as usize] == 8);
        assert_eq!((0..25).filter(|i| ATTRIBUTE.contains(i)).count(), 25);
        assert!(c.profil_treffer(&Suchprofil { pos: vec!["GK".into()], ..Default::default() }, 100_000).len() < alle, "a criterion narrows");
    }
    /// The filters of the transfer market: counted, joined with the simple ones above them, saved under a name.
    #[test]
    fn filter_im_markt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let k = Suchprofil { alter_max: 25, wert_max: 40, pos: vec!["CB".into(), "CF".into()], attr: vec![(0, 70), (1, 70)], tore: 5, ..Default::default() };
        assert_eq!((Suchprofil::default().aktiv(), k.aktiv()), (0, 6));
        let m = k.clone().mit(&["CF", "SS"], 21, 60);
        assert_eq!((m.alter_max, m.wert_max, m.pos.clone()), (21, 40, vec!["CF".to_string()]), "the narrower one counts");
        assert_eq!(k.clone().mit(&POSITIONEN, 0, 0), k, "nothing chosen above changes nothing");
        assert_eq!(c.profil_leer(&k), crate::inhalt::t("ui.sup.noch_keine_spiele"));
        assert_ne!(c.profil_leer(&Suchprofil::default()), crate::inhalt::t("ui.sup.noch_keine_spiele"));
        let n = c.profil_speichern(k.clone()).unwrap();
        assert!(!n.is_empty() && c.suchprofile[0].name == n);
        assert_eq!(c.profil_speichern(Suchprofil { name: n.clone(), tore: 9, ..k.clone() }).unwrap(), n);
        assert_eq!((c.suchprofile.len(), c.suchprofile[0].tore), (1, 9), "the same name replaces");
        let vorlage = c.profil_vorlagen()[0].name.clone();
        assert_ne!(c.profil_speichern(Suchprofil { name: vorlage.clone(), ..k.clone() }).unwrap(), vorlage, "a preset stays");
        while c.suchprofile.len() < PROFILE_MAX { c.profil_speichern(k.clone()).unwrap(); }
        assert!(c.profil_speichern(k).is_err(), "full");
    }
}
