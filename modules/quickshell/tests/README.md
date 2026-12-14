# The Shell's Cases

What the shell's checks in [`checks/`][1] run: QML cases that hold one of
its JavaScript files to what it says in Qt's own engine, the scripts and
pytest cases that drive the whole shell on a nested niri, and the
stand-ins in `stand-ins/` that answer for the daemons it reads.

Many entries because each case is named for the behaviour it proves, and
each check reads its case by that name, so a failing check leads straight
to the file. Every shell case that runs off a VM is here; what it shares
with other checks, such as the nested niri it runs on, is in the top-level
`tests/lib/`, and the stand-ins it borrows from other checks are in the
repository's `tests/stand-ins/` and `tests/desktop/stand-ins/`.

- `answers/`: each place's cases for the launcher's answers, which
  `answers.qml` runs in turn, as its README says.
- `compiled-once/`: a shell of three files, started three times by
  `compiled-once.sh` to show Qt compiles each once and keeps it.
- `screen-picture/`: a shell showing the wallpaper's picture as its
  screen goes and comes back, as its README says.

## Promises That Want a Measure

No case here judges how long something took, by the test's clock or by
the shell's own stamps: a builder's load stretches any bound, so such a
case fails a right shell and proves nothing (Joel, 2026-11-29). A case
proves what happened and in what order, through IPC or an event it waits
for, and waits on time only as a guard against a hang.

These promises are about speed, so they left the gate. Each wants a
measure on a quiet machine, such as the GPU rig, and none is built yet.
Each names the reading that would hold it:

- A key pressed into an idle collection waits no longer than the
  collection's longest slice, from its collected-idle lines' `longest`
  and each key's wait once heard.
- The margin cat steps in every frame it walks, about 50 a second, and
  draws a typical frame in 4 ms or less, from walk.json's `stepped`
  count and its `typical` frame.
- The cat's glance holds about 375 ms, from 0.2 to 0.9 s between its pose
  and its sitting again.
- The cat's stretch as the screen unlocks is about a second in all, its
  way in and out with it, from 0.6 to 2 s between its stretching and its
  sitting again.
- A pause's play ends within 2.5 s of beginning.
- A key ends the cat's stroll, or its visit, within 1 s of the press.
- A wake that waits on a frame from a stopped niri stops waiting within
  300 ms, from the slice's length while niri is held.
- Each of the launcher's wake slices ends within its 8 ms budget, half a
  frame, so a slice and its frame's drawing fit in one, from the woke
  line's `longestSlice`; on niri, the wake case charges each source the
  whole budget, so it sees slices end on their count, never their time.
- The daemon presses a paste within 20 ms of the keys being let go, from
  the stand-in's times of the release and the press.

[1]: ../checks/
