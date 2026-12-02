//! Timing of the steps that run in the interface, on a copy of a real (large) career:
//! CALCIOM_KARRIEREN=<folder with a copy> CALCIOM_MESS_KARRIERE=<name> cargo test --release leistung -- --ignored --nocapture
#[cfg(test)]
mod tests {
    use std::time::Instant;
    fn ms(t: Instant) -> String { format!("{:.0} ms", t.elapsed().as_secs_f64() * 1000.0) }
    #[test]
    #[ignore]
    fn leistung_echte_karriere() {
        let name = std::env::var("CALCIOM_MESS_KARRIERE").expect("CALCIOM_MESS_KARRIERE");
        let p = crate::game::save_dir().join(format!("{name}.json"));
        let t = Instant::now();
        let mut c = crate::game::load(&p).unwrap();
        eprintln!("laden: {} ({} Spieler, {} Vereine)", ms(t), c.world.players.len(), c.world.clubs.len());
        c.fl27_cpk.clear(); // nothing mirrored into a livecpk
        let t = Instant::now(); let f = c.db_fingerabdruck(); eprintln!("db_fingerabdruck: {} ({f:x})", ms(t));
        let t = Instant::now(); let k = c.clone(); eprintln!("clone (undo_merken): {}", ms(t)); drop(k);
        let t = Instant::now(); let d = serde_json::to_vec(&c).unwrap(); eprintln!("serde to_vec (save): {} ({} MB)", ms(t), d.len() >> 20); drop(d);
        let t = Instant::now(); let s = c.squad(); eprintln!("squad: {} ({})", ms(t), s.len());
        for i in 0..3 {
            if i == 1 && c.xi.len() > 1 { c.xi.swap(0, 1); }
            let t = Instant::now(); let r = c.fl27_schreiben(); eprintln!("fl27_schreiben #{i}: {} {:?}", ms(t), r.map(|(n, d)| (n, d)));
        }
        let t = Instant::now(); let r = c.db_schreiben(); eprintln!("db_schreiben: {} {:?}", ms(t), r.is_ok());
    }
}
