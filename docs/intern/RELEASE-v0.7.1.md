# CalcioM 0.7.1 – Calcio Management

Fixes a possible crash after the SmokePatch logo and brings the mod store, the Copa Libertadores and Sudamericana, a setting for how much happens around your club, and a hand-set bench. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Fix
- A possible crash after the SmokePatch logo: the home stadium rule first checks that the stadium tables exist (a stadiums.lua from another pack may lack them) and otherwise leaves the stadium to FL27.

## Mod store
- CalcioM now ships without real data (names of club officials, coaches, competitions and journalists). Open **Settings › Packs** and load the packs you want. The first visit asks which ones. Without packs, CalcioM uses neutral names.
- The start screen points to the mod store at the first start of each new version.

## New
- **CONMEBOL Libertadores and Sudamericana:** places from last season's table and cups, eight groups of four, then two-legged knockout rounds.
- **How much happens** (Settings › Features): Realistic (new default), More or Full drama. Player talks, dressing-room rows, discipline and stories follow the level; transfer and contract topics always come. Players act on their future: a key player with less than a year left sets a deadline for a new offer, and unhappy players ask to leave sooner.
- **Report a bug** (Settings › Save): shows the whole report first (version, system, what CalcioM found of FL27, the last log lines, with your home folder, user name and e-mail addresses removed), then opens a prefilled GitHub issue or copies it for Discord. After a crash the next start offers to send the report. Anonymous statistics are off by default and currently sent nowhere.
- **Line-up:** set the bench by hand (drag a bench card onto a reserve card or back).
- **Newspaper texts** in each paper's own voice (tabloid, quality paper, local paper, fan forum, ticker), only from real events.
- A career started without a club no longer looks like a start at a small club. The start opens the inbox with your job offers.

## Fixes
- Player photos show again in careers saved before the game folder moved.
- AI pass photos are painted only once per player.
- Clubs without an original crest get a drawn crest in their club colours.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. To keep the real names, load the packs in Settings › Packs. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it to check the download.
