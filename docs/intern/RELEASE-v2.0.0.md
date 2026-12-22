# CalcioM 2.0.0 – Calcio Management

**The stable version after the 1.9 beta:** a completely new look, all of CalcioM playable with a controller, exact FL27 overalls and a long list of community wishes. Thank you to everyone who tested 1.9 and reported bugs! Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Highlights
- **New look:** every page is redrawn. A narrow menu on the left, title and tabs in one line, flat rows with player faces, club stages in your shirt colours, numbered shirts on the pitch and a full-page goal. Kits are drawn with stripes, hoops, halves and sashes from your own game folder, and a "Who is on top" chart shows which side creates the chances. Your careers and all features stay as they are.
- **Play with a controller:** every button and list can be reached from the sofa. Stick or D-pad moves the frame, A chooses, B goes back, Y shows details, X is the right click, LB/RB and LT/RT switch tabs, the right stick scrolls, the menu button continues. Press the left stick for a free pointer. Text fields open a keyboard on the screen, a bar at the foot explains the buttons, and the manual has a page about it. The controller rests while a match runs in FL27 or CalcioM is in the background.
- **Overalls as in FL27:** with "FL27" chosen as the overall, CalcioM now calculates it exactly as the game does. Before, it was an estimate and could be several points off (thanks: Lurchi).

## New career and challenges
- **Choose countries** by name, with tabs for the best ones and each continent, and a search (idea: Kai). The nationality is a searchable list too, and held arrows run on.
- **Two new challenges:** Treble Hunter and The Great Escape (ideas: ewankirky).
- **Live start:** about 4 instead of 8½ minutes the first time, about 15 seconds again on the same day. Ages of new players and free agents are matched better.
- **Free photos for new real players** from Wikimedia Commons, with author and licence, when there is one of exactly this player.

## Transfers and clubs
- **Transfers between AI clubs:** Normal, Starters protected or Off, saved per career (idea: luismás).
- **Type the amount** of fee and wage next to the slider, in your currency, per week or year.
- **Filter by interest** on the transfer market (scouted players only).
- **Training centre and youth rating for every club,** shown with stars. Young players develop faster at a club with a good centre.

## Settings and languages
- **Features in bundles:** 32 switches instead of 66, with four presets (Minimal, Classic, Realistic, Immersive), Undo and a search.
- **Positions in your language** for French, Spanish, Italian, Greek and Portuguese.
- **Attribute radar** in the CalcioM or the classic layout.
- **Bench and reserves** show today's value, form included.

## Fixes
- Smaller clubs no longer sign starters from clearly bigger ones (thanks: luismás).
- Promoted and relegated clubs stand in their new league in FL27's database (thanks: edwinsyah).
- Day or Night picked by hand also holds in stadiums with their own time of day (thanks: Hasmie).
- The assistant puts players where they can play, and leaves out injured, banned and unregistered ones.
- Leagues with a split (Scotland, Switzerland, Northern Ireland, South Korea) play the right number of rounds; FA Cup and Scottish cup rounds stay on their real weekends.
- A challenge no longer starts with a tired and injured squad.
- No more crash when a cup tie against an amateur club is opened (thanks: Kai).
- The club choice of a new career follows the league, country or search you picked last.
- The complete list is in the [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Important
- **Keep a copy of your careers:** a career saved in 2.0.0 may not load in 1.9.0.
- **Restart FL27 once** after updating, so it reads the new league entries.
- **Linux:** run the `setcap` command again after unpacking (see below), otherwise CalcioM reads nothing from FL27 during a match.
- **Steam Controller, or no reaction to your controller:** add CalcioM to Steam as a non-Steam game, start it from there and pick the "Gamepad" template.

## Little tested
- The controller was tried on Linux with a Steam Controller. Other controllers, and controllers on Windows, are not tested on real hardware by us yet.
- The free player photos have not been seen inside FL27 yet.
- The league scoreboards and TV graphics of promoted and relegated clubs in FL27 are not confirmed in a match yet.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
