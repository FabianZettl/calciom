//! The club's memory (0.9, konzepte/spieltag-und-vereinsgedaechtnis.md D and E): the record against every opponent and
//! the records per club, from the own matches. Off with the feature "gedaechtnis".
use crate::game::Career;
use crate::spielgefuehl::SpielZeile;

/// A club's dearest moves while the coach was there: (player, fee, season).
pub type Rekordwechsel = (String, f64, u32);
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Transferrekord { pub zugang: Option<Rekordwechsel>, pub abgang: Option<Rekordwechsel> }

/// The record against one opponent, competitive matches only.
pub struct Direkt<'a> { pub bilanz: [u32; 5], pub spiele: Vec<&'a SpielZeile>, pub sieg: Option<&'a SpielZeile>, pub pleite: Option<&'a SpielZeile> }

pub fn bilanz_von<'a>(it: impl Iterator<Item = &'a SpielZeile>) -> [u32; 5] {
    let mut b = [0; 5];
    for z in it {
        b[if z.tore > z.gegentore { 0 } else if z.tore == z.gegentore { 1 } else { 2 }] += 1;
        b[3] += z.tore as u32;
        b[4] += z.gegentore as u32;
    }
    b
}
fn hoechster<'a>(it: impl Iterator<Item = &'a SpielZeile>) -> Option<&'a SpielZeile> { it.filter(|x| x.tore > x.gegentore).max_by_key(|x| (x.tore - x.gegentore, x.tore)) }
fn hoechste<'a>(it: impl Iterator<Item = &'a SpielZeile>) -> Option<&'a SpielZeile> { it.filter(|x| x.tore < x.gegentore).max_by_key(|x| (x.gegentore - x.tore, x.gegentore)) }

/// `spiele` are the matches in the log, `davor` the ones played at the club before it began (an imported Master
/// League career): they count in the number of matches, but hold no result the other records could use.
pub struct Rekorde<'a> { pub spiele: usize, pub davor: usize, pub sieg: Option<&'a SpielZeile>, pub pleite: Option<&'a SpielZeile>, pub torreich: Option<&'a SpielZeile>, pub ungeschlagen: usize, pub siege: usize, pub torschuetze: Option<(usize, u32)> }

impl Career {
    /// The club of a match line; lines from before 28.11. carry none and count for today's club (see karrierebilanz).
    pub fn verein_der_zeile<'a>(&'a self, z: &'a SpielZeile) -> &'a str { if z.verein.is_empty() { &self.club().name } else { &z.verein } }
    /// Competitive matches with one club, oldest first.
    pub fn spiele_mit(&self, verein: &str) -> Vec<&SpielZeile> { self.spiele.iter().filter(|z| !z.freundschaft && self.verein_der_zeile(z) == verein).collect() }
    /// The record of today's club against `g` under this coach; the matches newest first.
    pub fn direktvergleich(&self, g: usize) -> Direkt<'_> {
        let mut spiele = self.spiele_mit(&self.club().name);
        spiele.retain(|z| z.gegner == g);
        spiele.reverse();
        Direkt { bilanz: bilanz_von(spiele.iter().copied()), sieg: hoechster(spiele.iter().copied()), pleite: hoechste(spiele.iter().copied()), spiele }
    }
    /// Every opponent met with today's club, the most often met first.
    pub fn gegnerliste(&self) -> Vec<usize> {
        let mut z: Vec<(usize, usize)> = vec![];
        for x in self.spiele_mit(&self.club().name) { match z.iter_mut().find(|g| g.0 == x.gegner) { Some(g) => g.1 += 1, None => z.push((x.gegner, 1)) } }
        z.sort_by_key(|g| std::cmp::Reverse(g.1));
        z.into_iter().map(|g| g.0).collect()
    }
    /// The coach's clubs, today's first, then the latest one.
    pub fn stationen(&self) -> Vec<String> {
        let mut v = vec![self.club().name.clone()];
        for z in self.spiele.iter().rev() { let n = self.verein_der_zeile(z); if !v.iter().any(|x| x == n) { v.push(n.to_string()); } }
        v
    }
    pub fn rekorde(&self, verein: &str) -> Rekorde<'_> {
        let sp = self.spiele_mit(verein);
        let lauf = |ok: &dyn Fn(&SpielZeile) -> bool| sp.iter().fold((0, 0), |(n, m), x| if ok(x) { (n + 1, m.max(n + 1)) } else { (0, m) }).1;
        // goals for the club over every station and the running season, the coach's time or not
        let torschuetze = self.world.players.iter().enumerate().map(|(i, pl)| {
            let frueher: u32 = pl.profil.laufbahn.iter().filter(|x| x.1 == verein).map(|x| x.3 as u32).sum();
            (i, frueher + if pl.team >= 0 && self.world.clubs[pl.team as usize].name == verein { pl.goals as u32 } else { 0 })
        }).filter(|x| x.1 > 0).max_by_key(|x| x.1);
        Rekorde { spiele: sp.len(), davor: self.spiele_zuvor.get(verein).copied().unwrap_or(0) as usize, sieg: hoechster(sp.iter().copied()), pleite: hoechste(sp.iter().copied()), torreich: sp.iter().copied().max_by_key(|x| x.tore as u32 + x.gegentore as u32),
            ungeschlagen: lauf(&|x| x.tore >= x.gegentore), siege: lauf(&|x| x.tore > x.gegentore), torschuetze }
    }
    /// Daily after the transfer log: the dearest signing and sale of the club since the coach came (the log itself only
    /// keeps two seasons).
    pub fn transferrekord_merken(&mut self) {
        let (own, ab) = (self.own as i32, self.mgr_since);
        let mut r = self.transferrekorde.get(&self.club().name).cloned().unwrap_or_default();
        for w in self.world.wechsel.iter().filter(|w| w.art == 0 && w.fee > 0.0 && w.abs >= ab && (w.von == own || w.nach == own)) {
            let feld = if w.nach == own { &mut r.zugang } else { &mut r.abgang };
            if feld.as_ref().is_none_or(|x| w.fee > x.1) { *feld = Some((self.world.players[w.p].name.clone(), w.fee, w.abs / crate::date::SEASON_DAYS)); }
        }
        if r != Transferrekord::default() { let n = self.club().name.clone(); self.transferrekorde.insert(n, r); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direktvergleich_und_rekorde_je_verein() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let (heute, g, h) = (c.club().name.clone(), 1usize, 2usize);
        let z = |verein: &str, gegner, tore, gegentore, freundschaft| SpielZeile { verein: verein.into(), gegner, tore, gegentore, freundschaft, ..Default::default() };
        c.spiele = vec![z("A", g, 0, 9, false), z(&heute, g, 2, 1, false), z("", g, 0, 3, false), z(&heute, g, 9, 0, true), z(&heute, h, 1, 1, false), z(&heute, h, 4, 0, false), z(&heute, h, 2, 0, false)]; // roh
        let d = c.direktvergleich(g);
        assert_eq!(d.bilanz, [1, 0, 1, 2, 4], "neither the other club's match nor the friendly counts");
        assert_eq!((d.spiele[0].gegentore, d.sieg.unwrap().tore, d.pleite.unwrap().gegentore), (3, 2, 3));
        assert!(c.direktvergleich(3).spiele.is_empty());
        assert_eq!(c.gegnerliste(), vec![h, g]);
        assert_eq!(c.stationen(), vec![heute.clone(), "A".to_string()]); // roh
        let r = c.rekorde(&heute);
        assert_eq!((r.spiele, r.ungeschlagen, r.siege, r.sieg.unwrap().tore, r.pleite.unwrap().gegentore), (5, 3, 2, 4, 3));
        assert_eq!(c.rekorde("A").pleite.unwrap().gegentore, 9); // roh
    }
    #[test]
    fn transferrekord_bleibt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let w = |p, von, nach, fee, art| crate::world::Wechsel { p, von, nach, abs: c.mgr_since + 1, fee, art };
        c.world.wechsel = vec![w(1, 5, 0, 2e6, 0), w(2, 5, 0, 8e6, 0), w(3, 5, 0, 9e6, 1), w(4, 0, 6, 3e6, 0)];
        c.transferrekord_merken();
        c.world.wechsel.clear(); // the log forgets, the record stays
        c.transferrekord_merken();
        let r = &c.transferrekorde[&c.club().name];
        assert_eq!((r.zugang.as_ref().unwrap().1, r.abgang.as_ref().unwrap().1), (8e6, 3e6), "a loan is no record signing");
        assert_eq!(r.zugang.as_ref().unwrap().0, c.world.players[2].name);
    }
}
