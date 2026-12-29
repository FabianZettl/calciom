//! The staff goes on living: they get better with experience up to what is in them, contracts can be extended and are
//! warned about before they run out (scouts too), and bigger clubs ask for the good ones. Numbers in personal.toml
//! [leben]. Real people never get worse here and nothing is said about their character. Switch "stab_lebt" for growth and
//! offers; warnings and extensions always work.
use crate::game::*;
use crate::inhalt::t;
use crate::mensch::zufall;
use crate::personal::{gehalt, rollen_de_t};
use crate::world::{money, round_money};
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("personal", &format!("leben.{k}")) }
fn warnung_tage() -> Vec<u32> { crate::mensch::arr("personal", "leben.warnung_tage").iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect() }
const JAHR: u32 = crate::date::SEASON_DAYS;

/// What a member of the staff brings along beyond his contract (`pot` 0: not looked at yet).
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Leben {
    pub pot: f32,
    /// His ability when he came, and the day (abs) of it.
    pub start: f32,
    pub seit: u32,
    /// We insisted on his contract when a bigger club asked: the next one costs more.
    pub bestanden: bool,
}

impl Career {
    /// Contract end and yearly salary of someone on the staff or among the scouts.
    fn stab_vertrag(&self, name: &str) -> Option<(u32, f64)> {
        self.stab.iter().find(|s| s.name == name).map(|s| (s.bis, s.gehalt))
            .or_else(|| self.scouts.iter().find(|s| s.name == name).and_then(|s| s.p.as_ref()).map(|p| (p.bis, p.gehalt)))
    }
    /// The salary he wants for a new contract: what his ability is worth today, never less than now.
    pub fn stab_wunsch(&self, name: &str) -> f64 {
        if let Some(s) = self.stab.iter().find(|s| s.name == name) {
            return round_money((s.gehalt - self.stab_alt_von(name, s.bis)).max(self.stab_gehalt(s.rolle, s.f)) * if s.leben.bestanden { 1.0 + r("bestanden_aufschlag") as f64 } else { 1.0 });
        }
        self.scouts.iter().find(|s| s.name == name).and_then(|s| s.p.as_ref()).map_or(0.0, |p| (p.gehalt - self.stab_alt_von(name, p.bis)).max(self.scout_gehalt(&p.f)))
    }
    /// Can his contract be extended now (it runs for about a year or less)?
    pub fn stab_verlaengerbar(&self, name: &str) -> bool { self.stab_vertrag(name).is_some_and(|(bis, _)| bis > 0 && bis.saturating_sub(self.abs()) <= r("verlaengern_ab_tage") as u32) }
    /// A new contract on top of the running one for `lohn` a year.
    pub fn stab_verlaengern(&mut self, name: &str, lohn: f64) {
        let dazu = r(crate::id("jahre")) as u32 * JAHR;
        let abs = self.abs();
        if let Some(s) = self.stab.iter_mut().find(|s| s.name == name) { s.bis = s.bis.max(abs) + dazu; s.gehalt = lohn; s.leben.bestanden = false; }
        else if let Some(p) = self.scouts.iter_mut().find(|s| s.name == name).and_then(|s| s.p.as_mut()) { p.bis = p.bis.max(abs) + dazu; p.gehalt = lohn; }
        self.grund(name, t("ui.stab.verlaengert"), 0.0, &crate::tf!("ui.stab.verlaengert_grund", crate::world::lohn(lohn)));
    }
    /// He leaves the staff: when the first assistant goes, the best one left takes his place.
    pub fn stab_weg(&mut self, name: &str) {
        let Some(i) = self.stab.iter().position(|s| s.name == name) else { return };
        let s = self.stab.remove(i);
        if s.rolle == 1 && s.name == self.co_name { if let Some(n) = self.stab.iter().filter(|x| x.rolle == 1).max_by(|a, b| a.f.total_cmp(&b.f)).map(|x| x.name.clone()) { self.co_name = n; } }
    }
    /// Everybody whose contract ends within `tage` days: (name, days left).
    fn stab_laeuft_aus(&self, tage: u32) -> Vec<(String, u32)> {
        let abs = self.abs();
        self.stab.iter().map(|s| (s.name.clone(), s.bis)).chain(self.scouts.iter().filter_map(|s| s.p.as_ref().map(|p| (s.name.clone(), p.bis))))
            .filter(|x| x.1 > abs && x.1 - abs <= tage).map(|(n, b)| (n, b - abs)).collect()
    }
    /// Daily: a warning when contracts come close to their end, one message for all of them, twice before it is too late.
    pub fn stab_tag(&mut self) {
        if self.fired { return; }
        let warn = warnung_tage();
        if !warn.iter().any(|&w| self.stab_laeuft_aus(w).iter().any(|x| x.1 == w)) { return; }
        let wer = self.stab_laeuft_aus(warn.iter().copied().max().unwrap_or(0));
        let rolle = |c: &Career, n: &str| c.stab.iter().find(|s| s.name == n).map_or(t("ui.auftrag.scout"), |s| rollen_de_t()[s.rolle as usize % 5]);
        let abs = self.abs();
        let zeilen: Vec<String> = wer.iter().map(|(n, tage)| {
            let b = abs + tage;
            crate::tf!("ui.stab.warnung.zeile", n, rolle(self, n), crate::date::short(b / JAHR, b % JAHR), crate::world::lohn(self.stab_vertrag(n).map_or(0.0, |x| x.1)), crate::world::lohn(self.stab_wunsch(n)))
        }).collect();
        for m in self.inbox.iter_mut() { if !m.done && matches!(&m.action, Action::Wahl { art, .. } if art == "stab:warnung") { m.done = true; m.read = true; } }
        let opts = vec![(crate::id("alle").to_string(), crate::tf!("ui.stab.warnung.alle", r(crate::id("jahre")) as u32)), (crate::id("spaeter").to_string(), t("ui.stab.warnung.spaeter").to_string())];
        let key = self.vkey("ui.stab.warnung.text", &wer[0].0);
        let titel = if wer.len() == 1 { crate::tf!("ui.stab.warnung.titel_einer", wer[0].0.clone()) } else { crate::tf!("ui.stab.warnung.titel", wer.len()) };
        self.msg(1, t("ui.menu.verein"), &titel, &format!("{}\n\n{}", t(&key), zeilen.join(crate::id("\n"))), Action::Wahl { art: "stab:warnung".into(), bezug: vec![], optionen: opts });
        let frist = abs + wer.iter().map(|x| x.1).min().unwrap_or(1).min(r("antwort_tage") as u32);
        self.inbox[0].frist = frist;
    }
    /// Monthly: experience makes them better, and a bigger club may ask for one of the good ones.
    pub fn stab_leben_monat(&mut self) {
        if !self.feature("stab_lebt") || self.fired { return; }
        let abs = self.abs();
        let mut besser = vec![];
        for s in self.stab.iter_mut() {
            let l = &mut s.leben;
            if l.pot <= 0.0 {
                let z = zufall(&[crate::id("stabpot"), &s.name]);
                (l.pot, l.start, l.seit) = ((s.f + r("luft_von") + (r("luft_bis") - r("luft_von")) * z).min(95.0).max(s.f), s.f, abs);
            }
            let alt = s.f.round();
            // the closer to his best, the slower
            s.f += ((l.pot - s.f).max(0.0) * r("wachstum_jahr") / 12.0).min(r("wachstum_hoechstens") / 12.0);
            if s.f.round() > alt { besser.push((s.name.clone(), s.rolle)); }
        }
        for (n, rolle) in besser { self.grund(&n, rollen_de_t()[rolle as usize % 5], 1.0, t("ui.stab.erfahrung")); }
        self.stab_abwerbung();
    }
    fn stab_abwerbung(&mut self) {
        let abs = self.abs();
        if abs < self.stab_abwerbung_zuletzt + r("abwerbung_pause_tage") as u32 { return; }
        let monat = (crate::date::seit_start(abs) / 30).to_string();
        let ruf = self.club().rep;
        let kand: Vec<usize> = (0..self.stab.len()).filter(|&i| {
            let s = &self.stab[i];
            s.f >= r("abwerbung_ab") && abs >= s.leben.seit + r("abwerbung_ruhe_tage") as u32 && s.bis > abs + 30
                && zufall(&[crate::id("stababwerbung"), &s.name, &monat]) < r("abwerbung_monat") + r("abwerbung_je_punkt") * (s.f - r("abwerbung_ab"))
        }).collect();
        let Some(&i) = kand.iter().max_by(|a, b| self.stab[**a].f.total_cmp(&self.stab[**b].f)) else { return };
        let land = self.world.leagues[self.league()].land.clone();
        let mut zu: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && self.world.clubs[c].rep >= ruf + r("abwerbung_ruf")).collect();
        let nah: Vec<usize> = zu.iter().copied().filter(|&c| self.world.leagues[self.world.clubs[c].league].land == land).collect();
        if !nah.is_empty() { zu = nah; }
        if zu.is_empty() { return; }
        let c = zu[(zufall(&[crate::id("stabverein"), &self.stab[i].name, &monat]) * zu.len() as f32) as usize % zu.len()];
        let s = self.stab[i].clone();
        let mehr = round_money(self.stab_wunsch(&s.name) * (1.0 + r("abwerbung_aufschlag") as f64));
        let geld = round_money((s.gehalt * (s.bis - abs) as f64 / JAHR as f64 * r("abwerbung_entschaedigung") as f64).max(10_000.0));
        let cn = self.world.clubs[c].name.clone();
        let rolle = rollen_de_t()[s.rolle as usize % 5];
        self.stab_abwerbung_zuletzt = abs;
        let key = self.vkey("ui.stab.abwerbung.text", &s.name);
        let text = format!("{}\n\n{}", crate::tf!(&key, cn.clone(), s.name.clone(), rolle), crate::tf!("ui.stab.abwerbung.lage", crate::date::short(s.bis / JAHR, s.bis % JAHR), format!("{:.0}", s.f), crate::world::lohn(s.gehalt)));
        let opts = vec![(crate::id("halten").to_string(), crate::tf!("ui.stab.abwerbung.halten", crate::world::lohn(mehr), r(crate::id("jahre")) as u32)), (crate::id("gehen").to_string(), crate::tf!("ui.stab.abwerbung.gehen", money(geld))), (crate::id("spaeter").to_string(), t("ui.stab.abwerbung.bestehen").to_string())];
        self.msg(1, &cn, &crate::tf!("ui.stab.abwerbung.titel", cn, s.name.clone()), &text, Action::Wahl { art: format!("stab:abwerbung:{c}:{mehr:.0}:{geld:.0}:{}", s.name), bezug: vec![], optionen: opts });
        self.inbox[0].frist = abs + r("antwort_tage") as u32;
        self.inbox[0].vereine = vec![c];
    }
    pub fn stab_antwort(&mut self, sub: &str, key: &str) -> String {
        if sub == "warnung" {
            if key != "alle" { return t("ui.stab.warnung.spaeter_ok").into(); }
            let wer = self.stab_laeuft_aus(warnung_tage().into_iter().max().unwrap_or(0));
            for (n, _) in &wer { let l = self.stab_wunsch(n); self.stab_verlaengern(n, l); }
            return crate::tf!("ui.stab.warnung.ok", wer.len());
        }
        let x: Vec<&str> = sub.splitn(5, ':').collect();
        let (Some(Ok(c)), Some(Ok(mehr)), Some(Ok(geld)), Some(&name)) = (x.get(1).map(|x| x.parse::<usize>()), x.get(2).map(|x| x.parse::<f64>()), x.get(3).map(|x| x.parse::<f64>()), x.get(4)) else { return String::new() };
        if !self.stab.iter().any(|s| s.name == name) || c >= self.world.clubs.len() { return t("ui.stab.nicht_mehr_da").into(); }
        let cn = self.world.clubs[c].name.clone();
        match key {
            "halten" => { self.stab_verlaengern(name, mehr); crate::tf!("ui.stab.abwerbung.bleibt", name) }
            "gehen" => {
                self.book(t("ui.stab.abwerbung.buchung"), geld);
                self.world.clubs[c].balance -= geld;
                self.stab_weg(name);
                self.grund(name, t("ui.stab.weg"), 0.0, &crate::tf!("ui.stab.abwerbung.geht", name, cn.clone()));
                crate::tf!("ui.stab.abwerbung.geht", name, cn)
            }
            _ => { if let Some(s) = self.stab.iter_mut().find(|s| s.name == name) { s.leben.bestanden = true; } crate::tf!("ui.stab.abwerbung.bestanden", name) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); c.stab_an(); c }
    #[test]
    fn erfahrung_bis_zur_grenze_nie_schlechter() {
        let mut c = karriere();
        let vor: Vec<f32> = c.stab.iter().map(|s| s.f).collect();
        for m in 0..12 { c.world.day = m * 30; c.stab_leben_monat(); }
        let jahr: Vec<f32> = c.stab.iter().zip(&vor).map(|(s, v)| s.f - v).collect();
        assert!(jahr.iter().all(|&d| (0.0..=r("wachstum_hoechstens") + 0.01).contains(&d)) && jahr.iter().any(|&d| d > 0.3), "{jahr:?}");
        for _ in 0..600 { c.stab_leben_monat(); }
        assert!(c.stab.iter().all(|s| s.f <= s.leben.pot + 0.01 && s.f <= 95.0));
        let mut aus = karriere();
        aus.set_feature("stab_lebt", false);
        for _ in 0..12 { aus.stab_leben_monat(); }
        assert_eq!(aus.stab.iter().map(|s| s.f).collect::<Vec<_>>(), vor);
    }
    #[test]
    fn warnung_verlaengern_und_wechsel_des_co_trainers() {
        let mut c = karriere();
        let ende = c.stab[0].bis;
        let gehe = |c: &mut Career, abs: u32| { c.world.season = abs / JAHR; c.world.day = abs % JAHR; };
        let offen = |c: &Career| c.inbox.iter().filter(|m| !m.done && m.action_art() == Some("stab")).count();
        gehe(&mut c, ende - 121);
        c.stab_tag();
        assert_eq!(offen(&c), 0);
        gehe(&mut c, ende - 120);
        c.stab_tag();
        assert_eq!(offen(&c), 1, "one message for all");
        assert!(c.stab.iter().all(|s| c.inbox[0].body.contains(&s.name)));
        gehe(&mut c, ende - 30);
        c.stab_tag();
        assert_eq!(offen(&c), 1, "the second warning replaces the first");
        c.answer(0, true, 0);
        assert!(c.stab.iter().all(|s| s.bis == ende + r("jahre") as u32 * JAHR && s.gehalt >= c.stab_gehalt(s.rolle, s.f)));
        // the first assistant leaves: the other one takes his place
        let alt = c.co_name.clone();
        let mut zweiter = c.stab.iter().find(|s| s.rolle == 1).unwrap().clone();
        zweiter.name = "Second Man".into(); // roh
        c.stab.push(zweiter);
        c.stab_weg(&alt);
        assert_eq!(c.co_name, "Second Man");
    }
    #[test]
    fn abwerbung_halten_gehen_bestehen() {
        for (k, bleibt) in [(0u8, true), (1, false), (2, true)] {
            let mut c = karriere();
            let eigen = c.own;
            c.world.clubs[eigen].rep = 30.0;
            c.world.clubs[eigen + 1].rep = 80.0;
            for s in c.stab.iter_mut() { s.f = 80.0; }
            let mut n = 0;
            for m in 0..20 {
                c.world.season = m / 12; c.world.day = (m % 12) * 30;
                c.stab_leben_monat();
                n = c.inbox.iter().filter(|m| m.action_art() == Some("stab")).count();
                if n > 0 { break; }
            }
            assert_eq!(n, 1, "a bigger club asks within two years");
            let Action::Wahl { art, .. } = c.inbox[0].action.clone() else { unreachable!() };
            let name = art.rsplit(':').next().unwrap().to_string();
            let (geld, lohn) = (c.club().balance, c.stab_vertrag(&name).unwrap().1);
            c.answer(0, true, k);
            assert_eq!(c.stab.iter().any(|s| s.name == name), bleibt);
            match k {
                0 => assert!(c.stab_vertrag(&name).unwrap().1 > lohn),
                1 => assert!(c.club().balance > geld),
                _ => { let s = c.stab.iter().find(|s| s.name == name).unwrap(); assert!(s.leben.bestanden && s.gehalt == lohn); }
            }
        }
    }
    #[test]
    fn alter_stand_laedt() {
        let c = karriere();
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("stab_abwerbung_zuletzt").unwrap();
        for s in v["stab"].as_array_mut().unwrap() { s.as_object_mut().unwrap().remove("leben").unwrap(); }
        let mut alt: Career = serde_json::from_value(v).unwrap();
        alt.stab_leben_monat();
        assert!(alt.stab.iter().all(|s| s.leben.pot >= s.f));
    }
    /// A small club that keeps everybody for a season, whatever they ask, against the same season with the switch off:
    /// the staff costs a little more, the club does not go broke over it.
    #[test]
    fn kleiner_verein_haelt_alle_ein_jahr() {
        let lauf = |an: bool| {
            let w = crate::world::testwelt(5);
            let klein = (0..w.clubs.len()).filter(|&c| w.leagues[w.clubs[c].league].detail <= 1 && w.erste_von(c).is_none() && w.clubs[c].squad.len() > 20).min_by(|&a, &b| w.clubs[a].rep.total_cmp(&w.clubs[b].rep)).unwrap();
            let mut c = Career::new(w, klein, "Test");
            if !an { c.set_feature("stab_lebt", false); }
            c.stab_an();
            c.auto_lineup();
            // good people for the size of the club, their contracts end during the season
            for s in c.stab.iter_mut() { s.f = 70.0; if an { s.bis = 231; } }
            let vor: f64 = c.stab.iter().map(|s| s.gehalt).sum();
            let (mut kasse, mut fragen) = (0.0, 0);
            for _ in 0..364 {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                (c.ultimatum, c.mensch.vorstand) = (None, 60.0);
                while let Some((i, k)) = c.inbox.iter().enumerate().find_map(|(i, m)| if let (false, Action::Wahl { art, optionen, .. }) = (m.done, &m.action) { art.starts_with("stab:").then(|| (i, optionen.iter().position(|o| o.0 == "alle" || o.0 == "halten").unwrap_or(0))) } else { None }) { c.answer(i, true, k as u8); fragen += 1; }
                if c.world.day == 363 { kasse = c.club().balance - c.book.iter().filter(|x| x.0.starts_with("Ausbau")).map(|x| x.1).sum::<f64>(); break; } // roh
                c.end_day().unwrap();
            }
            let nach: f64 = c.stab.iter().map(|s| s.gehalt).sum();
            eprintln!("{} switch {an}: staff {:.0}k -> {:.0}k a year ({} people), {fragen} answers, balance {:.2}M, wages {:.2}M", c.club().name, vor / 1e3, nach / 1e3, c.stab.len(), kasse / 1e6, c.gehaelter() / 1e6); // roh
            (nach, kasse, c.gehaelter(), c.stab.len(), fragen)
        };
        let (mit, ohne) = std::thread::scope(|s| { let a = s.spawn(|| lauf(true)); let b = s.spawn(|| lauf(false)); (a.join().unwrap(), b.join().unwrap()) });
        assert!(mit.0 < mit.2 * 0.5, "staff {} against the squad's wages {}", mit.0, mit.2);
        assert!(mit.1 > ohne.1 - ohne.1.abs() * 0.25 - 1e6, "balance {} against {}", mit.1, ohne.1);
        assert!(mit.3 >= ohne.3 && mit.4 > 0 && mit.0 > ohne.0, "everybody extended: {} people, {} answers", mit.3, mit.4);
    }
}
