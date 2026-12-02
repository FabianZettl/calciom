# CalcioM 1.0.1 – Calcio Management

Italian as a fifth language, a Kit Studio, a percentile wheel for every player, crowds that react to the match, bans per competition, budgets by league strength and much faster days on big worlds. Thanks to mysteini and dcMario83 for their pull requests, and to everyone who reported bugs. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Italian** as a fifth language (over 33,000 texts, players call you "Mister"). About 24,000 Spanish and French texts that still showed in English are translated too. English player texts call the manager "Boss".
- **Kit Studio** (by dcMario83): Squad › Kit shows the club's kits in 3D and embeds the PES Kit Studio editor; "Save for Sider" writes a new kit set with backups. Brand and sponsor logos come from the mod-store pack kit-markenlogos. Embedding on Linux is little tested.
- **Percentile wheel** in the player profile: 16 wedges (7 for goalkeepers) or 6 areas, compared with his position group in his league, the top 5 or top 10 leagues, or with another player. FL27 matches count at a 90-minute level.
- **Settings › Features in six groups**, each with one switch (On / Mixed / Off); saves keep every single setting.
- **Attendance by match:** derbies near sold out, title and relegation races draw more late in the season, midweek games a little emptier, top matches against the four biggest clubs. A line in the match report and, with TV graphics on, a picture over FL27 around minute 80 (switch: Attendance pop-up). Fix: home gate income was always booked as an average match.
- **Standout player cards:** up to three players in the match report and, with TV graphics on, over FL27 at half-time and full time (own switch).
- **Bans per competition:** red cards and yellow-card bans count and are served only in their competition (league and cup every 5th yellow; Europe the 3rd, then every second).
- **Transfer budgets by league strength:** smaller leagues no longer start with top-club money (Celtic 25.7m instead of 178.8m); known real revenues count only in their own country. Country names in the interface language; five small countries named correctly.
- **Transfer list** of AI clubs moves every week with reasons; a loan request opens talks with club and player. Over budget only when it is: finished deals, sales and drafts no longer eat the budget.
- **Line-up** (by mysteini): compact bench and reserve rows, click a player to see his strength on every spot, a second click swaps; right-click opens the profile.
- **Invented coach names** unique in the world (by mysteini) instead of 20 repeating ones.
- **Faster days**, above all on big worlds (by mysteini and us): the AI market and loans check cheap things first, the day runs in the background with a progress ring, the LivePatch merge no longer stalls with FL27 running, line-up changes write the database in well under a second.
- **Continental cups** outside Europe: AFC Champions League Elite, CAF Champions League and CONCACAF Champions Cup are played like the Libertadores; non-European clubs never enter UEFA competitions.
- **Inbox:** a full inbox drops old read messages first, unread ones and open decisions stay. Answers stay in their own message (they could land in a newer one). **Trophy cabinet** by kind with counts. **Squad › Out on loan** tab.
- **Scouting age bands** 16–21 / 22–25 / 26–29 instead of "up to X".
- Selling a player against his will: the offer says so and stays open instead of "done". Own players on loan elsewhere no longer show up in the market search. The Master League import says why no world fits a save.
- **Adding countries to a running career:** `calciom --laender-nachtragen <save.json> <world folder> <country,…>` takes whole countries from another FL world into a career.
- **FL27:** a second match in the same FL27 session no longer shows the previous match (direct start 1.34, LivePatch 1.5); friendlies sent to FL27 wear the competition look (LivePatch 1.4). Little tested.
- The help pack for bug reports names the game executable.
- **Match loading into FL27:** line-up changes write the database in the background instead of freezing the window; second legs started from CalcioM know the first-leg score (extra time and penalties only on a level aggregate, no away goals; little tested); sider.ini gets its old module lines switched back on instead of new ones.
- **Kick-off times:** European nights spread over 18:45 and 21:00 (far-east Conference League hosts 16:30), shown in the home club's local time; finals and the Super Cup at their real times; a time per match in domestic cups; Premier League and Ligue 1 weekends as in reality. Older saves get times for their future matches once on load.
- **European cups:** the league phase has exactly 8 matchdays (Conference League 6); a match could show up as "Matchday 9" or 10. Knockout play-offs and the round of 16 follow the UEFA bracket (9th vs 24th …, 1st and 2nd only meet in the final).
- **Form shown where it counts:** the squad list, the player card and the profile show the rating a player plays with now (strength plus form), with a form icon (one or two chevrons up or down); the base value and the reasons on hover. The abilities in the profile and the spider show the current values, the ones the form moves carry a small arrow. The weekly development report names for each player the change of the week, what he plays with now against his base, the three abilities that moved most and why ("3 top games in a row", "he is on a run"), and a confirmed run (+1 for good) gets its own line.
- **Form bonus at most +5:** a player's bonus on top of his strength stops at +5 (was +8), and the last points need a brutal run (rises from +3 count half, a third from 30). A run confirmed for three weeks becomes a permanent +1 on his abilities, after which he can play himself up to +5 again; from 24 it takes four weeks, from 30 six (one a season), from 33 eight. Older saves come back to +5 on the next day.
- **Third theme "OLED black"** beside Sunday (light) and Floodlights (dark): a truly black background, cards set off only slightly (Settings › Display).

## Little tested
- Kit Studio embedding on Linux, standout cards and the attendance picture over a real FL27 match, the second match in the same FL27 session, second legs in FL27.
- **Windows** is still not tested on a real PC.
- Italian, Spanish and French come from a translation pass; tell us about odd lines in #bug-reports.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.0.1 may not load in 1.0.0. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it to check the download.
