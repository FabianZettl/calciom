# CalcioM 0.9.0 – Calcio Management

Match scenes and an open result in the simulated match, a memory for your club, real calendars and kick-off times, and a look of its own for each league. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## The simulated match
- One pitch instead of two views. Goals and chances are played as scenes, and the clock stops while they run. Both teams stand in their formations with and without the ball.
- The result is open: the match is drawn in blocks of five minutes from how things stand on the pitch (substitutions, tired legs, red cards, mentality, shouts, the half-time talk, your tactics).
- Change your tactics during the match in the new Tactics tab. "At work now" shows what helps or hurts. Your own plan is back after the match, and the opponent reacts.

## Club and season
- **Club memory:** your record against every opponent, club records, and the tables of the last five seasons with the champions.
- **A calendar closer to reality:** season dates and kick-off times for 45 leagues. Dates outside the eight big leagues are estimates.
- Fixtures page and career record in the office.
- **Clubs level on points** are ordered by the rule of their league (head-to-head in Spain and Italy, for example). Deciding matches, away goals and fair play are not built.
- A look of its own for each league and competition.
- **Player development** can be set: slow, realistic (the new default, faster than before), fast or rapid. Ratings move every week, with the reason. The academy reports once a month.
- Sponsor talks with sliders. One message for several players on the same day.

## Beside your match in FL27 (little tested)
- Live table, the other matches of your league and a note when a goal falls there. **Nobody has tried this with FL27 running yet.** You can switch it off in Settings › Features.

## Starting FL27
- **Linux (little tested):** choose automatic, Steam, Lutris, Heroic or "I start it myself" in Settings › Football Life 2027. CalcioM only starts a game it finds in your own launchers; before, it could start a different Lutris game. Heroic is new and nobody has tried a real start through it yet.
- Missing world database files come from the game's CPKs. No match starts with old, missing or unlisted CalcioM modules; CalcioM tells you which one.

## Mod store
- The pack "Realistischer Spielplan 26/27" (eight leagues, openfootball, CC0) sets the real fixtures in new careers.

## Fixes
- A failed write of the career database could bring back an older backup.
- A save that fails in the background is now reported.
- Own goals count for the right side in the live table, the other matches and the half-time score.
- The live table counts points deductions, imported tables and split groups.
- A club listed twice in the kitserver's map.txt showed the wrong kits in the kit choice.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. Real names: Settings › Packs. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it to check the download. Windows is not tested on a real PC.
