# CalcioM 1.3.0 – Calcio Management

Roles that follow FL27's playing styles, a strength history for every player, player comparison by attributes, a fixed captain and vice, country choice at the career start, a cup bracket with your own path, and fixes from your games. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- Fixes from your games: the press assistant answers the whole press conference, an old "contract running out" warning no longer reopens talks after a renewal, results in the weekly overview open the match, and older newspaper cards on the media page no longer flicker.
- **Cup bracket** from the last 16 on: your own club's way through the rounds in gold, save the bracket as an image, and a switch between bracket and list so the early rounds stay reachable.
- **Fixed captain and vice-captain:** set both on the set-piece page or leave them automatic; the vice wears the armband when the captain does not start, and a departure ends the choice with a note in the inbox.
- **Only the countries you want:** at the career start ("Simulated world") choose the countries the career simulates; with ten countries of the GigaPack a day runs several times faster. The other clubs stay as they are in FL27.
- **Player spider:** outfield players get 6 axes without a goalkeeping spoke, goalkeepers their own 7 (awareness, catching, clearing, reflexes, reach, distribution, athleticism), in squad list, profile, scout card and comparison.
- **Roles are now the FL27 playing styles**, each with its own icon. Choose a player's role directly on his card in the line-up; with the CalcioM overall on, his value updates as you switch. Hover a role value to see which abilities count and how much. Academy talents get a fitting style when promoted. The "Roles & fit" tab has moved into the line-up.
- **Goalkeeper role values:** the sweeper keeper counts ball control and balance instead of speed, the classic keeper also physical contact and balance.
- **Player comparison by CalcioM** (off by default): squad, market and scouting compare players by a single attribute, one of six attribute groups or a preliminary role value, with a minimum; the overall display switch moves under it. Display only.
- **Strength history:** a weekly record of strength and form per player; development tab with a step curve, phases and an outlook to age 27; a season account by cause; a trend column in the squad list; strength at every season end; a season review in the inbox.
- **Overall rating shown** (Settings › Display): FL27 (default) or the CalcioM formula (best role for the position on the FL27 scale, plus weak foot). Display only.

## Little tested
- Playing styles chosen on the line-up card reaching FL27, and the captain/vice armband in a real FL27 match.
- **Windows** is still not tested on a real PC.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.3.0 may not load in 1.2.x. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
