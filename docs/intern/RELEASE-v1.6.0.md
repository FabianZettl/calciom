# CalcioM 1.6.0 – Calcio Management

Tactics that learn from what FL27 measured, a stadium atmosphere behind the big moments, and eight new things that bring more life around your matches, each with its own switch in Settings › Features. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- Fix: bench and reserve rows in the line-up kept only a few pixels for the name with a larger interface size; the name now gets the free room (surname when short of space), a missing grade shows a dash.
- **More life around your matches**, each with its own switch: the assistant names the hardest worker of an FL27 match; signings from abroad need a few weeks to settle (compatriots and a mentor help); rivalries grow from finals, red cards, heavy results and title races; training against the opponent's strength lifts team spirit; the assistant follows a player chasing the club's scoring record; a choice of treatment for long injuries; lenient, normal or strict referees; the technical director objects to signings far over budget or against the club's way. The effects are estimates.
- **Tactics verdict from FL27:** your settings against what FL27 measured over the last 3 matches (line height, pressing, attacks left, centre and right).
- **Opponent report:** their pressing, back line and favourite side from your FL27 matches against them, with suggestions.
- Test (off by default, Linux): an "In FL27" button on the live sub ideas hands the change to the running match.
- **Stadium atmosphere:** celebrations, derby and final announcements and cup draws now stand in a night stadium with floodlights in the club's or competition's colours; the pages get a faint, slowly moving glow behind them (dark theme stronger, light theme subtle, off in OLED). The celebration card lands with a little spring and page changes fade more softly. Switch it off under Settings › Features › Stadium atmosphere.

## Important for Linux
The memory helper `calciom-speicher` can now do one more thing besides reading: hand a substitution to the running FL27 match. CalcioM only asks it to when you switch on **Subs into FL27 (test)** in Settings › Features (off by default). Run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- Subs into FL27 has worked in our tests, but not every time. That is why it is a test and off by default.
- The tactics verdict and opponent profile need a few matches played in FL27 before they say anything.
- The new effects (settling in, rivalries, referees, treatment) use our own estimates and will be tuned with your feedback.
- **Known issue:** the entrance of a second match in the same FL27 session can get stuck on a shot of the crowd; A and then START skipped it in our test.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.6.0 may not load in 1.5.x. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
