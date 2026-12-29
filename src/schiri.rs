//! A referee for every match (Immersion idea 11, Fabian 15.12.): how strict he is follows from the match (season, day,
//! home club), so the simulation of every detailed match and the opponent report agree. A strict one shows more cards,
//! a lenient one lets a lot go. The own match gets an invented name (first and last names of the country's players,
//! never a full name a real player has) in the opponent report the day before. FL27's own referee is not touched.
//! Switch "schiri"; numbers in spieltag.toml [schiri].
use crate::game::Career;
use crate::world::Fixture;

fn r(k: &str) -> f32 { crate::regeln::f("spieltag", &format!("schiri.{k}")) }

/// The factor on the cards of a match: from `min` (lenient) to `max` (strict), the same for the same match.
pub fn strenge(season: u32, day: u32, h: usize) -> f32 {
    let z = crate::mensch::zufall(&[crate::id("schiri"), &season.to_string(), &day.to_string(), &h.to_string()]);
    r(crate::id("min")) + z * (r(crate::id("max")) - r(crate::id("min")))
}

/// First and last word of a name, without suffixes and initials at the end. The referee's name is worked out anew each
/// time and stands in no save, so its parts stay as they were: spielername::vor_nach would rename referees already shown.
fn letztes_wort(p: &crate::world::Player) -> Option<(String, String)> {
    let zusatz = |x: &str| ["Jr", "Jr.", "Junior", "Sr", "Sr.", "II", "III"].contains(&x); // roh
    let mut t: Vec<&str> = p.name.split_whitespace().collect();
    while t.len() > 2 && t.last().is_some_and(|x| zusatz(x) || x.chars().count() <= 2) { t.pop(); }
    (t.len() >= 2 && !zusatz(t[t.len() - 1])).then(|| (t[0].to_string(), t[t.len() - 1].to_string()))
}

impl Career {
    /// An invented referee name from the country of the league: first and last name of two different players.
    pub fn schiri_name(&self, f: &Fixture) -> String {
        let (vor, nach) = self.namen_aus(self.world.land_nat(self.league()), letztes_wort);
        if vor.is_empty() || nach.is_empty() { return String::new(); }
        let salz = format!("{}:{}:{}", self.world.season, f.day, f.h);
        for k in 0..20 {
            let z = |t: &str| crate::mensch::zufall(&[crate::id("schiri_name"), &salz, t, &k.to_string()]);
            let name = format!("{} {}", vor[(z(crate::id("v")) * vor.len() as f32) as usize % vor.len()], nach[(z(crate::id("n")) * nach.len() as f32) as usize % nach.len()]);
            if !self.world.players.iter().any(|p| p.name == name) { return name; }
        }
        String::new()
    }
    /// The referee line of the opponent report.
    pub fn schiri_zeile(&self, f: &Fixture) -> Option<String> {
        if !self.feature("schiri") { return None; } // roh
        let name = self.schiri_name(f);
        if name.is_empty() { return None; }
        let s = strenge(self.world.season, f.day, f.h);
        let art = if s >= r("streng_ab") { "streng" } else if s <= r("locker_bis") { "locker" } else { "normal" }; // roh
        Some(crate::tf!(&format!("ui.schiri.{art}"), name))
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    #[test]
    fn strenge_wirkt_auf_karten() {
        let mut w = crate::world::testwelt(7);
        let (h, a) = (0, 1);
        // find a strict and a lenient day for the same home club
        let tage: Vec<(u32, f32)> = (0..200).map(|d| (d, super::strenge(w.season, d, h))).collect();
        let streng = tage.iter().max_by(|x, y| x.1.total_cmp(&y.1)).unwrap().0;
        let locker = tage.iter().min_by(|x, y| x.1.total_cmp(&y.1)).unwrap().0;
        w.schiri_an = true;
        let karten = |w: &mut crate::world::World, d: u32| { w.day = d; (0..200).map(|_| w.play(h, a, 1, None, None).events.iter().filter(|e| e.kind >= 2).count()).sum::<usize>() };
        let (s, l) = (karten(&mut w, streng), karten(&mut w, locker));
        assert!(s as f32 > l as f32 * 1.3, "strict {s} against lenient {l}");
    }
    #[test]
    fn name_und_schalter() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let f = c.next_match().expect("a match");
        let z = c.schiri_zeile(&f).expect("a referee");
        let name = c.schiri_name(&f);
        assert!(z.contains(&name) && !c.world.players.iter().any(|p| p.name == name), "{z}");
        assert_eq!(c.schiri_name(&f), name, "the same match, the same referee");
        let teile = |n: &str| super::letztes_wort(&crate::world::Player { name: n.into(), ..c.world.players[0].clone() });
        assert_eq!((teile("Chase Jr"), teile("Ross Russell Jr."), teile("Virgil van Dijk")), (None, Some(("Ross".into(), "Russell".into())), Some(("Virgil".into(), "Dijk".into()))));
        c.set_feature("schiri", false); // roh
        assert!(c.schiri_zeile(&f).is_none());
    }
}
