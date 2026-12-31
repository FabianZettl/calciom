//! Squad rules of the leagues (ligaregeln.toml, kader = …): foreigners and non-EU players at the signing, the
//! registration list with its home-trained places and deadlines, for our club (Squad › Registration) and the AI clubs.
use crate::game::*;
use crate::ligaregeln::Kader;

/// Cotonou states as far as the numbers tell: Africa without Algeria, Egypt, Libya, Morocco and Tunisia.
fn akp(n: u16) -> bool { (44..=100).contains(&n) && ![44, 58, 70, 76, 92].contains(&n) }
fn latein(n: u16) -> bool { n == 124 || (144..=155).contains(&n) }
/// The season day of "09-01".
fn tag(x: &str) -> Option<u32> {
    // asked for every club every day: worked out once per date
    thread_local! { static C: std::cell::RefCell<std::collections::HashMap<String, Option<u32>>> = Default::default(); }
    if let Some(t) = C.with(|c| c.borrow().get(x).copied()) { return t; }
    let t = (0..crate::date::SEASON_DAYS).find(|&d| { let (_, m, t) = crate::date::ymd(0, d); format!("{m:02}-{t:02}") == x });
    C.with(|c| c.borrow_mut().insert(x.to_string(), t));
    t
}

impl Career {
    /// The squad rules of the league club `c` plays in; None when switched off or the league has none.
    pub fn kader_regel(&self, c: usize) -> Option<&Kader> {
        if !self.kaderregeln { return None; }
        let l = self.world.clubs[c].league;
        self.world.leagues.get(l)?;
        self.world.regel_liga(l)?.kader.as_ref()
    }
    pub(crate) fn land_nr(&self, c: usize) -> u16 {
        let l = self.world.clubs[c].league;
        match self.world.regel_land(l) { Some(x) if x.pes_land > 0 => x.pes_land as u16, _ => self.world.land_nat(l) }
    }
    fn jahre_im_verein(&self, p: usize) -> u32 { (self.abs() - self.world.players[p].joined.min(self.abs())) / crate::date::SEASON_DAYS }
    /// Home-trained for club `c`: by nationality, a youth of a club of this country, or three years here before 21.
    /// shortcut: the world has no training history; a foreigner trained here before the career counts as foreign.
    pub fn heimisch(&self, c: usize, p: usize) -> bool {
        let pl = &self.world.players[p];
        if pl.nat == 0 { return true; }
        // a nation list of the league counts even with the rules of another tier (England and Wales)
        let nationen = self.world.leagues.get(self.world.clubs[c].league).and_then(|_| self.world.regel_liga(self.world.clubs[c].league)).and_then(|g| g.kader.as_ref()).map(|k| k.eigen_nationen.clone()).unwrap_or_default();
        let heim = self.land_nr(c);
        if pl.nat == heim || nationen.contains(&pl.nat) { return true; }
        if let Some(a) = self.world.eigen.get(&pl.id).and_then(|id| self.world.clubs.iter().position(|x| x.id == *id)) { if self.land_nr(a) == heim { return true; } }
        let j = self.jahre_im_verein(p);
        j >= 3 && (pl.age as u32).saturating_sub(j) <= 18
    }
    fn nicht_eu(&self, r: &Kader, p: usize) -> bool {
        let n = self.world.players[p].nat;
        n > 0 && (!crate::nationen::europaeisch(n) || r.nicht_eu_auch.contains(&n)) && !(r.akp && akp(n))
            && !(r.einbuergerung > 0 && latein(n) && self.world.players[p].team >= 0 && self.jahre_im_verein(p) >= r.einbuergerung)
    }
    /// Squad rule check for a signing of `p` by club `c`: None when it is allowed, else the reason.
    pub fn kaderregel_verstoss(&self, c: usize, p: usize) -> Option<String> {
        let n = self.world.players[p].nat;
        if n == 0 { return None; }
        if let Some(g) = self.erlaubnis_verstoss(c, p) { return Some(g); }
        let r = self.kader_regel(c)?;
        if r.nicht_eu_max.is_none() && r.nicht_eu_neu.is_none() && r.auslaender_max.is_none() { return None; }
        let land = || crate::nationen::anzeige(&self.world.leagues[self.world.clubs[c].league].land);
        let kader: Vec<usize> = self.world.clubs[c].squad.iter().copied().filter(|&x| x != p && self.world.players[x].youth == 0).collect();
        if r.nicht_eu_max.is_some() || r.nicht_eu_neu.is_some() {
            // a newcomer has no years at this club yet: the naturalised of the squad do not count
            let neu = { let mut k = r.clone(); k.einbuergerung = 0; self.nicht_eu(&k, p) };
            let drin: Vec<usize> = if neu { kader.iter().copied().filter(|&x| self.nicht_eu(r, x)).collect() } else { vec![] };
            if let Some(max) = r.nicht_eu_max { if neu && drin.len() >= max { return Some(crate::tf!("ui.kaderregel.nicht_eu", max, land())); } }
            if let Some(max) = r.nicht_eu_neu {
                let l_land = |t: i32| if t < 0 { String::new() } else { crate::transferki::land(&self.world, self.world.clubs[t as usize].league) };
                let hier = l_land(c as i32);
                let ab = abs_day(self.world.season, 0);
                let vom_ausland = |x: usize| self.world.wechsel.iter().rev().find(|w| w.p == x && w.nach == c as i32).is_none_or(|w| l_land(w.von) != hier);
                let geholt = drin.iter().filter(|&&x| self.world.players[x].joined > 0 && self.world.players[x].joined >= ab && vom_ausland(x)).count();
                // a squad without any other non-EU player may take one more
                let max = max + (drin.len() == geholt) as usize;
                if neu && l_land(self.world.players[p].team) != hier && geholt >= max { return Some(crate::tf!("ui.kaderregel.nicht_eu_neu", max, land())); }
            }
        }
        if let Some(max) = r.auslaender_max {
            let heim = self.land_nr(c);
            if n != heim {
                let fremd: Vec<usize> = kader.into_iter().filter(|&x| { let m = self.world.players[x].nat; m > 0 && m != heim }).collect();
                if fremd.len() >= max { return Some(crate::tf!("ui.kaderregel.auslaender", max, land())); }
                let alt = |x: usize| self.world.players[x].age >= r.aeltere_ab;
                if let Some(m) = r.auslaender_aeltere { if alt(p) && fremd.iter().filter(|&&x| alt(x)).count() >= m { return Some(crate::tf!("ui.kaderregel.auslaender_aeltere", m, r.aeltere_ab, land())); } }
            }
        }
        None
    }
    /// Takes a place on the league list (older than the free age).
    pub fn braucht_platz(&self, c: usize, p: usize) -> bool { self.kader_regel(c).is_some_and(|r| r.liste.is_some() && self.world.players[p].age > r.frei_bis) }
    /// No place on the list of club `c` for `p` (AI clubs do not buy whom they could not register).
    pub fn liste_voll(&self, c: usize, p: usize) -> bool {
        if !self.braucht_platz(c, p) { return false; }
        let mut drin: Vec<usize> = self.senioren(c).into_iter().filter(|&x| x != p && self.braucht_platz(c, x)).collect();
        drin.push(p);
        !self.passt(c, &drin, p)
    }
    /// Why club `c` could not register `p`: the league's squad rules or a full list. Asked before every bid and at the table.
    pub fn kein_platz(&self, c: usize, p: usize) -> Option<String> {
        self.kaderregel_verstoss(c, p).or_else(|| self.liste_voll(c, p).then(|| crate::inhalt::t("ui.tauschspieler.liste_voll").to_string()))
    }
    fn senioren(&self, c: usize) -> Vec<usize> { self.world.clubs[c].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0).collect() }
    /// Does the list still fit with `neu` on it (`drin` holds him too)?
    fn passt(&self, c: usize, drin: &[usize], neu: usize) -> bool {
        let Some(r) = self.kader_regel(c) else { return true };
        drin.len() <= r.liste.unwrap_or(usize::MAX)
            && (self.heimisch(c, neu) || r.fremde_max.is_none_or(|m| drin.iter().filter(|&&p| !self.heimisch(c, p)).count() <= m))
    }
    /// Who of club `c` stays off the league list: those in `aus` and whom the rules leave no place, the weakest first;
    /// two keepers always find one. With the list closed (`zu`) newcomers only get what is left.
    fn liga_liste(&self, c: usize, aus: &dyn Fn(usize) -> bool, zu: bool) -> Vec<usize> {
        if self.kader_regel(c).and_then(|r| r.liste).is_none() { return vec![]; }
        let (mut kader, mut raus): (Vec<usize>, Vec<usize>) = self.senioren(c).into_iter().filter(|&p| self.braucht_platz(c, p)).partition(|&p| !aus(p));
        kader.sort_by(|a, b| self.world.players[*b].ovr.total_cmp(&self.world.players[*a].ovr));
        let schluss = self.letzter_meldeschluss(c);
        let mut tw = 0;
        let mut folge: Vec<(bool, bool, usize)> = kader.into_iter().map(|p| { let pl = &self.world.players[p]; let k = pl.pos == "GK" && tw < 2; tw += k as u8; (!k, zu && pl.joined > schluss, p) }).collect(); // roh
        folge.sort_by_key(|x| (x.0, x.1));
        let mut drin = vec![];
        for (_, _, p) in folge { drin.push(p); if !self.passt(c, &drin, p) { drin.pop(); raus.push(p); } }
        raus
    }
    /// The registration deadlines of club `c` as season days: (summer, winter).
    fn meldeschluss(&self, c: usize) -> (u32, u32) {
        let l = self.world.clubs[c].league;
        let m = self.world.leagues.get(l).and_then(|_| self.world.regel_liga(l)).and_then(|g| g.meldeschluss.as_ref()).or(self.world.ligaregeln.standard.meldeschluss.as_ref());
        let d = |k: usize, sonst: u32| m.and_then(|m| tag(&m[k])).unwrap_or(sonst);
        (d(0, crate::world::WINDOWS[0].1), d(1, crate::world::WINDOWS[1].1))
    }
    fn letzter_meldeschluss(&self, c: usize) -> u32 {
        let (s, w) = self.meldeschluss(c);
        abs_day(self.world.season, if self.world.day > w { w } else { s })
    }
    /// The season day the open league list closes, None when it is closed.
    pub fn liga_meldung_offen(&self, c: usize) -> Option<u32> {
        let (s, w) = self.meldeschluss(c);
        let d = self.world.day;
        if d <= s { Some(s) } else if d >= crate::world::WINDOWS[1].0 && d <= w { Some(w) } else { None }
    }
    /// May this own player not play in the next own match? Off the league list in the league, not registered in Europe
    /// (Kai 20.12.: both still sat on the bench).
    pub fn liga_gesperrt(&self, p: usize) -> bool { self.gesperrt_in(self.next_termin(), p) }
    /// All of the squad who may not play in the next own match.
    pub(crate) fn liga_gesperrte(&self) -> Vec<usize> { let t = self.next_termin(); self.squad().into_iter().filter(|&p| self.gesperrt_in(t, p)).collect() }
    fn gesperrt_in(&self, termin: Option<(Wo, usize)>, p: usize) -> bool {
        match termin {
            Some((Wo::Liga(_), _)) => self.liga_nicht.contains(&p),
            Some((Wo::Pokal(ci), _)) if (1..=3).contains(&self.world.cups[ci].kind) => !self.liste_b(p)
                && self.meldungen.iter().find(|m| m.key == self.world.cups[ci].key && m.season == self.world.season).is_some_and(|m| !m.liste_a.contains(&p) && !m.extra.contains(&p)),
            _ => false,
        }
    }
    /// Registers an own player for the league or takes him off.
    pub fn liga_melden(&mut self, p: usize) -> Result<String, String> {
        if self.liga_meldung_offen(self.own).is_none() { return Err(crate::inhalt::t("ui.meldung.liga_zu").into()); }
        let n = self.world.players[p].name.clone();
        if self.liga_nicht.contains(&p) {
            let mut drin: Vec<usize> = self.senioren(self.own).into_iter().filter(|x| self.braucht_platz(self.own, *x) && !self.liga_nicht.contains(x)).collect();
            drin.push(p);
            if !self.passt(self.own, &drin, p) {
                let max = self.kader_regel(self.own).and_then(|r| r.liste).unwrap_or(0);
                return Err(if drin.len() > max { crate::tf!("ui.meldung.liga_voll", max) } else { crate::inhalt::t("ui.meldung.fremd_voll").into() });
            }
            self.liga_nicht.remove(&p);
            return Ok(crate::tf!("ui.meldung.gemeldet", n));
        }
        self.liga_nicht.insert(p);
        Ok(crate::tf!("ui.meldung.abgemeldet", n))
    }
    /// Every morning: our list (the assistant says who lost his place, a reminder before the deadline); the AI clubs'
    /// lists weekly and on the last day. A new summer starts every list afresh.
    pub fn kaderlisten_tag(&mut self) {
        let day = self.world.day;
        if day == 0 { self.liga_nicht.clear(); }
        for c in 0..self.world.clubs.len() {
            if c == self.own { continue; }
            let offen = self.liga_meldung_offen(c);
            if day % 7 != 0 && offen != Some(day) { continue; }
            let alt = &self.world.nicht_gemeldet;
            let raus = self.liga_liste(c, &|p| offen.is_none() && alt.get(&p) == Some(&c), offen.is_none());
            self.world.nicht_gemeldet.retain(|_, v| *v != c);
            for p in raus { self.world.nicht_gemeldet.insert(p, c); }
        }
        if self.fired { self.liga_nicht.clear(); return; }
        let offen = self.liga_meldung_offen(self.own);
        let raus = self.liga_liste(self.own, &|p| self.liga_nicht.contains(&p), offen.is_none());
        let neu: Vec<String> = raus.iter().filter(|p| !self.liga_nicht.contains(p)).map(|&p| self.world.players[p].name.clone()).collect();
        self.liga_nicht = raus.into_iter().collect();
        let liga = self.world.leagues[self.league()].anzeige();
        let co = self.co_name.clone();
        if !neu.is_empty() { self.msg(1, &co, &crate::tf!("ui.meldung.liga_raus_titel", liga.clone()), &crate::tf!("ui.meldung.liga_raus", neu.join(", "), liga.clone()), Action::None); self.meldung_karte_setzen(); }
        if !self.liga_nicht.is_empty() && offen.is_some_and(|x| x == day + 3) {
            self.msg(1, &co, &crate::tf!("ui.meldung.erinnerung_titel", liga.clone()), &crate::tf!("ui.meldung.liga_erinnerung", liga, crate::date::long(self.world.season, day + 3), self.liga_nicht.len()), Action::None);
            self.meldung_karte_setzen();
        }
    }
    /// The switch in the settings: off frees everybody, on lists them at once.
    pub fn kaderregeln_setzen(&mut self, an: bool) {
        self.kaderregeln = an;
        self.liga_nicht.clear();
        self.world.nicht_gemeldet.clear();
        if !an { return; }
        for c in (0..self.world.clubs.len()).filter(|&c| c != self.own) {
            for p in self.liga_liste(c, &|_| false, false) { self.world.nicht_gemeldet.insert(p, c); }
        }
        self.liga_nicht = self.liga_liste(self.own, &|_| false, false).into_iter().collect();
    }
    /// The own list for the page: registered, free of a place, not registered (by shirt number).
    pub fn liga_gruppen(&self) -> [Vec<usize>; 3] {
        let mut g: [Vec<usize>; 3] = Default::default();
        for p in self.senioren(self.own) { g[if self.liga_nicht.contains(&p) { 2 } else if self.braucht_platz(self.own, p) || self.kader_regel(self.own).is_none_or(|r| r.liste.is_none()) { 0 } else { 1 }].push(p); }
        for l in &mut g { l.sort_by_key(|&p| (self.world.players[p].no == 0, self.world.players[p].no)); }
        g
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    /// A club whose league gets the rule `regel` (the file's other rules stay).
    fn karriere(regel: &str) -> Career {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let k: super::Kader = toml::from_str(regel).unwrap();
        let l = c.league();
        let schluessel = c.world.leagues[l].key.clone();
        let mut d = (*c.world.ligaregeln).clone();
        for land in &mut d.land { for g in &mut land.liga { g.kader = None; g.meldeschluss = None; } }
        d.land.insert(0, crate::ligaregeln::Land { name: "X".into(), pes_land: 999, liga: vec![crate::ligaregeln::Liga { stufe: 1, schluessel: Some(schluessel), kader: Some(k), ..Default::default() }], ..Default::default() });
        c.world.ligaregeln = std::sync::Arc::new(d);
        c.world.leagues[l].land_nr = 999;
        c
    }
    fn alle(c: &mut Career, v: usize, nat: u16, age: u8) { for p in c.world.clubs[v].squad.clone() { c.world.players[p].nat = nat; c.world.players[p].age = age; } }

    /// The list: size, home-trained places, two keepers, the young free; own and AI club, league and cup, on and off.
    #[test]
    fn liste_und_fristen() {
        let mut c = karriere("liste = 20\nfrei_bis = 21\nfremde_max = 15");
        let ki = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.clubs[k].league == c.league()).unwrap();
        let own = c.own;
        for v in [own, ki] { alle(&mut c, v, 146, 27); }
        c.kaderregeln_setzen(true);
        let n = c.squad().len();
        assert_eq!(n - c.liga_nicht.len(), 15, "only foreigners: 15 places");
        assert!(c.squad().iter().filter(|&&p| c.world.players[p].pos == "GK" && !c.liga_nicht.contains(&p)).count() >= 2);
        let elf = |c: &Career| { let (a, b) = c.world.lineup(ki, 0, &[]); a.iter().map(|x| x.1).chain(b).collect::<Vec<_>>() };
        assert!(elf(&c).iter().all(|p| !c.world.nicht_gemeldet.contains_key(p)), "the AI club plays without them");
        assert!(c.world.nicht_gemeldet.values().filter(|&&v| v == ki).count() > 0);
        // home-trained players use the five other places, the young need none
        let q = *c.liga_nicht.iter().next().unwrap();
        c.world.day = 10;
        assert!(c.liga_melden(q).is_err());
        c.world.players[q].nat = 999;
        assert!(c.liga_melden(q).is_ok() && !c.liga_nicht.contains(&q));
        alle(&mut c, own, 146, 20);
        c.kaderregeln_setzen(true);
        assert!(c.liga_nicht.is_empty(), "up to 21 free");
        // deadlines: 1 September and 2 February
        alle(&mut c, own, 146, 27);
        c.kaderregeln_setzen(true);
        let drin = c.liga_gruppen()[0][0];
        c.world.day = 62; assert!(c.liga_melden(drin).is_ok(), "1 September");
        c.world.day = 63; assert!(c.liga_melden(drin).is_err(), "closed");
        c.kaderlisten_tag();
        assert!(c.liga_nicht.contains(&drin), "who is off stays off while the list is closed");
        c.world.day = 216; assert!(c.liga_melden(drin).is_ok(), "2 February");
        c.world.day = 217; assert!(c.liga_melden(drin).is_err());
        c.kaderregeln_setzen(false);
        assert!(c.liga_nicht.is_empty() && c.world.nicht_gemeldet.is_empty() && c.kader_regel(c.own).is_none());
    }
    /// An unregistered regular leaves the eleven of a league match; the bench has none either.
    #[test]
    fn nicht_gemeldet_spielt_nicht() {
        let mut c = karriere("liste = 20\nfrei_bis = 15");
        while !matches!(c.today_match(), Some((Wo::Liga(_), _))) { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        let p = c.current_xi()[10].1;
        c.xi = c.current_xi().iter().map(|x| x.1).collect();
        c.liga_nicht.insert(p);
        let wo = c.today_match().unwrap().0;
        c.meldung_pruefen(wo);
        assert!(!c.xi.contains(&p) && !c.bank_fuer(&c.xi).contains(&p));
    }
    /// User report 30.12.: a keeper off the list was refused on the bench but could start. Put into the eleven by hand
    /// he does not play and the page says why; before the match only his place changes, registered again he is back.
    #[test]
    fn nicht_gemeldet_nicht_in_die_startelf() {
        let mut c = karriere("liste = 20\nfrei_bis = 15");
        while !matches!(c.today_match(), Some((Wo::Liga(_), _))) { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        let ids = |c: &Career| c.current_xi().iter().map(|x| x.1).collect::<Vec<_>>();
        c.co_lineup = false;
        c.xi = ids(&c);
        let gk = c.squad().into_iter().find(|p| c.world.players[*p].pos == "GK" && !c.xi.contains(p) && c.world.verfuegbar(*p)).unwrap(); // roh
        let id = c.world.players[gk].id;
        c.xi[0] = gk;
        assert!(c.fehlgrund(id).is_none() && ids(&c)[0] == gk);
        c.liga_nicht.insert(gk);
        assert_eq!(c.fehlgrund(id), Some(crate::inhalt::t("ui.vorl.gemeldet")));
        let elf = ids(&c);
        assert!(elf.len() == 11 && !elf.contains(&gk) && elf[1..] == c.xi[1..], "only his place is filled anew");
        assert!(!c.bank_fuer(&elf).contains(&gk));
        c.liga_nicht.remove(&gk);
        assert_eq!(ids(&c)[0], gk, "registered again he keeps his place");
        c.liga_nicht.insert(gk);
        let vorher = c.xi.clone();
        c.meldung_pruefen(c.today_match().unwrap().0);
        assert!(!c.xi.contains(&gk) && c.xi[1..] == vorher[1..], "the rest of the coach's eleven stays");
    }
    /// Kai 20.12.: in the simulated match only the bench comes on, never a reserve or a player off the list.
    #[test]
    fn nur_die_bank_kommt_rein() {
        let mut c = karriere("liste = 20\nfrei_bis = 15");
        while !matches!(c.today_match(), Some((Wo::Liga(_), _))) { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        c.co_lineup = false;
        c.xi = c.current_xi().iter().map(|x| x.1).collect();
        // the best player outside the eleven goes off the list: no bench for him
        let mut frei: Vec<usize> = c.squad().into_iter().filter(|p| !c.xi.contains(p) && c.world.verfuegbar(*p)).collect();
        frei.sort_by(|a, b| c.world.players[*b].ovr.total_cmp(&c.world.players[*a].ovr));
        c.liga_nicht.insert(frei[0]);
        let bank = c.bank_fuer(&c.xi);
        assert!(!bank.contains(&frei[0]));
        for _ in 0..20 {
            let r = c.prepare_match(None);
            let side = if r.h == c.own { 0 } else { 1 };
            for e in r.events.iter().filter(|e| e.kind == 5 && e.side == side) { assert!(bank.contains(&e.pid2.unwrap()), "{} came on from outside the bench", c.world.players[e.pid2.unwrap()].name); }
        }
    }
    /// Signings: foreigners with the age part, non-EU with Cotonou and Britons; an AI club with a full list buys nobody.
    #[test]
    fn verpflichtungen() {
        let mut c = karriere("auslaender_max = 4\nauslaender_aeltere = 2\naeltere_ab = 24");
        let (own, l) = (c.own, c.league());
        alle(&mut c, own, 999, 27);
        let p = (0..c.world.players.len()).find(|&p| { let t = c.world.players[p].team; t >= 0 && crate::transferki::land(&c.world, c.world.clubs[t as usize].league) != crate::transferki::land(&c.world, l) }).unwrap();
        (c.world.players[p].nat, c.world.players[p].age) = (146, 27);
        let sq = c.squad();
        assert!(c.kaderregel_verstoss(own, p).is_none());
        for &x in &sq[..2] { c.world.players[x].nat = 146; }
        assert!(c.kaderregel_verstoss(own, p).is_some(), "two older ones");
        c.world.players[p].age = 20;
        assert!(c.kaderregel_verstoss(own, p).is_none());
        for &x in &sq[2..4] { c.world.players[x].nat = 146; }
        assert!(c.kaderregel_verstoss(own, p).is_some(), "four in all");
        let mut c = karriere("nicht_eu_max = 1\nakp = true\nnicht_eu_auch = [204]");
        alle(&mut c, own, 236, 27);
        c.world.players[p].nat = 146;
        assert!(c.kaderregel_verstoss(own, p).is_none());
        c.world.players[sq[0]].nat = 144;
        for (n, frei) in [(146, false), (204, false), (83, true), (44, false), (210, true)] { c.world.players[p].nat = n; assert_eq!(c.kaderregel_verstoss(own, p).is_none(), frei, "nation {n}"); }
        let mut c = karriere("nicht_eu_neu = 2");
        alle(&mut c, own, 236, 27);
        c.world.day = 20;
        c.world.players[p].nat = 146;
        c.world.players[sq[3]].nat = 144; // one who was here before: two newcomers
        for &x in &sq[..2] { assert!(c.kaderregel_verstoss(own, p).is_none()); c.world.players[x].nat = 144; c.world.players[x].joined = c.abs(); }
        assert!(c.kaderregel_verstoss(own, p).is_some());
        let mut c = karriere("liste = 10\nfrei_bis = 21");
        c.world.players[p].age = 27;
        let ki = (0..c.world.clubs.len()).find(|&k| k != own && c.world.clubs[k].league == l).unwrap();
        assert!(c.liste_voll(ki, p));
        c.world.players[p].age = 20;
        assert!(!c.liste_voll(ki, p));
    }
    /// Tottenham bid for one of ours while the note beside it said that they had no place for him.
    #[test]
    fn kein_angebot_ohne_kaderplatz() {
        let mut c = karriere("liste = 10\nfrei_bis = 15");
        let l = c.league();
        // everybody with money, so that the clubs of the full league are among the bidders
        for k in 0..c.world.clubs.len() { c.world.clubs[k].balance = 1e9; c.world.clubs[k].level = 70.0; }
        for p in c.squad() { c.world.players[p].listed = true; c.world.players[p].ovr = 70.0; }
        let (mut gebote, mut leihen) = (0, 0);
        for k in 0..24 {
            c.angebote_woche();
            // the whole AI market runs in every hour of deadline day: slow
            if k % 4 == 0 { c.deadline_stunde(); }
            for m in std::mem::take(&mut c.inbox) {
                match m.action {
                    Action::TransferOffer { pid, club, .. } => { gebote += 1; assert_ne!(c.world.clubs[club].league, l, "{} has no place", c.world.clubs[club].name); assert!(!c.liste_voll(club, pid)); }
                    Action::Wahl { art, bezug, .. } if art.starts_with("dl:leihe") => { leihen += 1; assert!(!c.liste_voll(m.vereine[0], bezug[0]), "loan"); }
                    _ => {}
                }
            }
            c.dl_stunde = 0;
            c.world.day += 7;
        }
        eprintln!("{gebote} bids, {leihen} loan requests");
        assert!(gebote > 5);
    }
    /// The file: the rules checked at a source are there, and no limit nobody could source.
    #[test]
    fn werte_der_datei() {
        let d = crate::ligaregeln::eingebaut();
        let k = |land: &str, st: u8| d.land.iter().find(|l| l.name == land).and_then(|l| l.liga.iter().find(|g| g.stufe == st)).and_then(|g| g.kader.clone());
        let e = k("England", 1).unwrap();
        assert_eq!((e.liste, e.frei_bis, e.fremde_max, e.sicher), (Some(25), 21, Some(17), true));
        assert_eq!(k("Türkei", 1).unwrap().auslaender_max, Some(14));
        assert_eq!(k("Spanien", 1).unwrap().nicht_eu_max, Some(3));
        assert!(k("Portugal", 1).is_none());
        assert!(!k("Saudi-Arabien", 1).unwrap().sicher, "not confirmed for this season");
        assert_eq!((super::tag("09-01"), super::tag("02-02")), (Some(62), Some(216)));
        assert_eq!(d.uefa.liste_fremde, Some(17));
    }
    /// Measuring in a real world (read only): CALCIOM_WELT=<pesdb folder>, 60 days from July with the rules on and off.
    #[test]
    #[ignore]
    fn echte_welt() {
        let Ok(d) = std::env::var("CALCIOM_WELT") else { return };
        for an in [true, false] {
            let w = crate::world::World::from_pesdb(std::path::Path::new(&d), 7).unwrap();
            let own = w.clubs.iter().position(|c| c.name.contains("Everton")).unwrap_or(0);
            let mut c = Career::new(w, own, "Test");
            c.kaderregeln_setzen(an);
            let t = std::time::Instant::now();
            for l in 0..c.world.leagues.len() {
                let vereine = c.world.leagues[l].teams.clone();
                let Some(r) = c.kader_regel(vereine[0]).cloned() else { continue };
                let aus: Vec<String> = vereine.iter().filter_map(|&v| { let n = c.world.nicht_gemeldet.values().filter(|&&x| x == v).count() + if v == own { c.liga_nicht.len() } else { 0 }; (n > 0).then(|| { let mut x: Vec<(f32, String)> = c.world.nicht_gemeldet.iter().filter(|y| *y.1 == v).map(|y| (c.world.players[*y.0].ovr, c.world.players[*y.0].name.clone())).collect(); x.sort_by(|a, b| b.0.total_cmp(&a.0)); format!("{} {n} ({:?})", c.world.clubs[v].name, x.first()) }) }).collect();
                let zu: usize = vereine.iter().filter(|&&v| c.world.clubs[v].squad.iter().filter(|&&p| c.nicht_eu(&r, p)).count() >= r.nicht_eu_max.unwrap_or(999)).count();
                eprintln!("{}: liste {:?}, unregistered: {} clubs {aus:?}; non-EU full at {zu} of {}", c.world.leagues[l].name, r.liste, aus.len(), vereine.len());
            }
            for _ in 0..60 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.press = None; c.fired = false; c.end_day().unwrap(); }
            let m = c.world.wechsel.len();
            let je = |land: &str| c.world.wechsel.iter().filter(|w| w.nach >= 0 && w.art < 2 && crate::transferki::land(&c.world, c.world.clubs[w.nach as usize].league) == land).count();
            eprintln!("rules {an}: {m} moves, England {}, Italien {}, Spanien {}, Frankreich {}, Deutschland {}; {:?}", je("England"), je("Italien"), je("Spanien"), je("Frankreich"), je("Deutschland"), t.elapsed());
        }
    }
}
