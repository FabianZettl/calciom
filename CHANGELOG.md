# Changelog

CalcioM (Calcio Management) was called PES M until version 0.2.1. Full release notes: [Releases page](https://github.com/FabianZettl/calciom/releases).

## Next release (planned)

## 2.0.0 – 22.12.2026
- **Controller:** all of CalcioM with a gamepad (Xbox, PlayStation and others). Stick or D-pad moves the frame, A chooses, B goes back, Y opens details and goes through the hover infos of the page, X is the right click, LB/RB and LT/RT switch tabs, the right stick scrolls, the menu button continues; a press on the left stick gives a free pointer. A bar at the foot shows the buttons, text fields get a keyboard on the screen. It rests while CalcioM is in the background or a match runs in FL27. Settings › Display › Controller: signs or off; the manual has a page about it.
- **Transfers between AI clubs:** Settings › Game & assistant has a choice of three: Normal, Starters protected (the eleven strongest players of every AI club stay, even from the transfer list, by release clause or on loan) and Off (AI clubs neither buy nor newly loan from each other). Saved per career, open talks end when you switch; your own transfers and offers for your players stay as they are (idea: luismás).
- Fix: clubs of second and lower divisions could sign starters under 30 from clearly bigger clubs, such as Aston Villa's in January. The rules for realistic moves now hold for every AI purchase (thanks: luismás).
- **New look:** every page is redrawn: a narrow menu rail, title and tabs in one line, flat rows with player faces, club stages in the shirt colours, numbered shirts on the pitch and a full-page goal. Careers and features stay as they are.
- Fix: new career, choice of club: with a competition chosen, a click on another league in the list works and the field shows it; choosing a competition or a country clears the search text and shows the league's clubs.
- **New career, less clicking:** the nationality is a list with a search, and the arrows for nationality and date of birth run on, faster and faster, while the mouse button is held.
- **New career, choose countries:** sorted by name, with tabs for the best countries and each continent, and a search (idea: Kai).
- Fix: the Italian manual shows the titles and texts of all its chapters.
- **Challenge, Treble Hunter:** a new scenario: early March, three points behind the leader, still in the national cup and in Europe; win all three (idea: ewankirky).
- **Challenge, The Great Escape:** the club is out of every cup and European competition, only the league's last matches are left (ewankirky).
- Fix: leagues with a split (Scotland, Switzerland, Northern Ireland, South Korea) play 33 + 5 rounds, the split in April and May, instead of a double round robin after the split that pushed the first 33 rounds into early March; a challenge start counts the split's matches and splits the table on its day.
- Fix: Scottish Cup rounds on their real weekends (2026-27), the Premiership rests on them; the League Cup final is on 20/21 March, no longer days before the FA Cup final.
- **Features in bundles and presets:** Settings › Features has 32 switches instead of 66: features that belong together share one, elementary ones (referee, momentum, player of the match …) have none. Four presets, Minimal, Classic, Realistic and Immersive, set them with one click, with Undo; a search finds a switch by name. A new career chooses its preset in the last step, Immersive is today's standard. Running careers stay exactly as they are until you click.
- Fix: with private life or the manager extras switched off, old stress no longer weakens the coach's talks and values for good; the board's letter about the season goal is settled when the goals are switched off.
- Fix: a challenge (and a live start's cups) no longer begins with every player on 20 % fitness and many injured: the days played up to the start now pass for the players too.
- **Free photos for new real players:** players a live start creates get a photo when Wikimedia Commons has a free one of exactly this player (same name and birth date), cut to a portrait for CalcioM and FL27, with author and licence on the player page. Works for careers started with this version. Feature "AI photos for real newcomers" (off by default) paints the others with made-up faces, if the AI pass photos are installed. Not yet seen inside FL27.
- Fix: photos kept in the game folder by another career no longer appear on players with the same number.
- **Brazilian Portuguese:** a seventh language, chosen under Settings › Display (dates as dd/mm/yyyy).
- **Positions in your language:** French, Spanish, Italian, Greek and Portuguese show their own position codes everywhere (French MDF, ARG, AC …); the retraining buttons show the whole code.
- Fix: tasks about a match (the word to the press before it, the tip about the next opponent, the board before a cup match) end when the match is played, without any effect; open ones in old saves are cleaned up on loading. The press conference after the match stays.
- **Radar of your choice:** Settings › Display switches the attribute radar between CalcioM and classic PES: attack at the top, defence at the bottom; keepers have their build-up at the top and the saving at the bottom. The same switch as under Features.
- **Type the amount:** fee and wage in the talks can be typed next to the slider (650k, 1.2m, 650000), to the euro, in your currency and per week or year. The demand of the other side can be met exactly, and what you offered is what is signed.
- **Filter by interest:** the transfer market can show only players who are likely, maybe or not at all interested in joining. Only scouted players have an interest. Fix: the open list of a filter at the right edge no longer cuts its entries.
- Fix: opening the matches list or a match no longer crashes when the match is a cup tie against an amateur club, such as Bayeux in the Coupe de France; saves that already hold such a tie work too (thanks: Kai).
- **FL27, LivePatch 1.10:** the module asks Sider for its per-frame event only when "Opponent's half-time change in FL27 (test)" is on (off by default). After switching it on, restart FL27 from CalcioM.
- **Training centre and youth rating for every club:** each club now has its own level for the training centre and the youth, shown with stars on the club page, at the club choice of a new career and in loan offers for young players. About 150 clubs have our own estimate (Benfica, Ajax or Sporting stand far above their league size), all others get one from reputation, country and home-grown players. Young players at clubs with a good centre develop faster, at a poor one slower; the world as a whole stays as strong as before. A new career starts with the club's own levels, without higher running costs for them; running careers keep their levels. Change clubs and the old club keeps what you built, also for your return. The estimates are in `assets/regeln/trainingszentren.toml` and can be changed.
- Fix: the academy rating no longer goes by a part of the club name (Charlton Athletic and Oldham Athletic had the value of Athletic Bilbao, Barcelona SC that of FC Barcelona).
- Fix: the assistant's line-up puts players where they can play: those who know the position (their own or a learned one), or someone from a related position who is clearly stronger there (8 points); anyone else only when nobody is left. Before, a strong centre-back such as Tah could end up as striker while a trained forward sat on the bench. All eleven places are chosen together, and injured, banned or unregistered players are left out while eleven others are available. The other clubs line up by the same rule.
- **Promotion and relegation in FL27:** clubs that went up or down now stand in their new league in the database FL27 reads, which should give their matches that league's scoreboard and TV graphics. If FL27 is running, restart it once (thanks: edwinsyah).
- Fix: Day or Night picked by hand for a match in FL27 now also holds in stadiums that force their own time of day, and with mod packs whose stadium module does not ask the weather module. sider.log now says which time of day was wanted and which one FL27 has (thanks: Hasmie).
- **Live start, faster:** about 4 instead of 8½ minutes the first time, about 15 seconds again on the same day. The own league's match reports and the real moves agreed for later now load after the start; Transfermarkt is read alongside the other sites. Without internet the live start takes tables, results and cups from the pack Real season, live (now with OpenLigaDB's data) and says what is missing.
- **Live start, ages:** a new player whom no source gives a birth date gets his age and nationality from Transfermarkt's search after the start (David Podar-Stiube: 16, not 24).
- **Live start, free agents:** a player of a real squad who is without a club in the database is signed instead of created again (Dani Carvajal at Getafe).
- Fix: FA Cup ties of Premier League clubs stay on their weekend; the league match of an opponent whose league plays then is postponed to a free Tuesday or Wednesday. Before, the tie moved to midweek and could end up the day before a Champions League match.
- Fix: your own academy no longer gets too many top talents since clubs have their own youth rating; players already in the academy stay as they are.
- **Overalls as in FL27:** with "FL27" chosen as the overall, CalcioM now calculates it exactly as the game does, in whole numbers, with the weak foot and FL27's own bonus for main, natural and learned positions. Before, it was an estimate: often 1 too high on the main position and several points off on other positions (Matheus Cunha as a striker: 77 in CalcioM, 73 in FL27). Line-up, squad list, profile, transfer market, phone view and the assistant's advice use it (thanks: Lurchi).
- **Bench and reserves show today's value:** the number includes the current form, like the card on the pitch; the base value is in the popup. The squad list sorts by the number it shows. Generated players get the weak foot CalcioM shows into FL27, too.

## 1.9.0 – 21.12.2026
- **Live start, real squads:** a player of the real squad who stands in the club's second team, youth side or elsewhere in the world is now moved up instead of created a second time, also under another first name (Santos Daiber at ESPN as David Daiber); beyond the club only when age and nationality fit. New and moved players take their real shirt number, and no first-team number is given twice (several number 7s at Bayern). A new player without a birth date anywhere starts at an academy age, not at 24.
- **Update notice:** a pre-release on GitHub is announced as a beta for testing.
- **Choose the mode first:** a new career starts with Normal, Live or Challenge, each card saying in a line what the mode is like; the world comes after.
- **Live start:** begin on today's date of the real season. Real tables, results and scorers; real cup draws for the national cups and the real league phase of the European cups; real injuries with diagnosis and time out; real transfers, loans and promoted youngsters; players of the real squads your world lacks are created (values from the FMInside pack or SoFIFA, learned from your world, else estimated and marked); match reports for the big six leagues with appearances, assists and a computed grade (the other leagues load in the background); moves agreed for 1 January or the summer happen on their real date. The board's target fits the club's claim and the table. Needs internet at the start and the Live sources pack.
- **Challenge mode:** take over at a fixed point of the season with a goal and a catch (debts, a weak squad); in the end you made it or not.
- **Continue career:** each saved career shows crest, place and league, the next match, the last results and the mode.
- **Packs at the first start:** CalcioM offers to load all data packs at once; packs new in the catalogue are offered once.
- Fix: player conversations stay in the chosen language: the sender's role, translations with fewer text variants and the tone of quick dressing-room chats no longer fall back to German. Messages already in the inbox keep the language they arrived in (thanks: finyfix).
- **Watch-only leagues:** at the career start every country can be active, watch only or off, plus the number of active tiers per country. Watched leagues play no matches, but their clubs and players stay in the world: scout them, buy them, face them in Europe. At the season end their table is estimated from club strength, so European places and qualifying rounds stay. About half the time per day on a big world.
- **Headlines:** after a friendly the paper has its own headlines; after a cup match it no longer writes about the table position or points.
- **Windows:** no more console windows flashing up (update check, pictures, packages, music, file dialogs, stats report).
- **Windows:** the test build compiles, and `tools/kennungen.py` reads files as UTF-8.
- Loan offers for your players: clubs only offer the wage share they can afford, players can turn down a move to a much smaller club, and the offer links the interested club (thanks: Kai).
- Match day squad: in simulated matches only the bench can come on, players off the league list or not registered for a European cup stay off the bench, and in FL27 the squad on match day is only the eleven and the bench (thanks: Kai).

## 1.8.0 – 21.12.2026
- **Supporters:** new Settings › Supporters tab and a Ko-fi button in the side bar (https://ko-fi.com/hollywoodkills). CalcioM stays free and open source; nothing is locked, names are shown only with consent.
- **Bigger player photos:** photos now fill their whole circle and are zoomed onto the face (the empty space above a miniface is cut away). New setting under Settings › Display › Player photo zoom (100–150 %, default 120 %); lower it if a face pack gets cut off (thanks: Joacoo).
- **Fourth kits:** a fourth shirt the kit folder does not list now shows in the kit selection, also one made in the game's editor, in its real colours (PR by nujoom17).
- **Real stadium in a running career:** install the stadium pack later and an untouched default ground becomes your club's real one, without a restart; the capacity stays. After a change of club you get the new club's ground.
- Fix: after a Master League import a retired player no longer stays on as a free agent next to the youngster who took over his number (new imports from the second season on; thanks: Peter B Parker).
- Fix: Formation and game plan now go into Plan A also for clubs whose Plan B comes first in the world's data (GigaPack: 78 clubs; reported 4-3-3 played as a back three). Clubs without any tactics record (GigaPack: 38) get one.
- **AI clubs train too:** with Realistic stamina on, AI clubs now train and have base fitness, so opponents also start FL27 matches tired (start_stamina), not just your own eleven (thanks: Kai).
- FA Cup rounds now have their own weekends on the real 2026/27 dates; the Premier League (and lower tiers in the early rounds) keep those weekends free, so no more cup tie the day before or after a Champions League night (reported by ewankirky).
- **Inbox buttons:** action buttons now sit on the right, right under the message text; squad registration reminders get a direct 'Go to squad registration' button, injuries open the medical department, board messages the boardroom.
- **Loan recalls with a playing-time clause:** loan offers now charge only for the rest of the season and name a playing-time clause (regular 50 %, rotation 20 % of the borrower's league matches, counted from 10 matches). If the borrower breaks it you can recall the player any time and keep the fee; otherwise a recall (only in a window) refunds the unused part of the fee plus 25 % compensation. No more profit from loan, recall, loan again.

## 1.7.2 – 20.12.2026
- Fix: money moved into the wage pot or granted by the board for wages now really raises the wage limit when a contract is signed, not only in the display (thanks: jondebeton).
- Distance run: km now match a real 90-minute match (the average outfield player 9.5–11.5 km); before, FL27's faster pace was scaled up to 20+ km.
- Line-up: the FL27 number on a player card now includes FL27's cut for positions a player does not play (e.g. an AMF at DMF), so it matches the game again.
- Fix: the LivePatch module no longer stops with an error before a match on some Windows setups (`VirtualProtect failed`): substitutions and match rules reach FL27 again. If FL27 gives no place for the first-leg score, a second leg ends after 90 minutes and CalcioM settles the tie (thanks: eXnife).
- Fix: weather and time of day from CalcioM now reach FL27 with its own weather module too, so an evening match is no longer played in daylight (thanks: yourdog).
- Fix: the board never asks for a relegation place. A weak or promoted club gets "stay up" as its goal (thanks: edwinsyah).
- Fix: the club's scoring record is the real one where it is known, goals from before the career count, and without a known record a player needs at least 100 goals (thanks: Roflcopter).
- Fix: matches played in FL27 can bring injuries, with the same risk per minute as simulated ones (thanks: HyuB).
- Fix: a Master League import no longer shows a retired player's name and face on a youngster who took over his number (a regen); he comes in as a new player. Careers imported before keep theirs (thanks: MarcoS, Peter B Parker).
- Fix: league scorers and form after a Master League import are right: cup goals stay out of the league list (PR by nujoom17).
- **Tactics › Line-up: ability spider on the overall.** Hover the overall of a player (top right of his pitch card, or right on his bench or reserve row) and his ability hexagon opens beside him, with photo, position and overall, so you no longer have to open each profile. With a player picked, the picked one's shape lies under it in gold, with both values on every axis (keepers are only compared with keepers).
- **FL27-style ability hexagon** (new opt-in feature under Settings › Features › Squad & players): CalcioM's hexagon, with its own categories and calculations, in a layout that resembles FL27's. Field players get CalcioM's categories where the game has its axes, clockwise from the top Finishing, Build-up, Physical, Defence, Movement and Technique (FL27: shooting, passing, physical, defence, speed, dribbling). Finishing and Build-up are the player DNA's, the others the usual hexagon groups, so their values stay the same. Display only; keepers keep their own hexagon.
- **More voices around your matches:** 76 new lines for pre-match interviews, TV pundits, press, rumours and transfer inquiries and 43 new press conference questions, in English, German, Spanish, French and Italian (thanks Octoooh).
- **EFL Trophy:** the 48 clubs of League One and League Two play it in 16 groups of three, then knock-out rounds up to the final; a level tie goes straight to penalties. No European place for the winner (thanks: Glen).

## 1.7.1 – 18.12.2026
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

## 1.7.0 – 16.12.2026
- **Wages per week and your currency:** Settings › Display can show wages per week instead of per year, and money in EUR, GBP, USD or CHF with an adjustable fixed rate. Display only, saves stay as they are.
- **Realistic stamina** (on by default, also in existing careers; switch under Settings › Features › Squad & players): a full match costs more and depends on the stamina value (keepers less, players over 30 a bit more), recovery is slower and personal (stamina, age, morale, medical staff and facilities), extra time costs about 40 % more, tired legs can pick up a muscle overload (3 to 14 days) and low fitness weakens simulated matches. AI clubs follow the same rules. Numbers in Settings › Rules.
- **Player names open the profile** in more places: academy, medical, dressing room, training, registration, contracts calendar, comparison, transfer market detail, club history, opponent report, matchday (key players, team talk, ratings, players of the matchday), season analysis and the player cards in inbox messages. Back returns to where you were.
- **Transfer market:** new Nationality filter (pick several countries, or type a country in the search).
- **Offers:** add one of your own players to the fee. The selling club values him by how much they need him, and he moves when the deal is signed.
- Fix: accepting a counter-offer no longer pays too much fee when it has instalments or add-ons.
- **Opponents set up against you like real coaches**, each part with its own switch under Settings › Features: a stubborn coach keeps his football, a pragmatic one turns to what the day asks, one who likes to experiment now and then surprises you; his profile (offensive, counter-press, compact …) colours his idea. The situation counts: home or away, relegation fight or title race, the last matchday, a second leg with the first-leg score, derbies, your club's name, their form and tired legs. He studies your fast wide men, a striker strong in the air, your possession and your top scorer, and remembers your last meeting. The opponent report says how he will probably line up, as exact as your scouts know him.
- **The opponent's bench reacts in simulated matches:** behind he throws on a striker, ahead he brings a defender, with ten men he reorganises, some coaches already at half-time ("switched to a 3-4-3 at the break"). It works next to your own Plan B, and the report tells it with the coach's name.
- **Transfer market:** interest in joining for scouted players (Likely / Maybe / No hope), from the same odds as the talks; switch under Settings › Features › Transfers (idea: TicTac).
- **Training › Skill points:** one list of everyone with Skill Points to spend, most first, with who spends them (you or the assistant); a click opens the player's Skill Tree. The squad list marks unspent points with a small gold "+2" (idea: TicTac).
- **Pictures from the game:** with the TV add-on CalcioM now takes real pictures of your FL27 match: goals (celebration and replay), cards, kick-off and full time. The match report shows a picture of each goal, title and milestone moments use one as their background, and the new **Club › History › Gallery** keeps them per season together with your big moments (a click shows a picture full size). Disk space per career is limited (500 MB, oldest ordinary matches go first). Switch under Settings › Features › Stories & extras. Update the TV add-on in the game folder for it.
- **Keep your best pictures:** in the full view of a picture, **Keep** takes it out of the disk limit for good, **Save copy** puts it in Pictures/CalcioM, and **Assign to player** gives it to one of your squad (kept too): his profile shows it under the new **Pictures** tab, also after he moves on. The full-time picture now comes at the final whistle, black bars at the edges (16:9 on a wide screen) are cut off and a black picture from a fade is taken again a second later.
- Fix: players away with their national team (senior or U21) now miss friendlies and club matches during the international break: they are left out of the line-up, the bench, the simulation and the FL27 squad. The squad marks them with an amber card and the day they return, and a friendly asked for or booked in a break says how many players will be away.
- **Signing announcement with more detail:** the welcome popup for a new signing now shows the contract (fee or free, wage, contract end, previous club, clauses), a scouting report (best abilities, recent figures, his role in the squad), the shirt number to pick right there (applies at once, also outside a transfer window) and more reactions: the player himself, his old club and your assistant. Switch: Settings › Features › Extras › Detailed signing announcement (off = the short popup).
- Test (off by default): the opponent's half-time change in FL27 comes by itself in the break, no F7 (LivePatch module 1.8, the live view says when), and his Plan B in the game's second tactics set.

## 1.6.0 – 15.12.2026
- Fix: bench and reserve rows in the line-up kept only a few pixels for the name with a larger interface size; the name now gets the free room (surname when short of space), a missing grade shows a dash.
- **More life around your matches**, each with its own switch: the assistant names the hardest worker of an FL27 match; signings from abroad need a few weeks to settle (compatriots and a mentor help); rivalries grow from finals, red cards, heavy results and title races; training against the opponent's strength lifts team spirit; the assistant follows a player chasing the club's scoring record; a choice of treatment for long injuries; lenient, normal or strict referees; the technical director objects to signings far over budget or against the club's way. The effects are estimates.
- **Note for Linux:** the memory helper `calciom-speicher` can now also hand a substitution to FL27 (only with the "Subs into FL27 (test)" switch on); run the `setcap` command again after unpacking.
- **Tactics verdict from FL27:** your settings against what FL27 measured over the last 3 matches (line height, pressing, attacks left, centre and right).
- **Opponent report:** their pressing, back line and favourite side from your FL27 matches against them, with suggestions.
- Test (off by default, Linux): an "In FL27" button on the live sub ideas hands the change to the running match.
- **Stadium atmosphere:** celebrations, derby and final announcements and cup draws now stand in a night stadium with floodlights in the club's or competition's colours; the pages get a faint, slowly moving glow behind them (dark theme stronger, light theme subtle, off in OLED). The celebration card lands with a little spring and page changes fade more softly. Switch it off under Settings › Features › Stadium atmosphere.

## 1.5.0 – 14.12.2026
- **Transfer or loan in one window:** asking for another club's player starts with the choice, a loan with its length (6 to 24 months) and buy terms (none, option, obligation). Clubs lend a talent of 23 or younger with a big future only without a buy clause, and never a player they cannot replace; they say why. AI clubs follow the same rules (idea: Octoh).
- **More statistics from FL27:** distance, stamina, average positions, heatmaps, pass direction, shots by body part, pressing (PPDA) and the share of the last third, read from the running match. In the live view, under Tactics › Analysis › FL27, and per player for the season under Statistics › FL27. Progressive passes and entries into the last third are estimates and marked so. A value that looks wrong is left out. Distances are scaled from the few real minutes of an FL27 match to 90 minutes.
- **Momentum curve** in the live view, the analysis and as a TV graphic; a TV graphic with the three players who ran most; **player of the match** in the report. All can be switched off under Settings › Features.
- **Feedback on your tactics from measured values** after matches in FL27: did the pressing bite, how high was the back line, how much went sideways. The result of a match doesn't change.
- Progressive passes, dribbles and balls lost of matches in FL27 are now split between the players by what FL27 counted; the team totals stay at the level of the simulation.
- Fix: FL27's own player ratings were read one byte off and never used; with the new place they count once they pass the check.
- **Entrance before kick-off with direct start:** players walking in, anthem and line-up play again. For that FL27 now starts in its main menu: pick Football → Local Match (confirm twice), then teams, kits and settings come from CalcioM as before, without the team selection. Between matches (quick start) FL27 still waits at the side selection.

## 1.4.1 – 14.12.2026
- Fix: with a career FL27 had never loaded, or with many changed squads, the step "LivePatch FL27" took several seconds after every day. It is skipped when the game has no folder of the career, and otherwise reads the database once instead of once per club.

## 1.4.0 – 14.12.2026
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

## 1.3.0 – 06.12.2026
- Fixes from your games: the press assistant answers the whole press conference, an old "contract running out" warning no longer reopens talks after a renewal, results in the weekly overview open the match, and older newspaper cards on the media page no longer flicker.
- **Cup bracket** from the last 16 on: your own club's way through the rounds in gold, save the bracket as an image, and a switch between bracket and list so the early rounds stay reachable.
- **Fixed captain and vice-captain:** set both on the set-piece page or leave them automatic; the vice wears the armband when the captain does not start, and a departure ends the choice with a note in the inbox.
- **Only the countries you want:** at the career start ("Simulated world") choose the countries the career simulates; with ten countries of the GigaPack a day runs several times faster. The other clubs stay as they are in FL27.
- **Player spider:** outfield players get 6 axes without a goalkeeping spoke, goalkeepers their own 7 (awareness, catching, clearing, reflexes, reach, distribution, athleticism), in squad list, profile, scout card and comparison.
- **Roles are now the FL27 playing styles**, each with its own icon. Choose a player's role directly on his card in the line-up; with the CalcioM overall on, his value updates as you switch. Hover a role value to see which abilities count and how much. Academy talents get a fitting style when promoted. The "Roles & fit" tab has moved into the line-up.
- **Goalkeeper role values:** the sweeper keeper counts ball control and balance instead of speed, the classic keeper also physical contact and balance.
- **Player comparison by CalcioM** (off by default): squad, market and scouting compare players by a single attribute, one of six attribute groups or a preliminary role value, with a minimum; the overall display switch moves under it. Display only.
- **Strength history:** a weekly record of strength and form per player; development tab with a step curve, phases and an outlook to age 27; a season account by cause; a trend column in the squad list; strength at every season end; a season review in the inbox.
- **Overall rating shown** (Settings › Display): FL27 (default) or the CalcioM formula (best role for the position on the FL27 scale, plus weak foot). Display only.

## 1.2.1 – 04.12.2026
- Fix: a crash at the end of the season when a young player had climbed above the potential ceiling of 95 (possible with MyWorld or Megapack databases). His potential now stays at his rating.

## 1.2.0 – 04.12.2026
- **Fixes from community reports:** cards in every simulated match with line-ups; European qualifying rounds for the places left, with a champions path, losers drop a competition; Transfers filter on the news page in every language; job offers only from clubs with a reason; no club placed at a namesake abroad on the map; bench order into FL27 as on the line-up page; budgets below the third tier a quarter of the tier above. New test switch "Competition title (test)", off by default.
- **Real careers:** with the new mod-store pack echte-laufbahnen the Career tab of a player profile shows his real club stations with games and goals up to and including 2025/26 (about 13,800 players of the FL27 world, from Wikipedia), loans marked, and a new "Career total" line that adds the seasons of your save. Without the pack nothing changes.
- Fix: goalkeepers (mostly the away side's) wore the game's default GK kit instead of their kitserver kit in the direct start (module 1.36).
- **Kit Studio:** your own sets (like 2627_fantasy1) can be saved again, the first version kept as *.bak-calciom; kits from packs stay protected and a new set is suggested right away. Short tutorial in docs/KIT-STUDIO.md.
- **Kick-off choices:** time of day next to the weather (by kick-off time, day, night, as in the game) and "as in the game" for the weather, which leaves it to FL27; sandbox matches get a kick-off bar with match length, weather, time of day and difficulty. Little tested.
- `calciom --ruhestand-nachtragen <save.json> [year]` gives retired players of older saves a career end, or brings them back to their real club when their contract runs on (SoFIFA export); `--ruhestand-liste` only lists the decisions.
- **Career end:** good players stop later (stars not before 35); a contract for next season makes stopping rarer, a long injury likelier.
- **Live statistics from FL27:** real possession (whole match, last 15 minutes, per 15 minutes) and FL27's own player grades in the live view, the standout cards and the match report; when they can't be read, the old estimate stays. To be confirmed in a test match.
- **New TV pictures:** attacking sides (left, centre, right), a goal card after each goal of your match (scorer with photo, assist, place in the scorer list), your club's streak, red cards and final scores from the other grounds, the table after the restart and at full time. New switches under Settings › Features › Matches.
- **Big TV pictures wait for a break** (corner, free kick, offside, goal kick, card, sub, goal, half-time, full time) instead of covering running play; pictures that wait too long are dropped. Timings in assets/regeln/live_spiel.toml.

## 1.1.1 – 03.12.2026
- Fix: the Champions, Europa and Conference League table could crash when a club had league-phase matches but was missing from the competition's club list (possible after importing a career).

## 1.1.0 – 03.12.2026
- **Lighter on Mac (CrossOver) and Windows:** no more helper process every two seconds to see whether FL27 runs, a gentler memory search under Wine, and fewer frames while FL27 runs and you do nothing. New switch "Read the match live" (Settings › Features › Matches): off, nothing is read during the match and the result is fetched once afterwards.
- **Match grades** closer to real rating sites: they start from 6.55 instead of 6.3, defensive work (tackles, interceptions, clearances, blocks, headers) and pass accuracy count more, a goal a little less. Thresholds that compare grades moved along, so form, awards and talks come as often as before. Fix: a friendly or tour match on the same day as a newly drawn cup match is played by the reserves.
- **Career end:** retired players stay in the world with their last club and what they do now (coach after a licence season, assistant, youth coach, scout, pundit, ambassador). They show in the search, in their profile and in a new transfer market tab, apply for staff jobs, and in the first two seasons a comeback can be bought for a big signing-on fee.
- **Lighter on Mac (CrossOver) and Windows:** CalcioM checks whether FL27 runs without starting a helper program every 2 seconds, and the check runs in the background. While FL27 runs and you don't touch CalcioM, it draws about 11 frames a second. Under Wine/CrossOver (noted in calciom.log) the memory search reads in small pieces with pauses and runs at most every 90 s. New switch **Read the match live** (Settings › Features › Matches, on by default): off, nothing is read during the match and "Get result from FL27" fetches the result once after the final whistle (subs and minutes then come from the 15-minute sections). Not yet tested on a real Mac.
- Fix: the rankings page of a cup with amateur clubs (FA Cup, Carabao Cup …) crashed.
- **Sandbox mode** (off by default, Settings › Features › Matches): play any open match of the world in FL27 from the fixtures page; the result is booked like a simulated match of other clubs and your career is not touched.
- **Coach photos** of AI coaches on the club page, on news cards and in the inbox, read at run time from your own game install; without a photo nothing changes.
- **Sponsor deals with conditions:** each contract has its own target (league place, cup quarter-final, Europe, staying up, title) and a bonus from 15 % to 100 % of the yearly sum, checked at season end; you choose where the bonus goes. Main sponsor plus two secondary sponsors, a sponsor database by country, level and budget, and Kit Studio puts your sponsors on the shirt. Real brands come with the mod-store pack echte-sponsoren.
- **Steam Deck:** in Gaming Mode CalcioM fills the screen, so Settings at the foot of the side menu can be clicked again (CALCIOM_VOLLBILD=1/0 forces full screen on or off). **F10** opens Settings from anywhere.
- **Windows:** careers live in %APPDATA%\calciom\karrieren; the old folder inside the CalcioM folder moves over at the first start (on another drive it stays and CalcioM remembers it). Not tested on a real Windows PC.
- **Text size** in Settings › Display (100 / 115 / 130 %): only the letters grow, the layout stays.
- CalcioM keeps the last 5 FL27 session logs (sider.log, ReShade.log) so crashes can be traced; the diagnostics pack includes them.

## 1.0.1 – 02.12.2026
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

## 1.0.0 – 01.12.2026
- **Older careers** get the FIFA points of the data pack (what a nation won or lost in the career stays) and, in mid-season, the board goals and the expectation of the fans when they are opened.
- **Rankings and groups from a data pack:** UEFA points per season, club rankings, European entrants and Nations League groups with promotion and relegation come from the pack "Echte Ranglisten und Gruppen 26/27" when it is installed. UEFA bonus points count. Fix: country names and confederations complete; the extra European place goes to the fifth, not on top of it.
- **Real club history, legends and player careers** moved out of the program into the pack "echte-vereinsgeschichte" (mod store). Without it, club history and most derbys are missing.
- Fix: spooling to the end of a training camp could crash with a full inbox.
- **Transfer market:** the boxes for and against a signing are as high as their text.
- **Player card beside the squad:** spider diagram of the abilities, the positions he can play on a small pitch, market value, wage, contract with the seasons left, potential, fitness, morale, the last five grades and the season in figures.
- **Phone access removed for now:** no settings tab and no server, even if it was switched on before.
- **Fixed:** impossible development arrows (−42.7 per season after a form low); name links in mail lay beside the text.
- **National-team tournaments, youth leagues and mail** wear a competition look, too: World Cup, Euros, Nations League and so on each have their own colours; match reports and tables in the inbox follow the competition. The fans page shows fan figures only.
- **Transfers, tactics, training:** search profiles belong to the watch list, scouts are hired on the staff market only, the line-up opens with one click and the opponent has his own tab, development is a view of the training. Doubled pages are gone (staff under training, short match preparation).
- **Squad:** contracts are a view of the squad now. Beside the list stands the chosen player with his mood, fitness, contract and the usual actions (renew, transfer list, training, medical); the second click opens his profile. The league ranking of a statistic wears the league's look.
- **One start page:** hub and overview are one page now: next match, what has to be done and why, form, club, season, league table, top scorers and fixtures. Every row leads to its page.
- **Competition look everywhere:** top scorers, assists, grades, clean sheets and cards, club statistics, league awards, UEFA rankings, squad registration, draws, trophy ceremonies and the whole match day wear the colours of their competition. Fixtures carry a stripe in the competition's colours; in the hub only the league's cards do, on a match day the whole hub. The Best has its own silver-blue look.
- **One look for all pages:** cards have the same quiet head with a colour mark; colours stand only for good, warning, problem, a club or a competition. Light mode is neutral grey and white instead of paper beige. Pages without inner tabs start right below the head.
- **New menu:** ten fixed entries instead of 21 in folding groups, at most five tabs each, one flat page head instead of two rows. Related pages share a tab with a switch (squad and contracts, board, goals, climate and fans …). Nothing was removed; the keys 1–9 and 0 open the entries. The inbox filter that showed press mail is now called Press.
- **Dressing-room rows only with a ground:** only between players of the same position, after at least eight competitive matches, and with the starts and grades of both named in the message. No more old-against-young rows, lateness or online posts out of nowhere.
- **"I want to play" only with a case:** a player complains after enough matches left out while fit (regular 4, rotation 6, fringe 8, goalkeeper 12 in a row), if he is good enough for the place. Friendlies, injuries and bans do not count.
- **No more filler stories** (lucky socks, dressing-room playlist, shoe pranks …). Instead the assistant coach reports on form, training progress and what your selection did to a player, at most once a week, with the effect on mood and form.
- **TV graphics in FL27:** live table, important goals on other grounds and match figures over the game, in the look of the competition (needs ReShade 6.8; one button in Settings › Features sets it up or takes it out). The other matches of Champions, Europa and Conference League now run beside yours as well.
- **Board goals:** the season goal stands for the whole season. The president's letter lets you take it, aim higher (more transfer money, a bonus or a malus at the end) or lower (less money, less trust). Goals for the cup and Europe, a review after the first half and a season review with every goal.
- **Expectations of the fans:** they have their own idea of the place and judge each match by what was possible; derbies count more. A popular coach gets more patience from the board, an unpopular one less.
- **Sacking:** relegation against the goal, the goal missed by far or two years running can cost the job. The letter names the reasons; fans and captain react. AI clubs name place and goal when they part with a coach.
- The three can be switched off one by one in Settings › Features; without sacking the own coach keeps the job.
- Fix: the crisis plan and the ultimatum counted one match too late, and friendlies checked them; an ultimatum no longer runs on into the next season.
- **Financial fair play** for your club: losses over three seasons and squad cost (wages plus fees spread over the contracts) have limits by league and UEFA. A breach brings a fine, then a purchase ban, then a points deduction. New tab Finances › Fair play.
- **Wage limits** by league: League One and Two, Italy, Spain, MLS and A-League (AI clubs: League One and Two, MLS, A-League). **TV money by table place**, shared as evenly or unevenly as the league does. Three switches in Settings › Features.
- Fix: European prize money, transfer fees (in English also sales), loans and other one-off income no longer lower the TV money, sponsors and tickets of the following months.
- **Load and relapses:** after a long injury a start too early can reopen it (short stints from the bench are safe), trips with the national team cost fitness by distance, and many matches in a few weeks slow the recovery and raise the injury risk, for AI clubs too. Physio and assistant give notice. Three switches in Settings › Features.
- **Youth development with ups and downs:** own academy talents and young players on loan now and then make a leap (points at once, weeks of faster growth, often a higher potential) or stand still for weeks (some lose a little potential), always with a reason from their situation: mentor, training with the first team, school, homesickness, growing, loan. Late and early developers now differ. Named in the monthly academy report, the academy and the profile.
- **Loans with feedback:** every month the matches, goals, grade and the word of the coach there; playing time and the level of the league shape the growth. Academy players from 17 get loan offers and return to the academy. If he hardly plays, you can bring him back (in a window, or any time when playing time was promised). A summary at the end. Fix: in leagues simulated by result only, a loaned player always looked as if he never played.
- Both can be switched off in Settings › Features.
- Fix: with both partner club places taken no application comes or stays open and the search ends. Partner clubs ask about every player on the loan list (weaker and academy players, with a full squad or other offers open), at once when he is put on the list and from the first day of the window.
- **Friendly tournaments and tours:** invitations in summer and winter with a fixed plan of several friendlies (International Champions Cup, USA and Asia tours, Premier League Summer Series and Asia Trophy, Audi Cup, Emirates Cup, Joan Gamper, Florida Cup, smaller invented cups), by club size and country. Real tournaments only invite clubs that have really taken part. Fees, prize, travel, fans, board. Play in FL27 or simulate; switch in Settings › Features.
- Fix: the number of substitutions follows the rules of the league, cup or European competition (five in three stoppages, one more in extra time; bench size by competition), in simulated matches, on the match screen and in FL27. Simulated matches made at most three. Values in ligaregeln.toml.
- Fix: position labels have their colour by part of the team in every list again (in German all of them were red), readable in both themes.
- **Squad rules of the leagues**, for you and the AI clubs: registration lists with places for home-trained players (England, Italy, Spain, USA), foreigner and non-EU limits (Spain, France, Italy, Turkey, Russia, Saudi Arabia, Qatar, USA, Mexico, Australia) and deadlines on 1 September and 2 February. New league tab in Squad › Registration; unregistered players sit out league matches, in FL27 too. List A in Europe keeps its eight home-trained places. Values in ligaregeln.toml, estimates are marked; limits without a source (Portugal, UAE) are gone. On or off in the settings.
- **Transfers closer to reality**, three switches in Settings › Features. Agents call when a client plays well for little money, and offer players who hardly play at their club and fit a gap. You can pay other clubs' release clauses (player card); when a club pays one of yours, the player has up to three days and decides himself, and you can fight for him. Fix: a player on loan with us could be bought away through his clause.
- Loan offers for your players can carry an option or an obligation to buy; you may ask for the loan without it. Three weeks before a loan with an option ends, you are asked whether to buy him.
- Players ask to leave for lack of playing time or for a bigger club they name: release, promise of matches, one more season by handshake, a loan, or no. The bigger club can really come with an offer.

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
