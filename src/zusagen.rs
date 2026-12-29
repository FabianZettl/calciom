//! Everything the coach has given his word on, in one list: players, the public, the board, a parent. Nothing is stored
//! here: the promises stay where they are decided (mensch, medien, krise, umfeld, vertragsanfrage, wechselmarkt), and
//! the consequences named are the numbers those places really book.
use crate::game::{Action, Career};
use crate::inhalt::t;
use crate::regeln::{f, f_oder};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lage { Offen, Gut, Neutral, Gehalten, Gebrochen }

pub struct Zusage {
    pub wem: String,
    pub pid: Option<usize>,
    pub was: String,
    /// The day it is decided (abs), for the order; None without a deadline.
    pub frist: Option<u32>,
    pub frist_text: String,
    pub lage: Lage,
    pub stand: String,
    pub folge: String,
    /// The message it came from starts with this kind (Action::Wahl), for the click.
    pub meldung: &'static str,
}

/// Climate numbers in words, only those that move.
fn wirkung(fans: f32, medien: f32, vorstand: f32, moral: f32) -> String {
    let z = |x: f32, n: String| (x != 0.0).then(|| format!("{n} {x:+.0}"));
    [z(vorstand, t("klima.praesidium").into()), z(fans, t("klima.fans").into()), z(medien, t("klima.medien").into()), z(moral, t("ui.zusagen.moral").into())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}
fn datum(abs: u32) -> String { crate::date::short(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS) }
fn jahr(vertrag: u32) -> String { (crate::date::START_YEAR as u32 + vertrag + 1).to_string() }

impl Career {
    /// All promises, open ones by deadline, the ones decided lately at the end.
    pub fn zusagen(&self) -> Vec<Zusage> {
        let abs = self.abs();
        let name = |p: usize| self.world.players[p].name.clone();
        let hier = |p: usize| self.world.players[p].team == self.own as i32;
        let saisonende = (self.world.season + 1) * crate::date::SEASON_DAYS - 1;
        let klima = |basis: &str, moral: bool| { let k = |s: &str| f_oder(if basis.starts_with("zusage_verein") { "gespraeche" } else { "medien" }, &format!("{basis}.{s}"), 0.0); wirkung(k("fanstimmung"), k("medienbild"), k("vorstandsvertrauen"), if moral { k("moral") } else { 0.0 }) }; // roh
        let mut l: Vec<Zusage> = vec![];
        // players (mensch.rs): conversations, stories, loans, wishes
        for v in &self.mensch.versprechen {
            if v.stand == 3 || (v.stand > 0 && abs >= v.entschieden + f("gespraeche", "uebersicht.entschieden_tage") as u32) { continue; }
            let pl = &self.world.players[v.pid];
            let stand = match v.art.as_str() {
                "spielzeit" => crate::tf!("ui.zusagen.stand.spielzeit", format!("{:.0}", self.zusage_spielzeit(v.pid) * 100.0), format!("{:.0}", f("gespraeche", "versprechen.spielzeit_anteil") * 100.0)),
                "rolle" => crate::tf!("ui.zusagen.stand.rolle", crate::mensch::rolle_name(pl.ps.rolle), crate::mensch::rolle_name(3)),
                "vertrag" => crate::tf!("ui.zusagen.stand.vertrag", jahr(pl.contract_end)),
                "gehalt" => crate::tf!("ui.zusagen.stand.gehalt", crate::world::money(pl.wage), crate::world::money(v.basis * f("gespraeche", "versprechen.gehalt_anstieg") as f64)),
                _ => t("ui.zusagen.stand.freigabe").into(),
            };
            let g = |k: &str| f("gespraeche", &format!("motor.{k}"));
            let mut folge = crate::tf!("ui.zusagen.folge.spieler", format!("{:+.0}", g("beziehung_gebrochen")), format!("{:+.0}", g("vertrauen_gebrochen") * v.gewicht), format!("{:+.0}", -f("entwicklung", "moral.zusage_gebrochen")));
            if v.art == crate::id("freigabe") { folge = format!("{} {folge}", t("ui.zusagen.folge.freigabe")); }
            let lage = match v.stand { 1 => Lage::Gehalten, 2 => Lage::Gebrochen, _ if self.versprechen_erfuellt(v) => Lage::Gut, _ => Lage::Offen };
            l.push(Zusage { wem: pl.name.clone(), pid: Some(v.pid), was: t(&format!("ui.zusage.art.{}", v.art)).into(), frist: Some(v.frist), frist_text: datum(v.frist), lage, stand, folge, meldung: "" });
        }
        // the public (medien.rs)
        if self.feature("medien") { // roh
            for (art, p, _, frist, stand) in &self.me.zusagen {
                let ziel = art == crate::id("saisonziel");
                let (s, gut) = if ziel { self.platz_stand() } else { (t("ui.zusagen.stand.da").to_string(), Lage::Gut) };
                let ende = if ziel { saisonende } else { *frist };
                l.push(Zusage {
                    wem: t("ui.medien.oeffentlichkeit").into(), pid: *p,
                    was: if ziel { t("ui.seiten.saisonziel_erreichen").into() } else { crate::tf!("ui.seiten.bleibt", p.map(name).unwrap_or_default()) },
                    frist: Some(ende), frist_text: if ziel { t("ui.zusagen.frist.saison").into() } else { datum(ende) },
                    lage: match stand { 0 => gut, 1 => Lage::Gehalten, _ => Lage::Gebrochen }, stand: s, folge: klima(&format!("zusage_verein.gebrochen.{art}"), true), meldung: "",
                });
            }
            for &(p, tag, _, dementi) in &self.me.geruechte {
                if !dementi || !hier(p) { continue; }
                let ende = tag + f("medien", "geruecht.dementi_frist_tage") as u32;
                l.push(Zusage { wem: t("ui.medien.oeffentlichkeit").into(), pid: Some(p), was: crate::tf!("ui.zusagen.was.dementi", name(p)), frist: Some(ende), frist_text: datum(ende), lage: Lage::Gut, stand: t("ui.zusagen.stand.da").into(), folge: klima("geruecht.widerlegt", false), meldung: "" });
            }
            if let Some((sender, _, tag)) = &self.me.sendung {
                l.push(Zusage { wem: sender.clone(), pid: None, was: t("ui.zusagen.was.sendung").into(), frist: Some(*tag), frist_text: datum(*tag), lage: Lage::Gut, stand: t("ui.zusagen.stand.termin").into(), folge: klima("konferenz.nicht_erschienen", false), meldung: crate::id("sendung") });
            }
        }
        // the board: the plan of the crisis meeting, the season goal he shook hands on
        if let Some((punkte, ziel, rest)) = self.krisenplan() {
            l.push(Zusage { wem: t("klima.praesidium").into(), pid: None, was: crate::tf!("ui.zusagen.was.plan", ziel, crate::krise::PLAN_SPIELE), frist: Some(abs + rest as u32 * 7), frist_text: crate::tf!("ui.zusagen.frist.spiele", rest), lage: if punkte >= ziel { Lage::Gut } else { Lage::Offen }, stand: crate::tf!("ui.zusagen.stand.plan", punkte, ziel), folge: wirkung(0.0, 0.0, -crate::krise::PLAN_WIRKUNG, 0.0), meldung: crate::id("krise") });
        }
        if self.mensch.ziel_angenommen {
            let (stand, lage) = self.platz_stand();
            let w = crate::regeln::wert("klima", "treiber").as_array().and_then(|a| a.iter().find(|x| x["id"] == "saison_ziel_verfehlt")).map(|x| x["wirkungen"].clone()).unwrap_or_default(); // roh
            let k = |s: &str| w[s].as_f64().unwrap_or(0.0) as f32;
            // a goal he set higher himself costs extra (umfeld.rs saisonbilanz)
            let selbst = if self.krise.umfeld.anspruch == 1 && self.ziel_fest() { f("praesidium", "umfeld.anspruch_ende") } else { 0.0 };
            l.push(Zusage { wem: t("klima.praesidium").into(), pid: None, was: crate::tf!("ui.zusagen.was.ziel", self.club().goal_pos), frist: Some(saisonende), frist_text: t("ui.zusagen.frist.saison").into(), lage, stand, folge: wirkung(k(crate::id("fanstimmung")), k(crate::id("medienbild")), k(crate::id("vorstandsvertrauen")) - selbst, 0.0), meldung: crate::id("vziel") });
        }
        if self.bleibt_bis > abs {
            l.push(Zusage { wem: self.club().name.clone(), pid: None, was: t("ui.zusagen.was.bleiben").into(), frist: Some(self.bleibt_bis), frist_text: datum(self.bleibt_bis - 1), lage: Lage::Neutral, stand: t("ui.zusagen.stand.laeuft").into(), folge: t("ui.zusagen.folge.bleiben").into(), meldung: "" });
        }
        // talks promised on a condition: the player has to deliver (vertragsanfrage.rs)
        for b in &self.bedingungen {
            if !hier(b.pid) { continue; }
            let pl = &self.world.players[b.pid];
            let rn = pl.rn.saturating_sub(b.rn0);
            let wert = match b.art { 0 => format!("{}", pl.goals.saturating_sub(b.tore0)), 1 => format!("{}", pl.apps.saturating_sub(b.apps0)), _ if rn > 0 => format!("{:.1}", (pl.rsum - b.rsum0) / rn as f32), _ => "–".into() };
            let ziel = if b.art == 2 { format!("{:.1}", b.ziel) } else { format!("{:.0}", b.ziel) };
            let gespielt = (self.spiele_seit(b.start_spiele, false).len() as u32).min(b.spiele);
            let a = |k: &str| f("gespraeche", &format!("anfrage.{k}"));
            l.push(Zusage { wem: pl.name.clone(), pid: Some(b.pid), was: crate::tf!("ui.zusagen.was.bedingung", Career::bedingung_text(b.art, b.ziel, b.spiele)), frist: Some(b.frist), frist_text: datum(b.frist), lage: Lage::Neutral, stand: crate::tf!("ui.zusagen.stand.bedingung", wert, ziel, gespielt, b.spiele), folge: crate::tf!("ui.zusagen.folge.bedingung", format!("{:+.0}", a("verfehlt_moral")), format!("{:+.0}", a("verfehlt_beziehung"))), meldung: "" });
        }
        // "one more season, then we talk again" (wechselmarkt.rs)
        for w in &self.wm.wuensche {
            let Some(p) = self.pid(w.id).filter(|&p| w.art == 1 && w.stand == 2 && hier(p)) else { continue };
            l.push(Zusage { wem: name(p), pid: Some(p), was: t("ui.zusagen.was.saison").into(), frist: Some(w.bis), frist_text: datum(w.bis), lage: Lage::Neutral, stand: t("ui.zusagen.stand.laeuft").into(), folge: t("ui.zusagen.folge.saison").into(), meldung: "" });
        }
        // a talent's parents (akademie.rs): the second team keeps to it by itself
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.youth > 0 && pl.ps.u23_stamm { l.push(Zusage { wem: crate::tf!("ui.zusagen.eltern", pl.name), pid: Some(p), was: t("ui.zusagen.was.eltern").into(), frist: None, frist_text: t("ui.zusagen.frist.ohne").into(), lage: Lage::Gut, stand: t("ui.zusagen.stand.eltern").into(), folge: t("ui.zusagen.folge.keine").into(), meldung: "" }); }
        }
        l.retain(|z| z.pid.is_none_or(hier)); // whoever has left is no longer shown (Fabian 29.12.)
        l.sort_by_key(|z| (matches!(z.lage, Lage::Gehalten | Lage::Gebrochen), z.frist.unwrap_or(u32::MAX)));
        l
    }
    /// The league position against the goal, in words.
    fn platz_stand(&self) -> (String, Lage) {
        if !self.world.table(self.league()).iter().any(|r| r.club == self.own && r.p > 0) { return (t("ui.zusagen.stand.vor_saison").into(), Lage::Neutral); }
        let (rang, ziel) = (self.world.rank_of(self.own), self.club().goal_pos);
        (crate::tf!("ui.zusagen.stand.platz", rang, ziel), if rang <= ziel { Lage::Gut } else { Lage::Offen })
    }
    /// Once, some days before the deadline: a word to a player that is not kept yet, or a talk that comes due.
    pub fn zusagen_erinnern(&mut self) {
        let tage = f("gespraeche", "uebersicht.erinnerung_tage") as u32;
        if self.fired || tage == 0 { return; }
        let faellig = self.abs() + tage;
        for z in self.zusagen() {
            let (Some(p), true) = (z.pid, z.frist == Some(faellig) && matches!(z.lage, Lage::Offen | Lage::Neutral)) else { continue };
            let n = self.world.players[p].name.clone();
            let (kt, kx) = (self.vkey("ui.zusagen.erinnerung.titel", &n), self.vkey("ui.zusagen.erinnerung.text", &n));
            let text = format!("{}\n\n{}\n{}", crate::tf!(&kx, n.clone(), z.was, z.frist_text, tage), crate::tf!("ui.zusagen.erinnerung.stand", z.stand), crate::tf!("ui.zusagen.erinnerung.folge", z.folge));
            let von = self.co_name.clone();
            self.msg(1, &von, &crate::tf!(&kt, n), &text, Action::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); c.mensch.ziel_angenommen = false; c }

    #[test]
    fn alle_zusagen_nach_frist() {
        let mut c = karriere();
        assert!(c.zusagen().is_empty(), "nothing promised yet");
        let (abs, s) = (c.abs(), c.squad());
        c.versprechen_geben(s[0], "freigabe");
        c.versprechen_geben(s[1], "gehalt");
        c.me.zusagen.push(("nicht_verkaufen".into(), Some(s[2]), abs, abs + 60, 0));
        c.me.geruechte.push((s[3], abs, false, true));
        c.me.geruechte.push((s[4], abs, false, false));
        c.me.sendung = Some(("TV".into(), 0, abs + 2));
        c.krise_antwort("plan");
        c.mensch.ziel_angenommen = true;
        c.bleibt_bis = abs + 700;
        c.wm.wuensche.push(crate::wechselmarkt::Wunsch { id: c.world.players[s[5]].id, art: 1, stand: 2, bis: abs + 200, ..Default::default() });
        let l = c.zusagen();
        assert_eq!(l.len(), 9, "a rumour that was not denied is no promise");
        assert!(l.windows(2).all(|x| x[0].frist <= x[1].frist));
        assert!(l.iter().all(|z| !z.folge.is_empty() && !z.stand.is_empty() && !z.was.contains('%') && !z.folge.contains("ui.")));
        assert_eq!(l[0].wem, "TV");
        // kept: at the end of the list for a while, then gone
        c.world.players[s[0]].listed = true;
        assert!(c.zusagen().iter().any(|z| z.pid == Some(s[0]) && z.lage == Lage::Gut));
        c.versprechen_entscheiden(0, true);
        assert!(c.zusagen().last().unwrap().lage == Lage::Gehalten);
        c.mensch.versprechen[0].entschieden = 0;
        c.world.season += 1;
        assert!(!c.zusagen().iter().any(|z| z.lage == Lage::Gehalten));
    }
    /// The numbers named are the ones booked when the word is broken.
    #[test]
    fn folge_ist_die_echte() {
        let mut c = karriere();
        c.krise_antwort("plan");
        let folge = c.zusagen()[0].folge.clone();
        let v = c.mensch.vorstand;
        for _ in 0..crate::krise::PLAN_SPIELE { crate::game::gewertet(&mut c, 'L', 0, 1); }
        c.krise_pruefen();
        assert!(folge.ends_with(&format!("{:+.0}", c.mensch.vorstand - v)), "{folge}");
        assert!(c.zusagen().is_empty());
    }
    #[test]
    fn erinnerung_einmal_und_nur_wenn_offen() {
        let mut c = karriere();
        let s = c.squad();
        c.versprechen_geben(s[0], "gehalt");
        c.versprechen_geben(s[1], "gehalt");
        c.world.players[s[1]].wage *= 2.0;
        let n = c.world.players[s[0]].name.clone();
        let vor = c.inbox.len();
        let frist = c.mensch.versprechen[0].frist;
        let mut gezaehlt = 0;
        while c.abs() < frist { c.zusagen_erinnern(); gezaehlt = c.inbox.len() - vor; c.world.day += 1; }
        assert_eq!(gezaehlt, 1);
        assert!(c.inbox[0].title.contains(&n));
    }
}
