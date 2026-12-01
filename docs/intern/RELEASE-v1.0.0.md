# CalcioM 1.0.0 – Calcio Management

A new, simpler interface and more of the rules of real football, most of which you can switch on or off in Settings › Features. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## The new interface
- **Ten fixed menu entries** instead of 21 in folding groups, at most five tabs each. Nothing was removed; related pages share a tab with a switch. The keys 1–9 and 0 open the entries.
- **One start page:** next match, what has to be done and why, form, club, season, table, scorers and fixtures.
- **Squad:** the chosen player stands beside the list with spider diagram, positions, value, wage, contract, form and season. Contracts are a view of the squad.
- **Transfers, tactics, training:** doubled pages merged, the line-up opens with one click, the opponent has his own tab.
- **One look** for all pages; light mode is neutral grey and white. **Competition look** for tables, rankings, awards, draws, trophy ceremonies, the match day, national-team tournaments, youth leagues and mail.

## Rules of real football
- **Substitutions** by league, cup and European competition, in simulated matches and in FL27.
- **Squad rules of the leagues:** registration lists, home-trained players, foreigner and non-EU limits, deadlines, for you and the AI clubs. Estimates are marked.
- **Friendly tournaments and tours** in summer and winter (International Champions Cup, USA and Asia tours, Audi Cup …). Fees are estimates.
- **Load and relapses:** an early comeback can reopen an injury, national-team trips and busy weeks cost fitness.

## Club and squad
- **Youth and loans:** leaps and standstills with a reason, monthly word from the loan club, recall, academy players can go out on loan.
- **Finances:** financial fair play (fine, purchase ban, points), wage limits by league, TV money by table place.
- **Board, fans, sacking:** a season goal you talk over, cup and European goals, reviews, the fans' own expectation.
- **Transfers:** agents, release clauses, loans with an option or obligation to buy, players who ask to leave.
- **Partner clubs** ask about your loan-listed players; no applications come when both places are taken.
- **Dressing room with grounds:** rows only between rivals for a position, "I want to play" only after enough matches left out, no more filler stories.

## TV graphics in FL27
- Live table, important goals elsewhere and match figures over the running match, in the look of the competition. Needs ReShade 6.8; one button in Settings › Features sets it up or takes it out. Other Champions, Europa and Conference League matches now run beside yours.

## Removed for now
- Phone access: no settings tab and no server, even if it was on before.

## Little tested
- **TV graphics** ran in FL27 on one Linux PC only, the match figures have not been checked there yet. Windows and HDR are not tested.
- Friendly tournaments have not been played in FL27 yet; the substitution rules are little tested in FL27.
- **Windows** is not tested on a real PC.
- **Spanish and French:** many new texts are still English.
- Existing careers carry on. On load they get the FIFA points of the data pack and, in mid-season, the board goals and fans' expectation; new counts (for example matches left out) start with the next match.

## Packs updated in ModStore
- **Real club history, legends and player careers** are no longer part of the program; they come with the pack "echte-vereinsgeschichte". Without it, club history and most derbys are missing, also in existing careers.
- **Rankings and groups:** UEFA points, club rankings, European entrants and Nations League groups (with promotion and relegation) come from the pack "Echte Ranglisten und Gruppen 26/27". UEFA bonus points count.

## Fixes
- Prizes, sales, loans and other one-off income no longer lower TV money, sponsors and tickets of the following months.
- A player on loan with us could be bought away through his clause.
- In leagues simulated by result only, a loaned player looked as if he never played.
- The crisis plan and the ultimatum counted one match too late.
- Spooling to the end of a training camp could crash with a full inbox.
- Country names and confederations are complete; the extra European place goes to the fifth.
- Development forecast (−42.7 per season after a form low), name links in mail, position colours in German.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Keep a copy of your careers: one saved in 1.0 may not load in 0.9. Real names: Settings › Packs. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it to check the download.
