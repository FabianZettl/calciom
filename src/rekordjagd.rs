//! Chasing the club record (Immersion idea 7, Fabian 15.12.): the career milestones of a player exist (meilensteine.rs);
//! this adds the hunt for the club's all-time top scorer. After every own match: the closest chaser in the squad gets a
//! word when he is `nahe` goals or fewer away (once per distance), and the day he takes the record is celebrated with
//! morale and a headline. Switch "rekordjagd"; numbers in meilensteine.toml [rekordjagd].
use crate::game::{Action, Career};
use crate::meilensteine::Feier;

fn r(k: &str) -> f32 { crate::regeln::f("meilensteine", &format!("rekordjagd.{k}")) }

impl Career {
    /// Goals of player `p` for club `verein`, all seasons: the real ones before the career (realdaten), then as in the club records.
    pub(crate) fn vereinstore(&self, p: usize, verein: &str) -> u32 {
        let pl = &self.world.players[p];
        let norm = crate::trainerbank::norm(verein);
        let echt: u32 = crate::realdaten::spieler(pl.id).map_or(0, |s| s.stationen.iter().filter(|x| crate::trainerbank::norm(&x.verein) == norm).filter_map(|x| x.tore).sum());
        echt + pl.profil.laufbahn.iter().filter(|x| x.1 == verein).map(|x| x.3 as u32).sum::<u32>()
            + if pl.team >= 0 && self.world.clubs[pl.team as usize].name == verein { self.saison_im_verein(p).1 } else { 0 }
    }
    /// The club's record scorer: (player of the world, name, goals). The real record counts until somebody beats it; without
    /// a known one the career's best only from `mindestens` goals on (Discord 18.12.: three goals were a "club record").
    fn rekordhalter_von(&self, verein: &str, echt: Option<&(String, u32)>) -> Option<(Option<usize>, String, u32)> {
        let welt = self.rekorde(verein).torschuetze.map(|x| x.0).into_iter().chain(self.squad())
            .map(|p| (p, self.vereinstore(p, verein))).max_by_key(|x| x.1).filter(|x| x.1 > 0);
        match (welt, echt) {
            (Some((p, n)), Some((_, e))) if n > *e => Some((Some(p), self.world.players[p].name.clone(), n)),
            (_, Some((name, e))) => Some((None, name.clone(), *e)),
            (Some((p, n)), None) if n as f32 >= r(crate::id("mindestens")) => Some((Some(p), self.world.players[p].name.clone(), n)),
            _ => None,
        }
    }
    /// After an own match: who is close to the club's scoring record, and who just broke it.
    pub fn rekordjagd(&mut self) {
        if !self.feature("rekordjagd") { return; } // roh
        let verein = self.club().name.clone();
        let echt = crate::realdaten::verein(&verein).and_then(|v| v.rekordtorschuetze.as_ref());
        self.rekordjagd_mit(&verein, echt);
    }
    fn rekordjagd_mit(&mut self, verein: &str, echt: Option<&(String, u32)>) {
        let verein = verein.to_string();
        let Some((halter, hn, rekord)) = self.rekordhalter_von(&verein, echt) else { return };
        // 0: the real record holder, who is nobody of this world
        let hid = halter.map_or(0, |p| self.world.players[p].id);
        let vorher = self.rekordhalter.replace(hid);
        // a player of ours just took the record from someone else
        if let Some(halter) = halter.filter(|&p| vorher.is_some_and(|v| v != hid) && self.world.players[p].team == self.own as i32) {
            let name = hn;
            let text = crate::tf!(&self.vkey("ui.rekord.neu", &name), name.clone(), verein.clone(), rekord);
            self.moral_wirkung(halter, r(crate::id("moral")), 0, &text);
            self.news(&crate::tf!("ui.rekord.neu_titel", name.clone(), verein.clone()), &text);
            let own = self.own;
            self.feier_sammeln("f_rekord", Feier { art: crate::id("meilenstein").into(), titel: crate::tf!("ui.rekord.neu_titel", name, verein), text, spieler: Some(halter), club: Some(own), ..Default::default() }); // roh
            return;
        }
        let Some((p, tore)) = self.squad().into_iter().filter(|&p| Some(p) != halter).map(|p| (p, self.vereinstore(p, &verein))).filter(|x| x.1 > 0).max_by_key(|x| x.1) else { return };
        let fehlt = rekord.saturating_sub(tore);
        if fehlt == 0 || fehlt as f32 > r(crate::id("nahe")) { return; }
        let id = self.world.players[p].id;
        if self.rekord_gemeldet.iter().any(|x| *x == (id, fehlt)) { return; }
        self.rekord_gemeldet.push((id, fehlt));
        let name = self.world.players[p].name.clone();
        let text = crate::tf!(&self.vkey("ui.rekord.nahe", &name), name.clone(), fehlt, hn, rekord);
        let co = self.co_name.clone();
        self.msg(0, &co, &crate::tf!("ui.rekord.nahe_titel", name, fehlt), &text, Action::Report { pid: p });
        self.meldung_art(crate::pages::Art::Meilenstein, vec![p]);
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    #[test]
    fn jagd_und_neuer_rekord() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        for p in c.world.players.iter_mut() { p.goals = 0; p.profil.laufbahn.clear(); p.id += 10_000_000; } // ids without real careers
        let sq = c.squad();
        let (alt, jaeger) = (sq[1], sq[2]);
        let verein = c.club().name.clone();
        c.world.players[alt].goals = 3;
        let n = c.inbox.len();
        c.rekordjagd_mit(&verein, None);
        assert!(c.rekordhalter.is_none() && c.inbox.len() == n, "three goals are no club record");
        c.world.players[alt].goals = 140;
        c.world.players[jaeger].goals = 138;
        c.rekordjagd_mit(&verein, None);
        assert!(c.inbox[0].title.contains(&c.world.players[jaeger].name), "two goals off: {}", c.inbox[0].title);
        let n = c.inbox.len();
        c.rekordjagd_mit(&verein, None);
        assert_eq!(c.inbox.len(), n, "the same distance once");
        c.world.players[jaeger].goals = 141;
        let m = c.world.players[jaeger].ps.gespr.len();
        c.rekordjagd_mit(&verein, None);
        assert!(c.world.players[jaeger].ps.gespr.len() > m, "the new record lifts him");
        assert!(c.feiern.iter().any(|f| f.spieler == Some(jaeger)));
        // a known real record stands above the career's goals until it is beaten
        let echt = ("Uwe Real".to_string(), 150); // roh
        c.feiern.clear();
        c.rekordjagd_mit(&verein, Some(&echt));
        assert!(c.rekordhalter == Some(0) && c.feiern.is_empty());
        c.world.players[jaeger].goals = 151;
        c.rekordjagd_mit(&verein, Some(&echt));
        assert!(c.feiern.iter().any(|f| f.spieler == Some(jaeger)), "the real record is broken");
        c.set_feature("rekordjagd", false); // roh
        c.world.players[alt].goals = 150;
        let n = c.inbox.len();
        c.rekordjagd();
        assert_eq!(c.inbox.len(), n);
    }
}
