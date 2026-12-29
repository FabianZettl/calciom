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
    pub fn co_bericht_woche(&self) -> bool { (crate::date::seit_start(self.abs()) / 7) % (stufe_wert("co_berichte_alle_wochen", self.drama).max(1.0) as u32) == 0 } // roh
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
    /// Count, not judge: every message kind of one season, the first day of each, and the rows by position.
    /// CALCIOM_SAMEN=7,8 picks the test worlds; CALCIOM_LISTE=1 prints the player talks with their day.
    #[test]
    #[ignore]
    fn meldungen_einer_saison() {
        let samen = std::env::var("CALCIOM_SAMEN").unwrap_or("7,8,9".into()); // roh
        let mut z: std::collections::BTreeMap<String, (usize, u32)> = Default::default();
        for s in samen.split(',').filter_map(|x| x.parse::<u64>().ok()) {
            // CALCIOM_WELT: a real database (only read); the built-in world has no abilities, so no training progress
            let mut c = match std::env::var("CALCIOM_WELT") { // roh
                Ok(d) => { let w = crate::world::World::from_pesdb(std::path::Path::new(&d), s).unwrap(); let own = w.clubs.iter().position(|c| c.name.to_lowercase().contains("chelsea")).unwrap_or(0); Career::new(w, own, "Test") }
                Err(_) => Career::new(crate::world::testwelt(s), (s % 12) as usize, "Test"), // roh
            };
            let mut gesehen = std::collections::HashSet::new();
            for _ in crate::date::KARRIERE_START..crate::date::SEASON_DAYS { // to 1 July: the first season
                c.auto_lineup();
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                c.ultimatum = None;
                let tag = c.world.day;
                if tag % 28 == 0 && std::env::var("CALCIOM_LISTE").is_ok() { // roh
                    let mut s: Vec<(f32, f32)> = c.squad().into_iter().map(|p| { let v: Vec<f32> = (0..5).map(|g| c.world.players[p].ent.verlauf.iter().rev().take(4).map(|w| w.gruppen[g]).sum()).collect(); (v.iter().copied().fold(0.0, f32::max), v.iter().copied().fold(0.0, f32::min)) }).collect();
                    s.sort_by(|a, b| b.0.total_cmp(&a.0));
                    eprintln!("T d{tag} plus {:?} minus {:?}", s.iter().take(3).map(|x| x.0).collect::<Vec<_>>(), s.iter().map(|x| x.1).fold(0.0, f32::min)); // roh
                }
                c.end_day().unwrap();
                if c.fired { break; }
                for m in &c.inbox {
                    if !gesehen.insert(m.id) { continue; }
                    let art = match &m.action {
                        crate::game::Action::Wahl { art, bezug, .. } => {
                            let mut k: String = art.split(':').take(2).collect::<Vec<_>>().join(":");
                            if art == "gespraech" || art.starts_with("gespraech:") { k = art.clone(); }
                            if art.starts_with("konflikt") || art.starts_with("disziplin:streit") { // roh
                                let pos: Vec<&str> = bezug.iter().map(|&p| c.world.players[p].pos.as_str()).collect();
                                k += if pos.len() == 2 && pos[0] == pos[1] { " =pos" } else if pos.len() == 2 && crate::world::part_of(pos[0]) == crate::world::part_of(pos[1]) { " =part" } else { " OTHER" }; // roh
                            }
                            k
                        }
                        crate::game::Action::None => format!("info {}", m.from.split(' ').next().unwrap_or("")), // roh
                        _ => "action".into(), // roh
                    };
                    if std::env::var("CALCIOM_LISTE").is_ok() && m.cat == 1 { eprintln!("L{s} d{tag} {art} | {} | {}", m.title, m.body.replace('\n', " ").chars().take(220).collect::<String>()); } // roh
                    let e = z.entry(art).or_insert((0, tag));
                    e.0 += 1;
                    e.1 = e.1.min(tag);
                }
            }
        }
        let mut v: Vec<_> = z.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
        eprintln!("TOTAL {}", v.iter().map(|x| x.1 .0).sum::<usize>()); // roh
        for (k, (n, d)) in v { eprintln!("M {n:5}  first day {d:3}  {k}"); } // roh
    }
}
