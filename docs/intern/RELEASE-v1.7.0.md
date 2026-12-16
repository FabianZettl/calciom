# CalcioM 1.7.0 – Calcio Management

Real pictures from your FL27 matches, realistic stamina, opponents who set up against you like real coaches, a proper welcome for new signings, wages per week in your own currency, and player names you can click almost everywhere. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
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

## Important
- **Realistic stamina is on by default**, also in careers you continue. Rotate more, or switch it off under Settings › Features › Squad & players.
- **Pictures from the game** need the updated TV add-on: install it once from Settings › Features after updating.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- Pictures from the game are not yet confirmed in a real FL27 match: a short stutter at the moment of the picture and what the kick-off picture shows are open.
- The opponent's half-time change and Plan B in FL27 are tests and off by default.
- Stamina, opponent tactics and the signing reactions use our own estimates and will be tuned with your feedback.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.7.0 may not load in 1.6.x. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
