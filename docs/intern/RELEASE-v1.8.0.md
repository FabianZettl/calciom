# CalcioM 1.8.0 – Calcio Management

A Supporters page, bigger player photos, AI clubs that train, FA Cup weekends of their own, loan recalls with a playing-time clause and a batch of fixes from your reports. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Supporters:** a new Settings › Supporters tab and a small heart button in the side bar that leads to the [Ko-fi page](https://ko-fi.com/hollywoodkills). The button can be hidden. CalcioM stays free and open source: nothing is locked, supporters get no extra features, and names are only listed with consent.
- **Bigger player photos:** photos now fill their whole circle and are zoomed onto the face. New setting under Settings › Display › Player photo zoom (100–150 %, default 120 %); lower it if a face pack gets cut off (thanks: Joacoo).
- **Fourth kits:** a fourth shirt the kit folder does not list now shows in the kit selection, also one made in the game's editor, in its real colours (PR by nujoom17).
- **Real stadium in a running career:** install the stadium pack later and an untouched default ground becomes your club's real one, without a restart; the capacity stays.
- **AI clubs train too:** with Realistic stamina on, AI clubs now train and have base fitness, so opponents also start FL27 matches tired, not just your own eleven (thanks: Kai).
- **FA Cup weekends:** FA Cup rounds now have their own weekends on the real 2026/27 dates; the league keeps them free, so no more cup tie right before or after a Champions League night (reported by ewankirky).
- **Inbox buttons:** action buttons sit on the right, right under the message text. Squad registration reminders get a direct button to squad registration, injuries open the medical department, board messages the boardroom.
- **Loan recalls with a playing-time clause:** loan offers charge only for the rest of the season and name a playing-time clause (regular 50 %, rotation 20 % of the borrower's league matches, counted from 10 matches). If the borrower breaks it, you can recall the player any time and keep the fee; otherwise a recall (only in a window) refunds the unused part of the fee plus 25 % compensation.

## Fixes
- **Tactics:** formation and game plan now go into Plan A also for clubs whose Plan B comes first in the data (GigaPack: 78 clubs; a 4-3-3 was played as a back three). Clubs without any tactics record (GigaPack: 38) get one.
- **Master League import:** a retired player no longer stays on as a free agent next to the youngster who took over his number (thanks: Peter B Parker).

## Important
- The Master League fix applies to new imports, from the second season on. Careers imported earlier keep the players they have.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- Fourth kits, the Plan A fix, tired AI opponents and the loan recall are tested in CalcioM, but not yet confirmed in a real FL27 match.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.8.0 may not load in 1.7.2. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
