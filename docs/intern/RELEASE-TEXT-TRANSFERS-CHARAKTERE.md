# Release text: transfers and characters (draft, 29.12.)

Numbers from the test world: 800 clubs, three seasons, two runs, against main aa7fd878. The part on characters only goes out if its tests are green.

## #dev-log (post as it is)

**Transfers that make sense, and players with a character**

**Clubs have a profile.** Some buy stars, some train their own, some buy to sell on, some look for experience. Every club gets its profile once and keeps it.

**No more stars at tiny clubs.** Every permanent move between AI clubs now passes one check. A player who is clearly too good only goes down with a reason: his age, no playing time, relegation, or a club that needs the money. In our test runs, moves of good players under 30 to a clearly weaker club fell by more than half (134 to 52).

**Contracts no longer run out by chance.** Clubs decide by a player's place in the squad, his age and their profile. After three seasons, about 40 good players were without a club instead of about 180.

**Free agents get picked up.** Clubs with a gap now look at players without a club every week, also while the transfer window is open. As they fill gaps that way, they buy a little less: about one in seven transfers between clubs fewer.

**Characters are whole people.** Until now every trait was rolled on its own. Now about six in ten players have a recognisable type, such as leader, model professional, hothead or loner, and their traits fit together. Difficult ones stay rare.

You see the full picture for your own players. Of others you get one word, and only once your scouts know them well enough.

**Running careers** come along: they are converted once when you load them, with a copy of the save in the backups folder. Both parts have a switch in the options.

## CHANGELOG.md (into "Next release" when main is merged)

- **Clubs have a transfer profile** (stars, own youth, buying to sell, experience and more), fixed for the career. Option "Club profiles".
- AI clubs no longer sign players who are clearly too good for them without a reason: age, no playing time, relegation or money trouble.
- Whether a contract runs out depends on the player's place in the squad, his age and the club's profile, no longer on chance alone.
- Clubs look for players without a club every week, also while the transfer window is open.
- **Players have a character type** whose traits fit together. Running careers are converted once, with a copy of the save in the backups folder. Option "Whole characters".
- The profile shows another club's player's character as one word, once your scouts know him well enough, no longer the exact values.
