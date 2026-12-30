//! The opponent reads our game (Fabian 29.12.): in the running FL27 match his coach looks at where our attacks go (left,
//! centre, right) and whether we build up short or long, and answers what repeats. A good coach sees it after fewer scenes
//! and answers better, a weak one late or never. He only knows what everyone in the ground can see, never the buttons.
//! Every answer opens something else: a closed centre leaves the wings, a wide defence leaves the centre, pressing high
//! leaves the space behind, dropping off leaves the space in front. After each look he starts counting again, so whoever
//! changes his game makes him change back. Written by livetaktik.rs through its checked way, as part of its limited number
//! of changes. Switch "gegner_liest"; numbers in gegner.toml [liest].
use crate::fl27::Extra;
use crate::game::Career;
use crate::gegnerplan::add;
use crate::taktik9::Taktik9;
use pesm_coaching_zone::live::MatchView;

fn g(k: &str) -> f32 { crate::regeln::f("gegner", &format!("liest.{k}")) }

/// What he found in our game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lesart { Mitte, Fluegel, Lang, Kurz }
/// Our game so far as he sees it: actions in his third (left, centre, right), and our mean pass against his.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bild { pub seiten: [u32; 3], pub laenge: Option<f32> }
/// What he knows: the answer he wants now, and the actions he had counted at the last look.
#[derive(Clone, Copy, Debug, Default)]
pub struct Notiz { pub will: Option<Lesart>, pub gezaehlt: [u32; 3] }

impl Bild {
    /// `wir`: our side in the view.
    pub fn aus(m: &MatchView, e: &Extra, wir: usize) -> Bild {
        let laenge = |s: usize| {
            let n: u32 = m.players.iter().filter(|p| p.side == s).map(|p| p.passes_ok).sum();
            let weg: f32 = e.plaetze.iter().filter(|p| p.side as usize == s).filter_map(|p| p.weg).map(|w| w[2]).sum();
            (n as f32 >= g("paesse_ab") && weg > 0.0).then(|| weg / n as f32)
        };
        Bild { seiten: e.angriff.map_or([0; 3], |a| a[wir]), laenge: laenge(wir).zip(laenge(1 - wir)).map(|(a, b)| a / b) }
    }
}
impl Lesart {
    /// What stands out; the side of the attacks goes before the build-up.
    fn erkennen(neu: [u32; 3], laenge: Option<f32>) -> Option<Lesart> {
        let n = neu.iter().sum::<u32>().max(1) as f32;
        let mitte = 100.0 * neu[1] as f32 / n;
        if mitte >= g("mitte_ab") { return Some(Lesart::Mitte); }
        if 100.0 - mitte >= g("fluegel_ab") { return Some(Lesart::Fluegel); }
        match laenge { Some(x) if x >= g("lang_ab") => Some(Lesart::Lang), Some(x) if x <= g("kurz_bis") => Some(Lesart::Kurz), _ => None }
    }
    /// His plan with the answer.
    pub fn plan(self, k: &Taktik9) -> Taktik9 {
        let mut n = k.clone();
        match self {
            Lesart::Mitte => add(&mut n, "kompakt", 1), // roh
            Lesart::Fluegel => add(&mut n, "kompakt", -1), // roh
            Lesart::Lang => add(&mut n, "linie", -1), // roh
            Lesart::Kurz => { add(&mut n, "linie", 1); add(&mut n, "pressing", 1); } // roh
        }
        n
    }
    /// The defensive zone FL27 knows, for a coach who can do more than move the lines (0 centre, 1 wings).
    pub fn bereich(self) -> Option<u32> { match self { Lesart::Mitte => Some(0), Lesart::Fluegel => Some(1), _ => None } }
    pub fn key(self) -> &'static str { match self { Lesart::Mitte => "mitte", Lesart::Fluegel => "fluegel", Lesart::Lang => "lang", Lesart::Kurz => "kurz" } } // roh
}

impl Career {
    /// How well the club's coach reads a match, 0..1: his name and his type.
    pub fn lese_koennen(&self, club: usize) -> f32 {
        let ruhm = self.world.clubs[club].trainer.as_ref().map_or(2, |t| t.fame).clamp(1, 5) as f32;
        let typ = crate::regeln::f("ki_trainer", &format!("typ.{}.anpassung", crate::ki::TYPEN[self.ki_typ(club)]));
        g(crate::id("ruhm")) * (ruhm - 1.0) / 4.0 + (1.0 - g(crate::id("ruhm"))) * (typ / 1.2).clamp(0.0, 1.0)
    }
    /// Another look at our game: enough new scenes, or he stays with what he has.
    pub fn liest(&self, club: usize, minute: u32, b: &Bild, z: &mut Notiz) -> Option<Lesart> {
        if !self.feature("gegner_liest") { return None; } // roh
        let k = self.lese_koennen(club);
        if k < g("koennen_ab") || (minute as f32) < g("ab_minute") || minute as f32 > g("bis_minute") { return z.will; }
        let neu: [u32; 3] = std::array::from_fn(|i| b.seiten[i].saturating_sub(z.gezaehlt[i]));
        if (neu.iter().sum::<u32>() as f32) < g("szenen_schwach") + (g("szenen_gut") - g("szenen_schwach")) * k { return z.will; }
        *z = Notiz { will: Lesart::erkennen(neu, b.laenge), gezaehlt: b.seiten };
        z.will
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere(ruhm: u8, typ: &str) -> (Career, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let t = crate::ki::TYPEN.iter().position(|x| *x == typ).unwrap();
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.ki_typ(k) == t).expect("a coach of this type");
        c.world.clubs[k].trainer.get_or_insert_with(Default::default).fame = ruhm;
        (c, k)
    }
    /// The first minute with an answer when we attack with these shares, two actions a minute.
    fn erste(c: &Career, k: usize, teil: [u32; 3], laenge: Option<f32>) -> Option<(u32, Lesart)> {
        let mut z = Notiz::default();
        (1..=90).find_map(|m| c.liest(k, m, &Bild { seiten: teil.map(|x| x * m * 2 / 100), laenge }, &mut z).map(|l| (m, l)))
    }
    #[test]
    fn gute_frueher_schwache_nie() {
        let (gut, a) = karriere(5, "reaktiv"); // roh
        let (mittel, b) = karriere(3, "pragmatisch"); // roh
        let (schwach, s) = karriere(1, "starr"); // roh
        let (x, y) = (erste(&gut, a, [8, 84, 8], None).unwrap(), erste(&mittel, b, [8, 84, 8], None).unwrap());
        assert!(x.1 == Lesart::Mitte && y.1 == Lesart::Mitte && x.0 >= 15 && x.0 + 5 < y.0, "{x:?} {y:?}");
        assert_eq!(erste(&schwach, s, [8, 84, 8], None), None);
        assert_eq!(erste(&gut, a, [16, 68, 16], None), None, "an ordinary mix");
        assert_eq!(erste(&gut, a, [50, 46, 4], None).unwrap().1, Lesart::Fluegel);
        assert_eq!(erste(&gut, a, [16, 68, 16], Some(1.4)).unwrap().1, Lesart::Lang);
        assert_eq!(erste(&gut, a, [16, 68, 16], Some(0.7)).unwrap().1, Lesart::Kurz);
    }
    /// Whoever changes his game makes him go back.
    #[test]
    fn er_rechnet_neu() {
        let (mut c, k) = karriere(5, "reaktiv"); // roh
        let mut z = Notiz::default();
        assert_eq!(c.liest(k, 30, &Bild { seiten: [2, 40, 2], laenge: None }, &mut z), Some(Lesart::Mitte));
        assert_eq!(c.liest(k, 32, &Bild { seiten: [12, 42, 12], laenge: None }, &mut z), Some(Lesart::Mitte), "too few new scenes");
        assert_eq!(c.liest(k, 50, &Bild { seiten: [30, 45, 30], laenge: None }, &mut z), Some(Lesart::Fluegel));
        assert_eq!(c.liest(k, 70, &Bild { seiten: [37, 80, 37], laenge: None }, &mut z), None);
        c.set_feature("gegner_liest", false); // roh
        assert_eq!(c.liest(k, 80, &Bild { seiten: [37, 180, 37], laenge: None }, &mut z), None);
    }
    /// Every answer has its price: what it closes in one place it opens in another.
    #[test]
    fn jede_antwort_kostet() {
        let k = Taktik9::default();
        let r = |l: Lesart, n: &str| l.plan(&k).r(n) as i32 - k.r(n) as i32;
        assert!(r(Lesart::Mitte, "kompakt") > 0 && r(Lesart::Fluegel, "kompakt") < 0 && r(Lesart::Lang, "linie") < 0 && r(Lesart::Kurz, "linie") > 0); // roh
    }
}
