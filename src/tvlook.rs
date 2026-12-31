//! The look of a TV graphic (tv.rs): every league and cup has one, from its entry in wettbewerbslook.toml (`tv`) or derived
//! from its colours or its country's. Whatever comes out is readable: colours that would swallow the text are moved.
use crate::pages::{Look, Seite};
use crate::ui::{alpha, hex, kontrast, on};
use macroquad::prelude::*;

/// Contrast of text on its ground: large bold type (heads), everything else.
const GROSS: f32 = 3.0;
const TEXT: f32 = 4.5;

pub struct TvLook {
    /// The colours of the page's look with the TV values in them: head (`verlauf`), rows, own row.
    pub se: Seite,
    pub kopf_text: [Color; 2],
    /// Ground of a card, top and bottom.
    pub flaeche: [Color; 2],
    pub fuss: Color,
    pub linie: Color,
    pub linie_h: f32,
    pub ecken: f32,
    pub sterne: bool,
    zeilen_text: Option<Color>,
}
fn mix(a: Color, b: Color, t: f32) -> Color { Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0) }
/// `c` moved towards `ziel` until `ok`.
fn bis(c: Color, ziel: Color, ok: impl Fn(Color) -> bool) -> Color { (0..=10).map(|k| mix(c, ziel, k as f32 / 10.0)).find(|x| ok(*x)).unwrap_or(ziel) }
/// The ground darker (light ones lighter) until small text on it reads well.
fn tragend(c: Color) -> Color { bis(c, if on(c) == WHITE { BLACK } else { WHITE }, |x| kontrast(on(x), x) >= TEXT) }

impl TvLook {
    pub fn aus(lk: &Look) -> Option<TvLook> {
        let mut se = lk.seite.clone()?;
        let w = lk.tv;
        let farbe = |v: &serde_json::Value| v.as_str().and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok()).map(hex);
        let paar = |k: &str, sonst: [Color; 2]| match (farbe(&w[k][0]), farbe(&w[k][1])) { (Some(a), Some(b)) => [a, b], _ => sonst };
        let zahl = |k: &str, sonst: f32| w[k].as_f64().map_or(sonst, |x| x as f32);
        let mut kopf = paar("kopf", se.verlauf); // roh
        // white as on TV wherever it can be read
        let auf = |c: Color| if kontrast(WHITE, c) >= GROSS { WHITE } else { on(c) };
        // a slanted head has two plates with a text each, a gradient one text over both ends
        if !se.schraeg { let t = auf(kopf[0]); kopf[1] = bis(kopf[1], kopf[0], |x| kontrast(t, x) >= GROSS); }
        let kopf_text = [auf(kopf[0]), if se.schraeg { auf(kopf[1]) } else { auf(kopf[0]) }];
        se.verlauf = kopf;
        let dunkel = |c: Color| bis(c, BLACK, |x| kontrast(WHITE, x) >= 9.0);
        let flaeche = paar("flaeche", [mix(se.farben[1], lk.c1, 0.12), se.farben[0]]).map(dunkel); // roh
        se.zeilen = paar("zeilen", se.zeilen).map(tragend); // roh
        let abstand = |x: Color| se.zeilen.iter().all(|z| kontrast(x, *z) >= 1.35);
        let eigen = tragend(farbe(&w["eigen"]).unwrap_or(se.eigen)); // roh
        // the own row stands out from both row colours
        se.eigen = if abstand(eigen) { eigen } else { let ziel = if on(se.zeilen[0]) == WHITE { WHITE } else { BLACK }; tragend(bis(eigen, ziel, abstand)) };
        let zeilen_text = farbe(&w["zeilen_text"]).filter(|t| se.zeilen.iter().all(|z| kontrast(*t, *z) >= TEXT)); // roh
        let linie = farbe(&w["linie"]).unwrap_or(lk.akzent); // roh
        Some(TvLook { kopf_text, flaeche, fuss: tragend(farbe(&w["fuss"]).unwrap_or(hex(0xf2f3f5))), linie, linie_h: zahl("linie_hoehe", 3.0), // roh
            ecken: zahl("ecken", if se.schraeg { 0.0 } else { 10.0 }), sterne: w["sterne"].as_bool().unwrap_or(false), zeilen_text, se }) // roh
    }
    /// The text colour on a ground of this look.
    pub fn auf(&self, bg: Color) -> Color { self.zeilen_text.filter(|_| self.se.zeilen.contains(&bg)).unwrap_or(on(bg)) }
    /// A quieter one for second lines, still readable.
    pub fn leise(&self, bg: Color) -> Color { let f = self.auf(bg); let m = mix(bg, f, 0.8); if kontrast(m, bg) >= TEXT { m } else { f } }
    /// A mark in the look's colour that shows on `bg`.
    pub fn marke(&self, bg: Color) -> Color { if kontrast(self.se.eigen, bg) > 1.3 { self.se.eigen } else { self.auf(bg) } }
    /// Ground of a card, with the stars where the look has them.
    pub fn grund(&self, r: Rect) {
        crate::ui::gradient_v(r.x, r.y, r.w, r.h, self.flaeche[0], self.flaeche[1]);
        if self.sterne { self.sterne_in(r); }
    }
    pub fn sterne_in(&self, r: Rect) {
        let n = (r.w * r.h / 9000.0).clamp(6.0, 60.0) as u32;
        for k in 0..n {
            let (fx, fy, g) = ((k * 7919 % 1009) as f32 / 1009.0, (k * 104729 % 997) as f32 / 997.0, 7.0 + (k % 4) as f32 * 6.0);
            if r.w > 2.0 * g && r.h > 2.0 * g { crate::pages::stern(r.x + g + (r.w - 2.0 * g) * fx, r.y + g + (r.h - 2.0 * g) * fy, g, alpha(self.linie, 0.09)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every entry of the rule file, every country and an unknown one: head, rows, own row, footer and ground can be read.
    #[test]
    fn jeder_wettbewerb_ist_lesbar() {
        let c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let schluessel = |k: &str| crate::regeln::wert("wettbewerbslook", k).as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
        let mut alle: Vec<(String, u8, String)> = vec![(String::new(), 1, String::new()), (String::new(), 2, String::new()), (String::new(), 3, String::new()), (String::new(), 6, "Nirgendwo".into())]; // roh
        alle.extend(schluessel("liga").into_iter().map(|k| (k, 9, String::new())));
        alle.extend(schluessel("pokal").into_iter().map(|k| (k.clone(), 0, k)));
        alle.extend(schluessel("land").into_iter().flat_map(|l| [(String::new(), 9, l.clone()), (String::new(), 0, l)]));
        assert!(alle.len() > 60);
        for (key, kind, land) in alle {
            let wer = format!("{key}/{kind}/{land}");
            let t = TvLook::aus(&crate::pages::wettbewerb_look(&c, &key, kind, &land)).expect("every look has page colours");
            let k = |a: Color, b: Color, min: f32, was: &str| assert!(kontrast(a, b) >= min - 0.01, "{wer}: {was} {:.2}", kontrast(a, b));
            for i in 0..2 {
                k(t.kopf_text[i], t.se.verlauf[i], GROSS, "head");
                k(t.auf(t.se.zeilen[i]), t.se.zeilen[i], TEXT, "row");
                k(t.leise(t.se.zeilen[i]), t.se.zeilen[i], TEXT, "second line");
                k(t.auf(t.flaeche[i]), t.flaeche[i], TEXT, "ground");
                k(t.se.eigen, t.se.zeilen[i], 1.3, "own row beside the others");
            }
            k(t.auf(t.se.eigen), t.se.eigen, TEXT, "own row");
            k(t.auf(t.fuss), t.fuss, TEXT, "footer");
        }
        let pl = TvLook::aus(&crate::pages::wettbewerb_look(&c, "ENGLAND_D1_LEAGUE", 9, "England")).unwrap(); // roh
        assert_eq!((pl.auf(pl.se.zeilen[0]), pl.linie_h, pl.ecken), (hex(0x37003c), 4.0, 20.0), "the entry's own values");
    }
}
