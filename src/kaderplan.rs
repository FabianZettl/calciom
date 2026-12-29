//! The squad of the coming season as it stands today: who leaves (contract, loan, pre-contract), who comes (pre-contract,
//! agreed deal, back from a loan), what is still open (academy, end of a career), and what that does to every position,
//! the age and the wages. Only looks ahead, changes nothing.
use crate::game::Career;
use crate::inhalt::t;

/// The position groups of the depth chart.
pub const GRUPPEN: [&str; 9] = ["tw", "iv", "av", "dm", "zm", "om", "fl", "hs", "st"]; // roh

pub struct Kaderplan {
    /// (player, why), our professionals who are gone then.
    pub geht: Vec<(usize, String)>,
    pub kommt: Vec<(usize, String)>,
    /// Not counted: nobody knows yet.
    pub offen: Vec<(usize, String)>,
    /// (group, players now, players then, gap now, gap then), gap as `kaderluecke`.
    pub gruppen: Vec<(&'static str, usize, usize, u8, u8)>,
    pub kader: (usize, usize),
    pub alter: (f32, f32),
    pub lohn: (f64, f64),
}

impl Career {
    pub fn kaderplan(&self) -> Kaderplan {
        let (season, own) = (self.world.season, self.own);
        let pl = |p: usize| &self.world.players[p];
        let jetzt: Vec<usize> = self.squad().into_iter().filter(|&p| pl(p).youth == 0).collect();
        let (mut geht, mut kommt, mut offen) = (vec![], vec![], vec![]);
        for &p in &jetzt {
            let x = pl(p);
            // an agreed swap takes him along
            let tausch = self.geplant.iter().find(|n| n.mit == Some(p)).map(|n| pl(n.pid).team).filter(|&c| c >= 0)
                .or_else(|| self.geplant.iter().find(|n| n.verkauf && n.pid == p && n.leihe.is_none()).map(|n| n.kaeufer as i32));
            // a loan from July on is for the season planned here, one from January is over by then
            let leihe = self.geplant.iter().find(|n| n.verkauf && n.pid == p && n.leihe.is_some() && self.geplant_ab(n) / crate::date::SEASON_DAYS > season).map(|n| n.kaeufer);
            if let Some(v) = self.vorvertraege.iter().find(|v| v.pid == p && v.nach != own) {
                geht.push((p, crate::tf!("ui.kp.n.unterschrieben", self.world.clubs[v.nach].name.clone())));
            } else if let Some(c) = tausch {
                geht.push((p, crate::tf!("ui.kp.n.unterschrieben", self.world.clubs[c as usize].name.clone())));
            } else if let Some(c) = leihe {
                geht.push((p, crate::tf!("ui.tt.leihe_geht", self.world.clubs[c].name.clone())));
            } else if let Some(l) = x.leihe.as_ref().filter(|l| l.von != own) {
                // an obligation to buy keeps him here
                if l.bis <= season && !l.pflicht { geht.push((p, crate::tf!("ui.kp.n.leihe_endet", self.world.clubs[l.von].name.clone()))); }
            } else if x.contract_end <= season {
                geht.push((p, t("ui.kp.vertrag_endet").into()));
            } else if crate::ruhestand::ende_chance(x, x.age + 1, season) >= crate::regeln::f("scouting", "auftrag.plan_karriereende_ab") {
                offen.push((p, crate::tf!("ui.kp.n.karriereende", x.age + 1)));
            }
        }
        for v in self.vorvertraege.iter().filter(|v| v.nach == own) { kommt.push((v.pid, crate::tf!("ui.kp.n.vorvertrag", self.world.clubs[v.von].name.clone()))); }
        for n in self.geplant.iter().filter(|n| !n.verkauf && !n.renew) {
            // a loan to us that is over before next season's matches (six months from January end in July)
            if n.leihe.is_some_and(|l| crate::ausserhalb::leihe_ende(self.geplant_ab(n), l.0) <= (season + 1) * crate::date::SEASON_DAYS + crate::date::KARRIERE_START) { continue; }
            // one who only comes after next season has begun is no part of that plan yet
            let da = self.geplant_ab(n).max(n.kl.leihe_bis);
            let tag = crate::wechseltermin::tag(da);
            if da <= (season + 1) * crate::date::SEASON_DAYS { kommt.push((n.pid, crate::tf!("ui.kp.n.kommt_am", tag))); } else { offen.push((n.pid, crate::tf!("ui.kp.n.spaeter", tag))); }
        }
        for p in 0..self.world.players.len() {
            let x = pl(p);
            let Some(l) = x.leihe.as_ref().filter(|l| l.von == own && x.team >= 0 && x.team != own as i32 && l.bis <= season && x.youth == 0) else { continue };
            let bei = self.world.clubs[x.team as usize].name.clone();
            if l.pflicht || x.contract_end <= season || self.vorvertraege.iter().any(|v| v.pid == p) { continue; }
            // the borrower may still buy him
            if l.option > 0.0 { offen.push((p, crate::tf!("ui.kp.n.option", bei, crate::world::money(l.option)))); } else { kommt.push((p, crate::tf!("ui.kp.n.rueckkehr", bei))); }
        }
        let ab = crate::regeln::f("jugendakademie", "hochziehen.abschluss_alter") as u8;
        for p in self.squad() {
            let x = pl(p);
            if x.youth == 19 && x.age + 1 >= ab && !x.ps.gast { offen.push((p, crate::tf!("ui.kp.n.jugend", x.age + 1))); }
        }
        let dann: Vec<usize> = jetzt.iter().copied().filter(|p| !geht.iter().any(|g| g.0 == *p)).chain(kommt.iter().map(|k| k.0)).collect();
        // the contract a new one signed counts, not the one that ends at his old club
        let neu = |p: usize| self.vorvertraege.iter().find(|v| v.pid == p).map(|v| (v.wage, v.vertrag_bis(season))).or_else(|| self.geplant.iter().find(|n| n.pid == p && !n.verkauf && n.leihe.is_none()).map(|n| (n.wage, crate::wechseltermin::vertragsende(self.geplant_ab(n), n.years))));
        let gruppen = GRUPPEN.iter().map(|&g| {
            let in_g = |l: &[usize]| l.iter().copied().filter(|&p| crate::scoutbericht::gruppe(&pl(p).pos) == g).collect::<Vec<_>>();
            let (a, b) = (in_g(&jetzt), in_g(&dann));
            let luecke = self.luecke_in(g, &b, 1, &|p| neu(p).map_or(pl(p).contract_end, |n| n.1));
            (g, a.len(), b.len(), self.kaderluecke(g), luecke)
        }).collect();
        let alter = |l: &[usize], plus: f32| if l.is_empty() { 0.0 } else { l.iter().map(|&p| pl(p).age as f32).sum::<f32>() / l.len() as f32 + plus };
        // what we pay of his wage today (loans share it)
        let weg: f64 = geht.iter().map(|g| pl(g.0).wage * pl(g.0).leihe.as_ref().map_or(1.0, |l| l.anteil as f64)).sum();
        let dazu: f64 = kommt.iter().map(|k| neu(k.0).map(|n| n.0).unwrap_or_else(|| pl(k.0).wage * pl(k.0).leihe.as_ref().map_or(1.0, |l| l.anteil as f64))).sum();
        let lohn = self.gehaelter();
        Kaderplan { kader: (jetzt.len(), dann.len()), alter: (alter(&jetzt, 0.0), alter(&dann, 1.0)), lohn: (lohn, lohn - weg + dazu), geht, kommt, offen, gruppen }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::termine::Vorvertrag;
    use crate::transfer::Leihe;
    #[test]
    fn wer_geht_wer_kommt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let s = c.world.season;
        for p in c.squad() { let pl = &mut c.world.players[p]; if pl.youth == 0 { (pl.contract_end, pl.age) = (s + 2, 25); } }
        let vor = c.kaderplan();
        assert!(vor.geht.is_empty() && vor.kommt.is_empty() && vor.kader.0 == vor.kader.1 && vor.lohn.0 == vor.lohn.1);
        assert!((vor.alter.1 - vor.alter.0 - 1.0).abs() < 0.01, "everyone a year older");
        let own: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0 && c.world.players[p].pos == "CB").collect();
        let fremd: Vec<usize> = c.world.clubs[c.own + 1].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).take(3).collect();
        let l = |von: usize, option: f64, pflicht: bool| Some(Leihe { von, bis: s, anteil: 0.5, option, spielzeit: false, start: 0.0, bis_tag: 0, pflicht, gebuehr: 0.0, beginn: 0, grund: Default::default() });
        // every centre-back out of contract: the position is empty then, not now
        for &p in &own { c.world.players[p].contract_end = s; }
        // a pre-contract brings one, one comes back from a loan, one more may be bought by the borrower
        c.vorvertraege.push(Vorvertrag { pid: fremd[0], von: c.own + 1, nach: c.own, wage: 5e6, years: 3, tag: 0, ab: 0, ablose: 0.0, kl: None, grund: String::new() });
        c.world.players[fremd[0]].contract_end = s;
        for (k, o) in [(1, 0.0), (2, 9e6)] { let pl = &mut c.world.players[fremd[k]]; (pl.leihe, pl.contract_end, pl.wage) = (l(c.own, o, false), s + 1, 2e6); }
        let k = c.kaderplan();
        assert_eq!(k.geht.iter().map(|x| x.0).collect::<Vec<_>>().len(), own.len());
        assert_eq!(k.kommt.iter().map(|x| x.0).collect::<Vec<_>>(), fremd[..2].to_vec());
        assert!(k.offen.iter().any(|x| x.0 == fremd[2]));
        assert_eq!(k.kader.1, k.kader.0 - own.len() + 2);
        let iv = k.gruppen.iter().find(|g| g.0 == "iv").unwrap();
        let ivs = fremd[..2].iter().filter(|&&p| c.world.players[p].pos == "CB").count();
        assert_eq!((iv.1, iv.2), (own.len(), ivs));
        if ivs == 0 { assert_eq!(iv.4, 2, "nobody left"); }
        let weg: f64 = own.iter().map(|&p| c.world.players[p].wage).sum();
        assert!((k.lohn.1 - (k.lohn.0 - weg + 5e6 + 1e6)).abs() < 1.0, "wages {:?}", k.lohn);
        // extended: he stays; signed for another club: he goes all the same
        c.world.players[own[0]].contract_end = s + 1;
        c.vorvertraege.push(Vorvertrag { pid: own[1], von: c.own, nach: c.own + 1, wage: 1e6, years: 2, tag: 0, ab: 0, ablose: 0.0, kl: None, grund: String::new() });
        let k = c.kaderplan();
        assert!(!k.geht.iter().any(|x| x.0 == own[0]) && k.geht.iter().filter(|x| x.0 == own[1]).count() == 1);
        // a loan with an obligation to buy stays, without one he goes back
        for (pflicht, geht) in [(true, false), (false, true)] {
            c.world.players[own[0]].leihe = l(c.own + 2, 1e6, pflicht);
            assert_eq!(c.kaderplan().geht.iter().any(|x| x.0 == own[0]), geht);
        }
    }
}
