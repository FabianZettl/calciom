# CalcioM 2.1.0 – Calcio Management

**A big Christmas update:** real formats for competitions around the world, the big international tournaments with qualifiers, menu anthems for cup nights, a proper opponent report, swaps, interviews, your own player photos and a long list of fixes from your reports. Thank you to everyone posting on Discord! Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Highlights
- **Menu anthems:** on the day of your own Champions League, Europa League, Conference League, DFB-Pokal or FA Cup match, every career page plays a piece composed for CalcioM (none of it is official competition music). Two switches under Settings › Features › Menu anthems.
- **Opponent report:** expected line-up on a pitch, playing style, recent results, table position and top scorer. Teams your scouts don't know well only show ranges.
- **The world plays its real formats:** promotion play-offs in 24 leagues, play-offs for Europe, league cups in 13 countries, supercups, Apertura/Clausura, MLS and USL with conferences, Argentina's two halves and the continental cups outside Europe in their real shape.
- **International football for real:** World Cup, Euro, Copa América, Africa Cup, Asian Cup, Gold Cup and OFC Nations Cup with real qualifiers, the Nations League to the end and international breaks day by day. Your players leave for tournaments and come home when their country is out.
- **UEFA coefficients** now decide each country's European places and entry rounds.

## Transfers and contracts
- **Answer a bid with a swap:** pick one of the bidding club's players and settle money on top.
- **A player's no counts in the sale talks** too, with his reasons and "Suggest the move".
- **Deadline day by the hour,** with answers within hours, and loans show their cost before you ask.
- **Partner clubs:** a bigger club from your country may lend you young players.
- **Releasing a player costs severance,** shown before he goes. Extensions count what is left of the contract.
- **Wage column** in the squad list.

## Your club and career
- **Edit details** of your players (shirt name, boots) and **upload your own player photos**.
- **Real photos of board and staff** with the new optional pack (123 free Wikimedia photos, author and licence on hover).
- **Interviews** after a TV, podcast, newspaper or radio invitation, and the press remembers what it asked.
- **Apply with your own plan** on the coach market, and a new "I'm staying" answer to job offers.
- **My preset** for the feature switches, a new **Injury frequency** setting and a **Realistic lower leagues** overall scale.
- **Youth network** with prices, search and one message for all new talents.
- **The data packs are part of the setup** in four groups and keep themselves up to date.
- Names in messages open the profile, the week in review is a list, conversations are easier to read.

## Fixes (a selection)
- Your own simulated matches no longer end 7-0 or 8-4 far too often.
- The assistant coach sticks to his own advice and no longer contradicts himself.
- Scouts no longer recommend players nobody can sign, and the comparison and scout report only show what your scouts know.
- Outfield players with high goalkeeping values are no longer far too weak inside CalcioM.
- Promotion from leagues with several groups, Belgium, Austria, Czechia, Wales and Scotland's split follow the 2026/27 rules.
- No more German leftovers in the other languages.
- The opponent brings only as many substitutes to FL27 as the competition allows (thanks: edwinsyah).
- The mouse's back and forward buttons page through CalcioM (thanks: Kai).
- The complete list is in the [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Important
- **Keep a copy of your careers:** a career saved in 2.1.0 may not load in 2.0.0.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.

## Little tested
- CalcioM on Windows is not tested on a real PC by us for this version, including the menu anthems.
- Starting an FL27 match while an anthem plays has not been tried in a real match yet.
- The board and staff photos have not been seen inside FL27.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
