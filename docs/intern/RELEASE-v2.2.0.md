# CalcioM 2.2.0 – Calcio Management

**Money, matches and a lot of your reports:** club finances on a realistic scale from the top flight down to village football, a deeper match simulation, live negotiations, an opponent who reacts during your FL27 match and many fixes from Discord. Thank you to everyone posting there! Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Highlights
- **Club money on a realistic scale:** every club, yours and the computer's, earns from its league, its size and, for the biggest clubs, real figures. TV money goes by league and place, with parachute payments after relegation from the Premier League. Wages, running costs, the wage limit and the transfer budget fit that revenue, and the budget is never more than the cash.
- **Amateur leagues have amateur money:** the lowest leagues have no TV money and no transfer budget, wages and staff follow the size of the club, and every promotion brings noticeably more (thanks: Kai).
- **Market values follow today's market,** and rich computer clubs now spend their money on clearly better players from all over the world.
- **Deeper match simulation:** in matches CalcioM simulates itself, attack, build-up, defence and goalkeeper count separately, from each player's abilities. Duels, special abilities, playing styles and the coach's style matter. Switch: Settings › Features › Match depth.
- **Live negotiations:** after the first answer, the club and the player talk back and forth with you, with offers and counter-offers on buttons.
- **The opponent reacts during your match in FL27 (Linux, on by default):** the AI coach changes tactics, formation and subs live when he falls behind, defends a lead or runs out of legs. It can be switched off.
- **CalcioM ratings in the FL27 line-up:** an optional switch (off by default) shows CalcioM's position rating in FL27's game plan instead of FL27's own number. Display only.

## Competitions
- Four cups closer to the real draw, national cups with their real rounds, group tables for league cups and yellow-card bans by country.
- Leagues of 18 more countries checked against 2026/27, and leagues with 8 or 9 clubs (Canada, Turkmenistan, Singapore, Moldova and others) are read when your game world has them (thanks: gianito9).
- The continental cups outside Europe have their own entries in the Competitions lists (thanks: gianito9).

## Your club and squad
- **Playing together** and **cohesion per formation**, **staff who get better with experience**, a **My promises** tab, **notes and reminders on the shortlist**, **more filters** on the transfer market and **work permits in England**.
- **Squad plan for next season** and a **load plan** for the next five matches.
- **Weather** changes simulated matches a little, your **set-piece takers** count and **penalty shoot-outs** go shot by shot.
- **Player photos without the circle** where they stand alone, **your own photo folder**, and Kit Studio finds kits with names of their own.

## Fixes (a selection)
- A club could buy players without the money for it. Signings now need free budget and free cash (thanks: Kai).
- National teams leave their best players at home far less often.
- An opponent with three centre-backs no longer starts a winger at centre-back in FL27 (thanks: lurchi2083).
- Friendlies no longer count for streaks, the board, the fans, contract promises or the week in review (thanks: Kai).
- Previews before the first league match no longer talk about table positions, and "0 days ago" is gone (thanks: Kai).
- The post-match talk starts fresh, and "same language" only counts for mentors when it really helps (thanks: Kai).
- Linux: CalcioM finds FL27 however you start it, also on systems like Bazzite (thanks: mcd_gaming).
- Closing the window saves your career first, and a full disk can no longer cost the save.
- The youth team keeps its goalkeepers and stays at the club when you move on.
- The complete list is in the [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Good to know
- **Running careers:** new market values apply when you load. Club money changes over once at the next season start, after a backup, and running contracts stay as they are; the board pays the difference until they end. A message explains it.
- **Little tested:** the live opponent and the FL27 ratings switch have not been tried on Windows by us. The live opponent is Linux only for now.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking (needed again with this version). Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
