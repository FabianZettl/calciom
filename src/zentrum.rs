//! Training centre and youth of every club, 1 to 10 each (Fabian 22.12.). Rated clubs come from trainingszentren.toml by
//! their fixed FL27 id (clubs of a league builder by country and full name), all others from reputation, country and home-grown players. The own club has its facility levels
//! (2 points each), a former club keeps the levels it was left with. The values are an estimate and shown as one.
use crate::game::*;
use crate::regeln::{f, wert};
use crate::world::*;

fn k(p: &str) -> f32 { f("trainingszentren", p) }
/// The facility level 1…5 (and the stars) of a value 1…10.
pub fn stufe(w: f32) -> u8 { ((w / 2.0).round() as u8).clamp(1, 5) }

impl World {
    /// The rating of [werte] or [[gebaut]]; a second team trains at its first team's centre.
    pub fn zentrum_eintrag(&self, club: usize) -> Option<(f32, f32)> {
        let cl = &self.clubs[self.erste_von(club).unwrap_or(club)];
        let land = &self.leagues[cl.league].land;
        let norm = crate::trainerbank::norm;
        let gebaut = || crate::mensch::arr("trainingszentren", "gebaut").iter().find(|g| g["land"].as_str() == Some(land) && g["namen"].as_array().is_some_and(|n| n.iter().any(|n| norm(n.as_str().unwrap_or_default()) == norm(&cl.name)))).map(|g| &g["werte"]);
        let w = wert("trainingszentren", "werte").get(&cl.id.to_string()).or_else(gebaut)?;
        Some((w[0].as_f64()? as f32, w[1].as_f64()? as f32))
    }
    /// The estimate (training, youth) without anything built in this career.
    pub fn zentrum_schaetzung(&self, club: usize) -> (f32, f32) {
        if let Some(w) = self.zentrum_eintrag(club) { return w; }
        let cl = &self.clubs[self.erste_von(club).unwrap_or(club)];
        let land = &self.leagues[cl.league].land;
        let region = wert("jugendakademie", "region").get(land.as_str()).and_then(|x| x.as_f64()).map_or(f("jugendakademie", "staerke.region_standard"), |x| x as f32);
        let formel = |p: &str| { let r = crate::mensch::arr("trainingszentren", p); let z = |i: usize| r[i].as_f64().unwrap_or(0.0) as f32; z(0) + z(1) * cl.rep + z(2) * region };
        let eigene = cl.squad.iter().filter(|&&p| self.eigen.get(&self.players[p].id) == Some(&cl.id)).count() as f32;
        let plus = (k("formel.jugend_je_eigengewaechs") * eigene).min(k("formel.jugend_eigengewaechse_hoechstens"));
        (formel("formel.training").clamp(1.0, 10.0), (formel("formel.jugend") + plus).clamp(1.0, 10.0))
    }
    /// Training centre and youth (1…10) of a club that is not the own one.
    pub fn zentrum(&self, club: usize) -> (f32, f32) {
        match self.anlagen.get(&self.clubs[self.erste_von(club).unwrap_or(club)].id) {
            Some(a) => (2.0 * a[2].max(1) as f32, 2.0 * a[3].max(1) as f32),
            None => self.zentrum_schaetzung(club),
        }
    }
    /// The training level (1…10 scale of the development step) of every club: 5 on average over the other clubs, so the
    /// world as a whole develops as before.
    pub fn trainingsniveau(&self, own: usize) -> Vec<f32> {
        let mut v: Vec<f32> = (0..self.clubs.len()).map(|c| self.zentrum(c).0).collect();
        let andere = |c: usize| c != own && !self.clubs[c].squad.is_empty();
        let (n, summe) = v.iter().enumerate().filter(|x| andere(x.0)).fold((0, 0.0), |a, x| (a.0 + 1, a.1 + x.1));
        let mittel = summe / n.max(1) as f32;
        let spreizung = k("entwicklung.spreizung");
        for (c, w) in v.iter_mut().enumerate() { *w = if c == own { 5.0 } else { 5.0 + spreizung * (*w - mittel) }; }
        v
    }
}

impl Career {
    /// Training centre and youth (1…10) of any club: the own one (and its second team) by its facility levels.
    pub fn zentrum(&self, club: usize) -> (f32, f32) {
        if self.world.erste_von(club).unwrap_or(club) == self.own { (2.0 * self.wi.stufen[2].max(1) as f32, 2.0 * self.wi.stufen[3].max(1) as f32) } else { self.world.zentrum(club) }
    }
    /// The coach leaves club `alt` (self.own is the new one already): it keeps its facilities and its ground, works under
    /// way count as finished. The new club gets its own, a former club what it was left with.
    pub fn anlagen_verlassen(&mut self, alt: usize) {
        let wi = std::mem::take(&mut self.wi);
        let id = self.world.clubs[alt].id;
        if wi.an {
            let mut a = wi.stufen;
            for (i, z, _) in wi.bau { a[i] = a[i].max(z); }
            self.world.anlagen.insert(id, a);
        }
        let hier = self.club().id;
        let neu = self.stadien_alt.remove(&hier).unwrap_or_default();
        let s = std::mem::replace(&mut self.stadion, neu);
        if s.an { self.stadien_alt.insert(id, s); }
    }
}

#[cfg(test)]
mod t {
    use super::*;
    fn verein(w: &World, id: u32) -> usize { w.clubs.iter().position(|c| c.id == id).unwrap_or_else(|| panic!("club {id}")) }
    fn karriere(id: u32) -> Career { let w = crate::world::testwelt(7); let own = verein(&w, id); Career::new(w, own, "Test") }

    /// The rated ids are fixed ones and stand in the built-in world under the name of their comment; the clubs of a league
    /// builder (their numbers mean other clubs in other worlds) are found by country and full name.
    #[test]
    fn nummern_und_namen_stimmen() {
        let mut w = crate::world::testwelt(7);
        // the built-in world names no country for the leagues of a builder ("England 3"), a real one does
        for l in w.leagues.iter_mut() { l.land = l.name.rsplit_once(' ').unwrap().0.into(); }
        let datei = include_str!("../assets/regeln/trainingszentren.toml");
        let (mut n, mut fehlt) = (0, vec![]);
        for z in datei.split("\n[werte]\n").nth(1).unwrap().lines().filter(|z| z.starts_with(|c: char| c.is_ascii_digit())) {
            let id: u32 = z.split(' ').next().unwrap().parse().unwrap();
            assert!(id < 70_000, "{z}: no fixed id");
            let name = z.split("# ").nth(1).unwrap().split(": ").next().unwrap();
            let Some(c) = w.clubs.iter().position(|c| c.id == id) else { fehlt.push(name); continue };
            assert_eq!(w.clubs[c].name, name);
            let e = w.zentrum_eintrag(c).unwrap();
            assert!((1.0..=10.0).contains(&e.0) && (1.0..=10.0).contains(&e.1), "{z}");
            n += 1;
        }
        assert_eq!(fehlt, ["FK Partizan"], "only Serbia is not in the built-in world");
        for g in crate::mensch::arr("trainingszentren", "gebaut") {
            let (land, name) = (g["land"].as_str().unwrap(), g["namen"][0].as_str().unwrap());
            let c = w.clubs.iter().position(|c| c.name == name && w.leagues[c.league].land == land).unwrap_or_else(|| panic!("{land}: {name}"));
            assert_eq!(w.zentrum_eintrag(c).map(|e| e.0), g["werte"][0].as_f64().map(|x| x as f32), "{name}");
            n += 1;
        }
        assert!((120..=155).contains(&n), "{n}");
        // another world's club behind a builder number, and a namesake in another country, are not the rated club
        let c = verein(&w, 71583);
        assert_eq!(w.zentrum_eintrag(c), Some((8.0, 7.0)), "VfL Wolfsburg");
        w.clubs[c].name = "Atlético Grau".into();
        assert_eq!(w.zentrum_eintrag(c), None);
        w.clubs[c].name = "CD Guadalajara".into();
        assert_eq!(w.zentrum_eintrag(c), None);
    }
    /// Clubs that only share a part of the name with a rated club get their own value.
    #[test]
    fn namensteil_zaehlt_nicht() {
        let w = crate::world::testwelt(7);
        assert_eq!(w.zentrum_eintrag(verein(&w, 258)), Some((8.0, 9.0)), "Athletic Bilbao");
        assert_eq!(w.zentrum_eintrag(verein(&w, 203)), Some((3.0, 6.0)), "Charlton Athletic");
        assert_eq!(w.zentrum_eintrag(verein(&w, 71667)), None, "Oldham Athletic");
        assert_eq!(w.zentrum_eintrag(verein(&w, 2658)), None, "Barcelona SC");
        for c in 0..w.clubs.len() { let z = w.zentrum(c); assert!((1.0..=10.0).contains(&z.0) && (1.0..=10.0).contains(&z.1), "{}", w.clubs[c].name); }
    }
    /// The other clubs' training level is 5 on average, so the mean factor of the development step stays what it was.
    #[test]
    fn mittlere_entwicklung_bleibt() {
        let w = crate::world::testwelt(7);
        let v = w.trainingsniveau(0);
        let mittel = v.iter().skip(1).sum::<f32>() / (v.len() - 1) as f32;
        assert!((mittel - 5.0).abs() < 0.001, "{mittel}");
        let jung = |tl: f32| 0.85 + 0.35 * (tl - 1.0) / 9.0;
        let f = v.iter().skip(1).map(|&t| jung(t)).sum::<f32>() / (v.len() - 1) as f32;
        assert!((f - jung(5.0)).abs() < 0.0001, "{f}");
        let (lo, hi) = v.iter().fold((9.9f32, 0.0f32), |a, &x| (a.0.min(x), a.1.max(x)));
        assert!(jung(lo) > 0.9 && jung(hi) < 1.25, "{} {}", jung(lo), jung(hi));
        assert!(v[verein(&w, 191)] > v[verein(&w, 4082)], "Benfica trains better than Viseu");
    }
    /// A new career at Benfica starts with full training and youth levels, whose upkeep costs no more than the size would.
    #[test]
    fn start_mit_benfica() {
        let mut c = karriere(191);
        assert_eq!((c.wi.stufen[2], c.wi.stufen[3]), (5, 5));
        assert!(c.wi.stufen_frei > 0);
        let b = c.betrieb_monat();
        let s = c.wi.stufen[4]; // the medical level is the size's
        // the starting levels are part of the club's running costs; what is lower was free before
        (c.wi.stufen_frei, c.wi.stufen[2], c.wi.stufen[3]) = (c.wi.stufen_frei - (10 - 2 * s as i32) as u8, s, s);
        assert!((c.betrieb_monat() - b).abs() < 1.0);
    }
    /// An old save (without the new fields) keeps its own levels; the other clubs get their values.
    #[test]
    fn alter_spielstand_behaelt_stufen() {
        let mut c = karriere(191);
        c.wi.stufen = [2, 2, 2, 3, 2];
        c.wi.stufen_frei = 0;
        let mut j = serde_json::to_value(&c).unwrap();
        assert!(j["world"].get("anlagen").is_none());
        j.as_object_mut().unwrap().remove("stadien_alt");
        j["wi"].as_object_mut().unwrap().remove("stufen_frei");
        let mut alt: Career = serde_json::from_value(j).unwrap();
        alt.wirtschaft_an();
        assert_eq!((alt.wi.stufen[2], alt.wi.stufen[3], alt.wi.stufen_frei), (2, 3, 0));
        assert_eq!(alt.zentrum(alt.own), (4.0, 6.0));
        assert_eq!(alt.zentrum(verein(&alt.world, 116)), (9.0, 10.0));
    }
    /// The old club keeps what was built there, also works under way, its ground included; back there it all counts again.
    #[test]
    fn wechsel_und_rueckkehr() {
        let mut c = karriere(4082); // Académico Viseu
        let (alt, neu) = (c.own, verein(&c.world, 191));
        c.wi.stufen[2] = 4;
        c.wi.bau.push((3, 3, u32::MAX));
        c.stadion.seiten[0].name = "Tribuna Teste".into();
        c.switch_club(neu, 1e6);
        assert_eq!((c.wi.stufen[2], c.wi.stufen[3]), (5, 5), "the new club has its own level");
        assert_ne!(c.stadion.seiten[0].name, "Tribuna Teste");
        assert_eq!(c.zentrum(alt), (8.0, 6.0), "the old club keeps its levels");
        c.switch_club(alt, 1e6);
        assert_eq!((c.wi.stufen[2], c.wi.stufen[3]), (4, 3), "valid again on return");
        assert!(c.wi.bau.is_empty());
        assert_eq!(c.stadion.seiten[0].name, "Tribuna Teste");
        assert_eq!(c.zentrum(neu), (10.0, 10.0));
    }
    /// Five seasons with fixed seed, for the comparison of two builds: strength per tier, young talents, the club's cash.
    /// CALCIOM_VEREIN_ID=191 cargo test --release fuenf_saisons_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn fuenf_saisons_messen() {
        let id: u32 = std::env::var("CALCIOM_VEREIN_ID").ok().and_then(|x| x.parse().ok()).unwrap_or(191);
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.id == id).unwrap();
        let mut c = Career::new(w, own, "Test");
        c.mensch.vertrag_bis = u32::MAX;
        c.aus.push("entlassung".into());
        c.wi.investor_frage = u32::MAX / 2;
        let zeile = |c: &Career| {
            let mut st = [(0.0f64, 0u32); 4];
            for cl in &c.world.clubs { let k = (c.world.leagues[cl.league].stufe as usize).clamp(1, 4) - 1; for &p in &cl.squad { let pl = &c.world.players[p]; if pl.youth == 0 { st[k].0 += pl.ovr as f64; st[k].1 += 1; } } }
            let jung: Vec<&Player> = c.world.players.iter().filter(|p| p.team >= 0 && p.youth == 0 && p.age <= 21).collect();
            let n = jung.len().max(1) as f32;
            let mut top: Vec<f32> = c.world.players.iter().filter(|p| p.team >= 0).map(|p| p.ovr).collect();
            top.sort_by(|a, b| b.total_cmp(a));
            println!("MESS {id} S{} tiers {} | U21 n {} ovr {:.2} pot {:.2} pot80+ {} pot85+ {} pot90+ {} | top100 {:.2} | cash {:.1}M upkeep {:.2}M levels {:?} place {}", c.world.season,
                st.iter().map(|x| format!("{:.2}", x.0 / x.1.max(1) as f64)).collect::<Vec<_>>().join(" "), jung.len(), jung.iter().map(|p| p.ovr).sum::<f32>() / n, jung.iter().map(|p| p.pot).sum::<f32>() / n,
                jung.iter().filter(|p| p.pot >= 80.0).count(), jung.iter().filter(|p| p.pot >= 85.0).count(), jung.iter().filter(|p| p.pot >= 90.0).count(), top[..100].iter().sum::<f32>() / 100.0,
                c.club().balance / 1e6, c.betrieb_monat() / 1e6, c.wi.stufen, c.world.rank_of(c.own));
        };
        let js: Vec<f32> = (0..c.world.clubs.len()).filter(|&x| x != own).map(|x| c.jugendstaerke(x).wert).collect();
        let n = js.len() as f32;
        println!("MESS {id} youth strength mean {:.3} rms {:.3} above7 {} above8 {}", js.iter().sum::<f32>() / n, (js.iter().map(|x| x * x).sum::<f32>() / n).sqrt(), js.iter().filter(|x| **x >= 7.0).count(), js.iter().filter(|x| **x >= 8.0).count());
        if std::env::var_os("CALCIOM_NUR_START").is_some() { for x in 0..c.world.clubs.len() { let j = c.jugendstaerke(x); println!("CLUB {} {} {} {} {} {} {} {} {:?}", c.world.clubs[x].id, c.world.clubs[x].rep, c.world.leagues[c.world.clubs[x].league].stufe, j.anlagen, j.stab, j.region, j.tradition, j.wert, j.bekannt); } }
        zeile(&c);
        let mut tief = f64::MAX;
        for t in 1..=5 * crate::date::SEASON_DAYS {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, Action::Wahl { .. } | Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
            c.ultimatum = None;
            let season = c.world.season;
            for p in c.world.clubs[c.own].squad.clone() { let pl = &mut c.world.players[p]; if pl.youth == 0 { pl.contract_end = pl.contract_end.max(season + 2); } }
            if c.world.day == crate::date::SEASON_DAYS - 1 {
                let mut b: std::collections::BTreeMap<String, f64> = Default::default();
                for (n, v) in &c.book { *b.entry(n.clone()).or_default() += v; }
                println!("BOOK {id} S{} rank {} lowest {:.1}M {}", c.world.season, c.world.rank_of(c.own), tief / 1e6, b.iter().filter(|x| x.1.abs() > 5e5).map(|(n, v)| format!("{n} {:.1}", v / 1e6)).collect::<Vec<_>>().join(", "));
            }
            c.end_day().unwrap();
            tief = tief.min(c.club().balance);
            if std::env::var_os("CALCIOM_NUR_START").is_some() { return; }
            if t % crate::date::SEASON_DAYS == 0 { zeile(&c); }
        }
    }
    /// Which rated clubs does a real world have (read only)? CALCIOM_WELT=<pesdb folder> cargo test --release bewertete_in_echter_welt -- --ignored --nocapture
    #[test]
    #[ignore]
    fn bewertete_in_echter_welt() {
        let w = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").unwrap()), 7).unwrap();
        let test = crate::world::testwelt(7);
        let norm = crate::trainerbank::norm;
        let namen: std::collections::HashSet<String> = (0..test.clubs.len()).filter(|&c| test.zentrum_eintrag(c).is_some()).map(|c| norm(&test.clubs[c].name)).collect();
        let treffer: Vec<usize> = (0..w.clubs.len()).filter(|&c| w.zentrum_eintrag(c).is_some()).collect();
        for &c in &treffer { if !namen.contains(&norm(&w.clubs[c].name)) { println!("other name: {} {} ({})", w.clubs[c].id, w.clubs[c].name, w.leagues[w.clubs[c].league].name); } }
        for n in &namen { if !treffer.iter().any(|&c| norm(&w.clubs[c].name) == *n) { println!("not found: {n}"); } }
        println!("{} clubs, {} rated", w.clubs.len(), treffer.len());
    }
}
