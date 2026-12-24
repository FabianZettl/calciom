# CalcioM 2.1.1 – Calcio Management

A small hotfix for 2.1.0 with two fixes. Everything else stays as in [2.1.0](https://github.com/FabianZettl/calciom/releases/tag/v2.1.0). Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Fixes
- **No more crash report after closing CalcioM on Windows.** The controller support could crash while CalcioM was closing, and the next start showed a crash report. Your careers were never affected (thanks: jondebeton, ewankirky).
- **Kit Studio can open kit folders again.** Inside CalcioM the browser's folder pickers could be blocked ("Quick folder picker is not available"), and the legacy picker did nothing. The warning now has a button that opens your system's own folder window through CalcioM. It only reads below the folder you choose (thanks: kuka205).

## Little tested
- Both fixes are not tested on a real Windows PC by us yet. Please tell us in #bug-reports whether the crash report is gone and the folder window opens.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
