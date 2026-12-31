//! Squad registration for the European competitions (Fabian 24.11.): list A of at most 25 players, list B free for
//! own players up to 21 (second team and youth too); whoever is not registered cannot play there. The list is set
//! before the first match (the assistant registers the best if nobody does) and in the winter window up to three
//! players may change. Numbers in assets/regeln/uefa.toml [meldung].
use crate::game::*;
use serde::{Deserialize, Serialize};

fn f(k: &str) -> f32 { crate::regeln::f("uefa", &format!("meldung.{k}")) }

/// A registration: the competition's key, the season, list A, and how many players were changed in winter.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Meldung { pub key: String, pub season: u32, pub liste_a: Vec<usize>, pub nachgemeldet: u8, #[serde(default)] pub extra: Vec<usize>, #[serde(default)] pub erinnert: u8 }

impl Career {
    /// The European competitions we play this season (cup indices).
    pub fn europa_wettbewerbe(&self) -> Vec<usize> { (0..self.world.cups.len()).filter(|&k| (1..=3).contains(&self.world.cups[k].kind) && self.world.europa_dabei(k, self.own)).collect() }
    /// List B: own players up to the age limit, from the first team, the second team or the academy; free to play.
    pub fn liste_b(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.age as f32 <= f("liste_b_alter") && pl.team == self.own as i32 && pl.youth == 0
    }
    /// Players who can be added with "+" (Fabian 25.11.): the second team and the academy, not registered yet.
    pub fn meldung_kandidaten(&mut self, ci: usize) -> Vec<usize> {
        let extra = self.meldung(ci).extra.clone();
        let own = self.own as i32;
        let z = self.zweite_mannschaft().map(|z| z as i32);
        (0..self.world.players.len()).filter(|&p| { let pl = &self.world.players[p]; (Some(pl.team) == z || (pl.team == own && pl.youth > 0)) && !extra.contains(&p) }).collect()
    }
    /// A free shirt number for a player joining the registered squad: his own if nobody of the first team or the
    /// registered players wears it, else the first free one of the usual numbers for his part (taktik.rs rules).
    fn freie_nummer(&mut self, ci: usize, p: usize) -> u8 {
        let mut belegt: Vec<u8> = self.squad().iter().filter(|&&q| q != p).map(|&q| self.world.players[q].no).collect();
        let extra = self.meldung(ci).extra.clone();
        belegt.extend(extra.iter().filter(|&&q| q != p).map(|&q| self.world.players[q].no));
        let pl = &self.world.players[p];
        if pl.no > 0 && !belegt.contains(&pl.no) { return pl.no; }
        crate::taktik::uebliche_nummern(&pl.pos).iter().copied().chain(1..=99).find(|n| !belegt.contains(n)).unwrap_or(99)
    }
    /// "+": registers a player of the second team or the academy (list B up to 21, else he counts for list A) and gives
    /// him a shirt number nobody else wears; again: takes him off.
    pub fn extra_melden(&mut self, ci: usize, p: usize) -> Result<String, String> {
        let (key, season) = (self.world.cups[ci].key.clone(), self.world.season);
        let winter = self.meldung_offen(ci)?;
        let _ = self.meldung(ci);
        let n = self.world.players[p].name.clone();
        let jung = self.world.players[p].age as f32 <= f("liste_b_alter");
        let max = f("liste_a") as usize;
        let m = self.meldungen.iter().find(|m| m.key == key && m.season == season).unwrap();
        if let Some(i) = m.extra.iter().position(|&x| x == p) { self.meldungen.iter_mut().find(|m| m.key == key && m.season == season).unwrap().extra.remove(i); return Ok(crate::tf!("ui.meldung.abgemeldet", n)); }
        let a_belegt = m.liste_a.len() + m.extra.iter().filter(|&&q| self.world.players[q].age as f32 > f("liste_b_alter")).count();
        if !jung && a_belegt >= max { return Err(crate::tf!("ui.meldung.voll", max)); }
        let mut belegt = m.liste_a.clone();
        belegt.extend(m.extra.iter().filter(|&&q| self.world.players[q].age as f32 > f("liste_b_alter")));
        if !jung && self.fremd_voll(&belegt, p) { return Err(crate::inhalt::t("ui.meldung.fremd_voll").into()); }
        let nr = self.freie_nummer(ci, p);
        self.world.players[p].no = nr;
        let m = self.meldungen.iter_mut().find(|m| m.key == key && m.season == season).unwrap();
        m.extra.push(p);
        if winter { m.nachgemeldet += 1; }
        Ok(crate::tf!("ui.meldung.extra_gemeldet", n, nr))
    }
    /// The registration for competition `ci` this season, made by the assistant with the 25 best when there is none.
    pub fn meldung(&mut self, ci: usize) -> &Meldung {
        let (key, season) = (self.world.cups[ci].key.clone(), self.world.season);
        if !self.meldungen.iter().any(|m| m.key == key && m.season == season) {
            let mut kader: Vec<usize> = self.squad().into_iter().filter(|&p| !self.liste_b(p)).collect();
            kader.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
            let mut liste: Vec<usize> = vec![];
            for p in kader { if liste.len() < f("liste_a") as usize && !self.fremd_voll(&liste, p) { liste.push(p); } }
            self.meldungen.push(Meldung { key: key.clone(), season, liste_a: liste, nachgemeldet: 0, ..Default::default() });
        }
        self.meldungen.retain(|m| m.season + 1 >= season);
        // whoever has moved on is off the list and his place is free (Fabian 29.12.)
        let (own, spieler) = (self.own as i32, &self.world.players);
        for m in self.meldungen.iter_mut().filter(|m| m.season == season) { m.liste_a.retain(|&p| spieler[p].team == own); m.extra.retain(|&p| spieler[p].team == own); }
        self.meldungen.iter().find(|m| m.key == key && m.season == season).unwrap()
    }
    /// Places of list A the training rule leaves for `neu` (ligaregeln.toml [uefa] liste_fremde).
    fn fremd_voll(&self, liste: &[usize], neu: usize) -> bool {
        let Some(max) = self.kaderregeln.then_some(self.world.ligaregeln.uefa.liste_fremde).flatten() else { return false };
        !self.heimisch(self.own, neu) && liste.iter().filter(|&&p| !self.heimisch(self.own, p)).count() >= max
    }
    pub fn gemeldet(&mut self, ci: usize, p: usize) -> bool { self.liste_b(p) || self.meldung(ci).liste_a.contains(&p) || self.meldung(ci).extra.contains(&p) }
    /// The players of the own club who may not play in today's European match (FL27 squad and simulation).
    pub fn nicht_gemeldet_heute(&mut self) -> Vec<usize> {
        if let Some((Wo::Liga(_), _)) = self.today_match() { return self.squad().into_iter().filter(|&p| self.liga_gesperrt(p)).collect(); }
        let Some((Wo::Pokal(ci), _)) = self.today_match() else { return vec![] };
        if !(1..=3).contains(&self.world.cups[ci].kind) { return vec![]; }
        self.squad().into_iter().filter(|&p| !self.gemeldet(ci, p)).collect()
    }
    /// A reminder in the inbox (Fabian 25.11.): a week before the first match of a competition, and when the winter
    /// window opens.
    pub fn meldung_erinnern(&mut self) {
        let day = self.world.day;
        for ci in self.europa_wettbewerbe() {
            let erster = self.world.cups[ci].fx.iter().filter(|x| x.f.h == self.own || x.f.a == self.own).map(|x| x.f.day).min().unwrap_or(u32::MAX);
            let winter = crate::world::WINDOWS[1].0;
            let stufe = if day >= winter && day <= winter + 1 { 2 } else if erster != u32::MAX && day + 7 >= erster && day < erster { 1 } else { 0 };
            if stufe == 0 || self.meldung(ci).erinnert >= stufe { continue; }
            let (key, season) = (self.world.cups[ci].key.clone(), self.world.season);
            if let Some(m) = self.meldungen.iter_mut().find(|m| m.key == key && m.season == season) { m.erinnert = stufe; }
            let wb = self.world.cups[ci].name.clone();
            let co = self.co_name.clone();
            let (titel, text) = if stufe == 1 { (crate::tf!("ui.meldung.erinnerung_titel", wb.clone()), crate::tf!("ui.meldung.erinnerung", wb, crate::date::long(season, erster))) } else { (crate::tf!("ui.meldung.winter_titel", wb.clone()), crate::tf!("ui.meldung.winter", wb, f("nachmeldungen") as u8)) };
            self.msg(1, &co, &titel, &text, Action::None);
            self.meldung_karte_setzen();
        }
    }
    /// The newest message is about the squad registration: the inbox shows a button straight to the page.
    pub fn meldung_karte_setzen(&mut self) {
        if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("kadermeldung").into(); }
    }
    /// Whether the list may change now: before the competition's first match, or in the winter window (at most three).
    pub fn meldung_offen(&mut self, ci: usize) -> Result<bool, String> {
        let erster = self.world.cups[ci].fx.iter().filter(|x| x.f.h == self.own || x.f.a == self.own).map(|x| x.f.day).min().unwrap_or(u32::MAX);
        let winter = crate::world::WINDOWS[1];
        if self.world.day < erster { return Ok(false); }
        if self.world.day >= winter.0 && self.world.day <= winter.1 {
            let n = self.meldung(ci).nachgemeldet;
            if (n as f32) < f("nachmeldungen") { return Ok(true); }
            return Err(crate::inhalt::t("ui.meldung.winter_voll").into());
        }
        Err(crate::inhalt::t("ui.meldung.geschlossen").into())
    }
    /// Register or take off a player (list A); a winter change counts once.
    pub fn melden(&mut self, ci: usize, p: usize) -> Result<String, String> {
        if self.liste_b(p) { return Err(crate::inhalt::t("ui.meldung.liste_b_frei").into()); }
        let winter = self.meldung_offen(ci)?;
        let max = f("liste_a") as usize;
        let (key, season) = (self.world.cups[ci].key.clone(), self.world.season);
        let _ = self.meldung(ci);
        let belegt: Vec<usize> = { let m = self.meldung(ci).clone(); m.liste_a.into_iter().chain(m.extra.into_iter().filter(|&q| self.world.players[q].age as f32 > f("liste_b_alter"))).collect() };
        let fremd = !belegt.contains(&p) && self.fremd_voll(&belegt, p);
        let m = self.meldungen.iter_mut().find(|m| m.key == key && m.season == season).unwrap();
        let n = self.world.players[p].name.clone();
        if let Some(i) = m.liste_a.iter().position(|&x| x == p) { m.liste_a.remove(i); return Ok(crate::tf!("ui.meldung.abgemeldet", n)); }
        if m.liste_a.len() >= max { return Err(crate::tf!("ui.meldung.voll", max)); }
        if fremd { return Err(crate::inhalt::t("ui.meldung.fremd_voll").into()); }
        m.liste_a.push(p);
        if winter { m.nachgemeldet += 1; }
        Ok(crate::tf!("ui.meldung.gemeldet", n))
    }
    /// Before a league or European match: players not registered leave the eleven; the assistant fills the places and says so.
    pub fn meldung_pruefen(&mut self, wo: Wo) {
        let wb = match wo { Wo::Liga(l) => self.world.leagues[l].anzeige(), Wo::Pokal(ci) if (1..=3).contains(&self.world.cups[ci].kind) => self.world.cups[ci].name.clone(), _ => return };
        let (xi, squad) = (self.xi.clone(), self.squad());
        let mut darf = |p: usize| match wo { Wo::Liga(_) => !self.liga_nicht.contains(&p), Wo::Pokal(ci) => self.gemeldet(ci, p) };
        let raus: Vec<usize> = xi.into_iter().filter(|&p| !darf(p)).collect();
        if raus.is_empty() { return; }
        // the unregistered are kept out like a suspension for the choice, then given back their state
        let alle: Vec<usize> = squad.into_iter().filter(|&p| !darf(p)).collect();
        let vorher: Vec<u8> = alle.iter().map(|&p| self.world.players[p].susp).collect();
        for &p in &alle { self.world.players[p].susp = self.world.players[p].susp.max(1); }
        for &p in &raus { self.co_nimmt_raus(p); }
        for (k, &p) in alle.iter().enumerate() { self.world.players[p].susp = vorher[k]; }
        let namen: Vec<String> = raus.iter().map(|&p| self.world.players[p].name.clone()).collect();
        let co = self.co_name.clone();
        self.msg(1, &crate::tf!("ui.pool.von_co", co), &crate::tf!("ui.meldung.nicht_gemeldet_titel", wb.clone()), &crate::tf!("ui.meldung.nicht_gemeldet", namen.join(", "), wb), Action::None);
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    /// Fabian 24.11.: 25 on list A, the young ones free, nobody unregistered plays, changes only at the right time.
    #[test]
    fn kadermeldung() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let ci = 0;
        c.world.cups[ci].kind = 1;
        if !c.world.cups[ci].teams.contains(&c.own) { c.world.cups[ci].teams.push(c.own); }
        let a = c.meldung(ci).liste_a.clone();
        assert!(a.len() <= 25 && a.iter().all(|&p| !c.liste_b(p)));
        // an unregistered regular in the eleven is replaced before the match
        let draussen = c.squad().into_iter().find(|&p| !c.gemeldet(ci, p));
        if let Some(p) = draussen {
            c.xi = vec![p];
            c.meldung_pruefen(Wo::Pokal(ci));
            assert!(!c.xi.contains(&p));
        }
        // before the first match changes are free, the list stays within 25
        c.world.day = 0;
        if let Some(&p) = a.first() { assert!(c.melden(ci, p).is_ok()); assert!(c.melden(ci, p).is_ok()); }
        // Fabian 25.11.: "+" registers a player from outside the first team with a shirt number nobody else wears
        let fremd = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32).unwrap();
        c.world.players[fremd].team = c.own as i32;
        c.world.players[fremd].youth = 17;
        c.world.players[fremd].no = c.world.players[c.squad()[0]].no;
        assert!(c.meldung_kandidaten(ci).contains(&fremd));
        c.extra_melden(ci, fremd).unwrap();
        let nr = c.world.players[fremd].no;
        assert!(c.gemeldet(ci, fremd) && nr > 0 && !c.squad().into_iter().filter(|&q| q != fremd).any(|q| c.world.players[q].no == nr), "unique number");
    }
}
