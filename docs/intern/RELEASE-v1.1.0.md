# CalcioM 1.1.0 – Calcio Management

Sponsor deals with real conditions, a sandbox to play any match of the world in FL27, former players who stay in the world, coach photos, fairer match grades, and fixes for Steam Deck, Windows and Mac. Thanks to everyone who reported bugs and sent ideas. Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## What's new
- **Lighter on Mac (CrossOver) and Windows:** no more helper process every two seconds to see whether FL27 runs, a gentler memory search under Wine, and fewer frames while FL27 runs and you do nothing. New switch "Read the match live" (Settings › Features › Matches): off, nothing is read during the match and the result is fetched once afterwards.
- **Match grades** closer to real rating sites: they start from 6.55 instead of 6.3, defensive work (tackles, interceptions, clearances, blocks, headers) and pass accuracy count more, a goal a little less. Thresholds that compare grades moved along, so form, awards and talks come as often as before. Fix: a friendly or tour match on the same day as a newly drawn cup match is played by the reserves.
- **Career end:** retired players stay in the world with their last club and what they do now (coach after a licence season, assistant, youth coach, scout, pundit, ambassador). They show in the search, in their profile and in a new transfer market tab, apply for staff jobs, and in the first two seasons a comeback can be bought for a big signing-on fee.
- **Lighter on Mac (CrossOver) and Windows:** CalcioM checks whether FL27 runs without starting a helper program every 2 seconds, and the check runs in the background. While FL27 runs and you don't touch CalcioM, it draws about 11 frames a second. Under Wine/CrossOver (noted in calciom.log) the memory search reads in small pieces with pauses and runs at most every 90 s. New switch **Read the match live** (Settings › Features › Matches, on by default): off, nothing is read during the match and "Get result from FL27" fetches the result once after the final whistle (subs and minutes then come from the 15-minute sections). Not yet tested on a real Mac.
- Fix: the rankings page of a cup with amateur clubs (FA Cup, Carabao Cup …) crashed.
- **Sandbox mode** (off by default, Settings › Features › Matches): play any open match of the world in FL27 from the fixtures page; the result is booked like a simulated match of other clubs and your career is not touched.
- **Coach photos** of AI coaches on the club page, on news cards and in the inbox, read at run time from your own game install; without a photo nothing changes.
- **Sponsor deals with conditions:** each contract has its own target (league place, cup quarter-final, Europe, staying up, title) and a bonus from 15 % to 100 % of the yearly sum, checked at season end; you choose where the bonus goes. Main sponsor plus two secondary sponsors, a sponsor database by country, level and budget, and Kit Studio puts your sponsors on the shirt. Real brands come with the mod-store pack echte-sponsoren.
- **Steam Deck:** in Gaming Mode CalcioM fills the screen, so Settings at the foot of the side menu can be clicked again (CALCIOM_VOLLBILD=1/0 forces full screen on or off). **F10** opens Settings from anywhere.
- **Windows:** careers live in %APPDATA%\calciom\karrieren; the old folder inside the CalcioM folder moves over at the first start (on another drive it stays and CalcioM remembers it). Not tested on a real Windows PC.
- **Text size** in Settings › Display (100 / 115 / 130 %): only the letters grow, the layout stays.
- CalcioM keeps the last 5 FL27 session logs (sider.log, ReShade.log) so crashes can be traced; the diagnostics pack includes them.

## Little tested
- Sandbox matches and comebacks in a real FL27 session, the Windows careers move (no real Windows PC yet), Steam Deck Gaming Mode, Mac/CrossOver.
- Italian, Spanish and French sponsor texts come from a translation pass.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on; keep a copy, as a career saved in 1.1.0 may not load in 1.0.x. **Windows:** careers now live in `%APPDATA%\calciom\karrieren` and move there by themselves at the first start. Real names and real sponsors: Settings › Packs. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking. Each package has a `.sha256` file next to it.
