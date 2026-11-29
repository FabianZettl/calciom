//! How much drama (Einstellungen › Features, Fabian 29.11.): Realistisch (the new default), Mehr, Absolutes Drama.
//! One factor on the chances of player talks, dressing-room rows, discipline incidents, stories and family moments;
//! transfer and contract themes stay as they are (drosselung.toml [drama]).
use crate::game::Career;

fn stufe_wert(key: &str, stufe: u8) -> f32 {
    crate::regeln::wert("drosselung", &format!("drama.{key}")).as_array().and_then(|a| a.get(stufe.min(2) as usize)).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32 // roh
}

impl Career {
    /// The factor on drama chances for the chosen level.
    pub fn drama(&self) -> f32 { stufe_wert("faktor", self.drama) } // roh
    /// New normal concerns of players per seven days.
    pub fn drama_woche(&self) -> usize { stufe_wert("woche", self.drama) as usize } // roh
    /// Whether this week's collected reports (co-trainer, development) are sent: every n-th week by the level.
    pub fn co_bericht_woche(&self) -> bool { (self.abs() / 7) % (stufe_wert("co_berichte_alle_wochen", self.drama).max(1.0) as u32) == 0 } // roh
    /// The factor for a player-talk theme: transfer and contract themes are not damped.
    pub fn drama_thema(&self, tid: &str) -> f32 {
        let aus = crate::regeln::wert("drosselung", "drama.ausgenommen"); // roh
        if aus.as_array().is_some_and(|a| a.iter().any(|x| x.as_str() == Some(tid))) { 1.0 } else { self.drama() }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    #[test]
    fn drama_stufen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        assert_eq!(c.drama, 0, "Realistisch is the default");
        let real = c.drama();
        c.drama = 2;
        assert!(c.drama() > real * 2.0 && c.drama_woche() > 1);
        assert_eq!(c.drama_thema("wechselgedanken"), 1.0, "transfer wishes are never damped");
        c.drama = 0;
        assert_eq!(c.drama_thema("wechselgedanken"), 1.0);
        assert!(c.drama_thema("kabinenstreit") < 0.5);
    }
}
