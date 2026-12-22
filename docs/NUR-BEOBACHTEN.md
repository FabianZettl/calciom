# Watch-only leagues (nur beobachten)

Community wish (21.12.): trim the world for speed without losing the clubs and players of the countries left out.

## What it does
- Career start › Simulated world › *Choose countries*: a click on a country goes active → watch only → off.
  First choice: the ten countries with the strongest first league active, all others watch-only. The own club's
  country is always active. *Active tiers per country* (All / 1 / 2 / 3): lower tiers of active countries are
  watched too (the own league always stays active).
- Off countries are not read at all (as before: `World::from_pesdb_nur`).
- Watched leagues (`League::beobachten`, serde default `false`, so old saves load unchanged):
  - no fixtures (`make_fixtures` returns early), no national cup made only of them (`pokal_anlegen_mit` ignores
    watched leagues), no promotion or relegation into or out of them (`wechsel_rechnen`);
  - their clubs don't buy in the daily AI market (`detailliert`) nor in the weekly simple market (`market_round`),
    don't train (`ki_training_tag`) and skip the daily recovery unless a European match left them tired or hurt
    (`recover_all`); the weekly development (`develop_week`) leaves them out;
  - they stay sellers: other clubs and the player can buy their players, scout them, open profiles;
  - season end (`beobachtet_saisonende`, first step of `season_end`): an estimated final table from club strength plus
    luck (sd 2.5 strength points) as the league's table base (`League::basis`), so the archive, European places,
    qualifying rounds, EPS and the CONMEBOL/AFC/CAF/CONCACAF cups read it; then the whole season's development in one
    step (`World::entwickeln(.., jahr = true)`). Ageing, contracts and retirements run with everyone's at the season end.
  - their European and continental matches are played as usual.
- League page of a watched league: a short note instead of an empty table (after the season end the estimated table).
- No job offers or applications at clubs of watched leagues (`angebot_erlaubt`, `bewerben`).

## Limits
- Watched clubs don't sell to each other and only reach a new squad through other clubs buying, the youth intake and
  the season-end refill (`kader_auffuellen`).
- Their players get no season stats (apps, goals) and so no performance-based potential change.
- Lower tiers of an active country that are watched: the lowest active tier has no relegation (and nobody comes up).
- The estimated table has no cup winner; a European cup-winner place falls to the next club of the table.
- The choice is made once at the career start; it can't be changed in a running career.
- In the start screen without a club and with "up to three leagues", the country list has little room (as before).

## Timing (Megapack: 189 countries, 337 leagues, 5030 clubs, 132,620 players; Chelsea; 372 days from the start)
Measured 21.12. with `src/tempo.rs`: `CALCIOM_TEMPO_WELT=<pesdb> CALCIOM_TEMPO_TAGE=372 [CALCIOM_TEMPO_LAENDER=10 [CALCIOM_TEMPO_REST=aus]]`.

| ms | all active | 10 active + rest watched | only 10 (rest off) |
|---|---|---|---|
| mean day | 473 | 222 | 103 |
| normal day (no match, no window) | 272 | 116 | 56 |
| window day without matches | 1152 | 555 | 206 |
| match day (>200 matches) | 499 | 219 | 139 |
| season change | 4208 | 3071 | 511 |
| save file | 483 MB | 436 MB | 105 MB |
| load | 3024 | 2520 | 634 |

What is left on watched window days is the market itself: AI clubs of the active leagues look through all 132k players
(the bigger pool is the point) and complete more deals. The save stays big because the watched players stay in it.
