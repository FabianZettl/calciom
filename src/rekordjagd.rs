//! Chasing the club record (Immersion idea 7, Fabian 15.12.): the career milestones of a player exist (meilensteine.rs);
//! this adds the hunt for the club's all-time top scorer. After every own match: the closest chaser in the squad gets a
//! word when he is `nahe` goals or fewer away (once per distance), and the day he takes the record is celebrated with
//! morale and a headline. Switch "rekordjagd"; numbers in meilensteine.toml [rekordjagd].
use crate::game::{Action, Career};
use crate::meilensteine::Feier;

fn r(k: &str) -> f32 { crate::regeln::f("meilensteine", &format!("rekordjagd.{k}")) }

impl Career {
    /// Goals of player `p` for club `verein`, all seasons (as in the club records).
    fn vereinstore(&self, p: usize, verein: &str) -> u32 {
        let pl = &self.world.players[p];
        pl.profil.laufbahn.iter().filter(|x| x.1 == verein).map(|x| x.3 as u32).sum::<u32>()
            + if pl.team >= 0 && self.world.clubs[pl.team as usize].name == verein { pl.goals as u32 } else { 0 }
    }
    /// After an own match: who is close to the club's scoring record, and who just broke it.
    pub fn rekordjagd(&mut self) {
        if !self.feature("rekordjagd") { return; } // roh
        let verein = self.club().name.clone();
        let Some((halter, rekord)) = self.rekorde(&verein).torschuetze else { return };
        let hid = self.world.players[halter].id;
        let vorher = self.rekordhalter.replace(hid);
        // a player of ours just took the record from someone else
        if vorher.is_some_and(|v| v != hid) && self.world.players[halter].team == self.own as i32 {
            let name = self.world.players[halter].name.clone();
            let text = crate::tf!(&self.vkey("ui.rekord.neu", &name), name.clone(), verein.clone(), rekord);
            self.moral_wirkung(halter, r(crate::id("moral")), 0, &text);
            self.news(&crate::tf!("ui.rekord.neu_titel", name.clone(), verein.clone()), &text);
            let own = self.own;
            self.feier_sammeln("f_rekord", Feier { art: crate::id("meilenstein").into(), titel: crate::tf!("ui.rekord.neu_titel", name, verein), text, spieler: Some(halter), club: Some(own), ..Default::default() }); // roh
            return;
        }
        let Some((p, tore)) = self.squad().into_iter().filter(|&p| p != halter).map(|p| (p, self.vereinstore(p, &verein))).filter(|x| x.1 > 0).max_by_key(|x| x.1) else { return };
        let fehlt = rekord.saturating_sub(tore);
        if fehlt == 0 || fehlt as f32 > r(crate::id("nahe")) { return; }
        let id = self.world.players[p].id;
        if self.rekord_gemeldet.iter().any(|x| *x == (id, fehlt)) { return; }
        self.rekord_gemeldet.push((id, fehlt));
        let (name, hn) = (self.world.players[p].name.clone(), self.world.players[halter].name.clone());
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
        for p in c.world.players.iter_mut() { p.goals = 0; p.profil.laufbahn.clear(); }
        let sq = c.squad();
        let (alt, jaeger) = (sq[1], sq[2]);
        c.world.players[alt].goals = 40;
        c.world.players[jaeger].goals = 38;
        c.rekordjagd();
        assert!(c.inbox[0].title.contains(&c.world.players[jaeger].name), "two goals off: {}", c.inbox[0].title);
        let n = c.inbox.len();
        c.rekordjagd();
        assert_eq!(c.inbox.len(), n, "the same distance once");
        c.world.players[jaeger].goals = 41;
        let m = c.world.players[jaeger].ps.gespr.len();
        c.rekordjagd();
        assert!(c.world.players[jaeger].ps.gespr.len() > m, "the new record lifts him");
        assert!(c.feiern.iter().any(|f| f.spieler == Some(jaeger)));
        c.set_feature("rekordjagd", false); // roh
        c.world.players[alt].goals = 44;
        let n = c.inbox.len();
        c.rekordjagd();
        assert_eq!(c.inbox.len(), n);
    }
}
