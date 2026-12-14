# CalcioM 1.4.0 – Calcio Management

A season review told in chapters, European qualifying played for real, Greek as a sixth language, correct schedules for leagues with an odd number of clubs, calmer TV graphics, and many ideas and reports from the community. Thanks to LampropoulosAntoine for the Greek translation, to nujoom17 for a pull request, and to Octoh, mr.anonymo., Magic and everyone else who wrote to us. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Season review in chapters:** after the last day of the season a short documentary looks back in five chapters (the season, the squad, team of the season, board and finances, the football world); older reviews stay under Club › History. Every league and cup names its **team of the season** when it ends; your own players in it gain a little morale and market value, the club a little reputation. Switch: Settings › Features (Octoh).
- **Packs in your language:** names, descriptions and licences in the pack store follow the language you picked; the first-start window fits all packs, with Tick all. LivePatch 1.7 hooks the competition look at team selection too, so scoreboards follow the competition when CommonLib loads later. Little tested.
- **Show acceptance odds** (Settings › Features › Transfers, on by default): switch it off and negotiations no longer show the chance that a fee or wage offer is accepted, neither as a figure nor as a word or colour. The talks themselves stay the same.
- Fix: leagues with an odd number of clubs (Regionalliga Nordost, Südwest, Bayern and about 40 others) had a broken schedule: every club met only half the league, four times. Now everyone plays everyone home and away. A league whose season hasn't started is planned anew when the career loads; a season under way keeps its plan until the next one. Split leagues with more or fewer clubs than in reality (Belgium, Bulgaria, Serbia, Wales, Egypt) play whole rounds before the split; Scottish Championship, League One, League Two and the Swiss Challenge League play 36 matches; the Serbian Prva liga and the Danish 2. division split as in reality.
- **League formats from a pack:** a pack can set the rounds, splits and play-offs of single leagues for one world; the first one, `liga-regeln-gigapack`, covers eight leagues of the Gigapack world (Settings › Packs).
- Fix: a negotiation waiting for the other side's answer showed "your turn" in the list, the menu counter and the centre; it now says it is waiting and no longer counts as open.
- **Calmer TV graphics:** small square cards bottom right instead of wide bars, the match figures only at half-time and full time, the live table three times for 3 seconds with rows sliding to their new place, at least 12 seconds between two graphics. Fix: text in a TV graphic could come out blank. Update the add-on once under Settings › Features.
- **European qualifying played for real** from the second season: Q1 to Q3 and a play-off round in August, two legs, champions path, losers drop as at UEFA 2025/26; all rounds under Competitions.
- **Relegation ties** with two places where the league has them (Ukraine, Romania, Czechia, Bulgaria, Georgia, North Macedonia, Montenegro); no relegation play-off zone where the world has no league below.
- **Cups:** before the bracket the rounds show as matchdays in the cup's look; undrawn bracket rounds get their heading.
- Fix: the opponent's captain was always their goalkeeper in FL27; CalcioM now picks him from their starting eleven (captaincy, experience, time at the club, standing, fighting spirit). A transferred player no longer takes the captain and set-piece roles to his new club.
- **Greek (Ελληνικά)** as a sixth language under Settings › Display, translated by LampropoulosAntoine.
- **Scorer lists open profiles:** under Competitions, a click on a player in the top scorers, points, assists or ratings opens his profile, in every league and cup; the scorers of past seasons too (mr.anonymo.).
- Fix: a Master League save with more than one season played imports with its current leagues: promoted and relegated clubs sit in the right table with their fixtures, as far as the world has that league (thanks to nujoom17).

## Little tested
- The LivePatch 1.7 hook for the competition look (scoreboards when CommonLib loads later), the opponent's captain and the new TV graphics in a real FL27 match.
- About 26,000 Greek texts (conversations, inbox messages) are machine-translated.
- **Windows** has no test on a real PC by us yet.

## Known issues
- Starting a match directly can skip the stadium, tunnel and line-up scenes. We are working on it.
- From the second season on, days can take longer with the LivePatch. We are looking into it.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.4.0 may not load in 1.3.x. A league that has not started gets its new schedule on load, a running season keeps its old one. **TV graphics:** update the add-on once under Settings › Features. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
