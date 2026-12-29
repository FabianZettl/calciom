# Season from 1 July to 30 June (28.12.2026)

Day 0 was 1 August until 28.12.2026. Now day 0 is **1 July** and day 364 is **30 June**, like the contracts and loans of
European football. A new career still starts on 1 August (day 31, `date::KARRIERE_START`). Every date keeps its weekday.

| | before | now |
|---|---|---|
| Season's end (loans back, contracts out, budgets, promotion, new fixtures) | 31 July | 30 June, new state on 1 July |
| Summer window | days 334–364 of the old season and 0–30 of the new | days 0–61, one piece |
| Winter window | 153–183 | 184–214 |
| Last league day, June finals | 301, 319 | 332, 350 |

## Running careers

`src/saisonjuli.rs`, called once by `game::load`. The marker is `Career::kalender` (missing or 0: old calendar, 1: July). Before
the conversion the file is copied to `<name>.vor-saison-juli.json` in the folder for backups; without that copy the career is not opened.

* **absolute** (season × 365 + day): + 31. Where 0 means "none" ("deadline" below), 0 stays 0. Values from `u32::MAX / 4` ("never") stay.
* **season day**: + 31.
* **pair** (season and day in two fields): + 31; an old day from 334 (July) becomes day − 334 of the next season.
* **length, count, id, season, year, week or month number**: unchanged. Week and month numbers are counted by `date::seit_start`
  from 1 August 2026 as before, so weekly and monthly things go on in their rhythm.

A career that stands **in July** is put on 30 June, converted, and gets its season's change at the end of loading
(`juli_nachholen`). It then stands on the same date in the new season. Friendlies fixed for July stay.

## The fields

All 170 serialised structs below `Career` were read. A field that is not in this table holds no date.

### Career and what hangs on it

| Struct | Field | Kind |
|---|---|---|
| Career | `mgr_since` | absolute; 0 of a live start without history stays 0 (set right by `load`) |
| Career | `trainees_ab`, `erlaubnis_ab`, `vorfall_zuletzt.0`, `welt_post.0`, `lockruf_bis`, `bleibt_bis`, `ruhe_bis`, `boykott_bis`, `live_stand` | deadline |
| Career | `erste_woche_ab`, `stab_abwerbung_zuletzt` | absolute; their 0 is the career's start, a new career sets day 31 |
| Career | `wissen_info.0`, `stab_alt.1` | deadline |
| Career | `probetrainings.1`, `vorab.0`, `sandbox.3`, `vorkauf.1`, `gespraech_termine.0`, `ultimatum`, `bitten.0`, `vfristen.1`, `meilensteine.1`, `spieler_ms.2`, `pool_antworten.1`, `pool_rauschen`, `pool_zuletzt.1`, `pool_folgen.2`, `teamevents.1`, `event_punkte.0` | absolute |
| Career | `trikotwahl.0` | season day |
| Msg, News | `season` + `day` | pair |
| Msg | `frist` / `spieltag` | deadline / absolute |
| Neg (talks, and `geplant`: agreed moves that wait for a window) | `reply_day`, `ends`, `liegt_bis`, `haken_bis`, `kl.ab`, `kl.leihe_bis` | deadline |
| Vorvertrag | `tag` / `ab`, `kl.*` | absolute / deadline |
| Vorvertrag | `years` | length after the season of `ab`: one less when `ab` was in July, which belongs to the next season now |
| Sondierung | `tag`, `antwort` | absolute |
| Auftrag | `start`, `ende` | absolute |
| Anbahnung, Rate, Kredit | `fertig`, `faellig`, `beginn` | absolute |
| Anbahnung | `ab` (first day of a later window, 0 = at once) | deadline |
| Bedingung, KoopAngebot, KoopSuche | `frist`, `frist`, `bis` | deadline |
| Belastungsplan | `pause.0`, `wichtig.0`, `stamm.0` | absolute |
| Bild, SpielZeile, VerlaufPunkt, SpielWerte | `abs` | absolute (`season` beside it is the season the match counted for: unchanged) |
| Moment | `abs` / `feier.tag` | absolute / deadline |
| MarktStatus | `seit` | absolute (signed), 0 stays |
| Abgang, Vorgabe | `tag` | absolute |
| Notiz | `datum`, `fenster` | deadline |
| Scout person | `bis`, `auftrag_bis` / `pruefen.2` | deadline / absolute |
| Stab, Leben | `bis`, `seit` | deadline |
| Neubau, Stadion | `fertig`, `bau.fertig`, `chronik.0` | deadline, absolute, absolute |
| Termin (friendlies), Tour | `tag`, `tage` | season day |
| Szenario | `tag` | season day, 0 stays |
| Zustaendig | `log.0` / `bericht` | absolute / deadline |
| Geschichten, Bogen | `start`, `last` / `tag`, `mem_last` | absolute / deadline |
| WeltStand, Abgabe | `shopping.1`, `gemeldet.1`, `bis` | absolute |
| Wechselmarkt, Wunsch, Fall | `anruf`, `angebot`, `wunsch`, `seit`, `bis` | deadline |
| Medien | `themen.1`, `zusagen.2/.3`, `geruechte.1`, `aussagen.0`, `aktion_sperre.1`, `sendung.2` / `sendung_zuletzt` | absolute / deadline |
| Mensch | `gruende`, `konflikte.seit`, `strafen.0`, `anliegen`, `job_sperre.1`, `neg_sperre.1`, `co_eintraege.0`, `co_sperre.1`, `story_sperre.1`, `story_folgen.2`, `story_anliegen.1`, `story_erzaehlt.1`, `elfen.abs` | absolute |
| Mensch | `vertrag_bis` | deadline |
| Versprechen | `seit`, `frist` / `entschieden` | absolute / deadline |
| Manager, Bewerbung | `anwerbung.1`, `bewerbung_sperre.1`, `seit` / `halten_bis`, `entscheid` | absolute / deadline |
| Privat | `jahrestag` | season day that comes round every year: (x + 31) mod 365 |
| Privat | `gruende.0`, `kinder.1`, `sponsoren.2`, `kurs.1`, `besuche.1`, `auszuege.abs` / `erschoepft_gemeldet`, `termine.bis`, `termine.abgesagt` | absolute / deadline |
| Wirtschaft | `bau.2`, `heimspiele.0`, `investor.seit` / `vertraege.frist`, `angebote.frist`, `investor_frage`, `ffp.sperre_bis` | absolute / deadline |

### World

| Struct | Field | Kind |
|---|---|---|
| World | `season` + `day` | pair (July: see above) |
| Fixture | `day` | season day; open league matches after 30 June move to free days before it |
| Turnier (title rounds) | `von`, `bis`, `tage`, `ko_tage` | season day; the open end (`bis`) at most 365 |
| Cup, CupFx | `days`, `f.day` | season day; may be past 364 (Club World Cup in July, see below) |
| PlanTage, PlanLiga | `pausen`, `europa`, `spiele.0` | season day |
| NatTurnier (finals and qualifying) | `spiele.tag` | deadline |
| World | `nat_weg` | absolute (from, until) |
| Wechsel | `abs` | absolute |
| Spielbericht | `season` + `day` | pair |
| Eingespielt | `seit.1` / `ab`, `vorher` | absolute / deadline |
| Club, Trainer, coach pool | `ki_bis`, `frei_ab` | deadline |
| Player | `joined`, `talk_day`, `leihe.bis_tag`, `leihe.beginn` | deadline |
| Profil | `verletzungen.0/.1` | pair |
| Profil | `oben`, `schon.von`, `schon.bis`, `daheim.1` | deadline |
| Ent | `seit`, `bis`, `sperre_bis`, `rueckkehr_bis`, `inj_beginn`, `rueck_bis`, `reha_bei`, `fitm_bis`, `wege.2` | deadline |
| Ent | `letzter_sprung`, `anlaesse.1`, `verlauf.tag`, `ausfaelle`, `ohne_bedarf.1` | absolute |
| Nw | `seit`, `bis`, `gefragt` / `ende.1` | deadline / absolute |
| Psyche | `vorfall`, `streik_ab`, `phase_bis`, `phase_sperre`, `sprung_sperre`, `versprechen_gebrochen`, `verlaengert` | deadline |
| Psyche | `dyn_gruende.0`, `gespr.0`, `angebote`, `sperre.1`, `umschulung.1`, `umschulung_start` | absolute |
| Baum (players and coach) | `lernziel.2`, `pos_lernt.1`, `log.0`, `vorschlag.1` | absolute |

### Looks like a date, is none (unchanged)

| Field | What it is |
|---|---|
| `contract_end`, `Leihe.bis`, `Koop.bis`, `Sponsor.bis`, `Profil.ende`, `comeback_frage`, `rueckkauf.2`, `Umfeld.antritt`, `stil_seit`, `spielplan_gemeldet`, `sommerfenster_aus`, `experten_platz.0`, `Ffp.kaeufe`, `Ffp.gewarnt`, `Geschichten.done/.hist` | season. "Ends with season s" was 31 July of that year and is 30 June now |
| `Neg.leihe.0`, `Kredit.monate`, `Ent.dauer`, `Neg.years` | length |
| `shm_monat`, `wg.woche`, `angebot_monat`, `anfrage` (sponsors), `wv_plan.0` | week or month number, always from `date::seit_start`: old day 100 and new day 131 give the same one |
| `wo_stand.1`, `elf_der_woche.1`, `rekord_gemeldet.1`, `Scout.seen` | count |
| `echt`, `echt_pokal`, `pool_ketten.1` | player or club ids |
| `NatSpiel.slot` | row of the bracket |

Files with dates as "MM-DD" (rules, tours, cups) are read through `date.rs` and needed no change. `spielplan.json` data packages count
from 1 August and still do; `ligaregeln.rs` adds the 31 days while reading.

Rule files (`regeln/*.toml`) of a data pack or the person's own copies that hold season days count from 1 August too, unless they carry
`saison_ab_juli = true` as the built-in ones do. `regeln.rs` (`alte_tage`) adds the 31 days while reading: `supercup_tag`, `gala_tag`,
the award days, `verfall_saisontag`, the tours' days and `vertrag_ab`. The pack echte-wettbewerbe is such a file (days 9 and 88): it
works as it is, with old and new versions. Whoever writes 1-July days into a pack adds the mark, but versions before the change
would then read them wrongly. An old own copy's transfer windows per country (`korridore.toml` `[fenster]`) are left out, because
they were cut at 1 August; the built-in windows count.

## Matches after 30 June

* National teams (Euro 2028 until 9 July, World Cup 2030 until 21 July, Copa, Africa Cup) store absolute days and simply go on.
* The Club World Cup stores season days. `Cup::ueber_wechsel` takes a running one along into the new season (days − 365).
  A converted career that stands in the middle of it goes the same way (test `karriere_in_der_klub_wm`).
* League rounds of 1 August have a Friday match on 31 July, but not in the first season: a career begins on 1 August.
* The UEFA qualifying rounds 1 and 2 are in July, round 3 and the play-offs in August. In the first season (start on 1 August) all rounds
  are played in August as before.

## Moves agreed for 1 July

1 July is the season's change and the first day of the window. The order:

1. The day step of 30 June ends. `saisonwechsel` starts, with `world.day` at 365: `World::letztes_fenster` reads that as 1 July.
2. `leihen_ende`: season loans end, so do loans whose day has come and loans of players whose contract with their club ends on
   30 June, whatever their end day (six months from January end on 2 July or later).
3. `vorvertraege_vollziehen`: pre-contracts and moves between AI clubs. Their contracts count from the season that begins
   (`Vorvertrag::vertrag_bis`).
4. Contracts run out, squads are filled, the new season begins on day 0.
5. The new transfer budget (`neues_saisonbudget`): fees promised for moves still to come stay set aside on top of it.
6. The day step of 1 July: our agreed purchases, sales and loans (`geplante_wechsel`), like on the first day of the winter window.

Nobody whose contract ends on 30 June can be bought or borrowed for 1 July; talks about him end when the winter window closes.
Test: `saisonjuli::vereinbartes_zum_ersten_juli`, with a career of this calendar and a converted one.

## Known limits

* The first season of a new career has eleven months (1 August to 30 June); the first contracts and loans end a month earlier than before.
* A career that stood in July: league matches still open there are not played, because its season ends while loading. It gets no
  tour invitation in that summer unless it had one.
* A Club World Cup won in July counts for the new season.
* The monthly step (`day % 30`) falls on another date than before, once a shorter or longer month while converting.
* The windows of Australia and Saudi Arabia keep their real dates.

## Tests that meant an old date (29.12., after merging main)

Day numbers in tests that came from main or were missed at first. Each stands for the same date as before (+31):

| Test | Old day | Why it failed |
|---|---|---|
| `wechseltermin`: `gehalt_der_kommenden_zaehlt`, `trainer_geht_kauf_bleibt_beim_alten_verein`, `vergebener_spieler_ist_gesperrt` | 60 → 91 (30 September) | day 60 is 30 August now, the window is open and he moves at once |
| `wechseltermin::klauseln_erst_mit_dem_wechsel` | 200 → 231 (17 February) | day 200 is 17 January now, window open |
| `nachwuchs::wirkt_je_faehigkeit` | start 2 → 33 | the leap waits for day 40, which weekly steps from day 2 never hit |
| `farm::zwei_partner_keine_bewerbung` | 190.. → 221.. | the days now ran over 1 February, when partners with too few loans leave |
| `ausserhalb::leihe_weg_wartet`, `transfer::leihe_im_juli_gilt_fuer_die_neue_saison` | July of season 0 → season 1 | a window in July belongs to the season that begins; both still check that the season's end before it does not end the loan |
| `pokalregeln::fa_cup_wochenenden` | 161 → 192 (9 January) | the number was missed, the weekend itself is right |
| `kontinental::alle_kontinente_zwei_saisons` | day 364 → 0 at the change | the test set up the new season on the old season's last day; the game sets the day first |
| `kaderliste::werte_der_datei` | 31, 185 → 62, 216 | 1 September and 2 February |
| `mlimport::saisontage` | 1 August, 31 July → 1 July, 30 June | first and last day of the season |
| `zustaendig::testspiele_bis_zur_grenze_und_alter_stand` | 2, 4, 6, 11 → 33, 35, 37, 42 | the friendlies lay before the career's start |
| `karrierestart_fertig_oder_gar_nicht`, `zweite_karriere_ueberschreibt_nie` | 0, 1 → 31, 32 | a career starts on day 31 |
| `mensch::saison_mit_allen_systemen`, `storys::regeln_und_texte_aus_der_vorlage` | 365 days → to 1 July | the loop ran a month into the next season, where the sacked coach has no club (main sacks him at the season's end as well) |
| `pesdb::megapack_16_bit` | 365 days → to 1 July | the same loop, red without data packs only |
| `medien::pokalspiel_ohne_punkte_und_tabelle` | – | no date: with another draw the bag was full and began again; the test now looks at every line drawn |

`saisonjuli::alter_spielstand_behaelt_jedes_datum` was right: the game put league matches on 31 July 2026, a day before the career
begins (`ligaregeln.rs`, `anstoss_mit`).

`zustaendig::eine_saison_alles_abgegeben` was right too: a promised contract was broken on its last day, and in the same evening the
staff extended the player's contract. The day a promise is decided now belongs to it (`zst_im_wort`); the staff acts a week later.
