# Live substitutions into a running FL27 match (state 15.12.2026)

## What is known
- 21.11.: two subs written from outside were made by FL27 (Zirkzee for Šeško, Kim for Kane), both with slot 10 going off.
  Other attempts the same evening were dropped, so the Coaching Zone went back to suggestions only (its v0.2.0; the write
  code is in its history, commits 72c8110 and ff9f5fd).
- The queue (6 entries of in-slot, out-slot, status; 1 = requested, 0x101 = done) and its head `?? ff 00 NN` (NN = limit)
  are read reliably. The first head byte is 0xff for a side a person controls and a slot number for a computer side. Whether
  it names the player the engine takes off next or is a switch is open: both successes had 10 there.
- The pause menu builds the queue anew from its own list when it opens and drops foreign entries. Without the menu the
  engine clears them at a stoppage unless the head byte is set.

## New (15.12., static reading of FL_2027.exe 1.00)
- The line-ups live in one object G whose pointer is at **0x1436f38a0** (the game's getter at 0x1408e1af0 is just
  `mov rax, [0x1436f38a0]; ret`, called from ~80 places). Home list at G + 0x14, away G + 0x14 + 0x248 (`imul …, 0x248;
  add …, 0x14` at 0x140911d77). Per side a block of 0x340 (`imul …, 0x340`), whose head is the queue head at L + 0x2b0
  (+0x340 for away), and a sub-object at G + 0x4a8 + side·0x340 used by the line-up screens. CalcioM tries the pointer
  first and searches only when it doesn't check out. Not yet confirmed in a running match.

## What CalcioM does now (feature `live_wechsel`, off by default, Linux only)
`fl27::wechsel`: the checks of the Coaching Zone (FL27's own list has the man going off in the eleven and the one coming
on on the bench, nothing doubled, limit), then the entry and the head byte = slot going off. The helper `calciom-speicher`
may do exactly this write and nothing else. The answer shows as a toast; the live view shows the sub once FL27 makes it.

## Test evening (Chelsea career PESMChelseaFC01, never Sunderland, ~15 minutes)
1. After the build: `sudo setcap cap_sys_ptrace+ep target/release/calciom-speicher`. Settings › Features › "Subs into FL27 (test)" on.
2. Start a match from CalcioM; after minute 30 a yellow card or a poor grade brings sub ideas.
3. Press "In FL27" on an idea whose player going off is **not** the striker in place 10. Play on to the next stoppage.
   Note: did FL27 make the sub? Same player off and on as asked?
4. Once with the striker (place 10), once for a player in the back four, once right before half-time.
5. If one is dropped: `target/release/calciom --fl27-dump /tmp/lw-N.json` straight after pressing and after the stoppage.
What it settles: the meaning of the head byte (slot or formation place), and whether the pointer finds the list every time.

## If the queue stays unreliable
Next way: call the game's own function that the pause menu uses to commit a sub, from a sider Lua module (as the direct
start already calls 0x1414c07b0). Finding it needs a watchpoint on the queue status during a menu sub (gdb under Wine,
with the game running), so it needs a test evening too.

## Also on the test evening: fluid formation (Discord 15.12.)
A player set 4-3-3 with and 4-4-2 against the ball; in FL27 the team stayed in 4-3-3. CalcioM writes three sets into
TacticsFormation.bin (0 kick-off, 1 with, 2 against the ball, game.rs at `formation_schreiben_saetze`); which set FL27 uses
for what was never confirmed, and the LivePatch team object holds only two formations (FM1 +784, FM2 +944). Check in FL27's
game plan (pause menu) which shape shows for attack and defence, with FL27 started fresh and with LivePatch.
