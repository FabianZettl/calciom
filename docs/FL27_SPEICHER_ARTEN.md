# FL27 stat block: the other kinds

State 2026-12-02. Read-only research; nothing was written to the game or its memory.

## Sources
- `src/fl27.rs`: record layout (0x2134 bytes per place, 40 places per side, kind k = 9 u32 at record + 8 + k·0x24, total = sections 0..7).
- The game's own getter table `StatsPlayer*` in FL_2027.exe (RVA 0x25d4640, 52 entries {name, getter}; each getter loads `edx = kind`).
  Found earlier in the Python project: `~/Projects/pesm/pesm-ml-raus/config/spielversionen/fl27_1.00.json` (`stat_arten_spieler`),
  `docs/intern/ENGINE-ANALYSE.md` §6. This gives names for 47 kinds; the names are the game's, the meaning is read from the name.
- One raw reading of a real match (spieltest 3, 2026-11-20, all kinds 0..0xAF per player, 10 snapshots during one match, 26 players
  who played): `~/Sicherungen/spieltest-3-2026-11-20-0952/speicher/stand*.json`. Positions from Player.bin (bit 434).
- Career match JSONs (`<karrieren>/<career>/spiele/*.json`): only one non-Sunderland file exists (in `papierkorb`), and it keeps only
  the 14 named STAT values plus goals/assists. No raw kinds are saved, so nothing to analyse there.

## Kinds
"sure" = name from the game's getter table and the values fit; "likely" = from the data pattern of one match (26 players);
"open" = present but meaning unknown. Group sums below are from that match (GK 2, DEF 10, MID 8, FWD 6 players).

| Kind | Meaning | Certainty | Reasoning |
|---|---|---|---|
| 2 / 3 | free-kick goal / penalty goal (inside GOAL 0) | sure | getter names FKGoal/PKGoal |
| 5 | key pass (pass that leads to a shot, not counted when it is an assist) | likely | sits between ASSIST 4 and SHOOT 6; only MID/FWD/one CB; key passes + assists ≤ shots per team (home 3+1 ≤ 7, away 6+1 ≤ 12); the two assisters have 0 |
| 10 | shots, a subset of SHOOT (inside the box?) | likely subset, meaning open | ≤ SHOOT for every player, FWD-heavy |
| 11 | on target, a subset of SHOOT_INFRAME (inside the box?) | likely subset, meaning open | ≤ SHOOT_INFRAME for every player |
| 12 | shots that scored (ShootSuccess) | sure | getter name |
| 19 | shots, a subset of SHOOT (headers?) | open | ≤ SHOOT, FWD 5 of 7; needs the test match |
| 20 | free-kick shots | likely | ≤ FK, equals 125 |
| 24/25, 26/27, 28/29, 30/31 | short / through / long passes, crosses: attempted / successful | sure | getter names |
| 32/33 | ground passes attempted / ok | likely | ≤ PASS, ≥ PASS_SHORT |
| 34/35 | lofted passes attempted / ok | likely | ≥ PASS_LONG; GK 12 of 40 |
| 36/37, 38/39 | two through-ball kinds (ground / lofted?) attempted / ok | likely pairs | 36 ≤ PassThrouh |
| 40/41, 42/43 | two more pass pairs (backward vs forward?) attempted / ok | likely pairs, meaning open | 40 DEF/GK-heavy, 42 even across lines |
| 44 = 45, 46/47 | pass-like pairs | open | 44 always equals 45; 46 ≥ 5 |
| 49 | tackle attempts | sure | getter Tackle; DEF 19, MID 14, FWD 1 |
| 50 | tackles won (TACKLE_OK, in use) | sure | getter TackleSuccess |
| 51 / 52 | dispossessed by delaying / by pressing | sure | getter DispossessDelay / DispossessPress |
| 53 | a tackle subtype (sliding?) | open | ≤ Tackle |
| 54 | clearances | sure (name), rare | getter Clear; only 1 in the match (also equals 168) |
| 62 | indirect free kicks | sure | getter IndirectFK |
| 65 / 66 | dribbles attempted / successful | sure | getter Dribble / DribbleSuccess; all outfield players, FWD lose most |
| 68–73 | ball-carrying family between BallTouch and the ball wins | open | 68 ≤ BallTouch, 71 ≥ 72 ≥ 73; 70 is large (hundreds-thousands, a time?), not possession: the team with twice the passes has the lower 70 sum |
| 77 | ball wins total | sure | getter SnatchTotal |
| 78 | interceptions (CUTPASS, in use) | sure | getter SnatchByPassCut |
| 85 / 86 / 87 | ball won by tackle / by block / by body (shoulder) | sure (names) | getter SnatchByTackle / SnatchByBlock / SnatchByWedge; 86 = blocks, 0 in this match |
| 89 | ball losses total | sure | getter SnatchedTotal; FWD 30, DEF 13 |
| 91 / 94 | lost the ball while dribbling / when passing | sure | getter names |
| 131 / 132 / 134 | GK: shots faced / on target faced / shots from the box faced | sure | getter GKShootFaced / GKInframeShootFaced / GKShootPA; only the 2 GKs |
| 135–141 | time in 7 pitch zones (see heatmaps) | likely | GK only in 135, CF mostly 139/140, wingers 137/138/140/141 |
| 149 | a duel count CB vs CF (aerial or body duels?) | open | CBs 50–85, CFs 24–41, wingers/GK low; too many for headers alone (576 against 378 ball touches) |
| 150 | GK-heavy, also CBs (high balls claimed?) | open | GKs 8 and 5 |
| 153 | equals SnatchByPassCut (78) | sure (copy) | equal for every player |
| 154 | ball wins in duels (tackle + delay + body) | likely | ≥ TackleSuccess+DispossessDelay+Wedge, ≤ SnatchTotal |
| 164 / 165 | running in defensive work? (164 ≤ 165) | open | GK 0, CB 240/320, CF 4/155 |
| 173 | distance covered (unit unknown), LAUF | likely | grows only on the pitch; GKs ≈ 150/section, outfield 230–570 |
| 176 (0xB0) | unknown | open | the game knows it (`kind < 0xb1`); the Coaching Zone does not read it; the new dump does |

Not found in this match: aerial duels won, sprints, box touches (139 may be box time).
The rest (7–9, 13–16, 18, 48, 74–76, 79–84, 88, 90, 92–99, 102–129, 142–147, 155–172, 174–175) is present but rare or unclear.

## Heatmaps
- **Zones 135–141** are a coarse position profile per player (seven areas, a tick count), not a grid. They do not split left and right
  (the old note says so too: a LWF and a LB both fill 137/138). Their sum is far from the time on the pitch (CF 3,000–4,500, CB
  14,000–18,000), so they may count only in some phases. Usable now for "where did he play" (deep / middle / up front).
- **Record tail:** each record is 0x2134 = 8,500 bytes, the 177 kinds end at byte 6,380. The last **2,120 bytes (530 u32)** are read
  by nobody and are not in any saved dump. 530 = 23·23 + 1 would fit a small grid, but that is a guess. `--fl27-dump` writes this tail
  as `rest` (u32 index → value, non-zero only); one dump at half-time tells whether it is a grid (many small counts that add up to
  roughly the time on the pitch) or empty.
- Nothing else near the block was checked; live memory was not touched for this note.

## Tool
`target/release/calciom --fl27-dump <out.json> [<Player.bin>]` (read only, Linux through `calciom-speicher` when CalcioM itself has no
ptrace right). It writes every stat block it finds (an old finished match can stay in memory as a second block): per player
place, id, name, position (only with Player.bin), rough minutes (sections with running × 15), all kinds with non-zero values as
their nine sections, and `rest`. Code: `fl27::rohdump`, test `fl27::t::rohdump_has_all_kinds_and_tail`.

## Test match for Fabian
Career PESMChelseaFC01 (never Sunderland). Before: `sudo setcap cap_sys_ptrace+ep target/release/calciom-speicher`.
Dump command (in a second terminal, the game keeps running; pause the game with Start before each dump):

    target/release/calciom --fl27-dump /tmp/fl27-N.json ~/.local/share/calciom/karrieren/PESMChelseaFC01/pesdb/Player.bin

1. Start a match (short match time is fine). Right after kick-off: pause, dump `fl27-0.json`.
2. With your centre-forward: **3 dribbles** past a defender (at least one lost). Pause, dump `fl27-1.json`.
3. **2 headed shots** on goal after crosses (one on target, one wide). Pause, dump `fl27-2.json`.
4. With a centre-back: **2 clearances** out of your own box (one header, one kick), and **block one shot** if you can. Pause, dump `fl27-3.json`.
5. **2 key passes**: a pass after which a team-mate shoots, no goal. Pause, dump `fl27-4.json`.
6. Leave the centre-forward standing in the opponent's box for about 30 s, then **sprint** (R2) 10 s with one winger. Pause, dump `fl27-5.json`.
7. At half-time one more dump `fl27-6.json`. Write down the player names and roughly what happened, and hand over the files.

Each step changes only a few kinds, so the difference between two dumps names them (headers, clearances, blocks, key passes, sprints,
box time and whether `rest` is a position grid).
