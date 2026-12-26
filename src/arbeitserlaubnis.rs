//! Work permits in England (feature "arbeitserlaubnis"): a simplified version of the FA's points system (GBE, 2026/27;
//! numbers, source and what is left out: arbeitserlaubnis.toml). Checked with the squad rules before every signing, for
//! our club and the AI clubs; whoever is at a club already stays. The non-EU places of the other countries are squad
//! rules of their leagues (kaderliste.rs).
use crate::date::SEASON_DAYS;
use crate::game::*;
use crate::world::World;

fn w(k: &str) -> &'static serde_json::Value { crate::regeln::wert("arbeitserlaubnis", k) }
fn n(k: &str) -> f32 { crate::regeln::f("arbeitserlaubnis", k) }
fn liste(k: &str) -> Vec<f32> { crate::mensch::arr("arbeitserlaubnis", k).iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect() }
fn zelle(k: &str, zeile: usize, spalte: usize) -> u32 { w(k)[zeile][spalte].as_u64().unwrap_or(0) as u32 }
/// The first row whose lower limit is reached.
fn zeile(k: &str, x: f32) -> Option<usize> { liste(k).iter().position(|&ab| x.round() >= ab) }
/// The first step a place falls into.
fn stufe(k: &str, x: u16) -> Option<usize> { liste(k).iter().position(|&bis| x as f32 <= bis) }

/// What the check needs of the whole world, worked out once a week: the rank of each nation, each player's place among
/// the players of his country and his club, the league matches of each club (played, all) and its European competition.
#[derive(Clone, Default)]
pub struct Stand { nation: std::collections::HashMap<u16, u16>, im_land: Vec<u16>, im_verein: Vec<u16>, spiele: Vec<(u16, u16)>, europa: std::collections::HashMap<usize, (usize, usize)> }

/// The verdict on one player for one club.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Erlaubnis {
    /// National team, league minutes, Europe, last season's place, league.
    pub teile: [u32; 5],
    pub punkte: u32,
    /// A regular of a strong national team, or proven in England: no points needed.
    pub sofort: bool,
    /// Short of points, but young enough for one of the club's places for talents: (free, all).
    pub talent: Option<(usize, usize)>,
}
impl Erlaubnis {
    fn genug(&self) -> bool { self.sofort || self.punkte >= n("punkte_noetig") as u32 }
    pub fn ok(&self) -> bool { self.genug() || self.talent.is_some_and(|t| t.0 > 0) }
}

impl World {
    pub(crate) fn erlaubnis_stand(&self) -> Stand {
        let mut s = Stand { im_land: vec![999; self.players.len()], im_verein: vec![999; self.players.len()], spiele: vec![(0, 0); self.clubs.len()], ..Default::default() };
        let mut land: std::collections::HashMap<u16, Vec<usize>> = Default::default();
        for (p, pl) in self.players.iter().enumerate() { if pl.team != -2 && pl.nat > 0 { land.entry(pl.nat).or_default().push(p); } }
        let nach = |a: &usize, b: &usize| self.players[*b].ovr.total_cmp(&self.players[*a].ovr).then(a.cmp(b));
        let mut punkte: Vec<(u16, f32)> = vec![];
        for (&nat, v) in land.iter_mut() {
            v.sort_by(nach);
            for (i, &p) in v.iter().enumerate() { s.im_land[p] = (i + 1).min(999) as u16; }
            // as World::fifa_punkte; a country with a handful of players has no team
            let mittel = |v: &[usize]| v.iter().take(11).map(|&p| self.players[p].ovr).sum::<f32>() / 11.0;
            if let Some(&x) = self.nat_punkte.get(&nat) { punkte.push((nat, x)); } else if v.len() >= 11 { punkte.push((nat, 1000.0 + (mittel(v) - 65.0) * 25.0)); }
        }
        punkte.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        s.nation = punkte.iter().enumerate().map(|(i, x)| (x.0, i as u16 + 1)).collect();
        for c in &self.clubs {
            let mut v: Vec<usize> = c.squad.iter().copied().filter(|&p| self.players[p].youth == 0).collect();
            v.sort_by(nach);
            for (i, p) in v.into_iter().enumerate() { s.im_verein[p] = i as u16 + 1; }
        }
        for f in self.leagues.iter().flat_map(|l| l.fixtures.iter()) { for c in [f.h, f.a] { s.spiele[c].1 += 1; if f.hg >= 0 { s.spiele[c].0 += 1; } } }
        for c in self.cups.iter().filter(|c| (1..=3).contains(&c.kind)) {
            for &t in &c.teams {
                let runde = if c.alive.contains(&t) { [2, 4, 8, 16, 32].iter().position(|&x| c.alive.len() <= x).unwrap_or(5) } else { 5 };
                s.europa.insert(t, ((c.kind > 1) as usize, runde));
            }
        }
        s
    }
    /// The column of a club's league in the tables (0 to 5).
    fn erlaubnis_stufe(&self, c: usize) -> usize {
        let l = self.clubs[c].league;
        let schluessel = format!("{}-{}", self.regel_land(l).map_or(0, |x| x.pes_land), self.stufe_von(l));
        ["s1", "s2", "s3", "s4", "s5"].iter().position(|s| w(&format!("stufen.{s}")).as_array().is_some_and(|a| a.iter().any(|x| x.as_str() == Some(schluessel.as_str())))).unwrap_or(5) // roh
    }
    /// The row of the club's last final table (before the first one: its place by strength).
    fn erlaubnis_platz(&self, c: usize) -> Option<usize> {
        let archiv = self.season.checked_sub(1).and_then(|s| self.archiv.iter().filter(|a| a.season == s).find_map(|a| a.tabelle.iter().position(|r| r.club == c).map(|k| (a.liga, k + 1, a.tabelle.len()))));
        let (l, k, alle) = archiv.unwrap_or_else(|| {
            let l = self.clubs[c].league;
            (l, 1 + self.leagues[l].teams.iter().filter(|&&t| self.clubs[t].level > self.clubs[c].level).count(), self.leagues[l].teams.len())
        });
        if k == 1 { return Some(0); }
        // up since then
        if archiv.is_some() && l != self.clubs[c].league && self.stufe_von(self.clubs[c].league) < self.stufe_von(l) { return Some(6); }
        if self.stufe_von(l) == 1 {
            let land = self.regel_land(l);
            for p in land.iter().flat_map(|x| x.europa.iter().chain(x.kontinental.iter())).flat_map(|x| x.plaetze.iter()) {
                let art = match p.wettbewerb.as_str() { "cl" | "libertadores" => 1, "el" | "uecl" | "sudamericana" => 3, _ => continue }; // roh
                if p.plaetze.iter().any(|o| matches!(o, crate::ligaregeln::Ort::Platz(x) if *x == k)) { return Some(art + (p.runde() > 0) as usize); }
            }
        }
        (k + self.ab_von(l) <= alle).then_some(5)
    }
}

impl Career {
    /// Refreshes what the check needs (weekly, after loading, and when the switch is turned on).
    pub fn erlaubnis_setzen(&mut self) { self.erlaubnis = self.feature("arbeitserlaubnis").then(|| self.world.erlaubnis_stand()); } // roh
    /// The club's places for talents; None when its league needs no work permits.
    fn talent_plaetze(&self, c: usize) -> Option<usize> {
        let l = self.world.clubs[c].league;
        if self.world.regel_land(l).map_or(0, |x| x.pes_land) != n(crate::id("land")) as u32 { return None; }
        liste("talent_plaetze").get((self.world.stufe_von(l) as usize).checked_sub(1)?).map(|&x| x as usize)
    }
    /// The share of the league minutes of the last twelve months in percent: this season's matches, for the rest last
    /// season's, and where nothing is known (the start, leagues without line-ups) his place in the squad.
    fn erlaubnis_minuten(&self, s: &Stand, p: usize) -> f32 {
        let pl = &self.world.players[p];
        let geschaetzt = stufe("annahme.verein_bis", s.im_verein.get(p).copied().unwrap_or(999)).map_or(0.0, |i| liste("annahme.verein_anteil")[i]);
        let Some(c) = usize::try_from(pl.team).ok() else { return self.erlaubnis_letzte(p, 38.0).unwrap_or(0.0) };
        let (gespielt, alle) = s.spiele.get(c).map_or((0.0, 0.0), |x| (x.0 as f32, x.1 as f32));
        if alle == 0.0 || self.world.leagues[self.world.clubs[c].league].detail > 1 { return geschaetzt; }
        let einsaetze: f32 = pl.profil.ligen.iter().filter(|x| x.l < 1000).map(|x| x.apps as f32).sum();
        let vorher = self.erlaubnis_letzte(p, alle).unwrap_or(geschaetzt);
        (einsaetze.min(gespielt) * 100.0 + vorher * (alle - gespielt)) / alle
    }
    fn erlaubnis_letzte(&self, p: usize, alle: f32) -> Option<f32> {
        let s = self.world.season.checked_sub(1)?;
        let mut v = self.world.players[p].profil.laufbahn.iter().filter(|x| x.0 == s).peekable();
        v.peek()?;
        Some((v.map(|x| x.2 as f32).sum::<f32>() / alle * 100.0).min(100.0))
    }
    /// The work permit of `p` for club `c`; None when he needs none (or the switch is off).
    pub fn arbeitserlaubnis(&self, c: usize, p: usize) -> Option<Erlaubnis> {
        let s = self.erlaubnis.as_ref()?;
        let pl = &self.world.players[p];
        let plaetze = self.talent_plaetze(c)?;
        if pl.nat == 0 || pl.team == c as i32 || liste(crate::id("frei")).contains(&(pl.nat as f32)) || self.heimisch(c, p) { return None; }
        let mut e = self.erlaubnis_punkte(s, p);
        if !e.genug() && pl.age as f32 <= n("talent_bis") && (e.teile[0] > 0 || self.erlaubnis_minuten(s, p) >= n("talent_einsatz")) {
            let belegt = self.world.clubs[c].squad.iter().filter(|&&q| q != p && self.world.players[q].youth == 0 && self.talent_belegt(s, c, q)).count();
            e.talent = Some((plaetze.saturating_sub(belegt), plaetze));
        }
        Some(e)
    }
    /// Does `q` of club `c` still take one of its places for talents? Not once he has the points or plays regularly.
    /// Only who came since the permits are on counts (nobody asked for one before).
    fn talent_belegt(&self, s: &Stand, c: usize, q: usize) -> bool {
        let pl = &self.world.players[q];
        pl.age as f32 <= n("talent_bis") && pl.joined >= self.erlaubnis_ab && pl.nat > 0 && !liste(crate::id("frei")).contains(&(pl.nat as f32)) && !self.heimisch(c, q) && !self.erlaubnis_punkte(s, q).genug()
    }
    fn erlaubnis_punkte(&self, s: &Stand, p: usize) -> Erlaubnis {
        let pl = &self.world.players[p];
        let mut e = Erlaubnis::default();
        let anteil = stufe("annahme.land_bis", s.im_land.get(p).copied().unwrap_or(999)).map_or(0.0, |i| liste("annahme.land_anteil")[i]);
        let rang = stufe("laenderspiele.raenge", s.nation.get(&pl.nat).copied().unwrap_or(999)).unwrap_or(4);
        if let Some(z) = zeile("laenderspiele.ab", anteil) { e.teile[0] = zelle("laenderspiele.punkte", z, rang); }
        if e.teile[0] == 99 { (e.teile[0], e.sofort) = (n("punkte_noetig") as u32, true); }
        // a free agent counts by the club he left last
        let verein = usize::try_from(pl.team).ok().or_else(|| self.world.wechsel.iter().rev().find(|x| x.p == p && x.von >= 0).map(|x| x.von as usize));
        if let Some(c) = verein {
            let (minuten, st) = (self.erlaubnis_minuten(s, p), self.world.erlaubnis_stufe(c));
            let z = zeile("liga.ab", minuten);
            e.teile[1] = z.map_or(0, |z| zelle("liga.minuten", z, st));
            if let Some(&(art, runde)) = s.europa.get(&c) { e.teile[2] = z.map_or(0, |z| zelle("europa.minuten", z, art)) + zelle("europa.runde", runde, art); }
            e.teile[3] = self.world.erlaubnis_platz(c).map_or(0, |z| zelle("liga.platz", z, st));
            e.teile[4] = w("liga.guete")[st].as_u64().unwrap_or(0) as u32;
            // proven in England: regular minutes there, or years at his club
            if pl.team >= 0 && self.talent_plaetze(c).is_some() { e.sofort |= minuten >= n("einsatz_reicht") || (self.abs() - pl.joined.min(self.abs())) as f32 >= n("aufenthalt_jahre") * SEASON_DAYS as f32; }
        }
        e.punkte = e.teile.iter().sum();
        e
    }
    /// The refusal for a signing, or None.
    pub fn erlaubnis_verstoss(&self, c: usize, p: usize) -> Option<String> {
        let e = self.arbeitserlaubnis(c, p).filter(|e| !e.ok())?;
        let noetig = n("punkte_noetig") as u32;
        Some(match e.talent { Some((_, alle)) => crate::tf!("ui.erl.nein_voll", e.punkte, noetig, alle), None => crate::tf!("ui.erl.nein", e.punkte, noetig) })
    }
    /// Two lines for the window before the talks: the verdict and where the points come from.
    pub fn erlaubnis_zeilen(&self, p: usize) -> Option<(String, String, bool)> {
        let e = self.arbeitserlaubnis(self.own, p)?;
        let noetig = n("punkte_noetig") as u32;
        let urteil = if e.sofort { crate::inhalt::t("ui.erl.sofort").to_string() } else if e.genug() { crate::tf!("ui.erl.ja", e.punkte, noetig) }
            else { match e.talent { Some((frei, alle)) if frei > 0 => crate::tf!("ui.erl.talent", e.punkte, noetig, frei, alle), Some((_, alle)) => crate::tf!("ui.erl.fehlt_voll", e.punkte, noetig, alle), None => crate::tf!("ui.erl.fehlt", e.punkte, noetig) } };
        let [a, b, c, d, f] = e.teile;
        Some((urteil, crate::tf!("ui.erl.teile", a, b, c, d, f), e.ok()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A career at an English club with the permits on, and a foreigner of a middling club abroad.
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let eng = (0..c.world.clubs.len()).find(|&x| { let l = c.world.clubs[x].league; c.world.regel_land(l).map_or(0, |y| y.pes_land) == 204 && c.world.stufe_von(l) == 1 }).expect("an English club");
        c.own = eng;
        c.set_feature("arbeitserlaubnis", true);
        c
    }
    #[test]
    fn punkte_wie_in_den_tabellen() {
        let mut c = karriere();
        let own = c.own;
        let l4 = (0..c.world.clubs.len()).find(|&x| c.world.erlaubnis_stufe(x) == 5 || c.world.erlaubnis_stufe(x) == 3).unwrap();
        let p = c.world.clubs[l4].squad.iter().copied().find(|&p| c.world.players[p].youth == 0).unwrap();
        { let pl = &mut c.world.players[p]; (pl.nat, pl.age) = (146, 27); }
        let setzen = |c: &mut Career, rang: u16, land: u16, verein: u16| { let s = c.erlaubnis.as_mut().unwrap(); s.nation.insert(146, rang); s.im_land[p] = land; s.im_verein[p] = verein; };
        // a regular of a top nation passes at once, one of a small nation does not
        setzen(&mut c, 3, 5, 30);
        assert!(c.arbeitserlaubnis(own, p).unwrap().sofort);
        setzen(&mut c, 80, 5, 30);
        let e = c.arbeitserlaubnis(own, p).unwrap();
        assert!(!e.sofort && e.teile[0] == 0 && !e.ok() && e.talent.is_none(), "{e:?}");
        assert!(c.kaderregel_verstoss(own, p).is_some(), "the check before every signing");
        // on the edge of a squad of rank 25: 20 % of the matches, 7 points
        setzen(&mut c, 25, 20, 1);
        let e = c.arbeitserlaubnis(own, p).unwrap();
        assert_eq!((e.teile[0], e.punkte), (7, e.teile.iter().sum()));
        // young: one of the four places, until they are taken
        setzen(&mut c, 80, 5, 1);
        c.world.players[p].age = 20;
        let e = c.arbeitserlaubnis(own, p).unwrap();
        assert!(e.ok() && e.talent == Some((4, 4)), "{e:?}");
        let vier: Vec<usize> = c.world.clubs[own].squad.iter().copied().filter(|&q| c.world.players[q].youth == 0).take(4).collect();
        let abs = c.abs();
        for &q in &vier { let pl = &mut c.world.players[q]; (pl.nat, pl.age, pl.joined) = (146, 20, abs); pl.profil.ligen.clear(); c.erlaubnis.as_mut().unwrap().im_verein[q] = 40; c.erlaubnis.as_mut().unwrap().im_land[q] = 500; c.world.eigen.remove(&c.world.players[q].id); }
        c.erlaubnis.as_mut().unwrap().europa.remove(&own);
        c.world.clubs[own].level = 0.0; // no points for the place
        let e = c.arbeitserlaubnis(own, p).unwrap();
        assert_eq!(e.talent, Some((0, 4)), "{:?}", vier.iter().map(|&q| c.erlaubnis_punkte(c.erlaubnis.as_ref().unwrap(), q)).collect::<Vec<_>>());
        assert!(!e.ok());
        // Irish and British players, our own players and other leagues: no permit needed
        for nat in [204, 214, 225, 232, 241] { c.world.players[p].nat = nat; assert!(c.arbeitserlaubnis(own, p).is_none()); }
        c.world.players[p].nat = 146;
        assert!(c.arbeitserlaubnis(own, vier[0]).is_none() && c.arbeitserlaubnis(l4, vier[0]).is_none());
        c.set_feature("arbeitserlaubnis", false);
        assert!(c.arbeitserlaubnis(own, p).is_none());
        // an older save knows nothing of it
        assert!(!Career::new(crate::world::testwelt(7), 0, "Test").feature("arbeitserlaubnis"), "off until switched on");
    }
    /// Every signing of an English club from elsewhere in `tage` days: how many, and those without a permit.
    fn zugaenge(mut c: Career, an: bool, tage: u32) -> (usize, usize, usize) {
        c.set_feature("arbeitserlaubnis", an);
        let (mut zu, mut ohne, mut kleinster) = (0, vec![], usize::MAX);
        let englisch = |c: &Career, t: i32| t >= 0 && c.talent_plaetze(t as usize).is_some();
        let profis = |c: &Career| -> Vec<usize> { (0..c.world.clubs.len()).filter(|&t| t != c.own && englisch(c, t as i32)).map(|t| c.world.clubs[t].squad.iter().filter(|&&p| c.world.players[p].youth == 0).count()).collect() };
        for tag in 0..tage {
            if tag % 7 == 0 { kleinster = kleinster.min(profis(&c).into_iter().min().unwrap()); }
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            (c.ultimatum, c.press, c.fired, c.mensch.vorstand) = (None, None, false, 60.0);
            let alt: Vec<(i32, bool)> = c.world.players.iter().map(|p| (p.team, p.leihe.is_some())).collect();
            let geprueft: Vec<(usize, usize, String)> = (0..alt.len()).filter(|&p| !englisch(&c, alt[p].0) && c.erlaubnis.is_some() && c.world.players[p].youth == 0 && alt[p].0 != -2)
                .filter_map(|p| c.erlaubnis_verstoss(c.own, p).map(|g| (p, c.own, g))).collect();
            c.end_day().unwrap();
            for (p, &(t, leihe)) in alt.iter().enumerate() {
                let pl = &c.world.players[p];
                // a loan that ended is no signing
                if pl.team == t || !englisch(&c, pl.team) || englisch(&c, t) || leihe && pl.leihe.is_none() || pl.youth != 0 { continue; }
                zu += 1;
                // the places for talents differ by club, so only those too old for one count
                if pl.age as f32 > n("talent_bis") { if let Some(x) = geprueft.iter().find(|x| x.0 == p) { ohne.push((pl.name.clone(), t, pl.team, x.2.clone())); } }
            }
        }
        eprintln!("permits {an}: {zu} signings from elsewhere, {} without a permit {:?}", ohne.len(), &ohne[..ohne.len().min(8)]); // roh
        let v = profis(&c);
        eprintln!("permits {an}, {tage} days: smallest squad of an AI club {kleinster}, at the end {} to {}, {:.1} on average", v.iter().min().unwrap(), v.iter().max().unwrap(), v.iter().sum::<usize>() as f32 / v.len() as f32); // roh
        (zu, ohne.len(), kleinster)
    }
    /// With the permits on, English clubs still find players, and nobody comes without one.
    #[test]
    fn ki_vereine_halten_sich_daran() {
        let (mit, frei) = std::thread::scope(|s| { let a = s.spawn(|| zugaenge(karriere(), true, 200)); let b = s.spawn(|| zugaenge(karriere(), false, 200)); (a.join().unwrap(), b.join().unwrap()) });
        assert!(mit.1 == 0 && mit.0 * 3 >= frei.0 && mit.2 >= 18, "{mit:?} against {frei:?}");
    }
    /// Measuring in a real world (read only): CALCIOM_WELT=<pesdb folder>.
    #[test]
    #[ignore]
    fn echte_welt() {
        let Ok(d) = std::env::var("CALCIOM_WELT") else { return };
        let d: &'static str = d.leak();
        let neu = move || {
            let w = World::from_pesdb(std::path::Path::new(d), 7).unwrap();
            let own = w.clubs.iter().position(|c| c.name.contains("Everton")).unwrap_or(0);
            let mut c = Career::new(w, own, "Test");
            c.set_feature("arbeitserlaubnis", true);
            c
        };
        let c = neu();
        let mut z: std::collections::BTreeMap<String, [usize; 5]> = Default::default();
        let mut bsp: Vec<String> = vec![];
        for (p, pl) in c.world.players.iter().enumerate().filter(|(_, pl)| pl.team >= 0 && pl.youth == 0 && pl.ovr >= 72.0) {
            if c.talent_plaetze(pl.team as usize).is_some() { continue; }
            let l = &c.world.leagues[c.world.clubs[pl.team as usize].league].name;
            let i = match c.arbeitserlaubnis(c.own, p) { None => 0, Some(e) if e.sofort => 1, Some(e) if e.genug() => 2, Some(e) if e.ok() => 3, _ => 4 };
            z.entry(format!("{l} (s{})", c.world.erlaubnis_stufe(pl.team as usize) + 1)).or_default()[i] += 1;
            if bsp.len() < 40 && p % 97 == 0 { bsp.push(format!("{} {} {:?}", pl.name, pl.ovr, c.arbeitserlaubnis(c.own, p).map(|e| (e.teile, e.sofort, e.talent)))); }
        }
        for (l, x) in z.iter().filter(|(_, x)| x.iter().sum::<usize>() >= 60) { eprintln!("{l}: none needed {}, at once {}, points {}, talent {}, no {}", x[0], x[1], x[2], x[3], x[4]); } // roh
        eprintln!("{bsp:#?}"); // roh
        let t = std::time::Instant::now();
        let s = c.world.erlaubnis_stand();
        eprintln!("weekly figures {:?}, nations {:?}", t.elapsed(), { let mut v: Vec<_> = s.nation.iter().filter(|x| *x.1 <= 12).map(|x| (*x.1, crate::nationen::name(&c.world, *x.0))).collect(); v.sort(); v }); // roh
        std::thread::scope(|s| { let t: u32 = std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(60); s.spawn(move || zugaenge(neu(), true, t)); s.spawn(move || zugaenge(neu(), false, t)); });
    }
}
