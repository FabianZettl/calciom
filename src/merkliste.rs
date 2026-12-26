//! Notes on the shortlist: a line of text per player and a reminder for a day, his contract running out or the next
//! transfer window. All that is due on a day comes in one message; each reminder comes once and is off then.
use crate::game::*;
use crate::world::WINDOWS;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Notiz {
    pub text: String,
    /// Remind on this day (abs, 0: no).
    pub datum: u32,
    pub vertrag: bool,
    /// Remind when the window opening on this day (abs) is there (0: no).
    pub fenster: u32,
}
impl Notiz { pub fn erinnert(&self) -> bool { self.datum > 0 || self.vertrag || self.fenster > 0 } }

fn tag(abs: u32) -> String { crate::date::short(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS) }

impl Career {
    /// The day the next transfer window opens (the first one of a season only carries on the summer's).
    pub fn naechstes_fenster(&self) -> u32 {
        let (s, abs) = (self.world.season * crate::date::SEASON_DAYS, self.abs());
        WINDOWS[1..].iter().map(|w| s + w.0).find(|&t| t > abs).unwrap_or(s + crate::date::SEASON_DAYS + WINDOWS[1].0)
    }
    /// The reminders of a note in words, for his row.
    pub fn notiz_wann(&self, n: &Notiz) -> String {
        let t = crate::inhalt::t;
        [n.vertrag.then(|| t("ui.notiz.vertrag").to_string()), (n.fenster > 0).then(|| crate::tf!("ui.notiz.am_fenster", tag(n.fenster))), (n.datum > 0).then(|| tag(n.datum))].into_iter().flatten().collect::<Vec<_>>().join(" · ") // roh
    }
    /// Every day: the reminders that are due, all in one message.
    pub fn merkliste_erinnern(&mut self) {
        // a note goes with the player from the list
        let liste = &self.merkliste;
        self.notizen.retain(|p, n| liste.contains(p) && *n != Notiz::default());
        if self.fired { return; }
        let (abs, bald) = (self.abs(), crate::regeln::f("scouting", "merkliste.vertrag_monate"));
        let (mut wer, mut zeilen) = (vec![], vec![]);
        for p in self.notizen.keys().copied().collect::<Vec<_>>() {
            let pl = &self.world.players[p];
            // signed by us or retired: nothing left to remember
            if self.gehoert_uns(p) || pl.team == -2 { continue; }
            let n = &self.notizen[&p];
            let mut was = vec![];
            if n.vertrag && pl.team >= 0 && self.monate_rest(p) <= bald { was.push(crate::tf!("ui.notiz.grund.vertrag", self.vertrag_text(p))); }
            if n.fenster > 0 && abs >= n.fenster { was.push(crate::inhalt::t("ui.notiz.grund.fenster").into()); }
            if n.datum > 0 && abs >= n.datum { was.push(crate::tf!("ui.notiz.grund.datum", tag(n.datum))); }
            if was.is_empty() { continue; }
            let club = if pl.team >= 0 { self.world.clubs[pl.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").into() };
            let mut z = format!("{} ({club}): {}", pl.name, was.join(", ")); // roh
            if !n.text.trim().is_empty() { z = format!("{z}\n{}", crate::tf!("ui.notiz.deine", n.text.trim())); }
            wer.push(p);
            zeilen.push(z);
            let vertrag = pl.team >= 0 && self.monate_rest(p) <= bald;
            let n = self.notizen.get_mut(&p).unwrap();
            if vertrag { n.vertrag = false; }
            if abs >= n.fenster { n.fenster = 0; }
            if abs >= n.datum { n.datum = 0; }
        }
        let Some(&p) = wer.first() else { return };
        let namen = self.world.players[p].name.clone();
        let (kt, kx) = (self.vkey("ui.notiz.titel", &namen), self.vkey("ui.notiz.anlass", &namen));
        let text = format!("{}\n\n{}", crate::inhalt::t(&kx), zeilen.join("\n\n")); // roh
        self.msg(6, crate::inhalt::t("ui.merk.absender"), crate::inhalt::t(&kt), &text, Action::Report { pid: p });
        if let Some(m) = self.inbox.first_mut() { m.spieler = wer; m.herkunft = crate::auftraege::AUF_ANFRAGE; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> (Career, Vec<usize>) {
        let c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p: Vec<usize> = c.world.clubs[1].squad.iter().copied().take(4).collect();
        (c, p)
    }
    #[test]
    fn alles_faellige_in_einer_nachricht_und_nur_einmal() {
        let (mut c, p) = karriere();
        c.world.day = 100;
        c.merkliste = p[..3].to_vec();
        for &q in &p { c.world.players[q].contract_end = 3; }
        c.world.players[p[1]].contract_end = 0;
        c.notizen.insert(p[0], Notiz { text: "Too dear in summer".into(), datum: c.abs() + 1, ..Default::default() }); // roh
        c.notizen.insert(p[1], Notiz { vertrag: true, ..Default::default() });
        c.notizen.insert(p[2], Notiz { fenster: c.naechstes_fenster(), ..Default::default() });
        // not on the list: gone
        c.notizen.insert(p[3], Notiz { datum: 1, ..Default::default() });
        let vor = c.inbox.len();
        c.merkliste_erinnern();
        assert_eq!((c.inbox.len(), c.notizen.len()), (vor, 3), "more than six months left, no window yet");
        c.world.day = WINDOWS[1].0;
        c.world.players[p[1]].contract_end = 0;
        assert!(c.monate_rest(p[1]) > 6.0);
        c.merkliste_erinnern();
        assert_eq!(c.inbox.len(), vor + 1, "date and window in one message");
        assert_eq!(c.inbox[0].spieler, { let mut v = vec![p[0], p[2]]; v.sort(); v });
        assert!(c.inbox[0].body.contains("Too dear in summer"));
        assert_eq!(c.notizen[&p[0]].text, "Too dear in summer", "the note stays, the reminder is off");
        c.merkliste_erinnern();
        assert_eq!(c.inbox.len(), vor + 1);
        c.world.day = 200;
        c.merkliste_erinnern();
        c.merkliste_erinnern();
        assert_eq!((c.inbox.len(), c.inbox[0].spieler.clone()), (vor + 2, vec![p[1]]), "his contract");
        // with us: no reminder any more
        c.notizen.insert(p[0], Notiz { datum: 1, ..Default::default() });
        c.world.players[p[0]].team = c.own as i32;
        c.merkliste_erinnern();
        assert_eq!(c.inbox.len(), vor + 2);
    }
    #[test]
    fn fenster_und_alter_stand() {
        let (mut c, p) = karriere();
        for (tag, soll) in [(0, 153), (152, 153), (153, 334), (340, 365 + 153)] { c.world.day = tag; assert_eq!(c.naechstes_fenster(), soll); }
        c.merkliste.push(p[0]);
        c.notizen.insert(p[0], Notiz { vertrag: true, ..Default::default() });
        let mut v = serde_json::to_value(&c).unwrap();
        let neu: Career = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(neu.notizen, c.notizen);
        v.as_object_mut().unwrap().remove("notizen").unwrap();
        assert!(serde_json::from_value::<Career>(v).unwrap().notizen.is_empty());
    }
}
