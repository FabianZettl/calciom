//! The career of a player as stations for his profile: one line per unbroken time at a club, the real career up to summer
//! 2026 and the seasons of this save together, the parts of it (seasons, second team) as lines below. Display only.
use crate::date::START_YEAR;
use crate::realdaten::Station;
use crate::world::World;

/// The first year of this save; the real data ends in its summer.
const AB: u32 = START_YEAR as u32;

/// Clubs the career pack spells differently from the game's database, each checked against the squads of 2026 (the pack's
/// open stations of the men who play there). A list, not a rule: "Lyon" is also close to another club.
const SCHREIBWEISEN: &[(&str, &str)] = &[("AGF", "Aarhus GF"), ("Barcelona", "FC Barcelona"), ("Bayern Munich", "Bayern München"), ("Bayern Munich II", "FC Bayern München II"), ("Benfica", "SL Benfica"), ("Brest", "Stade Brestois"), ("CSKA Moscow", "CSKA Moskva"), ("Celta", "Celta de Vigo"), ("Club Brugge", "Club Brugge KV"), ("Copenhagen", "FC København"), ("D.C. United", "DC United"), ("Dynamo Makhachkala", "Dinamo Makhachkala"), ("Dynamo Moscow", "Dinamo Moskva"), ("Everton", "Everton FC"), ("Kasımpaşa", "Kasimpaşa SK"), ("Krylia Sovetov Samara", "Krylya Sovetov Samara"), ("LA Galaxy", "Los Angeles Galaxy"), ("Laval", "Stade Lavallois"), ("Lokomotiv Moscow", "Lokomotiv Moskva"), ("Lyon", "Olympique Lyonnais"), ("New York Red Bulls", "New York RB"), ("OB", "Odense Boldklub"), ("Rapid Wien", "Sportklub Rapid"), ("Real Sociedad B", "Sociedad B"), ("Red Bull Salzburg", "RB Salzburg"), ("Rennes", "Stade Rennais FC"), ("Spartak Moscow", "Spartak Moskva"), ("TSG Hoffenheim", "TSG 1899 Hoffenheim"), ("Union SG", "Union Saint Gilloise"), ("Vitória de Guimarães", "Vitória Sport Clube")]; // roh

/// A season of this save at one club.
pub struct Spielzeit { pub saison: u32, pub verein: String, pub leihe: bool, pub spiele: u32, pub tore: u32, pub note: f32, pub laeuft: bool }

/// A part of a station: a season of this save, the real years before it, or (`verein` set) time in the second or youth team.
#[derive(Debug, Clone, PartialEq)]
pub struct Teil { pub von: u32, pub bis: u32, pub saison: Option<u32>, pub laeuft: bool, pub verein: Option<String>, pub zahlen: Option<(u32, u32)>, pub note: f32 }

#[derive(Debug, Clone, PartialEq)]
pub struct Abschnitt {
    pub verein: String,
    /// The club in this world, only when it is certain.
    pub club: Option<usize>,
    pub von: u32,
    /// None: still there.
    pub bis: Option<u32>,
    pub leihe: bool,
    /// Newest first, second and youth teams last; a single one says nothing more than the station.
    pub teile: Vec<Teil>,
}
impl Abschnitt {
    /// Games and goals for the first team (None: no numbers at all), and whether a part has none (a lower bound).
    pub fn summe(&self) -> (Option<(u32, u32)>, bool) {
        let t: Vec<_> = self.teile.iter().filter(|t| t.verein.is_none()).map(|t| t.zahlen).collect();
        (t.iter().flatten().copied().reduce(|a, b| (a.0 + b.0, a.1 + b.1)), t.contains(&None))
    }
}

/// The first team's name when the name is that of a second or youth team.
fn ohne_zusatz(name: &str) -> Option<String> {
    let alter = |t: &str| t.strip_prefix("under").or(t.strip_prefix('u')).is_some_and(|z| { let z = z.trim_start_matches('-').trim_end_matches('s'); z.len() == 2 && z.chars().all(|c| c.is_ascii_digit()) }); // roh
    if let Some(r) = name.strip_prefix("Jong ").or(name.strip_suffix(" Next Gen")) { return Some(r.to_string()); } // roh
    let (r, z) = name.rsplit_once(' ')?;
    z.to_lowercase().split('/').all(|t| alter(t) || ["b", "ii", "iii", "2", "3", "reserves", "youth", "academy"].contains(&t)).then(|| r.to_string()) // roh
}

/// `club`: the club of this world by name, `paare`: (second, first) teams of the world.
pub fn zusammenfassen(echt: &[Station], saisons: &[Spielzeit], club: &dyn Fn(&str) -> Option<usize>, paare: &[(usize, usize)]) -> Vec<Abschnitt> {
    let gleich = |a: &Abschnitt, verein: &str, k: Option<usize>| match (a.club, k) { (Some(x), Some(y)) => x == y, _ => a.verein == verein };
    let mut l: Vec<Abschnitt> = vec![];
    // the seasons from this save's first on count here, never in the real data as well
    let mut echt: Vec<&Station> = echt.iter().filter(|s| s.von < AB).collect();
    echt.sort_by_key(|s| (s.von, s.bis.unwrap_or(u32::MAX)));
    for s in &echt {
        let k = club(&s.verein);
        let teil = Teil { von: s.von, bis: s.bis.unwrap_or(AB), saison: None, laeuft: false, verein: None, zahlen: s.spiele.map(|x| (x, s.tore.unwrap_or(0))), note: 0.0 };
        // the same club without a break, and nobody else in between
        let da = l.iter().rposition(|a| gleich(a, &s.verein, k) && a.leihe == s.leihe && a.bis.is_none_or(|b| b >= s.von && !echt.iter().any(|o| o.verein != s.verein && o.von >= b && o.bis.is_some_and(|x| x <= s.von))));
        match da {
            Some(i) => { l[i].bis = l[i].bis.zip(s.bis).map(|(a, b)| a.max(b)); l[i].teile.push(teil); }
            None => l.push(Abschnitt { verein: s.verein.clone(), club: k, von: s.von, bis: s.bis, leihe: s.leihe, teile: vec![teil] }),
        }
    }
    let mut letzte: Option<usize> = None;
    for z in saisons {
        let k = club(&z.verein);
        let teil = Teil { von: AB + z.saison, bis: AB + z.saison + 1, saison: Some(z.saison), laeuft: z.laeuft, verein: None, zahlen: Some((z.spiele, z.tore)), note: z.note };
        let da = match letzte {
            Some(i) => Some(i).filter(|&i| gleich(&l[i], &z.verein, k) && l[i].leihe == z.leihe),
            // into the save without leaving; a loan of the real data without an end may have become a transfer
            None => l.iter().rposition(|a| gleich(a, &z.verein, k) && a.bis.is_none_or(|b| b >= AB) && (a.leihe == z.leihe || a.leihe && a.bis.is_none())),
        };
        let i = da.unwrap_or_else(|| { l.push(Abschnitt { verein: z.verein.clone(), club: k, von: teil.von, bis: None, leihe: z.leihe, teile: vec![] }); l.len() - 1 });
        l[i].leihe = z.leihe;
        l[i].bis = if z.laeuft { None } else { Some(teil.bis) };
        l[i].teile.push(teil);
        letzte = Some(i);
    }
    // only where he is now has no end
    for (i, a) in l.iter_mut().enumerate() { if a.bis.is_none() && !(Some(i) == letzte && a.teile.last().is_some_and(|t| t.laeuft)) { a.bis = Some(a.teile.iter().map(|t| t.bis).max().unwrap_or(AB)); } }
    for a in &mut l { a.teile.reverse(); }
    // second and youth teams go below the first team when they surely belong to it
    let mut i = 0;
    while i < l.len() {
        let r = &l[i];
        let rest = ohne_zusatz(&r.verein).map(|n| crate::trainerbank::norm(&n));
        let abstand = |a: &Abschnitt| a.von.saturating_sub(r.bis.unwrap_or(0)).max(r.von.saturating_sub(a.bis.unwrap_or(u32::MAX)));
        let haupt = r.bis.and_then(|_| (0..l.len()).filter(|&j| j != i && l[j].leihe == r.leihe && abstand(&l[j]) <= 2)
            .filter(|&j| r.club.zip(l[j].club).is_some_and(|p| paare.contains(&p)) || rest.as_ref().is_some_and(|n| *n == crate::trainerbank::norm(&l[j].verein)))
            .min_by_key(|&j| abstand(&l[j])));
        let Some(j) = haupt else { i += 1; continue };
        let r = l.remove(i);
        let j = j - (j > i) as usize;
        l[j].teile.extend(r.teile.into_iter().map(|t| Teil { verein: Some(t.verein.unwrap_or_else(|| r.verein.clone())), ..t }));
    }
    l.sort_by_key(|a| (std::cmp::Reverse(a.bis.unwrap_or(u32::MAX)), std::cmp::Reverse(a.von)));
    l
}

/// Every club he was at gets a line, also without a single game (Fabian 29.12.: a half season elsewhere vanished). The
/// games come from the season records, the order and the other clubs from the list of moves.
fn alle_stationen(v: &mut Vec<Spielzeit>, zuege: &[crate::world::Wechsel], name: &dyn Fn(usize) -> String) {
    let mut alle: Vec<u32> = v.iter().map(|x| x.saison).chain(zuege.iter().map(|x| x.abs / crate::date::SEASON_DAYS)).collect();
    alle.sort_unstable();
    alle.dedup();
    let mut rest = std::mem::take(v);
    for s in alle {
        let (mut da, weiter): (Vec<_>, Vec<_>) = rest.into_iter().partition(|x| x.saison == s);
        rest = weiter;
        let mut weg: Vec<(usize, Option<bool>)> = vec![];
        for z in zuege.iter().filter(|x| x.abs / crate::date::SEASON_DAYS == s) {
            if weg.is_empty() { if let Ok(c) = usize::try_from(z.von) { weg.push((c, None)); } }
            if let Ok(c) = usize::try_from(z.nach) { if weg.last().map(|x| x.0) != Some(c) { weg.push((c, Some(z.art == 1))); } }
        }
        let laeuft = da.iter().any(|x| x.laeuft);
        let mut reihe: Vec<Spielzeit> = weg.into_iter().map(|(c, leihe)| {
            let n = name(c);
            let mut x = da.iter().position(|x| x.verein == n).map(|i| da.remove(i)).unwrap_or(Spielzeit { saison: s, verein: n, leihe: false, spiele: 0, tore: 0, note: 0.0, laeuft: false });
            if let Some(l) = leihe { x.leihe = l; }
            x
        }).collect();
        // records the moves do not know (a second team, a save before the list) stay in front
        da.append(&mut reihe);
        if laeuft { let n = da.len(); for (i, x) in da.iter_mut().enumerate() { x.laeuft = i + 1 == n; } }
        v.append(&mut da);
    }
}

impl World {
    /// The club of this name if only one carries it. No similar names: Guaraní and Guarani are two clubs.
    fn club_genau(&self, name: &str) -> Option<usize> {
        let mut i = self.clubs.iter().enumerate().filter(|c| c.1.name == name).map(|c| c.0);
        i.next().filter(|_| i.next().is_none())
    }
}
impl crate::game::Career {
    /// His stations, newest first.
    pub fn laufbahn(&self, p: usize) -> Vec<Abschnitt> {
        let (w, pl) = (&self.world, &self.world.players[p]);
        let echt = crate::realdaten::spieler(pl.id).map(|r| r.stationen.as_slice()).unwrap_or_default();
        // the pack writes his club of today a little differently ("Everton"), or two clubs share the name: the station
        // that is still running says which one it is
        let hier = usize::try_from(pl.team).ok();
        let n = hier.map(|t| crate::trainerbank::norm(&w.clubs[t].name));
        let heute: Vec<&str> = echt.iter().filter(|s| s.bis.is_none() && n.as_ref() == Some(&crate::trainerbank::norm(&s.verein))).map(|s| s.verein.as_str()).collect();
        let club = |name: &str| hier.filter(|&t| w.clubs[t].name == name || heute.contains(&name)).or_else(|| w.club_genau(name)).or_else(|| w.club_genau(SCHREIBWEISEN.iter().find(|x| x.0 == name)?.1));
        // a loan is known from the list of moves, which goes back two years
        let leihe = |k: Option<usize>, s: u32| w.wechsel.iter().rev().find(|x| x.p == p && k.is_some_and(|k| x.nach == k as i32) && x.abs / crate::date::SEASON_DAYS <= s).is_some_and(|x| x.art == 1);
        let mut v: Vec<Spielzeit> = pl.profil.laufbahn.iter().map(|(s, n, a, g, note)| Spielzeit { saison: *s, leihe: leihe(club(n), *s), verein: n.clone(), spiele: *a as u32, tore: *g as u32, note: *note, laeuft: false }).collect();
        v.extend(self.laufende_saison(p));
        alle_stationen(&mut v, &w.wechsel.iter().filter(|x| x.p == p).cloned().collect::<Vec<_>>(), &|c| w.clubs[c].name.clone());
        let mut l = zusammenfassen(echt, &v, &club, &w.zweite);
        for a in &mut l { if let Some(k) = a.club { a.verein = w.clubs[k].name.clone(); } }
        l
    }
    /// The running season per club, his club of today last (also without a game yet).
    pub fn laufende_saison(&self, p: usize) -> Vec<Spielzeit> {
        let (w, pl) = (&self.world, &self.world.players[p]);
        let Ok(t) = usize::try_from(pl.team) else { return vec![] };
        let name = &w.clubs[t].name;
        let mut v: Vec<Spielzeit> = self.saison_stationen(p).into_iter().map(|(saison, verein, a, g, note)| Spielzeit { saison, leihe: false, laeuft: false, verein, spiele: a as u32, tore: g as u32, note }).collect();
        if v.last().is_none_or(|x| x.verein != *name) { v.push(Spielzeit { saison: w.season, verein: name.clone(), leihe: false, spiele: 0, tore: 0, note: pl.avg_rating(), laeuft: false }); }
        let x = v.last_mut().unwrap();
        (x.leihe, x.laeuft) = (pl.leihe.is_some(), true);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(verein: &str, von: u32, bis: Option<u32>, spiele: Option<u32>, tore: u32, leihe: bool) -> Station { Station { verein: verein.into(), von, bis, spiele, tore: spiele.map(|_| tore), leihe, ..Default::default() } }
    fn sz(saison: u32, verein: &str, spiele: u32, tore: u32, laeuft: bool) -> Spielzeit { Spielzeit { saison, verein: verein.into(), leihe: false, spiele, tore, note: 6.5, laeuft } }
    /// Arsenal 0, West Ham 1, Castilla 2, Real Madrid 3; every other name is unknown.
    fn club(n: &str) -> Option<usize> { ["Arsenal FC", "West Ham United", "Real Madrid Castilla", "Real Madrid CF"].iter().position(|x| *x == n) }
    fn kurz(l: &[Abschnitt]) -> Vec<(&str, u32, Option<u32>, Option<(u32, u32)>)> { l.iter().map(|a| (a.verein.as_str(), a.von, a.bis, a.summe().0)).collect() }

    #[test]
    fn eine_zeile_je_station_mit_u23_darunter() {
        // Declan Rice in the first season
        let echt = [st("West Ham United U23", 2016, Some(2018), Some(3), 0, false), st("West Ham United", 2016, Some(2023), Some(245), 15, false), st("Arsenal FC", 2023, None, Some(158), 21, false)];
        let l = zusammenfassen(&echt, &[sz(0, "Arsenal FC", 21, 0, true)], &club, &[]);
        assert_eq!(kurz(&l), [("Arsenal FC", 2023, None, Some((179, 21))), ("West Ham United", 2016, Some(2023), Some((245, 15)))]);
        assert_eq!((l[0].club, l[0].teile[0].saison, l[0].teile[1].zahlen), (Some(0), Some(0), Some((158, 21))));
        assert_eq!(l[1].teile[1].verein.as_deref(), Some("West Ham United U23"));
        // nothing lost, nothing twice: the lines add up to the career total below the table
        let alle: u32 = l.iter().flat_map(|a| &a.teile).filter_map(|t| t.zahlen).map(|z| z.0).sum();
        assert_eq!(alle, crate::realdaten::gesamt(&echt, &[], (21, 0)).0);
    }
    #[test]
    fn rueckkehr_ist_eine_neue_station() {
        let echt = [st("Arsenal FC", 2015, Some(2018), Some(50), 1, false), st("West Ham United", 2018, Some(2021), Some(60), 2, false), st("Arsenal FC", 2021, None, Some(70), 3, false)];
        // still there in season 0 and 1, away in 2, back in 3
        let s = [sz(0, "Arsenal FC", 30, 1, false), sz(1, "Arsenal FC", 31, 1, false), sz(2, "West Ham United", 32, 1, false), sz(3, "Arsenal FC", 5, 0, true)];
        let l = zusammenfassen(&echt, &s, &club, &[]);
        assert_eq!(kurz(&l), [("Arsenal FC", 2029, None, Some((5, 0))), ("West Ham United", 2028, Some(2029), Some((32, 1))), ("Arsenal FC", 2021, Some(2028), Some((131, 5))), ("West Ham United", 2018, Some(2021), Some((60, 2))), ("Arsenal FC", 2015, Some(2018), Some((50, 1)))]);
        // half a season away and back the same year
        let echt = [st("Arsenal FC", 2015, Some(2018), Some(1), 0, false), st("Genoa", 2018, Some(2018), Some(1), 0, false), st("Arsenal FC", 2018, Some(2020), Some(1), 0, false)];
        assert_eq!(zusammenfassen(&echt, &[], &club, &[]).len(), 3);
        // the source splits one time at the club in two
        let echt = [st("Arsenal FC", 2015, Some(2018), Some(1), 0, false), st("Arsenal FC", 2018, Some(2020), Some(2), 0, false)];
        assert_eq!(kurz(&zusammenfassen(&echt, &[], &club, &[])), [("Arsenal FC", 2015, Some(2020), Some((3, 0)))]);
    }
    /// A half season away without a game is a line of its own.
    #[test]
    fn jede_station_auch_ohne_spiel() {
        let z = |von, nach, abs, art| crate::world::Wechsel { p: 0, von, nach, abs, fee: 0.0, art, grund: 0 };
        let mut v = vec![sz(0, "Arsenal FC", 5, 0, true)];
        // City first, Arsenal in winter
        alle_stationen(&mut v, &[z(3, 1, 40, 0), z(1, 0, 190, 0)], &|c| ["Arsenal FC", "City", "x", "Old"][c].to_string());
        assert_eq!(v.iter().map(|x| (x.verein.as_str(), x.spiele, x.laeuft)).collect::<Vec<_>>(), [("Old", 0, false), ("City", 0, false), ("Arsenal FC", 5, true)]);
    }
    #[test]
    fn leihen_bleiben_eigene_stationen() {
        let echt = [st("Arsenal FC", 2020, None, Some(40), 1, false), st("Genoa", 2022, Some(2023), Some(30), 2, true)];
        let mut weg = sz(0, "West Ham United", 20, 0, true);
        weg.leihe = true;
        let l = zusammenfassen(&echt, &[weg], &club, &[]);
        // on loan now: the time at his own club stops, it does not run on
        assert_eq!(l.iter().map(|a| (a.verein.as_str(), a.von, a.bis, a.leihe)).collect::<Vec<_>>(), [("West Ham United", 2026, None, true), ("Arsenal FC", 2020, Some(2026), false), ("Genoa", 2022, Some(2023), true)]);
        // on loan first, bought later: two lines; an open loan of the source that is a transfer today: one
        let l = zusammenfassen(&[st("Arsenal FC", 2025, Some(2026), Some(10), 0, true)], &[sz(0, "Arsenal FC", 5, 0, true)], &club, &[]);
        assert_eq!(l.iter().map(|a| a.leihe).collect::<Vec<_>>(), [false, true]);
        let l = zusammenfassen(&[st("Arsenal FC", 2020, None, Some(234), 0, true)], &[sz(0, "Arsenal FC", 5, 0, true)], &club, &[]);
        assert_eq!((l.len(), l[0].leihe, l[0].summe().0), (1, false, Some((239, 0))));
    }
    #[test]
    fn zweite_mannschaft_nur_wenn_sicher() {
        let echt = [st("Real Madrid Castilla", 2014, Some(2017), Some(62), 5, false), st("Real Madrid CF", 2014, Some(2017), Some(2), 0, false), st("Willem II", 2017, Some(2018), Some(9), 0, false), st("Jong Ajax", 2018, Some(2019), Some(8), 0, false)];
        // Castilla has no suffix, only the world knows; Willem II is a club, and he was never in Ajax's first team
        assert_eq!(kurz(&zusammenfassen(&echt, &[], &club, &[(2, 3)])), [("Jong Ajax", 2018, Some(2019), Some((8, 0))), ("Willem II", 2017, Some(2018), Some((9, 0))), ("Real Madrid CF", 2014, Some(2017), Some((2, 0)))]);
        assert_eq!(zusammenfassen(&echt, &[], &club, &[]).len(), 4);
        for (n, r) in [("Arsenal U21", "Arsenal"), ("Porto U-23", "Porto"), ("Leeds United Under-21s", "Leeds United"), ("Stoke City U23/U21", "Stoke City"), ("FC Porto B", "FC Porto"), ("Juventus Next Gen", "Juventus")] { assert_eq!(ohne_zusatz(n).as_deref(), Some(r)); }
        for n in ["Arsenal FC", "Schalke 04", "Racing Club", "Udinese"] { assert_eq!(ohne_zusatz(n), None); }
    }
    /// The real data must stop where the save begins; a pack that goes on would count the same games twice.
    #[test]
    fn echte_jahre_und_spielstand_ueberschneiden_sich_nicht() {
        let echt = [st("Arsenal FC", 2023, Some(2026), Some(158), 21, false), st("Arsenal FC", 2026, None, Some(21), 0, false)];
        assert_eq!(kurz(&zusammenfassen(&echt, &[sz(0, "Arsenal FC", 21, 0, true)], &club, &[])), [("Arsenal FC", 2023, None, Some((179, 21)))]);
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        for s in c.world.players.iter().filter_map(|p| crate::realdaten::spieler(p.id)).flat_map(|r| &r.stationen) { assert!(s.von < AB && s.bis.is_none_or(|b| b <= AB), "{} {}–{:?}", s.verein, s.von, s.bis); }
    }
    #[test]
    fn verein_ohne_nummer() {
        // the same unknown name is one station, without a link; no numbers stay no numbers, or a lower bound
        let l = zusammenfassen(&[st("Šamorín", 2024, Some(2025), None, 0, false), st("Šamorín", 2025, None, None, 0, false)], &[], &club, &[]);
        assert_eq!((l.len(), l[0].club, l[0].bis, l[0].summe()), (1, None, Some(2026), (None, true)));
        let l = zusammenfassen(&[st("Šamorín", 2025, None, None, 0, false)], &[sz(0, "Šamorín", 4, 1, true)], &club, &[]);
        assert_eq!(l[0].summe(), (Some((4, 1)), true));
    }
    #[test]
    fn verein_nur_bei_eindeutigem_namen() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let q = c.world.clubs[1].squad[0];
        // an id no pack knows: with the packs he would bring a real career of his own
        c.world.players[q].id = u32::MAX;
        let (eins, zwei) = (c.world.clubs[1].name.clone(), c.world.clubs[2].name.clone());
        c.world.players[q].profil.laufbahn = vec![(0, zwei.clone(), 10, 1, 6.5), (1, eins.clone(), 11, 1, 6.5)];
        c.world.season = 2;
        let l = c.laufbahn(q);
        assert_eq!((l[0].club, l[0].von, l[0].bis, l[1].club), (Some(1), 2027, None, Some(2)));
        // two clubs with this name: his own is still certain, the former one is not
        c.world.clubs[3].name = zwei;
        c.world.clubs[4].name = eins;
        let l = c.laufbahn(q);
        assert_eq!((l[0].club, l[1].club), (Some(1), None));
        // the pack's spelling leads to the club of the game, and is shown as the game writes it
        let k = c.world.clubs.iter().position(|x| x.name == SCHREIBWEISEN[0].1).unwrap_or(5);
        c.world.clubs[k].name = SCHREIBWEISEN[0].1.into();
        c.world.players[q].profil.laufbahn[0].1 = SCHREIBWEISEN[0].0.into();
        let a = c.laufbahn(q).pop().unwrap();
        assert_eq!((a.club, a.verein.as_str()), (Some(k), SCHREIBWEISEN[0].1));
        // retired: no running season, every station has its end
        c.world.players[q].team = -2;
        assert!(c.laufbahn(q).iter().all(|a| a.bis.is_some()));
    }
}
