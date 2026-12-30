//! Club profiles (29.12.2026): what kind of buyer and seller an AI club is. Every club gets a main and a side profile once,
//! from its strength in the world and in its league, its money and its country (or from a pack), kept in the save and never
//! drawn again. They weigh the search (kimarkt.rs), the sale of regulars and the contracts that run out. Feature
//! "vereinsprofile", numbers in vereinsprofile.toml. The market is judged by true values, never by what our scouts know.
use crate::game::Career;
use crate::mensch::zufall;
use crate::sportdirektor::{mischen, Wirkung};
use crate::world::{Player, World};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

fn f(x: &str) -> f32 { crate::regeln::f("vereinsprofile", x) } // roh

/// The profile keys of a club, kept in the save.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Vereinsprofil { pub haupt: String, pub neben: String }

#[derive(Deserialize, Debug)]
struct Ableitung { grund: f32, welt: f32, liga: f32, geld: f32, arm: f32, land: f32, ab_welt: f32, ab_liga: f32, laender: Vec<String> }
/// One profile of vereinsprofile.toml.
#[derive(Deserialize, Debug)]
pub struct Profil {
    pub gewicht: [f32; 5],
    pub alter: [f32; 2],
    potenzial: f32,
    wert: f32,
    vertrag: f32,
    laender: Vec<String>,
    typen: Vec<String>,
    pub charakter: Vec<String>,
    pub charakter_nicht: Vec<String>,
    pub verkauf: f32,
    pub risiko: f32,
    ableitung: Ableitung,
}
/// All profiles by key; one a pack or the person's copy broke is left out.
fn profile() -> &'static std::collections::BTreeMap<String, Profil> {
    static P: OnceLock<std::collections::BTreeMap<String, Profil>> = OnceLock::new();
    P.get_or_init(|| crate::regeln::wert("vereinsprofile", "profil").as_object().unwrap().iter() // roh
        .filter_map(|(k, v)| match serde_json::from_value(v.clone()) { Ok(p) => Some((k.clone(), p)), Err(e) => { crate::fl27::log(&format!("vereinsprofile {k}: {e}")); None } }).collect()) // roh
}
/// A key nobody knows any more (its pack is gone) counts as the balanced profile.
pub(crate) fn profil(k: &str) -> &'static Profil { profile().get(k).or_else(|| profile().get("ausgewogen")).unwrap_or_else(|| profile().values().next().unwrap()) } // roh

/// The numbers of [mischung] the search asks for at every candidate, millions of times a day of the window.
struct Mischung { haupt: f32, jahr: f32, alter_min: f32, land: f32, typ: f32, charakter: f32 }
fn mischung() -> &'static Mischung {
    static M: OnceLock<Mischung> = OnceLock::new();
    M.get_or_init(|| Mischung { haupt: f("mischung.haupt"), jahr: f("mischung.jahr"), alter_min: f("mischung.alter_min"), land: f("mischung.bonus_land"), typ: f("mischung.bonus_typ"), charakter: f("mischung.bonus_charakter") })
}
/// Main and side profile of a club with its country and its sporting director, ready for the search.
pub struct Paar { pub haupt: &'static Profil, pub neben: &'static Profil, land: String, direktor: Option<Wirkung> }
impl Paar {
    fn mix(&self, g: impl Fn(&'static Profil) -> f32) -> f32 { let h = mischung().haupt; h * g(self.haupt) + (1.0 - h) * g(self.neben) }
    pub fn gewicht(&self) -> [f32; 5] { std::array::from_fn(|i| self.mix(|p| p.gewicht[i])) }
    pub fn risiko(&self) -> f32 { let v = self.mix(|p| p.risiko); self.direktor.as_ref().map_or(v, |d| mischen(v, d.risiko)) }
    /// How much he is what the club looks for, 0…1: age, room to grow, price for his strength, contract that runs out.
    pub fn passt(&self, pl: &Player, season: u32) -> f32 {
        let (jahr, unten) = (mischung().jahr, mischung().alter_min);
        let (luft, billig) = (((pl.pot - pl.ovr) / 10.0).clamp(0.0, 1.0), (guenstig(pl.value, pl.ovr) / 10.0 + 0.5).clamp(0.0, 1.0));
        let verein = self.mix(|p| {
            let a = pl.age as f32;
            let alter = (1.0 - jahr * (p.alter[0] - a).max(a - p.alter[1]).max(0.0)).max(unten);
            (alter + p.potenzial * luft + p.wert * billig + p.vertrag * (pl.contract_end <= season) as u8 as f32) / (1.0 + p.potenzial + p.wert + p.vertrag)
        });
        self.direktor.as_ref().map_or(verein, |d| mischen(verein, d.passt(pl)))
    }
    /// Extra points: a market the club likes, a player type it wants, a character that suits it. Never a limit.
    pub fn bonus(&self, pl: &Player, season: u32, land: impl Fn() -> String, charaktere: bool) -> f32 {
        let m = mischung();
        let land = if self.haupt.laender.is_empty() && self.neben.laender.is_empty() && !self.direktor.as_ref().is_some_and(|d| d.hat_maerkte()) { String::new() } else { land() };
        let typ = typ_von(pl);
        let ch = charaktere.then(|| crate::mensch::grundtyp(pl.id)).flatten();
        let hat = |v: &[String], x: Option<&str>| x.is_some_and(|x| v.iter().any(|y| y == x)) as u8 as f32;
        self.mix(|p| m.land * p.laender.iter().any(|x| *x == land || x == "eigen" && land == self.land) as u8 as f32 // roh
            + m.typ * hat(&p.typen, typ)
            + m.charakter * (hat(&p.charakter, ch) - hat(&p.charakter_nicht, ch)))
            + self.direktor.as_ref().map_or(0.0, |d| d.bonus(pl, season, &land, typ, ch))
    }
}
/// His player type (wertung.rs), kept while his strength stays the same: a day of the window asks for thousands.
fn typ_von(pl: &Player) -> Option<&'static str> {
    thread_local! { static C: std::cell::RefCell<HashMap<(u32, u32), Option<u8>>> = Default::default(); }
    C.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 200_000 { c.clear(); }
        *c.entry((pl.id, pl.ovr.to_bits())).or_insert_with(|| crate::wertung::bester_typ_auf(pl, &pl.pos))
    }).map(|t| crate::wertung::typen_liste()[t as usize].id.as_str())
}
/// The height of a line through points at `x`, flat before the first and after the last.
pub fn kurve(k: &[(f32, f32)], x: f32) -> f32 {
    if x <= k[0].0 { return k[0].1; }
    k.windows(2).find(|w| x < w[1].0).map_or(k[k.len() - 1].1, |w| w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0))
}
/// Strength points more than a price suggests (value curve of a 26-year-old; estimated rule).
pub fn guenstig(wert: f64, ovr: f32) -> f32 {
    let v = wert.max(10000.0).log10() as f32;
    let curve: [(f32, f32); 10] = [(50., 4.331), (55., 4.572), (60., 5.341), (65., 6.11), (70., 6.694), (75., 7.211), (80., 7.619), (85., 7.774), (90., 8.135), (95., 8.282)];
    let mut ovr_for_value = 50.0;
    for w in curve.windows(2) {
        let ((a, fa), (b, fb)) = (w[0], w[1]);
        if v >= fa && v <= fb { ovr_for_value = a + (b - a) * (v - fa) / (fb - fa); }
        if v > fb { ovr_for_value = b; }
    }
    ovr - ovr_for_value
}

impl World {
    /// Gives every club without a profile its two: the pack's, else by strength, money and country. Who has them keeps them.
    pub fn vereinsprofile_setzen(&mut self) { self.profile_mit(crate::regeln::wert_oder("vereinsprofile", "verein").and_then(|v| v.as_object())); } // roh
    fn profile_mit(&mut self, verein: Option<&serde_json::Map<String, serde_json::Value>>) {
        if self.clubs.iter().all(|c| c.profil.is_some()) { return; }
        let paket: HashMap<String, Vec<String>> = verein.into_iter().flatten()
            .map(|(n, v)| (crate::vereinsfuehrung::norm(n), v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| profile().contains_key(*x)).map(String::from).collect())).collect();
        let rang = |v: &[f64], x: f64| v.partition_point(|y| *y < x) as f32 / (v.len().max(2) - 1) as f32;
        let sortiert = |it: &mut dyn Iterator<Item = f64>| { let mut v: Vec<f64> = it.collect(); v.sort_by(f64::total_cmp); v };
        let welt = sortiert(&mut self.clubs.iter().map(|c| c.level as f64));
        let umsatz = sortiert(&mut (0..self.clubs.len()).map(|c| self.revenue(c)));
        let ligen: Vec<Vec<f64>> = self.leagues.iter().map(|l| sortiert(&mut l.teams.iter().map(|&t| self.clubs[t].level as f64))).collect();
        for c in 0..self.clubs.len() {
            let cl = &self.clubs[c];
            if cl.profil.is_some() { continue; }
            let (w, l, g) = (rang(&welt, cl.level as f64), rang(&ligen[cl.league], cl.level as f64), rang(&umsatz, self.revenue(c)));
            let (arm, land) = ((cl.balance < self.revenue(c) * 0.1) as u8 as f32, crate::transferki::land(self, cl.league));
            let mut punkte: Vec<(f32, &String)> = profile().iter().filter(|(_, p)| w >= p.ableitung.ab_welt && l >= p.ableitung.ab_liga).map(|(k, p)| {
                let a = &p.ableitung;
                (a.grund + a.welt * w + a.liga * l + a.geld * g + a.arm * arm + a.land * a.laender.contains(&land) as u8 as f32 + f("mischung.streuung") * zufall(&["vereinsprofil", &cl.id.to_string(), k]), k) // roh
            }).collect();
            punkte.sort_by(|a, b| b.0.total_cmp(&a.0));
            let fest = paket.get(&crate::vereinsfuehrung::norm(&cl.name)).cloned().unwrap_or_default();
            let mut reihe = fest.into_iter().chain(punkte.into_iter().map(|x| x.1.clone()));
            let haupt = reihe.next().unwrap_or_default();
            let neben = reihe.find(|x| *x != haupt).unwrap_or_else(|| haupt.clone());
            self.clubs[c].profil = Some(Vereinsprofil { haupt, neben });
        }
    }
    /// Did the club go down at the last season's change?
    pub fn abgestiegen(&self, c: usize) -> bool {
        let jetzt = self.leagues[self.clubs[c].league].stufe;
        self.archiv.iter().rev().take_while(|a| a.season + 1 >= self.season).any(|a| a.season + 1 == self.season && a.tabelle.iter().any(|r| r.club == c) && self.leagues[a.liga].stufe < jetzt)
    }
    /// Without the country, for the many questions that do not need it.
    fn profilpaar(&self, c: usize) -> Paar {
        let k = self.clubs[c].profil.as_ref();
        Paar { haupt: profil(k.map_or("", |k| &k.haupt)), neben: profil(k.map_or("", |k| &k.neben)), land: String::new(), direktor: None }
    }
}

impl Career {
    /// The profile of a club as it searches the market, with its sporting director's share (feature "sportdirektoren").
    pub fn vereinsprofil(&self, c: usize) -> Paar {
        let w = &self.world;
        Paar { land: crate::transferki::land(w, w.clubs[c].league), direktor: self.sportdirektor(c).and_then(|_| Wirkung::neu(w, c)), ..w.profilpaar(c) }
    }
    /// How easily club `c` lets a regular go (1 = as every club did before the profiles).
    pub fn verkauf_lust(&self, c: usize) -> f32 {
        if !self.feature("vereinsprofile") { return 1.0; } // roh
        let verein = self.world.profilpaar(c).mix(|p| p.verkauf);
        self.direktor_lust(c).map_or(verein, |d| mischen(verein, d))
    }
    /// The chance that `p` leaves AI club `c` for free when his contract runs out: by his place in the squad, his age and
    /// the club's profile; one who has outgrown the club would rather go.
    pub fn vertrag_geht(&self, p: usize, c: usize) -> f32 {
        let v = |k: &str| f(&format!("vertrag.{k}")); // roh
        let pl = &self.world.players[p];
        let rang = self.rang_im_kader(c, p).unwrap_or(99) as f32;
        let kurve: Vec<(f32, f32)> = crate::regeln::wert("vereinsprofile", "vertrag.rang").as_array().unwrap().iter().map(|x| (x[0].as_f64().unwrap() as f32, x[1].as_f64().unwrap() as f32)).collect(); // roh
        let mut x = self::kurve(&kurve, rang);
        x *= self.verkauf_lust(c);
        if pl.age as f32 <= v("jung_bis") && pl.pot >= pl.ovr + v("jung_luft") { x *= v("jung_faktor"); }
        x += (pl.age as f32 + 1.0 - v("alt_ab")).max(0.0) * v("alt_je_jahr");
        if (pl.age as f32) < v("alt_ab") { x += ((pl.ovr - self.world.clubs[c].level - v("zu_gut_ab")).max(0.0) * v("zu_gut_je_punkt")).min(v("zu_gut_max")); }
        x.min(v(crate::id("hoechstens")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(5), 3, "Test") }

    /// Given once: a club that grows or gets rich keeps its profile, a save without the field gets the same ones at the
    /// first load, a pack's choice comes first and an unknown key in it is ignored.
    #[test]
    fn profil_bleibt() {
        let mut c = karriere();
        let n = c.world.clubs.len();
        let alle = |c: &Career| c.world.clubs.iter().map(|x| x.profil.clone().unwrap()).collect::<Vec<_>>();
        let vorher = alle(&c);
        let mut zahl: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for v in &vorher { zahl.entry(&v.haupt).or_default().0 += 1; zahl.entry(&v.neben).or_default().1 += 1; }
        eprintln!("{n} clubs, main and side: {zahl:?}");
        let mut stark: Vec<usize> = (0..n).collect();
        stark.sort_by(|a, b| c.world.clubs[*b].level.total_cmp(&c.world.clubs[*a].level));
        for &k in &stark[..25] { eprintln!("  {} {:.0}: {} / {}", c.world.clubs[k].name, c.world.clubs[k].level, vorher[k].haupt, vorher[k].neben); }
        assert!((1..=n / 12).contains(&zahl["starkaeufer"].0), "few clubs buy ready-made stars: {zahl:?}");
        assert!(zahl.len() == profile().len() && zahl.values().all(|z| z.0 <= n * 2 / 5), "every profile exists, none rules: {zahl:?}");
        for x in &mut c.world.clubs { x.level = 90.0 - x.level / 2.0; x.balance *= 5.0; }
        c.world.vereinsprofile_setzen();
        assert!(alle(&c) == vorher, "never drawn again");

        let c = karriere();
        c.save().unwrap();
        let mut alt: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(c.save_path()).unwrap()).unwrap();
        assert!(alle(&crate::game::load(&c.save_path()).unwrap()) == vorher, "kept in the save");
        for x in alt["world"]["clubs"].as_array_mut().unwrap() { x.as_object_mut().unwrap().remove("profil").unwrap(); }
        std::fs::write(c.save_path(), alt.to_string()).unwrap();
        let geladen = crate::game::load(&c.save_path()).unwrap();
        assert!(geladen.world.clubs.iter().all(|x| x.profil.is_some()), "a save from before gets them");

        let mut w = crate::world::testwelt(5);
        let paket = serde_json::json!({ w.clubs[7].name.to_uppercase(): ["jugend", "sparfuchs"], w.clubs[8].name.clone(): ["gibtsnicht"] });
        w.profile_mit(paket.as_object());
        assert_eq!(w.clubs[7].profil, Some(Vereinsprofil { haupt: "jugend".into(), neben: "sparfuchs".into() }));
        assert!(profile().contains_key(&w.clubs[8].profil.as_ref().unwrap().haupt));
    }

    /// A star does not go to a clearly weaker club of the same league, listed or not; an older man, a player of a club
    /// in debt and one who fits there may.
    #[test]
    fn star_nicht_zum_schwachen_verein() {
        let mut c = karriere();
        let (mut p, mut von, mut nach) = (0, 0, 0);
        'suche: for l in 0..c.world.leagues.len() {
            let mut t: Vec<usize> = c.world.leagues[l].teams.iter().copied().filter(|&k| k != c.own).collect();
            t.sort_by(|a, b| c.world.clubs[*b].level.total_cmp(&c.world.clubs[*a].level));
            let s = |k: usize| c.world.clubs[k].level;
            for &n in &t {
                if !(3.0..=5.5).contains(&(s(t[0]) - s(n))) { continue; }
                if let Some(&q) = c.world.clubs[t[0]].squad.iter().find(|&&q| { let u = c.world.players[q].ovr - s(n); c.world.players[q].age < 29 && (3.2..=4.8).contains(&u) && c.rang_im_kader(t[0], q).unwrap() < 11 }) { (p, von, nach) = (q, t[0], n); break 'suche; }
            }
        }
        assert_ne!(von, nach, "a case in the test world");
        c.world.clubs[von].balance = 1e8;
        for listed in [false, true] {
            c.world.players[p].listed = listed;
            assert_eq!(c.plausi_verstoss(p, Some(von), nach), Some("unplausibel"), "listed {listed}");
            assert!(c.ki_kauf_verstoss(p, von, nach, 1.0).is_some());
        }
        let probe = |t: &dyn Fn(&mut Career)| { let mut d = c.clone(); t(&mut d); d.plausi_verstoss(p, Some(von), nach) };
        assert_eq!(probe(&|d| d.world.players[p].age = 33), None, "an older man");
        assert_eq!(probe(&|d| d.world.clubs[von].balance = -1e6), None, "his club needs the money");
        assert_eq!(probe(&|d| d.world.clubs[nach].level = d.world.players[p].ovr - 1.0), None, "he fits there");
        assert_eq!(probe(&|d| { d.world.players[p].age = 33; d.world.players[p].ovr += 6.0; }), Some("unplausibel"), "far too good, whatever the reason");
        assert_eq!(probe(&|d| d.set_feature("vereinsprofile", false)), None);
    }

    /// Whose contract runs out: a star seldom, a fringe player often, never for certain either way; age and room to grow count.
    #[test]
    fn vertrag_nach_rang_und_alter() {
        let mut c = karriere();
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].youth == 0).count() >= 26 && c.world.clubs[k].profil.as_ref().unwrap().haupt == "ausgewogen").unwrap();
        let mut sq: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&q| c.world.players[q].youth == 0).collect();
        sq.sort_by(|a, b| c.world.players[*b].ovr.total_cmp(&c.world.players[*a].ovr));
        let (star, rand) = (sq[4], sq[sq.len() - 1]);
        for q in [star, rand] { c.world.players[q].age = 26; }
        let (s, r) = (c.vertrag_geht(star, k), c.vertrag_geht(rand, k));
        assert!(s > 0.0 && s < 0.2 && r > 2.5 * s && r < 1.0, "star {s}, fringe {r}");
        c.world.players[rand].age = 19; c.world.players[rand].pot = c.world.players[rand].ovr + 10.0;
        assert!(c.vertrag_geht(rand, k) < r, "a talent stays rather");
        c.world.players[star].age = 35;
        assert!(c.vertrag_geht(star, k) > s, "an old man goes rather");
    }
}
