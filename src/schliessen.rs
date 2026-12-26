//! Closing the window (code audit 25.12.): the career is saved first. Before, everything since the last weekly autosave
//! was gone. A day step or a save still running is waited for; a save that fails keeps the window open once.

/// What the main loop does after a frame.
#[derive(Debug, PartialEq)]
pub enum Schritt { Weiter, Ende, Fehler(String) }

/// A second click on the close button after this many seconds quits at once (something hangs).
const GEDULD_S: f64 = 3.0;

#[derive(Default)]
pub struct Schliessen { seit: Option<f64>, gescheitert: bool }

impl Schliessen {
    /// Closing is under way: the "Saving …" card is shown and no new day starts.
    pub fn laeuft(&self) -> bool { self.seit.is_some() }
    /// Once per frame. `angefragt`: the window was asked to close in this frame; `arbeitet`: a day step or a save runs in
    /// the background; `sichern`: writes the open career. The frame of the request only shows the card.
    pub fn schritt(&mut self, angefragt: bool, jetzt: f64, arbeitet: bool, sichern: impl FnOnce() -> Result<(), String>) -> Schritt {
        match self.seit {
            None if angefragt => { self.seit = Some(jetzt); return Schritt::Weiter; }
            None => return Schritt::Weiter,
            Some(t) if angefragt && jetzt - t > GEDULD_S => return Schritt::Ende,
            Some(_) if arbeitet => return Schritt::Weiter,
            Some(_) => {}
        }
        match sichern() {
            Ok(()) => Schritt::Ende,
            // told once already: closing again quits without saving
            Err(_) if self.gescheitert => Schritt::Ende,
            Err(e) => { *self = Schliessen { seit: None, gescheitert: true }; Schritt::Fehler(e) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nie() -> Result<(), String> { panic!("no save in this frame") }
    #[test]
    fn sichert_vor_dem_schliessen() {
        let mut s = Schliessen::default();
        assert_eq!(s.schritt(false, 1.0, false, nie), Schritt::Weiter);
        assert_eq!(s.schritt(true, 2.0, false, nie), Schritt::Weiter, "the card comes first");
        assert!(s.laeuft());
        assert_eq!(s.schritt(false, 2.1, true, nie), Schritt::Weiter, "a running day is waited for");
        assert_eq!(s.schritt(true, 2.2, true, nie), Schritt::Weiter, "a double click does not cut it off");
        assert_eq!(s.schritt(false, 9.0, false, || Ok(())), Schritt::Ende);
    }
    #[test]
    fn fehler_haelt_das_fenster_einmal_offen() {
        let mut s = Schliessen::default();
        s.schritt(true, 1.0, false, nie);
        assert_eq!(s.schritt(false, 1.1, false, || Err("disk full".into())), Schritt::Fehler("disk full".into()));
        assert!(!s.laeuft());
        assert_eq!(s.schritt(false, 5.0, false, nie), Schritt::Weiter, "the game goes on");
        s.schritt(true, 6.0, false, nie);
        assert_eq!(s.schritt(false, 6.1, false, || Err("disk full".into())), Schritt::Ende, "the second time it closes");
    }
    #[test]
    fn haengt_etwas_schliesst_der_zweite_klick() {
        let mut s = Schliessen::default();
        s.schritt(true, 1.0, true, nie);
        assert_eq!(s.schritt(true, 5.0, true, nie), Schritt::Ende);
    }
}
