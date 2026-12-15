//! The way of treatment (Immersion idea 8, Fabian 15.12.): for a long injury of an own player the doctor offers a
//! choice. Surgery takes longer but the old spot stays safe afterwards; conservative treatment brings him back sooner
//! with a longer time of relapse risk (belastung.rs); a specialist abroad is quicker and normal, but costs money.
//! Unanswered the doctor goes on as before. Switch "behandlung"; numbers in medizin.toml [behandlung].
use crate::game::{Action, Career};

fn r(k: &str) -> f32 { crate::regeln::f("medizin", &format!("behandlung.{k}")) }
pub const WEGE: [&str; 3] = ["op", "konservativ", "spezialist"]; // roh

/// The factor on the relapse window after the injury, by the way chosen (1 OP, 2 conservative, 3 specialist, 0 none).
pub fn fenster_faktor(weg: u8) -> f32 {
    match weg { 1 => r("op_fenster"), 2 => r("konservativ_fenster"), _ => 1.0 }
}

impl Career {
    /// The specialist's bill: a share of the player's yearly wage, at least a floor.
    fn spezialist_kosten(&self, p: usize) -> f64 { (self.world.players[p].wage * r("spezialist_lohnanteil") as f64).max(r("spezialist_mindestens") as f64) }
    /// After a long injury of an own player: the doctor's choice in the inbox.
    pub fn behandlung_anbieten(&mut self, p: usize) {
        if !self.feature("behandlung") || (self.world.players[p].inj as f32) < r("ab_tagen") { return; } // roh
        let pl = &self.world.players[p];
        let (name, tage, art) = (pl.name.clone(), pl.inj as f32, pl.inj_name.clone());
        let t = |f: &str| format!("{:.0}", (tage * r(f)).round());
        let kosten = crate::world::money(self.spezialist_kosten(p));
        let opts = vec![
            (WEGE[0].to_string(), crate::tf!("ui.beh.op", t("op_tage"))),
            (WEGE[1].to_string(), crate::tf!("ui.beh.konservativ", t("konservativ_tage"))),
            (WEGE[2].to_string(), crate::tf!("ui.beh.spezialist", t("spezialist_tage"), kosten)),
        ];
        let text = crate::tf!(&self.vkey("ui.beh.text", &name), name.clone(), format!("{tage:.0}"), art);
        self.msg(1, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.beh.titel", name), &text, Action::Wahl { art: crate::id("behandlung:").into(), bezug: vec![p], optionen: opts });
        self.meldung_art(crate::pages::Art::Verletzung, vec![p]);
    }
    pub fn behandlung_antwort(&mut self, p: usize, key: &str) -> String {
        let Some(i) = WEGE.iter().position(|w| *w == key) else { return String::new() };
        if self.world.players[p].inj == 0 { return crate::inhalt::t("ui.beh.zu_spaet").into(); }
        let f = r(&format!("{key}_tage"));
        if i == 2 { let k = self.spezialist_kosten(p); self.book(crate::inhalt::t("ui.beh.buchung"), -k); }
        let name = self.world.players[p].name.clone();
        let pl = &mut self.world.players[p];
        pl.inj = ((pl.inj as f32 * f).round() as u16).max(1);
        pl.profil.behandlung = i as u8 + 1;
        crate::tf!(&format!("ui.beh.gewaehlt.{key}"), name, pl.inj)
    }
}

#[cfg(test)]
mod tests {
    use crate::game::{Action, Career};
    #[test]
    fn wege_und_folgen() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let p = c.squad()[4];
        c.world.players[p].inj = 5;
        let n = c.inbox.len();
        c.behandlung_anbieten(p);
        assert_eq!(c.inbox.len(), n, "a short injury needs no choice");
        c.world.players[p].inj = 40;
        c.behandlung_anbieten(p);
        assert!(matches!(&c.inbox[0].action, Action::Wahl { optionen, .. } if optionen.len() == 3));
        let geld = c.world.clubs[c.own].balance;
        c.behandlung_antwort(p, "spezialist"); // roh
        assert!(c.world.players[p].inj < 40 && c.world.clubs[c.own].balance < geld, "quicker, and the bill");
        // surgery: the relapse window afterwards is short
        let (mut a, mut b) = (c.world.players[p].clone(), c.world.players[p].clone());
        a.profil.verletzungen.push((0, 0, "x".into(), 40)); b.profil.verletzungen.push((0, 0, "x".into(), 40)); // roh
        (a.profil.behandlung, b.profil.behandlung) = (1, 2);
        crate::belastung::genesen(&mut a, 100);
        crate::belastung::genesen(&mut b, 100);
        assert!(a.profil.schon.bis < b.profil.schon.bis, "surgery {} against conservative {}", a.profil.schon.bis, b.profil.schon.bis);
        assert_eq!(a.profil.behandlung, 0);
    }
}
