# CalcioM 1.7.1 – Calcio Management

Your ground with its real layout and a plan to build it stand by stand, a fix for a crash at kick-off with some sider.ini setups, correct formations in FL27, and a handful of community wishes. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Stadium plan:** Club › Stadium shows your ground from above with its real layout (round or square, running track, stands with names, closed corners, roofs, terraces). Click a stand, corner or the pitch to see what can be built (a tier, a roof, seats instead of terraces, a closed corner, floodlights, scoreboard, removing the track) with cost, time, places and effect beforehand. Tight grounds bring a little more atmosphere and home advantage, roofs keep the weather off the crowd. A one-time free correction ("This is what my stadium looks like"), renaming stands, finished works in the club history and season review. A new stadium starts from a template (round arena, English box, with a running track, small jewel box) and a size. Real layouts come from the new pack `stadien` in the ModStore (© OpenStreetMap contributors, ODbL); clubs without data get a ground that fits their league and size. Existing careers keep their capacity. Switch under Settings › Features.
- Fix: the line-up card no longer mixes three strength figures: in FL27 mode it shows the overall FL27 shows for the player on that slot (form included), the hover explains it (base, form) and lists the simulation's match strength today apart; the swap markers use the same figure and the role list is labelled as role ratings (thanks: u/dr_Primus).
- **Match length and difficulty for the whole career:** the last step of a new career has two optional fields; a value picked there holds for every match and shows as fixed on match day (reaches FL27 with the direct start; FL27's own match menu can still change it) (thanks: yourdog).
- **Pre-match → press conference:** if the pre-match press conference is still pending, a button on the kick-off card takes you straight to its questions (thanks: dr_Primus).
- **Other matches:** scorers on the other grounds show their club's short name, in the list and in the goal flash (thanks: dr_Primus).
- Youth players and regens get a short shirt name (surname in capitals, with an initial when a squad mate shares it) instead of the full name; existing ones switch at the next match, real players stay as they are (thanks: Octoh).
- Fix: a penalty shoot-out played in FL27 in a friendly tournament (Audi Cup and the like) no longer counts as match goals (score, scorers, goals against); it decides the tie and shows as "1:1 (4:3 pens)". Matches already taken over keep their old figures (thanks: yourdog).
- Fix: youth players and regens are no longer all 188 cm / 80 kg: height depends on position, weight fits the height; existing careers redraw their generated players once on load, real FL players stay as they are (thanks: Da King).
- Fix: U17/U19 youth-league goals and matches no longer count as first-team numbers (scorer lists, news, awards, season review); the profile shows them in their own "Youth league" line, existing careers are cleaned up on load.
- Fix: formations other than 4-3-3 and 4-4-2 (3-5-2, 4-2-3-1, 5-3-2) could arrive in FL27 as 4-3-3; every player now stays inside the area FL27 allows for his position, also freely moved ones and the in/out of possession shapes (thanks: u/dr_Primus).
- Fix: with `luajit.ext.enabled = 0` in sider.ini the local match screen stayed empty (no teams, kits, stadium) and FL27 crashed at kick-off; CalcioM now switches it to 1 when it sets up sider.ini for a match and notes it in calciom.log (thanks: Roflcopter.).
- Fix: picking a preset like 4-4-2 for the shape with or against the ball no longer shuffles players into the wrong spots (wingers on the other side or up front); every player takes the nearest spot in the new shape.

## Important
- **Stadium plan** reads the real layout of each ground from the optional `stadien` pack (Settings › Packs, needs 1.7.1). Without it, grounds get a layout that fits their league and size. Old careers keep their capacity.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- The formation and shape fixes are not yet confirmed in a real FL27 match; whether FL27 switches shapes mid-match is still being tested.
- Stadium works and their effect on atmosphere use our own estimates.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.7.1 may not load in 1.7.0. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
