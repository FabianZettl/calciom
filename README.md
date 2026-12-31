<p align="center"><img src="docs/calciom-logo.png" width="180" alt="CalcioM logo"></p>

# CalcioM – Calcio Management

**A football manager that uses Football Life 2027 as its match engine.** Free and open source.

[Download](https://github.com/FabianZettl/calciom/releases/latest) · [Getting started](docs/GETTING-STARTED.md) · [Changelog](CHANGELOG.md) · [Discord](https://discord.gg/UcPWyG4cTc) · [Ko-fi](https://ko-fi.com/hollywoodkills)

You run a club over many seasons in CalcioM. The matches are simulated in CalcioM, or you play them yourself in Football Life 2027 (FL27), with your squad, your line-up and your tactics. CalcioM started as a small companion app for Master League under the name PES M.

**Current version: 2.5.0** for Windows and Linux. CalcioM is developed and tested on Linux. Windows is not tested on a real PC by the developer yet.

<p align="center">
  <img src="docs/screenshots/2.5/03-lineups-3d.jpg" width="98%" alt="Before the match: both line-ups face each other in 3D, with how each team plays and a word in private with a player">
  <img src="docs/screenshots/2.5/01-office-light.jpg" width="49%" alt="Office: the next match with a 3D player of each side, tasks, table, form and fixtures (light theme)">
  <img src="docs/screenshots/2.5/02-player-profile-3d-dark.jpg" width="49%" alt="Player profile with the 3D player, abilities, positions and player type (dark theme)">
  <img src="docs/screenshots/2.5/04-kick-off-3d.jpg" width="49%" alt="Kick-off page in the Champions League: kits, stadium, expected crowd and match settings">
  <img src="docs/screenshots/2.5/05-kick-off-home.jpg" width="49%" alt="Kick-off page of a Bundesliga home match">
  <img src="docs/screenshots/2.5/07-scouting-overview-light.jpg" width="49%" alt="Scouting overview: where the squad needs someone and the finds of the week">
  <img src="docs/screenshots/2.5/08-player-search-dark.jpg" width="49%" alt="Player search by position, type of player, country, league, age and fee">
  <img src="docs/screenshots/2.5/06-match-report-dark.jpg" width="60%" alt="Match report with expected goals, ratings and the player of the match in 3D">
</p>

> Screenshots from a test career. 3D players, kits, crests, photos and stadium pictures are not part of CalcioM's files: it reads them from your own FL27 install, or loads free pictures while it runs.

## Features

- **Careers over many seasons** in your FL27 world, day by day. Leagues, clubs and squads come from the game's database.
- **Four ways to start:** a normal career, a **Live Start** on today's date of the real season, a **Challenge** with a goal and a catch, or a Master League save (read only).
- **Squad and tactics:** line-up, 38 player types, roles, formations with and against the ball, set pieces, opponent reports, training, medical and development per ability.
- **Scouting and transfers:** player search, scouting files, negotiations, agents, clauses, loans and swaps. Every club has a transfer profile and a sporting director.
- **Club:** board, finances, stadium, sponsors, staff, youth academy, reserve team and partner clubs.
- **World:** leagues, national cups, continental competitions and national teams with play-offs, promotion and relegation.
- **People and media:** player talks, dressing room, press conferences, interviews and stories that unfold over weeks.
- **3D players** in the profile, before the match and in the match report, read from your FL27 folder. Players without a 3D face keep their photo.
- **Made to fit you:** controller support, three themes (light, dark, OLED black), feature presets from Minimal to Immersive, and single switches.
- **Seven languages:** English, German, Spanish, French, Italian, Greek and Brazilian Portuguese.

## New in 2.5.0

- **Scouting rebuilt.** The overview shows where your squad needs someone and the finds of the week, with a reason for and against each. The new search also finds players who "remind us of" someone you name.
- **A new way to the match in three pages.** Report your line-up, see both teams facing each other in 3D, then kick off with kits, stadium and expected crowd.
- **Deeper talks before the match.** The team talk has a topic, a tone and a focus, and you can speak to up to three players on their own. Talks change mood and today's strength, up or down.
- **New TV graphics over FL27** in the colours and font of each competition: goals, player of the match, score with scorers, expected goals and more. Every card has its own switch.
- **Formations with and against the ball work by themselves:** CalcioM switches on "Fluid Formation" in FL27 when they differ from the kick-off formation.

New since 2.0: season change on 1 July, talks all year, eight-tab club pages, real qualifiers and tournaments for national teams, and one overall for a player everywhere. The [changelog](CHANGELOG.md) has the full list.

## Install

You need your own copy of **SP Football Life 2027** with **Sider** to play matches in FL27. Without the game you can look around in a small built-in test world and simulate.

1. Download the archive for Windows or Linux from the [Releases page](https://github.com/FabianZettl/calciom/releases/latest).
2. Unpack it into a normal folder, not `C:\Program Files`, and keep `assets` next to the program.
3. **Windows:** start `calciom.exe`. **Linux:** allow the memory helper once, then start CalcioM:
   ```sh
   sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher
   ./calciom.sh
   ```
4. At the first start CalcioM loads its data packs with one button. Then choose your FL27 folder and your club.

**Updating:** back up your careers and unpack the new version over the old folder. On Linux, run the `setcap` command again. **Coming from PES M?** Your saves move over by themselves ([details](docs/GETTING-STARTED.md#upgrading-from-pes-m)).

The [Getting started guide](docs/GETTING-STARTED.md) covers every step up to your first FL27 match, and troubleshooting.

## Playing matches in FL27

- **Before the match** CalcioM writes squads, transfers, both line-ups and tactics into your career's own copy of the database. It also sets the competition, stadium, weather and kits.
- **Direct start:** in FL27 choose **Football › Local Match** and confirm twice. Teams, kits and settings are already there. FL27 can stay open between matches.
- **During the match** the opponent's coach can change tactics and formation and bring on substitutes. You can switch this off.
- **After the match** CalcioM reads the result and the real statistics from the game's memory and rates the players from them.
- **TV graphics** over the game are optional and need ReShade 6.8. CalcioM sets them up under *Settings › Features*.

The line-up you report on the new 2.5.0 pages is not confirmed in FL27 yet, so check your eleven before kick-off.

### What CalcioM changes in your game

CalcioM never changes your original FL27 database. Each career has its own copy in a separate LiveCPK folder. CalcioM backs up `sider.ini` and other originals before it changes them, and *Settings › Football Life 2027 › Uninstall* restores them. While a match runs, it reads the game's memory, and it writes the opponent's changes into it when that feature is on.

### Goes well with

- [Real Football Intelligence](https://github.com/FabianZettl/calciom-gameplay-modules): gameplay modules for FL27. You can install and set them in CalcioM under *Settings › Gameplay*.
- [PESM Coaching Zone](https://github.com/FabianZettl/pesm-coaching-zone): live stats on your phone while you play.
- [start_stamina](https://github.com/BlankState222/FL27---siders) by BlankState222: both squads start with their real fitness. Install it yourself, list it in `sider.ini` directly below `pesm-livepatch.lua`, then switch on *Write start fitness for start_stamina* under *Settings › Football Life 2027*.

## Help and support

Questions, bugs and ideas are welcome on [Discord](https://discord.gg/UcPWyG4cTc) or as a [GitHub issue](https://github.com/FabianZettl/calciom/issues). For a bug, please attach the archive from *Settings › Save & career › Diagnostics for bug reports*.

CalcioM is free and stays free. Nothing is locked behind a payment. If you want to support it anyway, there is a [Ko-fi page](https://ko-fi.com/hollywoodkills).

## Build it yourself

```sh
cargo build --release
./target/release/calciom
```

Tests: `CALCIOM_KARRIEREN=$(mktemp -d) cargo test --release`. Rules and numbers are in [MECHANICS.md](MECHANICS.md).

## Credits and license

MIT, see [LICENSE](LICENSE). Fonts: SIL Open Font License. Sounds: CC0. All sources and licences are in [CREDITS.md](CREDITS.md). Thanks to everyone who sends translations, pull requests and bug reports, and to [BlankState222](https://github.com/BlankState222) for the ideas behind the two-legged ties and start stamina modules.

CalcioM is an unofficial fan project, not affiliated with Konami or the Football Life team. This repository contains no game files or game databases.
