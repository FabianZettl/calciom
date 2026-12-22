# CalcioM 1.9.0 (Beta) – Calcio Management

**Beta / pre-release:** this release brings two new ways to start a career, Live Start and Challenge mode. They are new and less tested than the rest of CalcioM, so 1.9 comes as a beta. **Please test it a lot and report every bug in #bug-reports on [Discord](https://discord.gg/UcPWyG4cTc)**: what you did, what happened, and a screenshot if you can. Your reports go into 2.0, the next stable version. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Choose the mode first:** a new career starts with Normal, Live or Challenge, each with a short description; the world comes after.
- **Live Start:** begin your career on today's date of the real season (idea: ewankirky).
  - Real tables, results and scorers, the real cup draws of the national cups and the real league phase of the European cups.
  - Real injuries with diagnosis and expected return, cards and suspensions.
  - Real transfers, loans and promoted youngsters. Players of the real squads your world lacks are created, with values from the FMInside pack or SoFIFA, learned from your world, otherwise estimated and marked.
  - Match reports for the big six leagues with appearances, assists and a computed grade; the other leagues load in the background.
  - Moves already agreed for 1 January or the summer happen on their real date.
  - The board's target fits the club's claim and the table.
  - Nothing is made up: a real result without scorer data says so, and clubs or players that can't be matched safely are skipped.
  - Players your world already has, also in a second team, the youth side or elsewhere, are found instead of created twice.
  - Needs internet at the start and the **Live sources** pack from the mod store.
- **Challenge mode:** take over at a fixed point of the season with a goal and a catch (debts, a weak squad). Challenges are simple .toml files, so you can make your own.
- **Continue career:** each saved career shows crest, place and league, the next match, the last results and the mode.
- **Watch-only leagues:** at the career start every country can be active, watch only or off, plus the number of active tiers. Watched leagues play no matches, but their clubs and players stay: scout them, buy them, meet them in Europe. About half the time per day on a big world.
- **Português (Brasil):** CalcioM now speaks Brazilian Portuguese, dates in dd/mm/yyyy (PR by Edu Santiago).
- **Supporters:** the Supporters page has its first name, ewankirky. Thank you! CalcioM stays free and open source.
- **Packs at the first start:** CalcioM offers to load all data packs at once; packs new in the catalogue are offered once.

## Fixes
- **Player conversations** stay in the chosen language; the sender's role, short translations and dressing-room chats no longer fall back to German. Messages already in the inbox keep their language (thanks: finyfix).
- **Loan offers:** clubs only offer the wage share they can afford, players can turn down a move to a much smaller club, and the offer links the interested club. This holds for partner clubs too: they only ask about loan-list players whose wage they can carry and who could say yes (thanks: Kai).
- **Match day squad:** only the bench can come on in simulated matches; players off the league list or not registered for a European cup stay off the bench; in FL27 the squad on match day is the eleven and the bench (thanks: Kai).
- **Headlines:** a friendly gets its own headlines, and a cup match no longer talks about the league table (thanks: Edu Santiago).
- **Windows:** no more console windows flashing up, and the test build compiles again (thanks: Edu Santiago).

## Important
- A live career started with a test build before 1.9.0 keeps any players it created twice; start a new live career to get the fix.

## Little tested
- **Live Start** and **Challenge mode** are new; expect rough edges and please report them on Discord. Live data depends on outside sources, so a source that changes can leave a part empty for a while.
- The match day squad in FL27 is tested in CalcioM, but not yet confirmed in a real FL27 match.
- **Windows** has no test on a real PC by us yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.9.0 may not load in 1.8.0. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
