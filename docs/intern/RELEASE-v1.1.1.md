# CalcioM 1.1.1 – Calcio Management

A hotfix for 1.1.0. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Fixed
- The Champions League, Europa League and Conference League table could crash the game when a club had league-phase matches but was missing from the competition's club list (this could happen after importing a career). The table now simply counts that club and its matches. If your game crashed on the matchday or table page during a European week, update and load your save again.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
