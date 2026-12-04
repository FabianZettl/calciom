# CalcioM 1.2.0 – Calcio Management

Live statistics straight from FL27 with new TV graphics, real careers in the player profile, kick-off choices you can leave to the game, and a batch of fixes from your reports. Thanks to everyone who reported bugs on Discord. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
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

## Little tested
- Live statistics, the new TV graphics and FL27's own weather and time of day in a real FL27 match.
- The "Competition title (test)" switch is experimental and off by default.
- **Windows** is still not tested on a real PC.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.2.0 may not load in 1.1.x. Real careers: pack "echte-laufbahnen" in Settings › Packs. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
