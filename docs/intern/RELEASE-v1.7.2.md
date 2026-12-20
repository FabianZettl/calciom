# CalcioM 1.7.2 – Calcio Management

Mostly fixes from your bug reports, plus the EFL Trophy, an ability hexagon in the line-up and a lot of new interview and press texts. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **EFL Trophy:** the 48 clubs of League One and League Two play it in 16 groups of three, then knock-out rounds up to the final; a level tie goes straight to penalties. No European place for the winner (thanks: Glen).
- **Ability hexagon in the line-up:** hover a player's overall under Tactics › Line-up to see his hexagon next to the card. With another player picked, both shapes lie on top of each other (PR by cristianadrielbraun).
- **FL27-style ability hexagon:** new opt-in feature under Settings › Features › Squad & players. It keeps CalcioM's own categories and values and only borrows the familiar layout (PR by cristianadrielbraun).
- **More voices around your matches:** 76 new lines for pre-match interviews, TV pundits, press, rumours and transfer inquiries and 43 new press conference questions, in five languages (thanks: Octoooh).

## Fixes
- **Windows:** the LivePatch module no longer stops with an error before a match on some setups (`VirtualProtect failed`), so substitutions and match rules reach FL27 again (thanks: eXnife).
- **Evening matches:** weather and time of day from CalcioM now reach FL27 with its own weather module too, so a late match is no longer played in daylight (thanks: yourdog).
- **Distance run:** km now match a real 90-minute match (the average outfield player 9.5–11.5 km) instead of 20+ km.
- **Line-up:** the FL27 number on a player card includes FL27's cut for positions a player does not play.
- **Board goal:** never a relegation place any more; a weak or promoted club gets "stay up" (thanks: edwinsyah).
- **Club scoring record:** the real one counts where it is known, goals from before the career too; without a known record it takes at least 100 goals (thanks: Roflcopter).
- **Injuries:** matches played in FL27 can bring them, with the same risk per minute as simulated ones (thanks: HyuB).
- **Wage limit:** money moved into the wage pot, or granted by the board for wages, now counts when a contract is signed, not only in the display (thanks: jondebeton).
- **Master League import:** a youngster who took over a retired player's number comes in as a new player instead of with the old name and face (thanks: MarcoS, Peter B Parker). League scorers and form are right, cup goals stay out of the league list (PR by nujoom17).

## Important
- Careers imported from a Master League before 1.7.2 keep the names and faces they have.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- The LivePatch, weather and injury changes are tested in CalcioM, but not yet confirmed in a real FL27 match.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.7.2 may not load in 1.7.1. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
