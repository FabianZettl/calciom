# CalcioM 1.5.0 – Calcio Management

The entrance before kick-off is back, CalcioM reads far more statistics from your FL27 matches, and asking for a player starts with the choice between transfer and loan. Thanks to Octoh for the loan idea and to everyone who reported bugs. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Transfer or loan in one window:** asking for another club's player starts with the choice, a loan with its length (6 to 24 months) and buy terms (none, option, obligation). Clubs lend a talent of 23 or younger with a big future only without a buy clause, and never a player they cannot replace; they say why. AI clubs follow the same rules (idea: Octoh).
- **More statistics from FL27:** distance, stamina, average positions, heatmaps, pass direction, shots by body part, pressing (PPDA) and the share of the last third, read from the running match. In the live view, under Tactics › Analysis › FL27, and per player for the season under Statistics › FL27. Progressive passes and entries into the last third are estimates and marked so. A value that looks wrong is left out. Distances are scaled from the few real minutes of an FL27 match to 90 minutes.
- **Momentum curve** in the live view, the analysis and as a TV graphic; a TV graphic with the three players who ran most; **player of the match** in the report. All can be switched off under Settings › Features.
- **Feedback on your tactics from measured values** after matches in FL27: did the pressing bite, how high was the back line, how much went sideways. The result of a match doesn't change.
- Progressive passes, dribbles and balls lost of matches in FL27 are now split between the players by what FL27 counted; the team totals stay at the level of the simulation.
- Fix: FL27's own player ratings were read one byte off and never used; with the new place they count once they pass the check.
- **Entrance before kick-off with direct start:** players walking in, anthem and line-up play again. For that FL27 now starts in its main menu: pick Football → Local Match (confirm twice), then teams, kits and settings come from CalcioM as before, without the team selection. Between matches (quick start) FL27 still waits at the side selection.

## Known issues and little tested
- **Entrance:** in our tests it got stuck on a shot of the crowd when Tottenham hosted the second match right after an Arsenal home game. In one test, pressing A and then START skipped the scene and the match carried on normally. We are looking for the cause.
- **New FL27 statistics:** read from one running match so far, in minute 10. Substitutions, half-time and full time have not been checked in the game yet. Values that look wrong are left out; if a number looks odd, please tell us. Each view can be switched off in Settings › Features.
- **Windows:** the new direct start and the new statistics have only been tried on Linux.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.5.0 may not load in 1.4.x. **Direct start:** FL27 now opens in its main menu, choose Football › Local Match and confirm twice, CalcioM does the rest. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
