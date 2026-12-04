# CalcioM 1.2.1 – Calcio Management

A hotfix for 1.2.0. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Fixed
- A crash at the end of the season. With some databases (MyWorld, Megapack and others), a young star could climb above the potential ceiling of 95 during the season, and the season-end potential update then crashed the game. Players above the ceiling now simply keep their potential equal to their rating. If your career crashed at the end of the season, update and load your save again.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
