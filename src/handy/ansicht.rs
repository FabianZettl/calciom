//! The phone's views and commands (mobile-ansicht.md 2.4, Teil 3 Stufe 1): small JSON forms built on the PC from the
//! career (texts already translated), never the whole career; commands call the same functions as the PC buttons.
//! "Tag weiter" and "Bis zum nächsten Ereignis" need the app and are handled in main.rs.
use crate::game::{Action, Career, Msg, Wo};
use crate::world::{money, pos_de, FORMATIONS};
use serde_json::{json, Value};

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
fn farbe(c: u32) -> String { format!("#{:06x}", c & 0xffffff) }

/// Gives every message without a number one (saves from before the number).
pub fn nummern(c: &mut Career) {
    for i in (0..c.inbox.len()).rev() { if c.inbox[i].id == 0 { c.msg_id += 1; c.inbox[i].id = c.msg_id; } }
}

pub fn seite(c: &mut Career, name: &str, stand: u64) -> Value {
    nummern(c);
    let kopf = kopf(c, stand);
    let inhalt = match name {
        "stand" => Value::Null,
        "zentrale" => zentrale(c),
        "post" => post(c),
        "kader" => kader(c),
        "taktik" => taktik(c),
        "tabelle" => tabelle(c),
        "markt" => markt(c),
        "training" => training(c),
        "scouting" => scouting(c),
        "verhandlungen" => verhandlungen(c),
        _ => json!({"nur_pc": true}),
    };
    json!({"kopf": kopf, "seite": inhalt})
}

fn kopf(c: &Career, stand: u64) -> Value {
    let cl = c.club();
    let heute = c.today_match().is_some();
    json!({
        "stand": stand, "verein": cl.name, "vid": cl.id, "farbe": farbe(cl.c1), "farbe2": farbe(cl.c2), "kurz": cl.short,
        "datum": crate::date::short(c.world.season, c.world.day), "ungelesen": c.unread(), "offen": c.open_decisions(),
        "spiel_heute": heute, "deadline": c.deadline(), "stunde": c.dl_stunde,
        "weiter": if heute { t("ui.main.zum_spiel") } else if c.deadline() && c.dl_stunde < 12 { t("ui.dl.naechste_stunde") } else { t("ui.main.naechster_tag") },
        "presse": c.press.as_ref().map(|p| json!({"frage": p.q, "antworten": p.answers.iter().map(|a| a.0.clone()).collect::<Vec<_>>()})),
        "rueckgaengig": c.undo.is_some(),
    })
}

fn zentrale(c: &Career) -> Value {
    let naechstes = c.next_match().map(|f| {
        let heim = f.h == c.own;
        let g = if heim { f.a } else { f.h };
        json!({"gegner": c.world.clubs[g].name, "gid": c.world.clubs[g].id, "heim": heim, "datum": crate::date::short(c.world.season, f.day), "tage": f.day.saturating_sub(c.world.day), "farbe": farbe(c.world.clubs[g].c1)})
    });
    let tab = c.world.table(c.league());
    let platz = tab.iter().position(|r| r.club == c.own).map(|i| i + 1).unwrap_or(0);
    let letzte: Vec<Value> = c.spiele.iter().rev().take(5).map(|s| json!({"gegner": c.world.clubs[s.gegner].short, "tore": s.tore, "gegentore": s.gegentore, "heim": s.heim})).collect();
    let wichtig: Vec<Value> = c.briefe().filter(|(_, m)| !m.done && m.action != Action::None && !matches!(m.action, Action::Report { .. })).take(4).map(|(_, m)| json!({"id": m.id, "titel": m.title, "von": crate::inhalt::anzeige(&m.from)})).collect();
    json!({
        "naechstes": naechstes, "platz": platz, "teams": tab.len(), "liga": c.world.leagues[c.league()].anzeige(), "ziel": c.club().goal_pos, "ziel_wort": c.club().goal_kind,
        "vertrauen": c.mensch.vorstand.round(), "fans": c.fans.round(), "kasse": money(c.club().balance), "budget": money(c.transfer_budget),
        "letzte": letzte, "wichtig": wichtig,
    })
}

fn post(c: &Career) -> Value {
    let cats = crate::game::cats_t();
    let optionen = |m: &Msg| -> Vec<Value> {
        match &m.action {
            _ if m.done => vec![],
            Action::Wahl { optionen, .. } => optionen.iter().enumerate().map(|(k, o)| json!({"wahl": k, "text": o.1})).collect(),
            Action::TransferOffer { .. } | Action::Complaint { .. } | Action::Graduate { .. } | Action::Expiring { .. } => vec![json!({"wahl": 0, "ja": true, "text": t("ui.handy.ja")}), json!({"wahl": 0, "ja": false, "text": t("ui.handy.nein")})],
            Action::JobOffer { .. } => vec![json!({"wahl": 0, "ja": true, "text": t("ui.handy.annehmen")}), json!({"wahl": 1, "ja": true, "text": t("ui.handy.verhandeln")}), json!({"wahl": 0, "ja": false, "text": t("ui.handy.ablehnen")})]
                .into_iter().chain([json!({"wahl": 1, "ja": false, "text": t("ui.bleiben.saison")}), json!({"wahl": 2, "ja": false, "text": t("ui.bleiben.naechste")})].into_iter().filter(|_| !c.fired)).collect(),
            _ => vec![],
        }
    };
    let liste: Vec<Value> = c.briefe().take(60).map(|(i, m)| {
        // the offers of a day are one entry, each with its own answers (angebote.rs)
        let angebote: Vec<Value> = c.angebote(i).iter().map(|a| json!({"id": a.id, "titel": a.name, "text": a.text(), "optionen": c.inbox.iter().find(|m| m.id == a.id).map(&optionen).unwrap_or_default()})).collect();
        let (optionen, text) = if angebote.is_empty() { (optionen(&m), m.body.as_str()) } else { (vec![], "") };
        let von = crate::inhalt::anzeige(&m.from).to_string();
        let von = match m.herkunft_text() { Some(h) => crate::tf!("profil.kurz_text", von, h), None => von };
        json!({"id": m.id, "titel": m.title, "von": von, "text": text, "angebote": angebote, "gelesen": m.read, "erledigt": m.done, "datum": crate::date::short(m.season, m.day), "bereich": cats.get(m.cat as usize).copied().unwrap_or(""), "optionen": optionen, "pflicht": m.pflicht})
    }).collect();
    json!({"liste": liste})
}

fn kader(c: &Career) -> Value {
    let liste: Vec<Value> = c.squad().into_iter().map(|p| {
        let pl = &c.world.players[p];
        json!({"p": p, "fid": pl.id, "nr": pl.no, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "staerke": c.gesamt(p).wert, "potenzial": crate::wertung::potenzial(pl).round(), "fitness": pl.fit.round(), "moral": pl.morale.round(),
            "form": pl.form, "verletzt": pl.inj, "gesperrt": c.world.gesperrt(p), "sperre": c.sperr_hinweis(p), "elf": c.xi.contains(&p), "wert": money(pl.value), "vertrag": crate::date::START_YEAR as u32 + pl.contract_end + 1,
            "tore": pl.goals, "spiele": pl.apps, "note": if pl.rn > 0 { (pl.avg_rating() * 10.0).round() / 10.0 } else { 0.0 }})
    }).collect();
    json!({"liste": liste})
}

fn taktik(c: &Career) -> Value {
    let slots = c.eigene_slots();
    let xi: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
    let elf: Vec<Value> = xi.iter().enumerate().map(|(k, &p)| { let pl = &c.world.players[p]; let slot = slots.get(k).copied().unwrap_or(&pl.pos); json!({"p": p, "platz": pos_de(slots.get(k).copied().unwrap_or("")), "name": pl.name, "pos": pos_de(&pl.pos), "staerke": c.gesamt_auf(p, slot, None).wert, "fitness": pl.fit.round()}) }).collect();
    let bank: Vec<Value> = c.squad().into_iter().filter(|p| !xi.contains(p)).map(|p| { let pl = &c.world.players[p]; json!({"p": p, "name": pl.name, "pos": pos_de(&pl.pos), "staerke": c.gesamt(p).wert, "fitness": pl.fit.round(), "verletzt": !c.world.verfuegbar(p)}) }).collect();
    json!({"formation": c.formation, "formationen": FORMATIONS, "elf": elf, "bank": bank})
}

fn tabelle(c: &Career) -> Value {
    let l = c.liga_vorgabe();
    let zeilen: Vec<Value> = c.world.table(l).iter().enumerate().map(|(i, r)| json!({"platz": i + 1, "verein": c.world.clubs[r.club].name, "eigen": r.club == c.own, "sp": r.p, "tore": format!("{}:{}", r.gf, r.ga), "pkt": r.pts})).collect();
    let f = crate::pages::wo_look(c, Wo::Liga(l)).seite.map(|s| { let h = |x: macroquad::prelude::Color| format!("#{:02x}{:02x}{:02x}", (x.r * 255.0).round() as u8, (x.g * 255.0).round() as u8, (x.b * 255.0).round() as u8); // roh
        json!({"kopf": h(s.verlauf[0]), "kopf_text": h(crate::ui::on(s.verlauf[0])), "rand": h(s.verlauf[1]), "a": h(s.zeilen[0]), "b": h(s.zeilen[1]), "text": h(crate::ui::on(s.zeilen[0])), "eigen": h(s.eigen), "eigen_text": h(crate::ui::on(s.eigen))}) });
    json!({"liga": c.world.leagues[l].anzeige(), "zeilen": zeilen, "farben": f})
}

/// The market from the sofa (Stufe 2, first part): the scouts' reports with the verdict, and the shortlist.
fn markt(c: &Career) -> Value {
    let zeile = |p: usize| {
        let pl = &c.world.players[p];
        let urteil = if c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 { t(&format!("ui.sb.urteil.{}", c.scout_urteil(p).urteil)) } else { "" };
        json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").to_string() },
            "staerke": c.staerke_text(p), "preis": if pl.team >= 0 { money(c.ask_price(p)) } else { t("iq.wechsel.frei").to_string() }, "urteil": urteil, "gemerkt": c.merkliste.contains(&p)})
    };
    let mut berichte: Vec<usize> = c.inbox.iter().filter_map(|m| if let Action::Report { pid } = m.action { Some(pid) } else { None }).filter(|&p| c.world.players[p].team != c.own as i32).collect();
    berichte.dedup();
    json!({"berichte": berichte.into_iter().take(15).map(zeile).collect::<Vec<_>>(), "merkliste": c.merkliste.iter().map(|&p| zeile(p)).collect::<Vec<_>>(), "budget": money(c.transfer_budget), "fenster": c.in_window().is_some()})
}

/// Stufe 2 (Konzept 3): the running scouting assignments with their proposals, and a new search per position group.
fn scouting(c: &Career) -> Value {
    let auftraege: Vec<Value> = c.auftraege.iter().rev().take(8).map(|x| {
        let titel = format!("{} · {}", t(&format!("ui.auftrag.art.{}", crate::auftraege::ARTEN[x.art as usize])), if x.gruppe.is_empty() { x.spieler.map(|p| c.world.players[p].name.clone()).unwrap_or_default() } else { t(&format!("ui.auftrag.gruppe.{}", x.gruppe)).to_string() });
        let vorschlaege: Vec<Value> = x.vorschlaege.iter().map(|&(p, _)| { let pl = &c.world.players[p];
            json!({"p": p, "fid": pl.id, "name": pl.name, "pos": pos_de(&pl.pos), "alter": pl.age, "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() }, "staerke": c.staerke_text(p), "preis": money(c.ask_price(p)), "urteil": t(&format!("ui.sb.urteil.{}", c.scout_urteil(p).urteil)), "gemerkt": c.merkliste.contains(&p)}) }).collect();
        json!({"titel": titel, "scout": x.scout, "fertig": x.fertig, "tage": x.ende.saturating_sub(c.abs()), "vorschlaege": vorschlaege})
    }).collect();
    let gruppen: Vec<Value> = ["tw", "iv", "av", "dm", "zm", "om", "fl", "hs", "st"].iter().map(|g| json!({"id": g, "name": t(&format!("ui.auftrag.gruppe.{g}")), "luecke": c.kaderluecke(g)})).collect();
    json!({"auftraege": auftraege, "gruppen": gruppen, "laufend": c.auftraege_laufend(), "max": c.auftraege_max()})
}
/// Stufe 2: the running negotiations to read (bidding stays at the PC for now).
fn verhandlungen(c: &Career) -> Value {
    let liste: Vec<Value> = c.negs.iter().map(|n| { let pl = &c.world.players[n.pid];
        json!({"name": pl.name, "verein": if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() }, "art": if n.renew { t("ui.handy.verlaengerung") } else { t("ui.handy.transfer") }, "runde": n.round, "text": n.text}) }).collect();
    json!({"liste": liste})
}
/// The training week to read, and the ready-made weeks to pick.
fn training(c: &mut Career) -> Value {
    c.wochenplan_an();
    let tage: Vec<Value> = c.wochenplan.tage.iter().enumerate().map(|(d, tag)| json!({"tag": t(&format!("training.tag.{d}")), "typ": t(&format!("tp.typ.{}", crate::trainingsplan::TYPEN[tag.typ as usize])),
        "einheiten": tag.slots.iter().map(|s| s.as_ref().map(|z| crate::trainingsplan::name(&z.einheit)).unwrap_or("–")).collect::<Vec<_>>()})).collect();
    let vorlagen: Vec<Value> = crate::trainingsplan::werk().into_iter().map(|(id, _)| json!({"id": id, "name": t(&format!("tp.vorlage.{id}.name"))})).collect();
    json!({"tage": tage, "vorlagen": vorlagen, "co": c.co_training})
}

/// A command from the phone (except the day steps, main.rs). Answer {ok, meldung}.
pub fn befehl(c: &mut Career, b: &Value) -> Value {
    nummern(c);
    let was = b["befehl"].as_str().unwrap_or("");
    let ok = |m: &str| json!({"ok": true, "meldung": m});
    let fehler = |m: &str| json!({"ok": false, "meldung": m});
    match was {
        "rueckgaengig" => if c.rueckgaengig() { ok(t("ui.handy.rueckgaengig_ok")) } else { fehler(t("ui.handy.nichts_rueckgaengig")) },
        "speichern" => match c.save_mit_sicherung() { Ok(()) => ok(t("ui.pages.gesichert")), Err(e) => fehler(&e) },
        "post_gelesen" => {
            let id = b["id"].as_u64().unwrap_or(0);
            match c.inbox.iter().position(|m| m.id == id) { Some(i) => { c.brief_gelesen(i); ok("") } None => fehler(t("ui.handy.nachricht_weg")) }
        }
        "post_entscheiden" => {
            let id = b["id"].as_u64().unwrap_or(0);
            let Some(i) = c.inbox.iter().position(|m| m.id == id) else { return fehler(t("ui.handy.nachricht_weg")) };
            if c.inbox[i].done { return fehler(t("ui.handy.schon_erledigt")); }
            c.undo_merken();
            c.answer(i, b["ja"].as_bool().unwrap_or(true), b["wahl"].as_u64().unwrap_or(0) as u8);
            ok(t("ui.handy.entschieden"))
        }
        "presse" => {
            if c.press.is_none() { return fehler(t("ui.handy.keine_presse")); }
            c.answer_press(b["wahl"].as_u64().map(|x| x as usize));
            ok(t("ui.handy.geantwortet"))
        }
        "formation" => { let f = b["nr"].as_u64().unwrap_or(0) as usize; if f < FORMATIONS.len() { c.formation_wechseln(f, 0.0); ok(FORMATIONS[f]) } else { fehler("") } }
        "co_aufstellen" => { c.auto_lineup(); ok(t("ui.handy.co_aufgestellt")) }
        // Stufe 2: a player search with a free scout in the own league, or a scout sent to one player
        "auftrag" | "scouten" => {
            let belegt: Vec<String> = c.auftraege.iter().filter(|x| !x.fertig).map(|x| x.scout.clone()).collect();
            let Some(scout) = c.scouts.iter().find(|s| !belegt.contains(&s.name)).map(|s| s.name.clone()) else { return fehler(t("ui.pages.alle_scouts_haben_schon_einen")) };
            let x = if was == "auftrag" {
                crate::auftraege::Auftrag { art: crate::auftraege::SUCHE, scout, gruppe: b["gruppe"].as_str().unwrap_or("st").to_string(), alter_min: 17, alter_max: 30, liga: Some(c.league()), ..Default::default() }
            } else {
                let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
                if p >= c.world.players.len() { return fehler(""); }
                crate::auftraege::Auftrag { art: crate::auftraege::BEOBACHTEN, scout, spieler: Some(p), ..Default::default() }
            };
            match c.auftrag_anlegen(x, if was == "auftrag" { 14 } else { 21 }) { Ok(m) => json!({"ok": true, "meldung": m}), Err(e) => fehler(&e) }
        }
        "merken" => {
            let p = b["p"].as_u64().unwrap_or(u64::MAX) as usize;
            if p >= c.world.players.len() { return fehler(""); }
            if c.merkliste.contains(&p) { c.merkliste.retain(|&x| x != p); ok(t("ui.handy.von_merkliste")) } else { c.merkliste.push(p); ok(t("ui.post.auf_merkliste")) }
        }
        "trainingswoche" => {
            let id = b["id"].as_str().unwrap_or("");
            match crate::trainingsplan::werk().into_iter().find(|w| w.0 == id) { Some(w) => { c.wochenplan = w.1; c.plan_uebernehmen(); ok(t("tp.ok.uebernommen")) } None => fehler("") }
        }
        "tauschen" => {
            let (a, z) = (b["a"].as_u64().unwrap_or(u64::MAX) as usize, b["b"].as_u64().unwrap_or(u64::MAX) as usize);
            let sq = c.squad();
            if !sq.contains(&a) || !sq.contains(&z) { return fehler(t("ui.handy.nicht_im_kader")); }
            // the eleven as it would play: whoever may not play next has given his place up already
            let elf = c.current_xi();
            if elf.len() == 11 { c.xi = elf.iter().map(|x| x.1).collect(); }
            for (rein, raus) in [(a, z), (z, a)] {
                if c.xi.contains(&raus) && !c.xi.contains(&rein) { if let Some(g) = c.fehlgrund(c.world.players[rein].id) { return fehler(&format!("{}: {g}", c.world.players[rein].name)); } } // roh
            }
            match (c.xi.iter().position(|&x| x == a), c.xi.iter().position(|&x| x == z)) {
                (Some(i), Some(j)) => c.xi.swap(i, j),
                (Some(i), None) => c.xi[i] = z,
                (None, Some(j)) => c.xi[j] = a,
                _ => return fehler(t("ui.handy.einer_in_der_elf")),
            }
            ok(t("ui.handy.getauscht"))
        }
        "simulieren" => {
            if c.today_match().is_none() { return fehler(t("ui.handy.kein_spiel")); }
            c.undo_merken();
            c.press = None;
            let res = c.prepare_match(None);
            c.apply_own_match(res);
            let r = c.last_result.clone().unwrap_or_default();
            let (eig, geg) = if r.h == c.own { (r.hg, r.ag) } else { (r.ag, r.hg) };
            let _ = c.save_mit_sicherung();
            // the events for the phone's minute-by-minute replay (goals, cards, substitutions, chances)
            let name = |p: usize| c.world.players[p].name.clone();
            let ereignisse: Vec<Value> = r.events.iter().map(|e| json!({"min": e.min, "seite": e.side, "art": e.kind, "name": name(e.pid), "zweiter": e.pid2.map(name)})).collect();
            json!({"ok": true, "meldung": format!("{} {}:{} {}", c.world.clubs[r.h].name, r.hg, r.ag, c.world.clubs[r.a].name),
                "ergebnis": {"eigen": eig, "gegner": geg, "bericht": r.reason, "heim": c.world.clubs[r.h].name, "gast": c.world.clubs[r.a].name, "hid": c.world.clubs[r.h].id, "aid": c.world.clubs[r.a].id,
                    "hfarbe": farbe(c.world.clubs[r.h].c1), "afarbe": farbe(c.world.clubs[r.a].c1), "hg": r.hg, "ag": r.ag, "ereignisse": ereignisse}})
        }
        _ => fehler(t("ui.handy.nur_pc")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stufe_zwei_scouting() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let s = seite(&mut c, "scouting", 0);
        assert_eq!(s["seite"]["gruppen"].as_array().unwrap().len(), 9);
        let r = befehl(&mut c, &json!({"befehl": "auftrag", "gruppe": "av"}));
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(seite(&mut c, "scouting", 0)["seite"]["auftraege"].as_array().unwrap().len(), 1);
        assert!(seite(&mut c, "verhandlungen", 0)["seite"]["liste"].is_array());
    }
    /// Two friendly requests of a day are one entry; each is answered by its own number.
    #[test]
    fn angebote_eines_tages_einzeln_beantworten() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.inbox.clear();
        c.world.day = crate::world::WINTER_BREAK.0;
        for g in [3, 4] {
            let n = c.world.clubs[g].name.clone();
            let art = format!("testanfrage:{g}:{}", c.world.day + 3);
            c.msg(1, &n, &n, "x", Action::Wahl { art, bezug: vec![], optionen: vec![("zusagen".into(), "Accept".into()), ("absagen".into(), "Decline".into())] });
        }
        let liste = |c: &mut Career| seite(c, "post", 0)["seite"]["liste"].clone();
        let l = liste(&mut c);
        assert_eq!((l.as_array().unwrap().len(), l[0]["angebote"].as_array().unwrap().len(), l[0]["optionen"].as_array().unwrap().len()), (1, 2, 0));
        assert_eq!(l[0]["angebote"][1]["optionen"].as_array().unwrap().len(), 2);
        befehl(&mut c, &json!({"befehl": "post_gelesen", "id": l[0]["id"]}));
        assert!(c.inbox.iter().all(|m| m.read));
        let id = l[0]["angebote"][1]["id"].clone();
        let r = befehl(&mut c, &json!({"befehl": "post_entscheiden", "id": id, "wahl": 1, "ja": true}));
        assert_eq!(r["ok"], true, "{r}");
        let l = liste(&mut c);
        assert_eq!((l[0]["erledigt"].as_bool(), l[0]["angebote"][1]["optionen"].as_array().unwrap().len(), l[0]["angebote"][0]["optionen"].as_array().unwrap().len()), (Some(false), 0, 2));
    }
}
