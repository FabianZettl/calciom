<p align="center"><img src="docs/calciom-logo.png" width="180" alt="CalcioM logo"></p>

# CalcioM – Calcio Management

**A football manager that uses Football Life 2027 as its match engine.**

> [!NOTE]
> **CalcioM (Calcio Management), formerly PES M.** Current version: 2.0.0. Downloads for Linux and Windows are on the [Releases page](https://github.com/FabianZettl/calciom/releases) (Windows is not tested on a real PC yet). Or build it yourself (see [Build](#build)).
> **Coming from PES M?** Unpack CalcioM into the same folder and start it: your saves move over by themselves ([details](docs/GETTING-STARTED.md#upgrading-from-pes-m)). Old PES M versions show the update notice too (the old repository link forwards here).
> **New here?** Read the [Getting started guide](docs/GETTING-STARTED.md): from the first launch to a career and your first FL27 match, for Windows and Linux.
> CalcioM never touches your original FL27 database: it always works on **its own copy of the database in a separate LiveCPK folder** per career.

<p align="center">
  <img src="docs/screenshots/2.0/01-office-dark.jpg" width="49%" alt="Office: next match on a stage in both clubs' colours, tasks, table, form and fixtures (dark theme)">
  <img src="docs/screenshots/2.0/02-lineup-dark.jpg" width="49%" alt="Line-up: numbered shirts on the pitch with rating, role, mood and fitness; the popup shows radar, roles and positions">
  <img src="docs/screenshots/2.0/03-squad-light.jpg" width="49%" alt="Squad list with today's overall as in FL27 (light theme)">
  <img src="docs/screenshots/2.0/04-player-profile-dark.jpg" width="49%" alt="Player profile: position map, abilities and player DNA">
  <img src="docs/screenshots/2.0/05-matchday-dark.jpg" width="49%" alt="Kick-off: matchday stage with stadium and the way there">
  <img src="docs/screenshots/2.0/06-new-career-mode-light.jpg" width="49%" alt="New career: choose Normal, Live (today) or Challenge first">
  <img src="docs/screenshots/2.0/07-challenge-dark.jpg" width="49%" alt="Challenges with a goal and a catch, and the four feature presets">
  <img src="docs/screenshots/2.0/08-feature-presets-light.jpg" width="49%" alt="Settings › Features: four presets, six groups, a search">
  <img src="docs/screenshots/2.0/09-transfers-dark.jpg" width="49%" alt="Transfer market with the player's card and his interest in joining">
  <img src="docs/screenshots/2.0/10-champions-league-dark.jpg" width="49%" alt="Champions League league phase in the competition's look">
</p>

> Screenshots of CalcioM 2.0 from a test career, light and dark theme, with CalcioM's own crests and without player photos. Crests, player photos and stadium pictures are read at runtime from the player's own game install; they are **not** shipped in this repository.

> Unofficial fan project. Not affiliated with Konami or the Football Life team. This repository contains **no** game files, crests, photos or databases. You need your own copy of FL27.

---


CalcioM (formerly PES M) started as a small companion app for Master League. It is now a football manager of its own: you run a club over many seasons, and the matches themselves are played in Football Life 2027.

### What CalcioM does

- **Careers over many seasons** on your FL27 world (leagues, clubs and squads are read straight from the pesdb). One day is one step.
- **Start from your Master League save:** pick one of the saves CalcioM finds (or "Import ML save…") in the world step; it takes over the date, squads, contracts, abilities, form, injuries, tables and fixtures of an FL27 Master League save (read only, tested with copies of real saves).
- **Live Start and Challenges:** start on today's date of the real season, or take over mid-season with a goal and a catch.
- **Controller support:** play all of CalcioM from the sofa with a gamepad.
- **Squad and tactics:** a player card beside the list, line-up, roles and instructions, set pieces, opponent reports, training, medical, form, development per ability.
- **Market:** transfers with negotiations, agents with their own goals, clauses, loans, scouting, shortlist, staff market.
- **Club:** board and objectives, finances, stadium and facilities, sponsors, coaching staff, academy, reserve team, partner clubs.
- **World:** leagues, cups and European competitions with real rules (play-offs, relegation), tables, rankings, club history, world map.
- **People and media:** inbox, player talks, dressing room, press conferences, newspaper, fans, stories that unfold over weeks.
- **Matches as scenes:** the simulated match plays goals and chances on one pitch and its result stays open; you change tactics while it runs.
- **Club memory:** records, the balance against every opponent and the tables of the last seasons.
- **Seven languages** (English, German, Spanish, French, Italian, Greek, Brazilian Portuguese) and two themes (light "Sonntag", dark "Flutlicht").

### New in 2.0

- **A new look for every page:** a slim menu rail, title and tabs in one line, player faces everywhere, club stages in both clubs' colours, numbered shirts on the pitch and a full-page goal. Kits are drawn with stripes, hoops, halves and sashes from your own game folder.
- **Play with a controller:** all of CalcioM with a gamepad (Xbox, PlayStation and others), with an on-screen keyboard and a button bar. *Settings › Display › Controller*.
- **Overalls exactly as in FL27:** with "FL27" chosen, CalcioM calculates the overall the way the game does, including weak foot and position. Bench and reserves show today's value with form.
- **Live Start:** begin your career on today's date of the real season, with real tables, results, cup draws, injuries, suspensions and transfers. About 4 minutes the first time, 15 seconds on the same day.
- **Challenges:** take over mid-season with a goal and a catch (debts, a weak squad, Treble Hunter, The Great Escape). Challenges are simple .toml files.
- **Feature presets:** 32 switches in six groups instead of 66, four presets from Minimal to Immersive, with Undo and a search.
- **Training centre and youth rating for every club,** transfers between AI clubs you can control, promoted and relegated clubs in their new league in FL27, watch-only leagues for big worlds.

Full list: [CHANGELOG](CHANGELOG.md).

### Since 1.0

- **New interface:** ten fixed menu entries with at most five tabs each, one start page, one look for all pages; everything from a competition wears that competition's colours.
- **Squad:** player card beside the list, contracts as a view of the squad.
- **Rules of the leagues:** number of substitutions, squad registration, home-trained and foreigner limits, deadlines. Also for AI clubs.
- **Friendly tournaments and tours** in summer and winter, by club size and country.
- **Injuries and load:** relapses after an early return, travel with the national team, many matches in a few weeks.
- **Youth:** leaps and standstills with a reason, loans with feedback from the coach there.
- **Finances:** financial fair play, wage limits, TV money by table place.
- **Club:** board goals you can negotiate, expectations of the fans, sackings with reasons.
- **Transfers:** agents that call, release clauses, loans with an option or obligation to buy, players who ask to leave.
- **Dressing room with grounds:** rows and complaints only from what really happened.
- **TV graphics in FL27:** live table, goals on other grounds and match figures over the game (needs ReShade 6.8).

Most of these can be switched off in *Settings › Features*.

### FL27 as the match engine

On match day you can simulate the match in CalcioM (with a live ticker) or play it yourself in FL27:

- CalcioM writes squads, transfers and **both line-ups** into your career's own copy of the pesdb and mounts it through Sider.
- It sets the **competition** (scoreboard, walk-out, ball), the home team's **stadium** and the **weather**.
- FL27 starts through Steam, Lutris, Heroic or by hand and opens in its main menu: choose **Football › Local Match**, confirm twice, and CalcioM brings teams, kits and settings, **without the team selection** and with the entrance before kick-off. Switch it on under *Settings › Football Life 2027 › Direct start*; CalcioM builds the files it needs from your own game install.
- **Quick start:** FL27 stays open between matches. After the final whistle it waits at the side selection; on the next match day CalcioM loads the next fixture, your line-up, stadium and weather into the waiting game and brings it to the front.
- After the match CalcioM reads the **real statistics** (goals, assists, shots, passes, cards, saves …) from the game's memory and rates the players from them. Reading only.
- Goes well with the [PESM Coaching Zone](https://github.com/FabianZettl/pesm-coaching-zone): live stats on your phone while you play.

CalcioM backs up the originals before it changes anything in your game folder; "Rückbau" in the settings restores them. The flow files for the direct start are **not** in this repository: CalcioM builds them on your PC from your own game files.

**Status:** stable (2.0), still actively developed. Tested on Linux (Proton via Lutris); Windows is not tested on a real PC yet.

### Build

```sh
cargo build --release
./target/release/calciom
```

Without FL27, CalcioM starts with a small built-in sample world (real clubs, made-up player names). Tests: `CALCIOM_KARRIEREN=$(mktemp -d) cargo test --release`.

Rules and numbers: [MECHANICS.md](MECHANICS.md). Sources and licences: [CREDITS.md](CREDITS.md).

Thanks to [BlankState222](https://github.com/BlankState222) for the ideas behind the two-legged ties and start-stamina FL27 modules.

**Start fitness in FL27 (optional):** install BlankState222's `start_stamina` module yourself from [github.com/BlankState222/FL27---siders](https://github.com/BlankState222/FL27---siders) and list it in `sider.ini` directly below the CalcioM-LivePatch module (`pesm-livepatch.lua`). Then switch on *Settings › Football Life 2027 › Write start fitness for start_stamina*: before every match CalcioM writes `SiderAddons/modules/start_stamina.txt` with the fitness of both squads. All credit for the module goes to BlankState222.

## License

MIT, see [LICENSE](LICENSE). Fonts: SIL Open Font License. Sounds: CC0.
