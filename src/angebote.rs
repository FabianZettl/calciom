//! The offers of one day in one message: friendly requests and tour invitations that came on the same day are shown as
//! one, each with its own answer. The save keeps a message per offer, so deadlines, the assistant and open requests of
//! older saves work as before; only what the person sees and counts is put together here.
use crate::game::*;
use crate::inhalt::t;
use crate::world::money;
use std::borrow::Cow;

/// `Msg::karte` of the shown message; never in a save.
pub const KARTE: &str = "angebote"; // roh

/// The days an offer needs: its name, the opponent (friendly), the match days, the first and last day taken.
struct Plan { name: String, club: Option<usize>, spiele: Vec<u32>, von: u32, bis: u32 }

/// One offer as the message shows it.
pub struct Angebot { pub id: u64, pub name: String, pub club: Option<usize>, pub termin: String, pub frist: String, pub info: String, pub konflikte: Vec<String>, pub antwort: Option<String> }
impl Angebot {
    /// Everything but the name, a line each (phone).
    pub fn text(&self) -> String {
        [&self.termin, &self.frist, &self.info].into_iter().chain(&self.konflikte).chain(&self.antwort).filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join("\n") // roh
    }
}

fn ist_angebot(m: &Msg) -> bool { matches!(m.action_art(), Some("testanfrage" | "tour")) } // roh

impl Career {
    /// The messages shown together with message `i` (itself included), newest first; empty when it stands alone.
    pub fn angebote_mit(&self, i: usize) -> Vec<usize> {
        let m = &self.inbox[i];
        if !ist_angebot(m) { return vec![]; }
        let v: Vec<usize> = (0..self.inbox.len()).filter(|&k| { let o = &self.inbox[k]; (o.season, o.day) == (m.season, m.day) && ist_angebot(o) }).collect();
        if v.len() > 1 { v } else { vec![] }
    }
    /// The message that stands for message `i` in the inbox: the first of its offers, else itself.
    pub fn brief_platz(&self, i: usize) -> usize { self.angebote_mit(i).first().copied().unwrap_or(i) }
    /// Message `i` as the inbox shows it: the offers of a day as one, open until the last is answered.
    pub fn brief(&self, i: usize) -> Cow<'_, Msg> {
        let v = self.angebote_mit(i);
        let Some(&k) = v.first() else { return Cow::Borrowed(&self.inbox[i]) };
        let mut m = self.inbox[k].clone();
        m.read = v.iter().all(|&k| self.inbox[k].read);
        m.done = v.iter().all(|&k| self.inbox[k].done);
        m.frist = v.iter().map(|&k| &self.inbox[k]).filter(|m| !m.done).map(|m| m.frist).min().unwrap_or(0);
        m.from = self.co_name.clone();
        m.title = crate::tf!("ui.angebote.titel", v.len());
        m.body = v.iter().map(|&k| self.inbox[k].from.as_str()).collect::<Vec<_>>().join(", ");
        m.karte = KARTE.into();
        Cow::Owned(m)
    }
    /// The inbox as it is shown: place of the message and what stands there.
    pub fn briefe(&self) -> impl Iterator<Item = (usize, Cow<'_, Msg>)> { (0..self.inbox.len()).filter(move |&i| self.brief_platz(i) == i).map(move |i| (i, self.brief(i))) }
    /// Read message `i`, with everything shown in it.
    pub fn brief_gelesen(&mut self, i: usize) { for k in self.angebote_mit(i).into_iter().chain([i]) { self.inbox[k].read = true; } }
    /// All open offers of the message to the assistant.
    pub fn angebote_delegieren(&mut self, i: usize) {
        let ids: Vec<u64> = self.angebote_mit(i).into_iter().map(|k| self.inbox[k].id).collect();
        for id in ids { if let Some(k) = self.inbox.iter().position(|m| m.id == id) { self.delegieren(k); } }
    }
    fn angebot_plan(&self, m: &Msg) -> Option<Plan> {
        let Action::Wahl { art, .. } = &m.action else { return None };
        let (kind, sub) = art.split_once(':')?;
        if kind == crate::id("tour") {
            let x = &self.touren[self.tour_index(sub)?];
            return Some(Plan { name: crate::touren::name(&x.id).to_string(), club: None, von: x.tage.first()?.saturating_sub(1), bis: *x.tage.last()?, spiele: x.tage.clone() });
        }
        let (g, tag) = sub.split_once(':')?;
        let (g, tag): (usize, u32) = (g.parse().ok()?, tag.parse().ok()?);
        Some(Plan { name: self.world.clubs.get(g)?.name.clone(), club: Some(g), spiele: vec![tag], von: tag, bis: tag })
    }
    /// Would accepting one of the two rule out the other?
    fn angebote_stoeren(&self, a: &Plan, b: &Plan) -> bool {
        a.von <= b.bis && b.von <= a.bis || a.spiele.iter().any(|&d| self.tag_stoert(d, b.von, b.bis)) || b.spiele.iter().any(|&d| self.tag_stoert(d, a.von, a.bis))
    }
    /// The offers of message `i` by date, with what stands in their way now.
    pub fn angebote(&self, i: usize) -> Vec<Angebot> {
        let mut v: Vec<(u32, Angebot)> = self.angebote_mit(i).into_iter().map(|k| {
            let m = &self.inbox[k];
            // a tour of an earlier season is forgotten: its name is all that is left
            let Some(p) = self.angebot_plan(m) else { return (0, Angebot { id: m.id, name: m.from.clone(), club: None, termin: String::new(), frist: String::new(), info: String::new(), konflikte: vec![], antwort: m.done.then(|| antwort(m)) }) };
            let lang = |d: u32| crate::date::long(m.season, d);
            let (ab, bis) = (p.spiele[0], *p.spiele.last().unwrap());
            let termin = if ab == bis { lang(ab) } else { format!("{} – {}", lang(ab), lang(bis)) }; // roh
            let info = match p.club {
                Some(g) => format!("{}: {}{}", t("ui.post.staerke"), crate::stufe_wort(self.world.clubs[g].level), if m.done { String::new() } else { self.weg_hinweis(ab) }), // roh
                None => self.tour_kurz(m),
            };
            let (mut frist, mut konflikte) = (String::new(), vec![]);
            if !m.done && m.season == self.world.season {
                let tage = m.frist.saturating_sub(self.abs());
                let rest = match tage { 0 => t("ui.post.frist_heute").to_string(), 1 => crate::tf!("ui.post.frist_noch_eins", 1), _ => crate::tf!("ui.post.frist_noch", tage) };
                frist = crate::tf!("ui.angebote.frist", crate::date::long(m.frist / crate::date::SEASON_DAYS, m.frist % crate::date::SEASON_DAYS), rest);
                let mit_tag = |n: &str, d: u32| format!("{n} ({})", crate::date::short(m.season, d)); // roh
                let weg: Vec<String> = self.tour_im_weg(p.von, p.bis).iter().map(|(d, n)| mit_tag(n, *d)).collect();
                if !weg.is_empty() { konflikte.push(crate::tf!("ui.angebote.im_weg", weg.join(", "))); }
                let auch: Vec<String> = self.inbox.iter().filter(|o| o.id != m.id && !o.done && o.season == m.season && ist_angebot(o)).filter_map(|o| self.angebot_plan(o)).filter(|o| self.angebote_stoeren(&p, o)).map(|o| mit_tag(&o.name, o.spiele[0])).collect();
                if !auch.is_empty() { konflikte.push(crate::tf!("ui.angebote.auch_offen", auch.join(", "))); }
            }
            (ab, Angebot { id: m.id, name: p.name, club: p.club, termin, frist, info, konflikte, antwort: m.done.then(|| antwort(m)) })
        }).collect();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|x| x.1).collect()
    }
    fn tour_kurz(&self, m: &Msg) -> String {
        let Action::Wahl { art, .. } = &m.action else { return String::new() };
        let Some(x) = art.split_once(':').and_then(|a| self.tour_index(a.1)).map(|k| &self.touren[k]) else { return String::new() };
        let gegner: Vec<&str> = x.teams.iter().skip(1).filter_map(|&c| self.world.clubs.get(c)).map(|c| c.name.as_str()).collect();
        crate::tf!("ui.angebote.tour", t(&format!("ui.tour.region.{}", x.id)), gegner.join(", "), money(x.antritt), money(x.kosten), money(x.praemie))
    }
}
/// What became of an answered offer: the answer and its result, or that it lapsed.
fn antwort(m: &Msg) -> String {
    match crate::pages::antwort_trennen(m) {
        Some((_, o, nach)) => format!("{o}: {nach}").trim_end_matches([':', ' ']).to_string(), // roh
        None => t("ui.vorgang.ohne_antwort_abgelaufen").trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A career in the winter break with nothing planned, and a request per (club, day), all sent today.
    fn karriere(anfragen: &[(usize, u32)]) -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = crate::world::WINTER_BREAK.0;
        c.inbox.clear();
        for &(g, plus) in anfragen { anfrage(&mut c, g, plus); }
        c
    }
    fn anfrage(c: &mut Career, g: usize, plus: u32) -> u64 {
        let (n, tag) = (c.world.clubs[g].name.clone(), c.world.day + plus);
        c.msg(1, &n, &n, &n, Action::Wahl { art: format!("testanfrage:{g}:{tag}"), bezug: vec![], optionen: ["zusagen", "absagen"].map(|k| (k.to_string(), k.to_string())).to_vec() });
        c.inbox[0].id
    }
    /// The first free days of the break, as distances from today, at least `ab` apart.
    fn frei(c: &Career, ab: u32) -> Vec<u32> {
        let mut v: Vec<u32> = vec![];
        for d in 2..60 { if c.tag_frei(c.world.day + d, 1) && v.last().is_none_or(|l| d >= l + ab) { v.push(d); } }
        v
    }
    fn platz(c: &Career, id: u64) -> usize { c.inbox.iter().position(|m| m.id == id).unwrap() }

    #[test]
    fn ein_tag_eine_nachricht_und_jedes_angebot_einzeln() {
        let mut c = karriere(&[]);
        let f = frei(&c, 5);
        let a = anfrage(&mut c, 3, f[0]);
        assert_eq!((c.briefe().count(), c.brief(0).karte.as_str(), c.angebote(0).len()), (1, "", 0), "a single offer stays a normal message");
        let b = anfrage(&mut c, 4, f[1]);
        c.msg(0, "x", "other", "x", Action::None);
        assert_eq!((c.briefe().count(), c.unread(), c.open_decisions()), (2, 2, 1));
        let i = c.brief_platz(platz(&c, a));
        assert_eq!(c.brief(i).karte, KARTE);
        assert!(crate::pages::antworten(&c, &c.brief(i)).is_empty(), "the answers stand at the offers");
        let l = c.angebote(i);
        assert!(l.iter().map(|x| x.id).eq([a, b]) && l.iter().all(|x| x.konflikte.is_empty() && x.antwort.is_none() && !x.termin.is_empty() && !x.frist.is_empty()));
        c.brief_gelesen(i);
        assert_eq!(c.unread(), 1);
        // the first is accepted, the second stays open
        let k = platz(&c, a);
        c.answer(k, true, 0);
        assert_eq!((c.termine.len(), c.open_decisions()), (1, 1));
        let i = c.brief_platz(platz(&c, b));
        let l = c.angebote(i);
        assert!(l[0].antwort.is_some() && l[1].antwort.is_none() && !c.brief(i).done);
        let k = platz(&c, b);
        c.answer(k, true, 1);
        assert_eq!((c.termine.len(), c.open_decisions()), (1, 0));
        assert!(c.brief(c.brief_platz(platz(&c, b))).done);
        // tomorrow's offer is a message of its own
        c.world.day += 1;
        let neu = anfrage(&mut c, 5, f[2]);
        assert!(c.angebote_mit(platz(&c, neu)).is_empty());
    }
    #[test]
    fn angebote_nennen_was_im_weg_steht() {
        let mut c = karriere(&[]);
        let d = frei(&c, 5)[0];
        let (a, b) = (anfrage(&mut c, 3, d), anfrage(&mut c, 4, d));
        let i = c.brief_platz(platz(&c, a));
        let l = c.angebote(i);
        assert!(l.iter().all(|x| x.konflikte.len() == 1), "both ask for one day");
        assert!(l.iter().find(|x| x.id == a).unwrap().konflikte[0].contains(&c.world.clubs[4].name));
        let k = platz(&c, a);
        c.answer(k, true, 0);
        let l = c.angebote(c.brief_platz(platz(&c, b)));
        let weg = &l.iter().find(|x| x.id == b).unwrap().konflikte;
        assert!(weg.len() == 1 && weg[0].contains(&c.world.clubs[3].name), "{weg:?}");
    }
    /// An open request of an older save has the same form: it is put together too, and the save keeps single messages.
    #[test]
    fn spielstand_co_trainer_und_verfall() {
        let mut c = karriere(&[]);
        let f = frei(&c, 5);
        for (g, d) in [(3, f[0]), (4, f[1]), (5, f[2])] { anfrage(&mut c, g, d); }
        let s = serde_json::to_string(&c).unwrap();
        assert!(!s.contains(&format!("\"karte\":\"{KARTE}\"")));
        let mut alt: Career = serde_json::from_str(&s).unwrap();
        assert_eq!((alt.inbox.len(), alt.briefe().count(), alt.angebote(0).len()), (3, 1, 3));
        alt.angebote_delegieren(0);
        assert!(alt.inbox.iter().all(|m| m.done) && alt.open_decisions() == 0);
        // unanswered: every offer ends with its own deadline
        c.inbox[1].frist = c.abs() + 1;
        for i in [0, 2] { c.inbox[i].frist = c.abs() + 3; }
        c.world.day += 1;
        c.vorbereitung_tag();
        let i = c.brief_platz(c.inbox.iter().position(|m| m.action_art() == Some("testanfrage")).unwrap());
        assert_eq!(c.angebote(i).iter().filter(|x| x.antwort.is_some()).count(), 1);
        assert!(!c.brief(i).done);
    }
}
