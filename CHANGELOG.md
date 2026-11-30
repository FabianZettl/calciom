# Changelog

CalcioM (Calcio Management) was called PES M until version 0.2.1. Full release notes: [Releases page](https://github.com/FabianZettl/calciom/releases).

## Next release (planned)

## 0.9.0 – 30.11.2026
- **Player development** can be set in Settings › Features: slow, realistic (the new default, faster than before), fast or rapid, for all clubs and at most up to the potential. Young players who play a lot grow faster.
- **Weekly ratings:** every week players go up and down by performances, training, morale, team spirit and results, with the reason. The development report comes every week; the academy report once a month.
- **Fixtures** page in the office with every own match of the season, and the coach's **career record**.
- **A calendar as in reality:** season dates and kick-off times for 45 leagues, the strongest match in the top slot, the last day together, midweek rounds only where needed. Dates outside the eight big leagues are estimates.
- **Mod store:** the pack "Realistischer Spielplan 26/27" (eight leagues, openfootball, CC0) sets the real fixtures of 2026/27 in new careers.
- **Sponsor talks with sliders:** sum, years and bonus, three attempts, the sponsor's mood as a bar.
- **One message for several players:** debuts, first call-ups and the like of one day are summed up in the inbox, the paper and the full screen.
- Fix: a save that fails in the background is now reported.
- **Starting FL27 on Linux:** choose automatic, Steam, Lutris, Heroic or "I start it myself" in Settings › Football Life 2027. Fix: CalcioM could start a different Lutris game; only a game found in your own launchers is started. Heroic is new and little tested.
- Missing world database files come from the game's CPKs, and no match starts with old, missing or unlisted CalcioM modules.
- **Match scenes.** The simulated match has one pitch instead of two views. Goals and chances are played as scenes (build-up, through ball, cross, cut-back, counter, corner, free kick, long shot, rebound, own goal) and the clock stops while they run. Both teams stand in their formations with and without the ball and move by their plan.
- **The result is open.** Your simulated match is drawn in blocks of five minutes from how things stand on the pitch: substitutions, tired legs, red cards, mentality, shouts, the half-time talk and your tactics.
- **Tactics during the match:** a style or single settings in the new Tactics tab; "At work now" shows what helps or hurts. After the match your own plan is back. The opponent reacts to the score and to your change.
- Shots already taken stay as they were after an intervention. Own goals count for the right side in the live table, the other matches and the half-time score.
- A look of its own for each league and competition.
- **Club memory:** the record against every opponent (club history, opponent report, match page), records per club with the longest winning run, record scorer, record signing and sale, and the tables of the last five seasons with the league's champions.
- **The other grounds beside your match in FL27:** live table, the other matches of your league and a small note when a goal falls there. Kick-off times count, also in the simulated match. A match broken off in FL27 changes nothing about the other results. Not yet tried with FL27 running.
- **Clubs level on points** are ordered by the rule of their league (31 leagues differ from goal difference first), for example head-to-head in Spain and Italy. Deciding matches, away goals and fair play are not built.
- Each of these can be switched off in Settings › Features. Fix: the live table counts points deductions, imported tables and split groups.
- Fix: a club listed twice in the kitserver's map.txt showed the kits of the first line in the kit choice; the game uses the last one.
- Fix: a failed write of the career database could bring back an older backup.

## 0.8.0 – 30.11.2026
- **New tactics engine.** Ten tactic styles plus a clean slate, each with a short description, the staff's strengths and risks, and formations with and without the ball. The squad's fit is shown per style. Mentality in seven steps. Roles with the ball are FL27's own playing styles. Transitions, phases and rest defence: counter-press or regroup after losing the ball, counter at once or hold shape after winning it. The tabs follow a coach's order: Style, Line-up, Roles & fit, Instructions & FL27, Set pieces, Opponent.
- **Opponents play their coach's own style**, adapted to the gap in strength and to how you play. The opponent tab shows the coach's real formation.
- Tactics corrections: no thumbs up for a style without the players' abilities, "Opponents adapt" switched off writes nothing into FL27, regroup after losing the ball holds with high pressing too, roles as dropdowns with stars, and the opponent tab falls back to the world's formation.
- **Live into the running FL27:** your tactics and game plan (the seven team switches, support, line, compactness), and the opponent's adapted plan. New and little tested: transfers between clubs FL27 knows also go into its squads. Brand-new players still need a restart.
- **Kit choice is back** for every team: kitserver kits, otherwise the game's own kits from its archives. Kits you change in FL27 stay.
- **Negotiations with sliders and choice fields:** fee, wage, length, raises, goal, match and title bonuses, milestone and survival bonuses, sell-on, release clause, buy-back, instalments.
- **AI clubs sign fewer players per window.** The limit depends on the club's strength in its league and the tier: 7 to 10 arrivals in summer (1 to 5 on loan), 2 to 4 in winter (1 or 2 on loan). Free transfers count too. A thin squad or position may still be filled.
- **Team spirit:** a player protest costs team spirit only when it grows, and it grows at most every two weeks. In July several offers could run out on the same day and take it up two steps at once. Unhappy players ask to leave a little less often.
- **Injuries and bans in full screen** like a signing, with the matches missed and the assistant's stand-in.
- **Club page:** arrivals and departures of the latest transfer window.
- Long lists scroll in many views instead of being cut off.
- Fewer unsellable players: a club only says no outright when its squad would break, for its idol or for a top club's young regular. A key player is expensive instead.
- Talks and press: the answers show only their tone, what they change comes after the click.
- Anonymous statistics now have a receiver. They stay off unless you switch them on (Settings › Save).

## 0.7.1 – 29.11.2026
- **Fix:** a possible crash after the SmokePatch logo: the home stadium rule first checks that the stadium tables exist (a stadiums.lua from another pack may lack them) and otherwise leaves the stadium to FL27.
- **Mod store** in Settings › Packs: CalcioM itself ships without real data (names of club officials, coaches, competitions, journalists). You load the packs you want in the mod store; the first visit asks which ones. The start screen points to the mod store at the first start of each new version.
- **CONMEBOL Libertadores and Sudamericana:** places from last season's table and cups, eight groups of four, then two-legged knockout rounds.
- **How much happens** (Settings › Features): Realistic (new default), More or Full drama. Player talks, dressing-room rows, discipline and stories follow the level; transfer and contract topics always come. Players act on their future: a key player with less than a year left sets a deadline for a new offer, and unhappy players ask to leave sooner.
- **Report a bug** (Settings › Save): shows the whole report first (version, system, what CalcioM found of FL27, the last log lines, with your home folder, user name and e-mail addresses removed), then opens a prefilled GitHub issue or copies it for Discord. After a crash the next start offers to send the report. Anonymous statistics are off by default and currently sent nowhere.
- **Line-up:** set the bench by hand (drag a bench card onto a reserve card or back).
- **Newspaper texts** in the voice of each paper (tabloid, quality paper, local paper, fan forum, ticker), only from real events: your match report, long injuries, the day's biggest transfer, the table on Mondays, the top scorer on Thursdays.
- A career started without a club no longer looks like a start at a small club: the side bar says no club, club pages stay hidden until you take a job, and the start opens the inbox with the offers.
- Player photos show again in careers saved before the game folder moved.
- AI pass photos are painted only once per player.
- Clubs without an original crest get a drawn crest in their club colours.

## 0.7.0 – 29.11.2026
- **National teams have their own menu group** with National teams and U21 national teams. Each has a Teams tab built like the club page (stadium, coach, squad by lines; U21 with its own coach) and a Competitions tab with a dropdown: World Cup, Euros, Nations League, Copa América, Africa Cup, Asian Cup, Gold Cup, OFC Nations Cup (U21: U21 Euros, U23 Asian Cup, Olympics). It shows the next edition with its drawn groups (or the field as it stands today) and the winners so far.
- The national coaches nominate their A and U21 squads right at the career start (also in existing saves), no waiting for the first international break.
- Fixture list: at the start of each season your league's fixtures arrive as a message (every matchday with date, home or away) and the opening match is in the news.
- World Cup, Euros and the other big tournaments are drawn half a year before they start: the groups come as news and a message (your players' nations marked) and the tournament is played in exactly those groups.
- Draws: "Draw all" now shows the remaining ties at once instead of starting the draw again. The European league phase (Champions League, Europa League, Conference League) has its own draw moment with your opponents by pot.
- **More going on in the world.** AI clubs now have events with consequences, and they show up in the news: a relegated club holds a fire sale (its best players cheaper), an investor buys into a club that then goes shopping, a new coach clears out older players and changes the style, a club deep in debt has to sell two good players, and the star of a smaller club asks to leave. All of it stays inside the squad rules.
- **Livelier league news** on two news days a week: a new league leader, winning runs and crises, a coach under pressure, the surprise player and the flop of the league, and derby previews. At most six such stories a week, so nothing spams. (Spanish and French show these in English for now.)
- **Smarter AI transfers.** AI clubs no longer make silly moves: they never sell or loan out below 21 players or their last two fit goalkeepers (or the last cover of any position), never take a fifth keeper or overfill a position, never go above 32 players, and do not pay more than 2.5 times a player's value or more than they can afford (fees and wages). They no longer sell far below value or let their best player of a position go without an equal replacement (unless the offer is big), and they skip signings that would not improve a full position (young talents excepted). At the season change every AI club fills its missing positions first. The same minimum applies when you bid: a club with no cover for a position will not sell.
- Kit choice is switched off in CalcioM for now, because FL27's standard teams keep their kits in the game's own archives. Kits can be changed in FL27 again, as before.
- Stadium: every friendly in FL27 is played at the home team's own stadium, set by the stadium module itself.
- Match length and difficulty are set by CalcioM before the match and can still be changed in FL27.
- European matches through FL27 start again: players not registered for the competition leave the eleven and the bench before the match (your assistant fills the places and tells you).
- No more crash on a cup's fixtures page when the cup has amateur clubs (Carabao Cup, FA Cup).
- Linux: FL27 starts through its Steam shortcut when there is one (Steam Input, overlay), otherwise through Lutris as before.
- After each match CalcioM removes its presets (stadium, weather, competition, match rules) right away, not only when FL27 closes: a friendly played next in a still open FL27 no longer gets your home stadium.
- Possession read from FL27 is no longer always 50/50.
- FL27 plays a match by day or night from its kick-off time and the month's sunset (a Champions League evening match was played in daylight).
- Spanish and French: every conversation topic has its title in the language.
- The built-in media pool has only invented papers, stations and reporters; the real ones come from the real-data pack.

## 0.6.0 – 26.11.2026

**Before the match**
- Kit choice: pick both teams' kits from FL27's kitserver on the kick-off screen, shown as 2D pictures. The direct start puts them on in FL27.
- Match length, weather (with "Realistic") and difficulty are dropdowns on the kick-off screen.
- The hub's next-match card shows the competition logo and "league, matchday N" between the crests.
- Direct start and quick start are one switch. A career without the direct start asks on load what it misses, until you say you only simulate.
- The direct start no longer loads FL27's own edit data, which could overwrite the career database.
- Stadium packs and other add-ons are no longer switched off in sider.ini (only whole worlds with a Player.bin are). Add-ons an older version switched off come back on at your next match start, if they were on before your career.
- CalcioM warns before kick-off if the home stadium can't be set: no line for the home team in map_teams.txt, its stadium folder missing, or stadiums.lua without the CalcioM addition.
- Safety: once FL27 is closed after a match, sider.ini goes back to the state without CalcioM. FL27 started by hand opens normally (main menu, its own database). The next match start from CalcioM sets everything up again; quick start between matches is not affected.
- If the direct start setup fails, the error page names the real reason.

**Matches and reports**
- Match page for every club: right-click a club crest › Fixtures. The season by month with time, venue, result and competition (round and leg). Next to it is the chosen match with scorers, cards and ratings, plus earlier meetings.
- Every match in the world has a full report (scorers, assists, minutes, cards, ratings), written with the squads of the match day.
- Opponent report: no goalkeeper as the most dangerous player.

**Talks and events**
- Player talks differ from save to save and from player to player: ego, temper, ambition and morale decide how often someone comes forward.
- 28 new talk scenarios from real matches:
  - **Players and captain:** a super-sub who wants to start, the captain speaking up for a teammate, scoring but benched, goal drought, red card, bad game, keeper on the bench, youngster pushing, losing and winning runs, a tired ever-present.
  - **Assistant:** late goals against, a busy week.
  - **Board:** embarrassing defeat, derby win, cup bonus.
  - **Scout:** the opponent's star, an expiring contract.
  - **Youth coach:** a prospect ready for first-team training.
  - **Opposing coach:** a dig after your win.
  - **Press:** title talk, coach under pressure, derby defeat, goal drought, super-sub, keeper debate.
  - **Fans:** after an away defeat, after a comeback.
- "Scorer on a run" no longer reaches goalkeepers.

**Calendar, squad and settings**
- Calendar: click a day and choose "Play on to here". Own matches and press conferences still stop it.
- Settings › Game: switch off this season's summer transfer window for everyone.
- Player actions: send a young first-team player (19 or younger) back to the U19.

**CalcioM shows that it is working**
- Autosave runs in the background with a small "Saving …" badge, and opening a career shows "Loading the career …" instead of a frozen window (Windows reported "not responding").
- Pages that take a moment to build show "Loading …" first, and a slow day step or playing on shows "Simulating …".

**Under the hood**
- Real-world data (club leadership, coaches, competition and cup names, partner teams, journalists) sits in its own data pack; the program has neutral stand-ins without it.

## 0.5.3 – 26.11.2026 (hotfix)
- Read from the FL27 .cpk files: each database file now comes from the .cpk that contains it (FL27 update packages like data_s26272.cpk have players but no competitions).

## 0.5.2 – 26.11.2026
- FL27 started from CalcioM landed in its main menu instead of the side selection (after the rename a folder was missing that the direct start needs; CalcioM creates it now).
- Read from the FL27 .cpk files no longer gets stuck or fails on an incomplete _FL26MyWorld (or old career folder) in sider.ini; it reads the .cpk files instead.
- FL27 closed during a match: the last score read is no longer counted by itself. CalcioM asks: count this result, or discard it and play the match again or simulate it.
- New friendlies are set to "Play in FL27" by default; "Simulate" is still one click away.
- **AI pass photos for academy graduates (optional).** Promote a youngster from your academy and CalcioM paints him a real-looking pass photo on your own PC from his in-game face (skin, hair, beard). It shows in CalcioM and as his portrait in FL27. Turn it on under Settings › Features: one download of about 2.7 GB (stable-diffusion.cpp from GitHub and a smaller copy of SDXL-Lightning by the Hugging Face user mzwing, both checked by checksum). Without it nothing changes. "New photo" in the player profile paints another one.

## 0.5.1 – 26.11.2026
- Master League import: the ML saves found on your computer (FL27 save folder and save… copies) now show up as buttons with club and date under New career › 1 World, no file dialog needed.
- The big club crest at the top left sits on a light disc (a red crest disappeared in the red glow).

## 0.5.0 – 26.11.2026 – first stable release, new name
- **CalcioM, formerly PES M.** Unpack it into your old folder: data folder, careers and settings move over by themselves; old careers keep their names.
- **Quick start:** FL27 stays open between matches. After the final whistle it waits at the side selection. On the next match day, the next fixture, your line-up, stadium and weather go into the waiting game, and FL27 comes to the front.
- The restart check compares against the squads FL27 actually loaded. **Start anyway** covers transfer windows, when transferred players may be missing.
- **Start from a Master League save:** "Import ML save…" in the world step (read only).
- New logo, start picture and lawn-green default accent.
- Update check and links point to github.com/FabianZettl/calciom; the old links forward.

## 0.2.1-beta – 26.11.2026
- **Direct start:** FL27 boots straight into your match. The first start asks once and builds the files from your own game install; no game files are shipped.
- Spanish and French as interface languages.
- With direct start on, GigaPack's fl26match statistics call is switched off (with a backup), which stops random FL27 crashes.

## 0.2.0-beta – 26.11.2026
- Own trophy ceremony after a won final.
- Player looks from FL27 (skin, hair, beard), plus passport photos for players without a photo.
- Sharper text at every resolution and high-DPI support.

## 0.1.4-beta – 25.11.2026
- Award season, a European framework, the Skill Tree, kick-off times per league, an extended calendar and feature switches.

## 0.1.3-beta – 24.11.2026
- Duel screen, opponent view, live match menus, matchday round-up, tactics engine and transfer AI.
