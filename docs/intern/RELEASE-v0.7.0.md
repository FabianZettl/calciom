# CalcioM 0.7.0 – Calcio Management

Stadium and kits are back in FL27's hands, European matches start again, and the Carabao Cup crash is fixed. National teams get their own menu, the big tournaments are drawn ahead of time, and the AI clubs make sensible transfers and live their own stories. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## New in 0.7.0

**National teams**
- National teams and U21 national teams have their own menu group. Each team has a page like a club page (stadium, coach, squad by lines) and a Competitions tab: World Cup, Euros, Nations League, Copa América, Africa Cup, Asian Cup, Gold Cup, OFC Nations Cup (U21: U21 Euros, U23 Asian Cup, Olympics) with the next edition's groups and all winners so far.
- National coaches pick their A and U21 squads right at the career start, also in existing saves.

**Fixtures and draws**
- At the start of each season your league's fixture list arrives as a message, and the opening match is in the news.
- World Cup, Euros and the other big tournaments are drawn half a year before they start. The groups come as news and a message (your players' nations marked), and the tournament is played in exactly those groups.
- "Draw all" shows the remaining ties at once. The European league phase (Champions League, Europa League, Conference League) has its own draw with your opponents by pot.

**A livelier world**
- AI clubs have events with consequences, shown in the news: fire sale after relegation, an investor who goes shopping, a new coach who clears out older players, a club in debt that must sell, a small club's star who wants to leave.
- League stories on two news days a week: new leader, winning runs and crises, coach under pressure, surprise and flop of the league, derby previews. At most six a week. (Spanish and French show these in English for now.)

**Smarter AI transfers**
- AI clubs keep at least 21 players and two fit goalkeepers, never go above 32, never overfill a position and never pay more than 2.5 times a player's value or more than they can afford. They no longer sell far below value or let their best player in a position go without a replacement. At the season change they fill missing positions first.
- The same rule applies to your bids: a club with no cover for a position won't sell.

**Fixes**
- Kit choice is switched off in CalcioM for now (FL27's standard teams keep their kits in the game's own archives). You can change kits in FL27 again, as before.
- Every friendly in FL27 is played at the home team's own stadium, set by the stadium module itself.
- Match length and difficulty are set by CalcioM before the match and can still be changed in FL27.
- European matches through FL27 start again: players not registered for the competition leave the eleven and the bench (your assistant fills the places and tells you).
- No more crash on a cup's fixtures page when the cup has amateur clubs (Carabao Cup, FA Cup).
- Linux: FL27 starts through its Steam shortcut when there is one, otherwise through Lutris as before.
- After each match CalcioM removes its presets (stadium, weather, competition, match rules) right away, not only when FL27 closes. A friendly played next in a still open FL27 no longer gets your home stadium.
- Possession read from FL27 is no longer always 50/50.
- FL27 plays a match by day or night from its kick-off time and the month's sunset (a Champions League evening match was played in daylight).
- Spanish and French: every conversation topic has its title in the language.
- The built-in media pool has only invented papers, stations and reporters. The real ones come from the real-data pack.

## Updating
Unpack over your old CalcioM (or PES M) folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it to check the download.
