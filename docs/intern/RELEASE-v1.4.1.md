# CalcioM 1.4.1 – Calcio Management

A hotfix for 1.4.0. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Fixed
- **Slow days with big careers.** After every day the step "LivePatch FL27" read the same database files again for each changed club, about 240 times on a large career. It now reads them once (on a copy of a large career 0.07 s instead of 16.6 s), and it is skipped when FL27 has never loaded the career.

If your days are still slow with 1.4.1, please tell us in #bug-reports and attach the diagnostics pack (Settings › Save).

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
