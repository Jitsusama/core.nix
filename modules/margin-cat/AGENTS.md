# The Margin Cat

A pixel-art cat, 32 pixels square in shades of the theme's voice
(`modules/theme/animals.nix`), that lives in the margin above Joel's windows on niri: it
sits over the column the keys are in, walks, climbs and leaps to the next
one when they move, and plays a little while he rests. `MarginCat.qml` is
its surface, one per screen, `MarginCatScreen.qml` follows niri's
layout for it, and `MarginCatLedge.qml` draws what lies beside it: a
letter for each thing that's for Joel, and the puppy that brings them in
its mailbag, sits by them, and holds one up while somebody waits on his
answer to it, as the margin says them
(`modules/quickshell/MarginSays.qml`). The scripts work out everything it
does, so the Qt cases in `tests/` reach all of it in Qt's own engine, in
seconds:

| Script               | Works out                                                |
| -------------------- | -------------------------------------------------------- |
| `MarginCat.js`       | how lively it is, its plays, niri's spring, its drawings |
| `MarginCatPaths.js`  | its way to a seat: a walk, or a move between workspaces  |
| `MarginCatLedges.js` | where it can stand or hang on the columns, and its paces |
| `MarginCatRoutes.js` | the stops a way goes by: tops, sides, gaps and the floor |
| `MarginCatStacked.js` | a move down a workspace walked as one screen             |
| `MarginCatCarried.js` | riding its window as niri moves it, or walking on        |
| `MarginCatWays.js`   | a way's legs as beats in time, and where it is at a time |
| `MarginCatPosed.js`  | a moment of a way as drawn: its stride, its leap's pose  |
| `MarginCatRuns.js`   | a run: a gallop's leg, and which ways after the keys run |
| `MarginCatFalls.js`  | what it does as the window under it moves or goes        |
| `MarginCatFloats.js` | floating windows' tops as stops                          |
| `MarginCatPlays.js`  | a play's beats, as a route on its ways                   |
| `MarginCatChases.js` | the plays that cover ground: hops, a dash and the butterfly |
| `MarginCatPuppy.js`  | the puppy's visit: its track, and the cat's answer       |
| `MarginCatLetters.js` | where the pile, the bag and the puppy lie, and the corner |
| `MarginCatMail.js`   | the puppy's gestures with a letter, a drawing at a time  |
| `MarginCatPosts.js`  | its round: what it does next for what the margin says    |
| `MarginCatRounds.js` | its ways with the bag on: in, out, and along her top     |
| `MarginCatTrots.js`  | its trot beside the pile, and its way in and out         |
| `MarginCatShown.js`  | how its walks reached the screen, the beats they passed  |
| `MarginCatTiles.js`  | niri's layout read as tiles                              |

How it looks and moves is the design's ([docs/design.md][design]); what it
must keep, whatever a ruling says, is Joel's.

What a letter or the puppy means is the margin's to say, not the cat's: the
cat draws how many the margin counts, with the puppy that brought them sat
by them, and has it hold one up while the margin says somebody waits: for
an ask that is waiting on him, until he answers or sends it off. Nothing here names a
sound, a count's rule or what an ask does without him, and nothing is
drawn that settles two asks from one window; those are another's to rule.

It hopped across the row of marks the margin drew at the top centre, one
at a time, perched on each. That row is gone (Joel, 2026-12-14: "I am not
a fan of the icons on the top of my screen", "i don't like squinting to
make thiyngs out"), so `MarginMarks.drawn`, `Paths.marks`, the hops and
perches across them, the routes that priced them and their cases went with
it. What's true now stands as made things in the gap's top right corner,
and its room ends before them instead (`MarginSays.corner`,
`MarginCatLetters.js`'s `corner`): where it sits, wanders and plays. A
walk in from the screen's right edge still passes under them on its way to
its seat, drawn beneath them.

The theme's checks read its walk too: `modules/theme/walk-read.nix` reads
the frozen `WALKS` and `STRIDING` in `MarginCatWays.js`, and the cat's
pose check holds her strides to it. A change to `WALKS`'s strides fails it
until hers are drawn for it, and a gait added to `STRIDING` by a list
other than `WALKS` fails it until `walk-read.nix` reads it. The puppy's
check reads its trot the same way, from the one line of `TROTS` in
`MarginCatPuppy.js`, which stays as it's written. The reader
takes the walk from those two declarations alone, and fails the file if
either is declared twice or `WALKS` is named anywhere else; a gait the
code strides by outside `STRIDING` passes unseen, as do the forms its
opening comment says it doesn't see.

## Joel's Words

Each design Joel has stated for the cat, in his words and dated, and the
cases that hold it, in Qt's engine or on niri. A ruling on the cat's design
is read against this list first, so none quietly replaces what he asked for;
one that crosses his words fails a case before anyone builds it. The check
`the-cat-keeps-joels-words` reads this section: every design says when he
said it, every case it names is in that file outside a comment, of `tests/`
or, for its two files of cases on niri, of `modules/quickshell/tests/`,
and a design with no case yet is listed as owed, with the date it was owed
from, so the list says what's still to do. A new design he states goes
here, owed, the moment it's taken up.

### Smooth, With Character

Joel, 2026-11-12 16:35: "the cat is not animated, it just jerkily moves, it
is not enjoyable with this change. we need proper smooth animations with
character to them"

- Held by `margin-cat.qml`: "it turns its head the way it's going first, standing where it sat"
- Held by `margin-cat.qml`: "it draws back a cell, crouched, before it sets off"
- Held by `margin-cat.qml`: "in its four strides, in turn"
- Held by `margin-cat.qml`: "each stride a stretch of ground, never a frame's time"

### Mild While He Works, More as He Rests

Joel, 2026-11-12: "mild movements when i'm active, increeeasing as I'm less
engaged"

- Held by `margin-cat-scenes.qml`: "while he types it's mild"
- Held by `margin-cat-scenes.qml`: "ten seconds with no keys, a little more"
- Held by `margin-cat-scenes.qml`: "a minute with none, livelier"

### Play Random, Gentle and Playful

Joel, 2026-11-12 21:22: "I would like for it to play a bit more and not wait
too long. it's play should be a bit random, gentle, but playful."

- Held by `margin-cat-scenes.qml`: "a pause rests 3 to 8 s"
- Held by `margin-cat-scenes.qml`: "a minute with no keys rests 2 to 5 s"
- Held by `margin-cat-scenes.qml`: "never the same play twice running"
- Held by `margin-cat-scenes.qml`: "each play short, under two and a half seconds"

### Walk Between Workspaces as One Screen

Joel, 2026-11-12 21:15: "it would be nice if when changing workspaces up or
down it walked up or down to the new location"

Joel, 2026-11-14 17:30: "when going up or down it should appear on the
screen from the position that would make sense for how it would have to
path if they were all on one screen. so the top of the left would have to
walk to the right, climb down the right side, drop down and grab with its
claws on the top of the window below, climb up, and then walk over."

Joel, 2026-11-15 21:20: "when transitioning screens it should be able to
poke its head up and then come in." And at 23:34: "the whole kitty should
not have to be rendered when you are seeing it come on to your screen."
It comes in head first, three rows over the screen's edge, its paws
moving; it peers and looks about, then comes on. Only the screen's edge
cuts it.

- Held by `margin-cat.qml`: "down a workspace to a window under another, never gliding"
- Held by `margin-cat-one-screen.qml`: "the drop ends in a grab at a top's corner in its reach"
- Held by `margin-cat-one-screen.qml`: "with no corner in its reach, the drop lands on the top
  under it, never the floor"
- Held by `margin-cat-one-screen.qml`: "it comes in at the top over the gap, head first"
- Held by `margin-cat-one-screen.qml`: "it comes in at the bottom beside a side, head first"
- Held by `margin-cat-one-screen.qml`: "no more of it than its head over the edge till it has
  looked"
- Held by `margin-cat-one-screen.qml`: "its head over the edge, it looks about for 400 ms"
- Held by `margin-cat-one-screen.qml`: "its head comes over the edge with its paws moving"
- Held by `margin-cat-one-screen.qml`: "then it comes on with a drop or a leap up"
- Held by `margin-cat-one-screen.qml`: "the leap up ends hanging on a side's foot, never its
  underside"
- Held by `margin-cat-one-screen.qml`: "up from a top under the crack above, it leaps from there
  straight up it"
- Held by `margin-cat-one-screen.qml`: "up with no side over any top, it comes in at the nearest
  side's foot, unmoved"
- Held by `margin-cat-one-screen.qml`: "told late, never ahead of niri's slide into its window"

### Walk the Strip to a Column Off the Edge

Joel, 2026-11-14 17:24: "is the kitty supposed to be climbing down the sides
of windows yet? ... workspace changes, or focusing to a window off the left or
right edge"

niri lays a workspace's columns on one strip and scrolls it. While the keys
rest on the new column it stays on the window it sat on, carried off the
screen with it on niri's spring if that's where niri scrolls it, and back
with it the same way if the keys come back first. niri says the keys back
and the scroll back in two words, so on the first alone it waits where it
was carried, its window cut by the screen's edge and not moved since, for
the second, and takes its seat as it did before once the keys have rested
there with niri moving nothing. Then it comes back in at
that edge head first, as between workspaces, and walks the strip to its
seat, leaping the gap at the edge only where its window is all past it.
Caught mid-walk by the scroll standing on its window's top, it stops where
it's drawn and rides the same way, then walks on to its seat as the keys come
back; caught mid-leap or anywhere else, or carried by a drag or a column
moved beside it rather than a scroll, it walks on to that window where it
moved. Back on its column grown or shrunk across, it walks to its seat; back
on it as niri slides it aside for a column opening, closing or resizing
beside it, it rides there on niri's spring, as with a scroll. A
ride isn't a rest: no play sets off and no pet starts till it ends. A scroll
runs for niri's spring from when niri says it began, so a scroll's word left
on a window long after reads as ended. A column's move begun inside a
scroll's spring is ridden from its own begin, the later, since niri says
only each tile's latest motion and draws its window by that one; ridden from
the scroll's, the cat was drawn ahead of its window. niri can say its window
scrolled wholly off the screen before it says the keys left that window; the move is
taken then, as it would be after, since it's never heard again: sitting, it
rides off with that window, a walk to it is caught and a puppy's visit over
it cut. While the keys give it no seat, so on another screen or in the
overview too, only a scroll's move is taken, across, on the screen or off
it, and never a window gone fullscreen, resized or elsewhere. Moved
to another workspace while it's off the edge, it holds out of sight through
niri's slide, then comes in at that edge head first over the new workspace's
windows; with its workspace emptied, it comes in at that edge along the floor.

- Held by `margin-cat-one-screen.qml`: "its window scrolled, it's carried as far"
- Held by `margin-cat-one-screen.qml`: "its window moved with no seat for the keys"
- Held by `margin-cat-one-screen.qml`: "A said off the screen first"
- Held by `margin-cat-one-screen.qml`: "a walk to A is caught"
- Held by `margin-cat-one-screen.qml`: "a visit over A is cut"
- Held by `margin-cat-one-screen.qml`: "where a scroll carried it, its window not moved
  since, it waits"
- Held by `margin-cat-one-screen.qml`: "carried here, only with its window cut by an edge
  of the screen"
- Owed since 2026-12-07: a case of the view's part of that wait: that carried() keeps the
  carry after its ride, that follow() hands backOn the keys' window's tile and the cat's
  place, and that seatsSoon seats it once the keys rest. On niri,
  `test_keys_back_on_its_column_ride_it_back_with_its_window` reaches the wait only when
  niri's two words come apart, and the Qt cases hold only the choice.
- Held by `margin-cat-tiles.qml`: "a column's move asked of long after keeps its begin and reads
  as ended"
- Held by `margin-cat-tiles.qml`: "a column's move begun inside a scroll, the move's"
- Owed since 2026-11-27: a case of the view's hearing as each layout comes, that
  onRevisionChanged and onSettledChanged call scrolling() and columnsHeard(); the case
  above holds only that Tiles.hears keeps a word's first begin, and passes with both calls
  gone, since only the view, which needs Quickshell and niri, can drive those handlers.
- Owed since 2026-11-27: a case on niri that the cat rides back to its seat as a column
  opening beside its window slides it aside; the Qt cases hold only which word is heard.
- Held by `margin-cat-one-screen.qml`: "drawn where it was as niri sets off, nearer as it
  slides, there as it stops"
- Held by `margin-cat-one-screen.qml`: "it comes in at the edge on the top there, head first"
- Held by `margin-cat-one-screen.qml`: "then it leaps the gap at the edge onto the window inside
  it"
- Held by `margin-cat-one-screen.qml`: "on a window partly on the screen, it walks to its gap, then
  leaps only the gap"
- Held by `margin-cat-one-screen.qml`: "then it comes on facing in, never thinking again or going
  back out"
- Held by `margin-cat-one-screen.qml`: "and walks the tops to its seat"
- Held by `margin-cat-one-screen.qml`: "it holds out of sight as niri slides"
- Held by `margin-cat-one-screen.qml`: "it comes in at that edge, head first"
- Held by `margin-cat-one-screen.qml`: "a floating window dragged, it sits there at once"
- Held by `margin-cat-one-screen.qml`: "walking along its top"
- Held by `margin-cat-one-screen.qml`: "in the air of a leap onto it"
- Held by `margin-cat-tiles.qml`: "a scroll's word left on a window as another's layout comes
  keeps its begin"
- Held by `margin-cat-tiles.qml`: "a layout sent again mid-scroll keeps the scroll's begin"
- Held by `margin-cat-tiles.qml`: "a new scroll beside an old one's word left on another window
  is dated by the new"
- Held by `margin-cat-one-screen.qml`: "standing on its top as niri scrolls"
- Held by `margin-cat-one-screen.qml`: "standing on its top as a drag carries it"
- Held by `margin-cat-one-screen.qml`: "held short of this seat by a scroll, it walks on to
  it"
- Held by `margin-cat-one-screen.qml`: "its column grown across, it walks there"
- Held by `margin-cat-one-screen.qml`: "off the right under it"
- Held by `margin-cat-one-screen.qml`: "a pixel on the left, it comes straight down"
- Owed since 2026-11-25: on nested niri, a walk caught by a scroll off the edge rides its
  window, and a floor came to from off the edge.
- Owed since 2026-11-26: a Qt case that no play, wander or pet starts during a ride; the
  view's `still`, `play()` and `strollsNot()` each check `carry`, which nothing pins. A key's
  walk back home (`stroll("")`) and a stroll's walk back over its column are let through
  mid-ride, from where the cat is drawn as niri's spring slides; no case holds that either.
- Owed since 2026-11-27: a case of the view's own wiring, that follow() gives backOn
  `held` only for the seat a scroll held it short of, and `heldShortOn` is cleared once it
  plays; the choices are pinned in MarginCatCarried.js, not what the view passes them.
- Owed since 2026-11-27: a case of the view's own wiring, that follow() takes a move said
  while the keys give no seat through takeMoved, as it does once they do; on nested niri
  the order can't be chosen, so `the-margin-cat-follows-the-keys-on-niri` reaches it only
  when the race goes that way, and the choice is pinned in MarginCatCarried.js alone.
- Owed since 2026-11-27: a case that a column moved before its tile record keeps a
  scroll's date; a layout object made afresh from the stale tile reads as a scroll begun.
- Owed since 2026-11-25: a word cached before the tiles watch goes live is dated as begun
  its `ago` before the shell heard it, not before niri sent it, so an old scroll may read as
  just begun and start a ride for one spring; unmeasured. niri's own stream, connecting as a
  stand-in and taken again after, dates its old words the same way.

### Climb, Path and Leap About the Windows

Joel, 2026-11-13: "it should stay on top of the previous workspaces window
... climb up ... pathfinding through the spaces between windows"; "when
crossing across gaps between windows, the kitty should jump"

Joel, 2026-11-13, by WCJQSG: "i might be on a window in the second row and
it needs to travel to it. or I am in a column on the left and change
workspaces where the last focused window is on the right"

Joel, 2026-11-13, by WCJQSG: "the cat should always be moving from where it
is to where my focus shifts, in a believable and adorable way. the windows
are the walls and roofs it is climbing or jumping off of"

A gap's leap is an arc that reads at 60 Hz, and the arc is what moves (VKCF3Z, 2026-11-15,
5f8bf9e9 and 69bb37d0). It held each pose for a third of the way and was over in 160 ms;
since Joel's words of 2026-12-15 (What He Saw on the Page of Her Every Move) it is a thrown
thing's arc, as long in the air as its height takes. And a gap she walks up to she bounds
in her stride: she stopped to crouch before each and to land after it, twice a gap, which
over a way of several windows was most of what read as choppy.

- Held by `margin-cat.qml`: "across a gap she walks up to she leaps in her stride, and
  walks on from it"
- Held by `margin-cat.qml`: "from a stand at its edge it crouches, leaps and lands"
- Held by `margin-cat.qml`: "in the air as long as falling the 8 it rises takes, twice over:
  400 ms"
- Held by `margin-cat.qml`: "rising as it stretches, within a cell of its top tucked, falling
  as it reaches"
- Held by `margin-cat.qml`: "on a ledge under a row, no higher than the row's bottom"
- Held by `margin-cat.qml`: "to a window under another it goes down a side and leaps the gap to it"
- Held by `margin-cat.qml`: "windows come, it climbs to its seat by an edge, never up a face"
- Held by `margin-cat-journeys.qml`: "each ends on its seat, every frame of it a cat's"

### Insanely High Quality

Joel, 2026-11-13 17:15: "insanely high quality pixel art and the animations
are held to an insanely high quality"

- Held by `margin-cat-rides.qml`: "each frame of its own a whole number of cells from where its
  beat starts or ends"
- Held by `margin-cat.qml`: "each seen two frames at 60 Hz"
- Held by `margin-cat.qml`: "up and down again in an arc, never a glide"
- Held by `margin-cat.qml`: "never a jump between two frames"

### Climb at Walking Pace

Joel, 2026-11-13 17:22: "Going up the side of a window should be at the same
speed roughly as walking on top, it seems accelerated in the video"

- Held by `margin-cat-journeys.qml`: "it climbs a side at about its walking pace, within a fifth"

### Believable Routes

Joel, 2026-11-13 17:22: "it would not be able to drop down near the center
of a window below. we need it to be very believable"

- Held by `margin-cat-journeys.qml`: "falls from"
- Held by `margin-cat.qml`: "and in no face from there to its seat, never a fall"

### Resized Windows

Joel, 2026-11-13, by WCJQSG: "the kitten also needs to handle resizing
windows"

- Held by `margin-cat-rides.qml`: "told of the resize late, it rides as far into niri's spring
  as the edge has gone"
- Held by `margin-cat-rides.qml`: "its column narrowed out from under it, it falls"

### Closed Rows

Joel, 2026-11-14 17:24: "when a row in a column is deleted, it seems to hang
out in the middle then walk across, that is not believable"

- Held by `margin-cat-rides.qml`: "a row closed under it, it falls at once onto the floor, never
  shoved or thinking"
- Held by `margin-cat-rides.qml`: "and from the floor to its seat by an edge, in no face, never
  gliding"
- Held by `margin-cat-rides.qml`: "the window over it grown down too, it falls never above that
  window's edge"
- Held by `margin-cat-rides.qml`: "told by niri when the window began to grow, it goes as far into
  it as niri says"
- Held by `margin-cat-rides.qml`: "heard to close once the row below moved into its place, it
  falls all the same"

### Floating Windows

Joel, 2026-11-13 18:59: "we need to have the cat support jumping down on to
a floating window, and then jumping to the top of a non floating one when it
closes or loses focus"

It's never over a floating window's face but where the screen's top draws it there, as deep
as its feet sit, and at its corner: with no room over one for its hop, standing over the
screen's top where she's held at its edge, it steps down off the
end within its own height, paws moving, crossing the corner for a body-length's walk, under
three tenths of a second on a long way, over it or off a seat, where she walks on from it
with no stop, or up to half a second on a short way, the smaller break than walking
one on the air (WCJQSG 1ee24751, 2026-11-18: "Stepping down a small ledge with its paws
moving is what a cat does"). With room for its hop, a drop of a cell or two steps from the
edge too, rather than walk a body-length on the air first (WCJQSG 3697e429); its feet a cell
over the top, it's never drawn over the face doing it. A deeper one, with room, hops clear
and falls. Its walk replanned partway down a step, it goes on clear of the end the near way,
in front of the tiled windows, before it settles, never behind the window it stepped off.
Sitting on the tiles under a floating window's corner, it stays under it as it sets off.

- Held by `margin-cat-floats.qml`: "onto a floating window it drops straight down from the top
  over it"
- Held by `margin-cat-floats.qml`: "off it, it crouches and leaps straight up onto the ledge
  in reach"
- Held by `margin-cat-floats.qml`: "its window closed, it leaps up at once, never thinking or
  walking first"
- Held by `margin-cat-floats.qml`: "on a floating window it's drawn over the tiled ones"
- Held by `margin-cat-floats.qml`: "dropping onto a floating window, it's drawn over the tiled
  ones"
- Held by `margin-cat-floats.qml`: "leaping off one, over them until it lands on the ledge"
- Held by `margin-cat-floats.qml`: "with no floating window on its way, never over them"
- Held by `margin-cat-floats.qml`: "never over its face, on or off it"
- Held by `margin-cat-floats.qml`: "crossing the corner of its face 3 deep, for a
  body-length's walk"
- Held by `margin-cat-floats.qml`: "cramped a step down, it steps off from its edge rather
  than walk clear first"
- Held by `margin-cat-floats.qml`: "cramped a step down on its way over one, it steps off
  from its edge too"
- Held by `margin-cat-floats.qml`: "a step down off one with room for its hop, it steps off
  from its edge"
- Held by `margin-cat-floats.qml`: "stepping down a step from its edge, it's never drawn over
  its face"
- Held by `margin-cat-floats.qml`: "replanned partway down its step, it's never behind the
  window it stepped off"
- Held by `margin-cat-floats.qml`: "and it goes on clear of the end it was stepping off, never
  back across"
- Held by `margin-cat-floats.qml`: "sitting on the tiles under a floating window's corner, it
  walks off under it"
- Held by `margin-cat-floats.qml`: "up to its own height down off one at the top, it steps
  off; a pixel more, drops"
- Held by `margin-cat-floats.qml`: "its own height down off it on a short way, it steps off
  as slowly as it ambles"
- Held by `margin-cat-floats.qml`: "at 1.5x it steps its own height down, never sunk; a pixel
  more, it drops"
- Held by `margin-cat-floats.qml`: "at 1.5x over it on its way, and off one a part-cell over
  the top, never sunk"
- Held by `margin-cat-floats.qml`: "off a seat its own height down, it steps; a pixel more,
  it walks clear and drops"
- Held by `margin-cat-floats.qml`: "at a cell of 2, its own height down off a seat it steps;
  a pixel more, it drops"
- Held by `margin-cat-floats.qml`: "at a cell of 2, an odd drop off a seat, it goes a cell
  along first, never sunk"
- Held by `margin-cat-floats.qml`: "one across the tops on its way, it walks over its top"
- Held by `margin-cat-floats.qml`: "a floating window a leap up on its way is a step"
- Held by `margin-cat-floats.qml`: "a floating window off its way changes nothing"
- Owed since 2026-11-16: on its way, straight up off a floating window onto a ledge over
  it, down onto one from a ledge over it, and from one floating window to another.
- Owed since 2026-11-13: its floating window's focus gone, it waits out the keys' rest, then
  leaps up off it; the wait is the screen's, which no Qt case reaches yet.

### Unobtrusive and Cute

Joel, 2026-11-11 22:55, by P9R1KI: "i think having something crawl around
my screen in a way that is unobtrusive and cute is fun. i think making sure
the way things look on screen is joyful but not distracting is fun."

- Held by `margin-cat-scenes.qml`: "while he types it's mild"
- Held by `margin-cat-scenes.qml`: "each play short, under two and a half seconds"

### Never Skid

Joel, 2026-11-14 17:19: "i never want the kitty to skid into place, i always
want to see its paws moving when it is walking or running."

- Held by `margin-cat.qml`: "it walks onto its seat, never past it"
- Held by `margin-cat.qml`: "at a trot, at most six cells a stride, three a drawing"
- Held by `margin-cat.qml`: "a walk starts a pair on from its stand, and stops at most a
  pair off it"
- Held by `margin-cat-floats.qml`: "set off mid-stride into a turn and a think, it steps to its
  stand a pair at a time"
- Held by `margin-cat-floats.qml`: "re-planned as it turns in a stride before it's seen, it
  holds it a stride more"
- Held by `margin-cat-floats.qml`: "re-planned once the stride it turns in is seen, it steps a
  pair on at once"
- Held by `margin-cat-floats.qml`: "set off again easing in, it eases in; at its pace, it keeps
  it"
- Held by `margin-cat-floats.qml`: "a step back reads as a skid, but onto its stand as it holds
  there"
- Held by `margin-cat-floats.qml`: "a stride drawn under 25 ms flashes, set off in nothing too,
  but the one before"
- Held by `margin-cat-floats.qml`: "it walks out of its stand and back onto it a pair of feet
  at a time"
- Held by `margin-cat-floats.qml`: "nor fails to go, or skids or flashes a stride, any way,
  set off or climbing"
- Held by `margin-cat.qml`: "set off from another stride, it's never both pairs off the one
  it stops into"
- Held by `margin-cat-floats.qml`: "set off again every frame, a stride steps once a stride's
  ground"
- Held by `margin-cat-floats.qml`: "set off mid-stride into a turn, it turns in the stride drawn"
- Held by `margin-cat-floats.qml`: "stepped into early to stop, a stride counts from where it was
  first drawn"
- Held by `margin-cat-journeys.qml`: "each ends on its seat, every frame of it a cat's"
- Held by `margin-cat-floats.qml`: "onto and off one 2 above the tops, it steps within its
  walk, never leaping"
- Held by `margin-cat-floats.qml`: "at the screen's top, a float with no room for an arc is
  walked on, stepped off"
- Held by `margin-cat-floats.qml`: "never walking or falling above the screen's top, there or
  back"

### Paws Moving Up and Across Edges

Joel, 2026-11-14 22:40: "the kitten when crawling up or across window edges
still often does not look like its paws are moving."

- Held by `margin-cat-journeys.qml`: "each ends on its seat, every frame of it a cat's"

### Play With the Mouse

Joel, 2026-11-12 15:56: "i want to be able to also use my mouse to engage with my
animals."

- Held by `margin-cat-pets.qml`: "a pointer moved onto it as it sits strokes it"
- Held by `margin-cat-pets.qml`: "never one it came to under, still where it was"
- Held by `margin-cat-pets.qml`: "resting on it 300 ms, and leaning 600 ms after it goes"
- Held by `margin-cat-pets.qml`: "it leans toward the pointer's side"
- Held by `margin-cat-pets.qml`: "leaning either way, its body and tail are on sitting's pixels"
- Held by `margin-cat-pets.qml`: "and only its head a pixel down and toward the hand, eyes shut"
- Held by `margin-cat-pets.qml`: "a pointer crossing it swats about one time in three"
- Held by `margin-cat-pets.qml`: "never one that stopped on it, never twice within 20 s, never
  asleep"
- Held by `margin-cat-pets.qml`: "its paw is back down within 250 ms"
- Held by `margin-cat-pets.qml`: "toward its tail its right fore paw is up by that cheek, off
  the ground, joined to it"
- Held by `margin-cat-pets.qml`: "or its left reached out low from its chest, under its head,
  as much its own leg"
- Held by `margin-cat-games.qml`: "a click on the cat rolls its yarn in, noticed and eyed"
- Held by `margin-cat-games.qml`: "from just behind its column's edge, its thread held there"
- Held by `margin-cat-games.qml`: "a click on the yarn's near side rolls it four to eight cells
  away"
- Held by `margin-cat-games.qml`: "a cell short of its column's end, and with no room for a bat,
  it eyes it"
- Held by `margin-cat-games.qml`: "the cat's eyes follow it, it walks up to it and bats it on"
- Held by `margin-cat-games.qml`: "the cat never on the yarn"
- Held by `margin-cat-pets.qml`: "held by the scruff, it hangs under the pointer, wholly on the
  screen"
- Held by `margin-cat-pets.qml`: "its scruffed drawing hangs whole, as wide as it sits"
- Held by `margin-cat-pets.qml`: "over the windows held and falling, then by its landing, then
  its seat"
- Held by `margin-cat-games.qml`: "let go over a window, it falls onto its top, lands and flicks
  an ear"
- Held by `margin-cat-games.qml`: "falling the whole way, straight down and never up"
- Held by `margin-cat-games.qml`: "over a window's face, onto the next window's top, never up
  onto its own"
- Held by `margin-cat-games.qml`: "two pixels under a top, it scrambles up nothing and falls to
  the floor"
- Held by `margin-cat-games.qml`: "over a floating window, onto its top"
- Held by `margin-cat-games.qml`: "let go on a top, it only lands and flicks an ear"
- Held by `margin-cat-games.qml`: "a long fall moves every frame, as far each as the fastest
  fall goes"

### A Little Puppy Too

Joel, 2026-11-12 15:18: "I love the cat! So much! Can we have it move around
gently in between windows, bat balls of yarn and stuff? And maybe throw in a
little puppy too?"

The puppy visits only once he's left the keys, as the cat's other moves
come, and rests 20 to 40 minutes between visits so it stays a treat rather
than a second animal always about. The cat answers it where it sits. A key
ends a visit: the puppy fades where it is and the cat sits from where it's
got to, or, with the keys on another column, goes back over the window it
sat on until they rest there. Dozing off ends none by itself. A scroll that
carries the window it sat on away ends one too, dozing or not: the puppy
fades and the cat goes to its seat on that window, riding niri's scroll or
its column's slide aside, or there at once as a drag carries it, never left
on the air where the window was. Under the launcher's card the puppy goes at
once rather than fading.

Joel, 2026-12-15 19:39Z: "he just starees at me". Sat by her it faced out of the screen at
him all through her answer. It now sits turned three quarters her way (`puppySettling`),
and no drawing of its visit has it square on to him.

Joel, 2026-12-15 19:39Z: "i want more attention on the dog". By her each pose of it was one
drawing held and then swapped for the next: it stood, held one bow most of a second, was
sat a frame later and sat frozen a second more, then faced the other way mid-trot. Now it's
brought from each into the next, as he asked of everything on 14 Dec ("things don't ever
just pop into view, I want them to be brought in"): it goes down into the bow through two
drawings and wags in it, comes up through a stand to sit, looks up after her as she hops,
wags where it sits as she flicks an ear, then gets up, turns about in a drawing of its own
shown each way, and trots off. By her no drawing of it shows a third of a second, and none
under two frames.

- Held by `margin-cat-puppy.qml`: "from just behind its column's edge, drawn only within it,
  facing the cat"
- Held by `margin-cat-puppy.qml`: "it goes down into its bow as the cat eyes it and wags
  there, as long as she thinks"
- Held by `margin-cat-puppy.qml`: "the cat answers with a hop where it sits; it gets up, sits
  and looks up after her"
- Held by `margin-cat-puppy.qml`: "and flicks an ear after, the puppy wagging where it sits"
- Held by `margin-cat-puppy.qml`: "by the cat no drawing of it is held a third of a second,
  nor under two frames"
- Held by `margin-cat-puppy.qml`: "then it gets up, turns about and trots back behind the
  edge as the cat watches"
- Held by `margin-cat-puppy.qml`: "turning where it stood, moved not a cell until it trots"
- Held by `margin-cat-puppy.qml`: "the cat never leaves its seat"
- Held by `margin-cat-puppy.qml`: "all its visit it's side on or turned her way, never sat
  square on to Joel"
- Held by `margin-cat-one-screen.qml`: "its window scrolled away, it rides to its seat"
- Held by `margin-cat-one-screen.qml`: "cut mid-hop as a drag carries it, it sits on its seat
  at once"
- Held by `margin-cat-one-screen.qml`: "scrolled wholly off the right, it rides as far as
  niri carried it"
- Held by `margin-cat-plays-on-niri-test.py`:
  "test_a_column_moved_past_its_window_after_a_focus_ended_the_visit_is_ridden"
- Held by `margin-cat-puppy.qml`: "a new drawing each three cells it covers, its trot's eight in
  order"
- Held by `margin-cat-games.qml`: "and the puppy a few times, 20 minutes apart at the least,
  unevenly"
- Owed since 2026-11-12: the puppy answering his pointer as the cat does, for "engage with my
  animals" (Play With the Mouse)
- Owed since 2026-11-26: on nested niri, a focus moved mid-visit leaving the cat over the
  window it sat on till the keys rest, a doze mid-visit letting the puppy trot off, and the
  card coming up mid-visit taking the puppy at once; and a journal case that a cut visit is
  told as the puppy's, not the walk's.
- Owed since 2026-11-27: a case of the view's wiring, that follow() ends a visit as niri
  carries its window, and passes visitCut that window's seat; the choice is pinned in
  MarginCatCarried.js, not what the view gives it. Nor does a case say where the puppy fades
  as its window is carried off, or what a key cutting a hop before niri's scroll is heard
  does.

### Faster, Truer and More at Play

Joel, 2026-11-28 14:04: "every part of [the desktop] needs insane speed and
reactivity. it needs more whimsy, it needs to lead to more joy. the cat needs
more fidelity. better physics. it also needs to logically handle when i move
left/right across windows, when a view on a window shifts left and right it
stays pinned on the screen which makes no sense. it also seems to be sitting
still too much. i need more play."

On his machine the cat stayed where it was on the screen as niri scrolled
its window's view left or right, though Walk the Strip says it rides that
window. So it rides the window it's on as the view scrolls, off the edge and
back in head first, wherever the scroll catches it. Its leaps fly as thrown
things do under one gravity, its landings give, and its tail and ears follow
it as springs, settling without a wobble. It draws in more frames, turns and
expressions at the same pixel size, in the theme's roles alone. It rests
less and plays more, each play still short; while he types it stays mild but
not frozen; and it reacts within a frame to what happens around it.

- Owed since 2026-11-28: on nested niri, a view scrolled left and then right under the
  cat seated, walking and visited, each carrying it with its window and back in head
  first, never left pinned on the screen. The view scrolls with the keys kept on the
  cat's window, as centring its column or a swipe does, since a scroll a focus
  brings already passes there.
- Owed since 2026-11-28: Qt cases of a leap's path as a throw's, a landing that gives, and
  a tail and ears that lag and settle as springs.
- Owed since 2026-11-28: Qt cases of the new frames, turns and expressions, each drawn in
  the theme's roles.
- Held by `margin-cat-scenes.qml`: "typing rests 20 s at the least"
- Held by `margin-cat-chases.qml`: "else a quiet play where it sits: a lick, a wash, a scratch
  or a yawn"
- Held by `margin-cat-scenes.qml`: "and half a move, each of them"
- Owed since 2026-11-28: Qt cases of a reaction within a frame to a window opening beside
  it, a notice or a key held long.

### Finer, in Shades, With Room and More Life

Joel, 2026-12-14: "i want to have my kitty cat in higher fidelity pixel art,
and preferly in a few shades, i think i want slight more padding around
windows to give her more room. i want her to also be more active. generally
at list licking herself, scratching, hopping around, chasing string, dashing
around or what not. i want her generally on my focused window, and
definitely chasing after whichever window is active when switching, but also
not so confined and static."

Joel, 2026-12-14 00:19: "i am convinced that i will want larger margins and
in-between window padding to give my kitty some more room to be expressive
and for things to feel not so tight. and remember, i am looking for pixel
art here, no ascii art."

So its drawings are pixel art in shades of the theme's voice, drawn as filled
pixels and never as characters, 32 pixels square since that afternoon (the
next heading), where they were 8 and for a morning 24. This replaces the
reading of 28 November's "more fidelity" as more frames at the same pixel
size. The gap round the windows is 32 pixels, where it was 12, and it stands
a cell clear of the border in it. It keeps to his focused window and goes
after the one he switches to: it sets off a third of a second after the
keys rest there, where it waited two; that it then ran a long way in a
gallop was taken back the same day, and it walks. Between, it does more and
roams further: it licks its paw, washes
its face, scratches behind its ear and yawns, even while he types; and once
he's left the keys it hops along its window's top, dashes to the far end of
it and back, and chases what slips away each time it's pounced on: a string
as first drawn, a butterfly since he took the string for a snake (What He Saw
Wrong in the Finer Cat, below).
It kept to its own window's top that morning; since the afternoon it goes onto the
top next door as well (the next heading).

- Held by `margin-cat.qml`: "its drawing is twice as fine as its steps, 32 pixels across"
- Held by `margin-cat.qml`: "in the gap of 32 each is two of the screen's pixels at 2, and one
  at 1.5"
- Held by `margin-cat.qml`: "it stands a cell clear of the border where the gap has the room"
- Held by `margin-cat-pets.qml`: "sitting, it's drawn in eight shades and clear, a letter each"
- Held by `margin-cat-pets.qml`: "and each drawing of it, its yarn and the puppy in those alone,
  32 pixels square"
- Held by `margin-cat-on-niri-test.py`: "def test_the_cat_is_drawn_in_whole_pixels"
- Held by `margin-cat-chases.qml`: "it lifts its paw and licks it, its tongue out on it, and
  scratches in quick strokes"
- Held by `margin-cat-chases.qml`: "hops' beats, in order, three of them"
- Held by `margin-cat-chases.qml`: "a dash's beats, in order"
- Held by `margin-cat-chases.qml`: "the butterfly's beats, in order, three rounds of it"
- Held by `margin-cat-chases.qml`: "as are a gallop's four, a lick, a wash, a scratch and a yawn"
- Held by `margin-cat-chases.qml`: "it sets off after the window he switches to within a third
  of a second"
- Held by `margin-cat-chases.qml`: "from the cell it drew back to, 240 cells at the most, two
  seconds' run"
- Held by `margin-cat-scenes.qml`: "24 to 128 cells, either way"
- Owed since 2026-12-14: on nested niri, a switch of windows gone after a third of a
  second on, and hops, a dash and the butterfly each seen whole on real columns.
- Held by `margin-cat-scenes.qml`: "away, half its wanders go next door, either way"
- Owed since 2026-12-14: a hop, a dash or the butterfly on the top next door, for "not so
  confined"; only a wander goes there, and those three keep to its own window's top.

### Cuter, Calm, and No Part of Her Stiff

Joel, 2026-12-14 16:00, of the finer cat shown him at its real size: "I like the
direction. I want the kitty to look cuter, and details to be better, diagonal
lined legs does not look nice. she needs to jump over window bridges, she
should feel free to move around even while i am typing, i don't want her to
completely take up the margin, but i don want her to take up a good portion of
it. i don't want her running at an insane pace unless she is chasing
somethiyng, and even then i want it to look nicer. i want more action in each
part of her body, i don't want any part of her to look stiff when she is
moving. we need to spend an insane amount of attention on every pixel of her
and of everything else. she needs to give me insane amounts of joy and
companionship."

So she's drawn again, 32 pixels square: a big round head with her eyes set low
and lit, a small body and a thick tail, her legs short and whole rather than
lines on a slant, in eight shades. Sitting she's 28 of the gap's 32 pixels
tall, seven eighths of it, four rows clear over her ears: a good portion and
never all of it, and the room a hop rises in. Her walk is eight drawings where
it was four, each stride drawn as itself and then a step on, and in every one
of the eight her feet move and so does something above them, her head, her
back or her tail, which the theme's check holds (`modules/theme/pose-rules.nix`,
the walk's `whole` rule). Where she stops to turn or think she stands on all
four paws rather than in mid-stride. After the keys she walks however far it
is, an amble near and a trot far, 60 cells a second at the most, under four of
her lengths; a gallop is only for what she chases, her butterfly and her dash,
at 120, and its four drawings are held to the same rule as her walk's
(`every-drawing-of-the-cats-gallop-moves-her`): gathered with her back
arched, launched with her chest rising and her tail streaming, stretched flat
in flight, and landed head low with her rump and tail thrown up. While he
types, one of her scenes in three is a stroll: off along her window's top at
an amble, one to four of her lengths, a sit of about four
seconds there, and back, about every minute and a half; his keys don't end it,
nor does his stopping, where every other play still ends at a key. She jumps the
bridges between his windows: one stroll in three while he types, and half her
wanders once he's left the keys, go next door, a leap over the gap onto the
top beside her own where it's level with hers, one to three of her lengths on,
a sit of about three seconds, and the leap back. Where no top lies level
beside hers, or none would hold her clear of the letters and the corner's
things, she wanders her own. A top that moves, shrinks or goes while she's on
it has her walk home. Where the launcher has nothing to list she's the same
cat, in the same drawings and shades at the size she is over his windows:
sitting by an empty list, reading by a find that found nothing and asleep in
her tray where nothing waits for him; that's the launcher's to hold, in its own
cases (`modules/quickshell/tests/pixels.qml`, and its rows on the desktop). Whether
she's cute, and whether a run looks nice, his eye says on his own screen and
no case can: a drawing he turns down is drawn again.

- Held by `margin-cat.qml`: "sitting she takes seven eighths of the gap, never all of it"
- Held by `margin-cat.qml`: "far, it trots, never more than 60 cells a second"
- Held by `margin-cat-chases.qml`: "after the keys she walks however far, never in a gallop's
  drawings"
- Held by `margin-cat-chases.qml`: "at a trot at the most, 60 cells a second, never an insane
  pace"
- Held by `margin-cat-chases.qml`: "a stride is its own drawing, and from half its ground the
  one a step on"
- Held by `margin-cat-chases.qml`: "her walk is eight drawings in order, each of them drawn"
- Held by `margin-cat-chases.qml`: "where she stops to turn or think she stands, all four paws
  under her"
- Held by `margin-cat-chases.qml`: "no higher than her leap's drawings leave clear over her
  ears"
- Held by `margin-cat-scenes.qml`: "one in three it strolls: off along its window's top, a sit, and
  back"
- Held by `margin-cat-scenes.qml`: "a stroll runs on as he types, stops typing or leaves the keys"
- Held by `margin-cat-scenes.qml`: "any other scene ends at a key, and none runs on from a rest"
- Owed since 2026-12-14: on nested niri, a stroll as keys come, walked there and back with
  no key ending it; the check that plays on niri turns strolls off, since its other cases
  count on a cat that keeps its seat while they press keys, and `MarginCat.qml`'s own
  choice to let a wander run on (`onLivelyChanged`) needs Quickshell.
- Held by `margin-cat-scenes.qml`: "next door, it goes over the gap onto the top beside its own,
  its cells in"
- Held by `margin-cat-scenes.qml`: "only onto a top level with its own: a higher or a lower is a
  climb"
- Held by `margin-cat-scenes.qml`: "with no top beside its own it wanders along its own"
- Held by `margin-cat-scenes.qml`: "nor across its letters or the corner's things, wandering short
  of them instead"
- Held by `margin-cat-scenes.qml`: "and no longer once that top has moved, shrunk, risen, fallen
  or gone"
- Held by `margin-cat-scenes.qml`: "one stroll in three goes next door: over the gap, a sit, and
  back"
- Held by `margin-cat-scenes.qml`: "never a trip next door just after a stroll, nor a stroll after
  one"
- Held by `margin-cat-pets.qml`: "every tile is wanted while it's held, as while it
  travels, and only then"
- Held by `margin-cat-plays-on-niri-test.py`:
  "def test_away_it_goes_over_the_gap_onto_the_top_next_door_and_walks_back"
- Owed since 2026-12-14: on nested niri, a trip next door as keys come, for the same
  reason the stroll's is owed; and the top next door moved or closed under her there,
  walked home from, which the view's `rangesStill()` does and needs Quickshell.
- Owed since 2026-12-14: a top next door higher or lower than her own, climbed to at play;
  she leaps only to one level with hers, and climbs only on her way to his window.

### A Stretch She Goes Into and Comes Out Of

Joel, 2026-12-14 19:34Z, of the cat on his laptop: "the current cat will sometimes go
into a cat stretch and it looks very unnatural." And 19:38Z, of her and the ledge: "we also
need to make sure animation speeds feel right, transitions between frames are smooth. we
need to this to feel insanely polished and joyous."

Her stretch was one drawing she was snapped to from sitting and back: a head on the
floor, no fore legs, a hind leg a straight post. It's drawn again as a bow, her fore legs
flat out along the ground with her chin on them, her chest low, her rump high over hind
legs bent at the hock, her tail up and curled forward, and she goes into it and comes out
of it: from sitting she turns half round (`halfTurned`) and stands, her fore paws step
out (`stretchingA`), her chest sinks and her arms reach (`stretchingB`), she's down
(`stretching`), and she rises the way she
came, each drawing between held an eighth of a second. By itself, while he reads, she
pushes a little deeper before she rises, eyes shut and claws out (`stretchingDeep`); after
a yawn and as the screen unlocks she's down and up, a second and a third in all. She leans back
as she bows, her head drawing back from her paws a pixel a drawing while her hind feet
stay where they stood, so no part of her is carried stiff. Whether it reads as a cat's
stretch, and whether its pace feels right, his eye says on his own screen.

- Held by `margin-cat-scenes.qml`: "a stretch is gone into and come out of, a drawing at a
  time, pushed deeper between"
- Held by `margin-cat-scenes.qml`: "after a yawn she bows into it and rises the way she came"
- Held by `margin-cat-scenes.qml`: "as the screen unlocks she bows, holds it and rises, a
  second and a third in all"
- Held by `margin-cat-scenes.qml`: "each drawing between held an eighth of a second, never
  snapped past"
- Held by `margin-cat-on-niri-test.py`: "def test_the_cat_stretches_as_the_screen_unlocks"
- Owed since 2026-12-14: on nested niri, the drawings of the unlock's stretch seen in their
  order; the case there reads only that she stretches and then sits, since her report says
  she's stretching and not which drawing she's at.

### What He Saw Wrong in the Finer Cat

Joel, 2026-12-14 ~23:00Z, of the finer cat on his laptop the first evening: "the stretch
is still a bit off. the yarn rolling to her is weird, having a trailing string that stsays
the same length makes no sense. the cat looks like it is frowning. there was also something
that looked like a snake or something? not a fan of that. i would like the yarn to behave
better. i do think this is an improvement though. please evaluate all of the frames to make
them as amazing as possible, also ensure every frame transition looks beautiful." And
~23:10Z: "the cat's jump looks very low and also seems like the cat's geometry is off, like
it is getting squished down."

Her frown was two things at her size: her brow's stripes met between her eyes, a scowl,
and her mouth was two lines falling from her nose. The stripes stand apart now, high
between her ears, and her mouth is a w under her nose with its corners up, in every
drawing that shows her face; with her eyes shut in a smile they sit a row higher, clear of
it.

Her jump was low because it didn't rise: on his laptop she's as tall as her gap, the
screen held her square to its top, and a hop was a change of drawing, to long flat ones,
which is the squish. Her leap's three drawings keep her whole trunk, tipped nose up as she
rises, level at the top with her eyes open, nose down as she comes in; they stand low in
their square, eleven rows clear over her ears; and in a leap the screen puts her
square over its top as far as her drawing is clear in it, so none of her is cut. In any
other drawing it's held to the top as it was, and so is a leap that begins or ends over
the screen's top, which is drawn at the top throughout, so she never snaps up and back as
its drawings change. A key that ends a play mid-leap finds her in the air over her
window: she comes down onto it and lands, as the leap would have, and neither grabs at a
corner nor shakes a fall off. A hop where she sits is five cells high, ten rows
of her and all the gap's height she doesn't fill, and a hop along her window's top
four, where they were one or two, then three while her rising and falling drawings
stood taller. Her
crouch is three rows down from standing, where it was five, and her gallop's drawings keep
her whole trunk too. Through her gallop her head keeps near level, her ears' tips within
two rows from one drawing to the next, where they fell six from her launch to her flight:
launched she's two rows lower over her push, and in flight she holds her head up over her
reach. Her head's edge and her tail's tip, which the side of two of its drawings cut off,
are drawn whole.

The yarn's thread was a few pixels drawn on the ball, the same wherever it rolled. No end
is drawn on the ball now: the shell lays its thread from the edge the ball came out from to
the ball, so it's as long as the ball has rolled, and winds back up as the ball rolls back.
The ball turns as a wheel does, an eighth of a turn a drawing, forward as it rolls one way
and back the other, and lies as it stopped: a belt of strands through its middle turns with
it, level, rising, upright, falling, with its other windings lying across the belt, so each
of its four drawings is plainly another. The shell lays the thread to under the ball's
middle from either edge, and none of it shows while the ball is still behind the edge. It
still rolls in by itself; if that is what read as weird, rather than the thread, his eye
says.

A play that brings its own thing where her yarn lies shows that thing from its first
frame, coming in from the edge, while the lying yarn fades beside it: nothing waits behind
the fade and then appears (his word of ~18:27Z, "I want to make sure that things don't ever
just pop into view, I want them to be brought in").

The snake was her string, a line lying in waves and drawn thicker that afternoon, which
made it worse. A string couldn't be drawn to read as one at her size, so what she chases is
a butterfly: it flies in six cells off the ground, comes down by her paws with its wings
spread, and each time she runs after it and leaps at it, it's off again from under her
nose, then away behind the edge. It's up already as it comes over the edge and still up as
it goes off over it, never along the ground there, and its wings beat about 90 ms a
drawing however slowly it's going, so it never glides on still wings. She never pins it;
what she catches is her yarn. His "chasing string" is kept as the play it named.

The stretch he saw was still the one drawing snapped to; the bow she goes into (A Stretch
She Goes Into and Comes Out Of) reached his laptop after he said this.

Of the changes between her drawings, the one that jumped most was between her sit, where
she faces him, and anything in profile, her stand and her crouch: her whole head, her
trunk and her tail were somewhere else from one frame to the next. A drawing stands
between them now (`halfTurned`): she's still sat, her head half round and between the
two sizes, her chest up off her haunch, her tail half lifted. Any stand or crouch that
follows her sit or one of her sat poses is drawn so for its first four frames, and any
that her sit follows for its last four, wherever she walks, climbs, hops or pounces.
Where she sets off walking or running straight from a sat pose, as after her butterfly
or up to her yarn, or stops into one, with no stand between, it's that sat pose's own
last four frames, or first. It changes only what's drawn, never where she is or how
long the hold is, and a hold too short to show its own drawing besides keeps its own.
Into a stretch and out of it, where each drawing is held an eighth of a second, it's
held as long as the rest.

On 15 Dec, asking how to see her animations, he said: "i want to make sure all motions
are smooth and look right." Played one after another from her own scripts, the change
that still jumped was her turning about. Sat, she's drawn turned the way she last went,
her tail to that side of her; turned the other way her tail is on the other side and
she's six columns over in her square. So wherever she turned about, to play the other
way, to walk back from a play or to follow his keys back, her tail jumped across her
and she jumped over with it. A drawing stands in that turn now (`turnedAbout`): she
faces him in the middle of her square, her tail swung behind her. A route's first hold,
where she sat turned the other way before it, opens on it, ahead of its half turn where
it has one: four frames, or two where the hold is too short for four and its half turn
both. A sat hold closes on it where the beat after faces the other way. And a play now
begins turned the way she sat, where it began turned left whichever way she sat, so she
turns about only where the play is the other way.

On her feet she still jumped: turned back mid-stride, or landed from a leap and walking
back the way she came, she was mirrored in the one frame, her head leaping from one end
of her square to the other. Level and in profile, a hold that faces the other way from
the beat before it, or from the way she was drawn as the route began, opens as a sat one
does: turned about for two frames, half round for four, then her stand or the stride she
goes on from. On a window's side too: set off again the other way along it, she was
mirrored head for tail as she climbed; she holds there a turn's time now
(`MarginCatFalls.js`'s `turnsBack()`), turned about with her feet to the window, then half
round, then climbs. At the foot of a side over a ledge, where there's no climb left and
she goes straight into her step down off it, she was still mirrored into it, head up to
head down; she turns about there first now. And in a lane as wide as she is, as his
laptop's are, she hangs by a side of each window along it: set off again there she was
taken for a cat on the other window's side, flipped belly for back in the one frame, and
climbed that. She keeps the side she's drawn turned to (`MarginCatFalls.js`'s
`holding()`). Only between a side and the level does she still twist, as she comes
onto it or off it (`Posed.rounds`). And sat on a floating window, her walk along it to where she
gets off began on her feet in the one frame, with no getting up: she turns there first,
as she does on a tiled window (`MarginCatFloats.js`'s `off()`), and down off it the way
she goes on she no longer stands a turn's time for nothing (`MarginCatPaths.js`'s
`onward()`). Hopped down onto one facing away from her seat on it, she turns there too
before she walks along it (`lands()`).

- Held by `margin-cat-games.qml`: "five cells up and back where it sat, never along"
- Held by `margin-cat-games.qml`: "with no room above its square, it still hops five cells"
- Held by `margin-cat-games.qml`: "and its leap's drawings are clear that far over its ears,
  and more"
- Held by `margin-cat-games.qml`: "in no other drawing is its square put over the screen's
  top"
- Held by `margin-cat-games.qml`: "so the screen draws that hop whole, five cells over its
  top"
- Held by `margin-cat-games.qml`: "and a leap from a top over the screen's is drawn at the
  screen's top throughout"
- Held by `margin-cat-rides.qml`: "cut at the top of a hop, it comes down onto its window
  and lands, then walks"
- Held by `margin-cat-rides.qml`: "by its window's end too, where a corner is in reach"
- Held by `margin-cat-chases.qml`: "each rising four cells and landing on the top again"
- Held by `margin-cat.qml`: "on the top row it rises to five cells over the screen's top and
  no further"
- Held by `margin-cat-games.qml`: "its thread is held at the edge it came out from, whichever
  side that is"
- Held by `margin-cat-games.qml`: "and no end is drawn on the ball, which stands in the middle
  of its square"
- Held by `margin-cat-games.qml`: "it turns as it rolls, through all four of its drawings,
  never mirrored"
- Held by `margin-cat-games.qml`: "batted on, it turns back the other way, and lies as it
  stopped again"
- Held by `margin-cat-games.qml`: "rolling the other way it turns back through them, from
  the first to the last"
- Held by `margin-cat-games.qml`: "each drawing of its turn differs from every other in
  forty pixels or more"
- Held by `margin-cat-games.qml`: "the screen lays it from that edge to under the ball's
  middle, from either side"
- Held by `margin-cat-games.qml`: "and none of it in its room while the ball is still
  behind the edge"
- Held by `margin-cat-games.qml`: "a click's play takes it up as it lay, its thread held
  where it was"
- Held by `margin-cat-chases.qml`: "drawn as a butterfly, its wings beating as it flies and
  spread as it rests"
- Held by `margin-cat-chases.qml`: "it flies six cells off the ground, up from where it rested
  and down to rest"
- Held by `margin-cat-chases.qml`: "it flies in over the edge six cells up and off over it
  as high"
- Held by `margin-cat-chases.qml`: "off the ground its wings never hold still longer than a
  beat and a half"
- Held by `margin-cat-pets.qml`: "her mouth turns up at its corners, her brow's stripes
  apart, wherever she faces him"
- Owed since 2026-12-14: on nested niri, a hop's rise seen on the screen's top row, the
  thread's length seen to follow the ball, and the butterfly seen off the ground; the Qt
  cases hold where the scripts put each, not what the screen draws.
- Owed since 2026-12-15: a case of the view's wiring, that a play bringing its own thing
  over a lying yarn shows it from its first frame while the yarn fades; it's
  `MarginCatScreen.qml`'s, which needs Quickshell and niri.
- Held by `margin-cat-chases.qml`: "getting up from her sit she's half turned for four
  frames, then stands"
- Held by `margin-cat-chases.qml`: "sitting down she's crouched, then half turned for her
  last four frames"
- Held by `margin-cat-chases.qml`: "and never between two drawings in profile, as her stand
  and her crouch"
- Held by `margin-cat-chases.qml`: "nor where a hold is too short to show its own drawing
  besides"
- Held by `margin-cat-games.qml`: "she goes into its crouch and comes out of its landing
  half turned"
- Held by `margin-cat-games.qml`: "as she does from watching her yarn into a crouch, and
  from landing on it to pin it"
- Held by `margin-cat-games.qml`: "she turns half round out of her watch to walk up to it,
  and into her bat"
- Held by `margin-cat-chases.qml`: "from watching it flit she turns half round for four
  frames, then bolts"
- Held by `margin-cat-chases.qml`: "sat turned the other way she turns about, then half
  round, then stands"
- Held by `margin-cat-chases.qml`: "and sat turned the way she goes she only turns half
  round"
- Held by `margin-cat-chases.qml`: "a play begins turned the way she sat, and she turns
  about only to play"
- Held by `margin-cat-chases.qml`: "turned back mid-stride she turns about through her
  front, never mirrored at once"
- Held by `margin-cat-floats.qml`: "landed and turning back she faces him, then half
  round, then stands"
- Held by `margin-cat-floats.qml`: "sat on one she gets up half turned before she walks
  along it, never at once"
- Held by `margin-cat-floats.qml`: "down on one facing away from her seat she turns before
  she walks along it"
- Held by `margin-cat-journeys.qml`: "turned back partway up a side she turns about there,
  half round, then climbs down"
- Held by `margin-cat-journeys.qml`: "and set off again on a side the way she was climbing,
  she climbs on"
- Held by `margin-cat-journeys.qml`: "as in every journey thrown at it that's turned back
  on a side"
- Held by `margin-cat-journeys.qml`: "set off again up a lane her width she keeps her side
  of it, turning about there"
- Held by `margin-cat-journeys.qml`: "and at a side's foot, head up, she turns about before
  she steps down off it"
- Owed since 2026-12-15: a case of the view's wiring, that her screen tells a walk and a
  play the way she sits; it's `MarginCatScreen.qml`'s, which needs Quickshell and niri.
- Owed since 2026-12-14: "every frame transition looks beautiful" for the changes between
  drawings not yet gone over, and "evaluate all of the frames" for the drawings this pass
  and the last didn't redraw. Gone over on 2026-12-15 and left: a moving play's end, where
  she stops crouched, half turns and looks about or sits, each drawing seen; and a walk's
  last stride into its stop, where she eases out with each drawing seen 33 ms or more,
  though her last step skips the drawing between two stands where under half a stride of
  ground is left.
- Held by `margin-cat-chases.qml`: "through her gallop her head keeps within two rows from
  a drawing to the next"
- Held by `margin-cat-chases.qml`: "and none of its four is cut off at her drawing's side"

### What He Saw on the Page of Her Every Move

Joel, 2026-12-15 03:22Z, having watched each of her motions on a page that runs her own
scripts: "so, the self cleaning looks bizarre, the batting does not look like her paw is
attached to her. the butterflies resting state look like a beetle. her hop across window
boundaries looks choppy and weird and not very natural. the speed is also off. her
animation to jump on to the sides of windows looks very awkward. i do over all like it
though. i want to make sure we have a good amount of frames and consistent animation
speeds, particularly when traveling over distances." And ~03:50Z: "we need to make sure
the kitten has profiles for walking up and down the screens from various mirrored
positions and that it looks natural. we need to make sure that jumping on to any surface
makes sense too."

Her cleaning and her bat were a paw drawn over her sit: all four feet stayed on the ground
and a fifth paw hung by her face, joined to nothing. Each is her own leg now. The fore leg
she lifts is gone from the ground, her belly in shadow where it stood, and runs unbroken
from her side to the paw; a scratch lifts a hind leg the same way. A paw is lifted and set
down by a drawing between (`pawRaised`, `hindRaised`), her head goes down to her paw and
comes up a pixel or two at a time, a wash draws the paw down from her ear (`washingUp`,
`washing`) with a lick to wet it, and a bat is a swipe down one side of her, up by her
cheek, through the middle (`battingMid`) and out low. A swat at the pointer toward her
tail is her right fore paw (`battingRight`). A play in place keeps one pace throughout,
drawn once for the whole of it, where each drawing's time was drawn apart.

After a fall, when a window closes under her, she "shook it off" by turning to face him
and freezing a third of a second in the drawing she washes in: the same cleaning, where
none belongs. She shakes on her feet now, in profile as she landed (`MarginCatFalls.js`'s
`shakes()`): from her crouch, two drawings of her stand turn and turn about six times,
her eyes shut, her head and ears tossed one way and her tail the other, the fur along her
back up in tufts (`shakingA`, `shakingB`), and she walks on from there.

The butterfly at rest was seen from behind with its wings laid flat, a wide low oval with
two feelers: a beetle. It rests seen from above with four wings open, the upper pair wide
and the lower small, the notch between them the shape a butterfly is known by.

Her leap over a gap was a dart: over in 160 ms at most whatever it rose, a third of it in
each of three drawings, across ground she walks at a fifth of that pace. It is a thrown
thing's arc now (`MarginCatWays.js`'s `lasts()`): as long in the air as its height takes,
a third of a second over his laptop's top row, and never faster over the ground than her
run; she is stretched as she rises, tucked over the top and reaching as she comes down.

Onto a side and off one she was slid across level in one drawing and then drawn a quarter
turned, all at once, and a crouch at the top of a wall drew her flipped head down. She
rounds each corner nose first now, a part of the way in each of two drawings between her
stand and her climb (`MarginCatPosed.js`'s `rounds()`): stretched and then reared to go
up a side, tipped and then diving to go down one, and the same two the other way about to
come off it. Each is drawn facing as she does level, so a window's left side and its right
are one motion mirrored, from either way she faced. Over a top's edge she goes out level,
clear of the window, then dives head first until her hind paws are on its side
(`MarginCatPaths.js`'s `ontoSide()`), and a crouch on a side is drawn as her climb was.
Across a gap onto the side facing her she reared half way over and slid the rest upright,
her paws on nothing. She's stretched for two thirds of it now and rears only as she
reaches the side; and walked up to the gap she leaps it in her stride, with no crouch, and
climbs on at her pace. Leapt off a side across a gap she gathers first, since she turns to
do it, and lands only where she stops: with her own length or more to walk she walks on.

Her walk was stepped a whole cell at a time, two of her drawing's pixels, at whatever pace
its length gave between 24 cells a second and 60. His laptop's own record of 15 December
(256 walks and hops on a panel at 120 Hz, each frame drawn in under 3 ms and one in all
never shown) says no frame was dropped: she was stepped that slowly. At an amble she was in
a new place every fifth frame, 24 times a second, and at her trot every other frame; a
pace between the two can't fall on whole frames, so its steps come two frames apart and
then three, by turns, which is seen as a shudder. She steps by her
drawing's own pixels now, half a cell (`MarginCatScreen.qml`'s `pixel`, a way's `grain`),
and walks at one of two gaits and nothing between (`MarginCat.js`'s `pace()`): an amble
of 30 cells a second over a way of up to five of her lengths, a pixel on every other frame
of 120 Hz, and a trot of 60 past that, a pixel on every frame. So she's in twice as many
places a second as she was at her trot and two and a half times as many at her amble, each
held as long as the last. Her yarn, her butterfly and the puppy step by the same pixels.

Walking into a leap she takes in her stride, she took the last steps of a stop she wasn't
making: a drawing skipped, and two shown for a frame or two each, just before she left the
ground. She strides to the edge now as she has all along, each drawing in its turn, and
none begins in her walk's last 33 ms (`MarginCatWays.js`'s `on`).

A window that floats she still got onto in her old drawings. Climbing its side she went
from her walk to clinging with no drawing between, came over its top nose down and
crouched there a quarter turn round, her feet to its edge. She rears to its side out of
her walk now (`Posed.rounds`) and comes up over its top as she does a tiled window's,
bent over its corner and planted (`Posed.bends`, below), and walks on along it, landing
only where she stops. Sprung up beside
one within a leap she stretched twice in the air, once going up and again coming over; it's
one leap now, stretched as she rises, tucked over its corner and reaching down onto its
top (`MarginCatFloats.js`'s `springs()`). Down onto one from the top over it her walk
ended in a fall, as if the ground had gone from under her; she gathers first now, a crouch
as before any leap, and hops down. Up off one onto a top at the screen's very top, within
her own height, she walked straight up the air with her paws moving, from when a leap
there had no room to rise; with every end of it on the screen it has (`ROOM_OVER`), so she
crouches and leaps, and off the end of one standing at the screen's top she hops clear and
falls. Only a leap with an end over the screen's top is still walked (`cramped()`).

Set off again partway down such a hop, or down a fall off a floating window's end, she's
in the air in front of the tiled window behind her, and she was shoved clear of it as if
it had grown into her: crouched, up its face to its top, as far as five of her heights
in 140 ms. She falls on now, onto the floating window under her or what any fall lands
on, drawn in front of the windows till she's down, and lands before she goes anywhere
(`MarginCatFalls.js`'s `fallsOn()`).

Her yarn lay by her paws and she stared straight out at him past it, then a paw was out
low on it from nowhere and back again. She has her eye on it now, her face turned to it
and down and her tail's tip twitching (`eyeing`, `eyeingSwish`); her bat brings her paw
up, through and out low, a drawing after a drawing; and she sets it down as she looks
after the yarn, and again after she's pinned it (`MarginCatGames.js`'s `stares()`,
`bats()`, `setsDown()`). A butterfly come down by her paws gets the same stare and bat.

- Held by `margin-cat-pets.qml`: "each fore paw she lifts where she sits leaves the ground,
  her other feet on it"
- Held by `margin-cat-pets.qml`: "and to scratch it's a hind leg that leaves it, both her
  fore paws down"
- Held by `margin-cat-chases.qml`: "a wash wets its paw, wipes down from its ear twice, wets
  it and wipes again"
- Held by `margin-cat-chases.qml`: "a lick, a wash and a bat each end setting the paw down,
  and a scratch her hind leg"
- Held by `margin-cat-chases.qml`: "a bat is a swipe: up by its cheek, down through the
  middle, out low, and back up"
- Held by `margin-cat-chases.qml`: "a play in place keeps one pace: each lick, wipe and
  stroke as long as the last"
- Held by `margin-cat-chases.qml`: "resting, each side of its body shows two wings, an upper
  and a lower"
- Held by `margin-cat-chases.qml`: "and a paw raised, fore and hind, a wash's top, a bat's
  middle and a swat to her tail"
- Held by `margin-cat.qml`: "in the air as long as falling the 8 it rises takes, twice over:
  400 ms"
- Held by `margin-cat.qml`: "an arc, as high a frame from its end as that frame from its
  start, within a cell"
- Held by `margin-cat.qml`: "held low by a row over it, it still takes as long as a run
  across would"
- Held by `margin-cat-journeys.qml`: "round each corner her nose leads, no drawing 60 degrees
  on, no leap past a run"
- Held by `margin-cat-journeys.qml`: "off a top's end and down its side, or up one and over
  its top, she keeps her pace"
- Held by `margin-cat-journeys.qml`: "across a gap onto a side she leaps in her stride,
  rearing to it as she reaches it"
- Held by `margin-cat-rides.qml`: "landed from a fall she shakes it off on her feet, never
  frozen in a wash"
- Held by `margin-cat-floats.qml`: "onto one she climbs she rears to its side and comes up
  bent over its corner"
- Held by `margin-cat-floats.qml`: "nor is her ink, bent over the corner of one she climbs"
- Held by `margin-cat-floats.qml`: "and stopped at its edge she lands facing along its top,
  not a quarter turn round"
- Held by `margin-cat-floats.qml`: "sprung up beside one's edge she comes over its corner
  tucked, then reaching"
- Held by `margin-cat-floats.qml`: "over it she gathers before she hops down, her walk
  never ending in a fall"
- Held by `margin-cat-floats.qml`: "up off one within her height of the screen's top she
  leaps, never walking the air"
- Held by `margin-cat-floats.qml`: "onto one standing at the screen's top she leaps, and off
  it she hops clear"
- Held by `margin-cat-floats.qml`: "set off again as she drops onto one she falls on onto
  it, never shoved"
- Held by `margin-cat-floats.qml`: "and as she falls off one's end, on down in front of them
  to the floor"
- Held by `margin-cat-games.qml`: "eyeing her yarn her face is turned to it and her tail's
  tip twitches"
- Held by `margin-cat-games.qml`: "her bat brings her paw up, through and out low, and she
  sets it down after"
- Held by `margin-cat.qml`: "up to five of her lengths she ambles, 30 cells a second, and
  past it trots at 60"
- Held by `margin-cat.qml`: "at a trot she's a pixel of her drawing on each frame of 120 Hz,
  half a cell"
- Held by `margin-cat.qml`: "at an amble a pixel on every other frame of 120 Hz, which is
  each of 60"
- Held by `margin-cat-games.qml`: "and by her drawing's pixels, half a cell, where her screen
  says them"
- Held by `margin-cat-puppy.qml`: "and by the cat's own pixels, half a cell, where her screen
  says them"
- Held by `margin-cat.qml`: "into a leap in her stride she skips no drawing and shows none
  under 33 ms"
- Owed since 2026-12-15: "a good amount of frames and consistent animation speeds,
  particularly when traveling over distances": a case of the view's wiring, that her
  screen says her drawing's pixel to each way and play; and his own eye on his own
  screen, which no case stands in for.

### Letters Beside the Kitty, the Puppy for What Waits

Joel, 2026-12-14 00:21Z: "I love the idea of integrating the kitty into
this, maybe even introducing the puppy more for certain things."

Joel, 2026-12-14 02:36Z, of the letters, the puppy and the corner's
things: "i actually like that quite a bit more than what i have now. I'm
not yet convinced about super+o, but the rest seems nice. I think super+o
needs a lot more thinking and refinement."

He asked for a calm screen that still says what needs him (2026-12-14: "I
am not a fan of the icons on the top of my screen", "i like minimalism, i
don't like squinting to make thiyngs out. i need to have some indication
that something needs me and the importance of that something", "i really
don't like large popups ... especially ones that linger for a long time,
or others that blink and go away"). So each thing that's for him is a
letter lying on her ledge, up to four, in one fanned pile. They first lay
each whole in a row, since two readers of the page had read an overlapped
row as one envelope and slivers, until he asked for the pile (the same
day: "i think i would like to see the letters overlapping when there is
more than one, with new ones getting pushed by the puppy below other
ones"): the top letter whole and nearest her, each under it showing a
sliver of five of her pixels on the side away from her, and every letter
its full size wherever it is ("the letter should remain the same size").
Two clear pixels past where a full pile ends lies the puppy's mailbag, its
mouth to the pile, there however many lie, so nothing shifts as letters
come; and two past the bag the puppy sits, for as long as a letter lies.
It stood on its hind legs with its forepaws on a letter until he saw it
(about 16:52Z: "i also don't like the look of the puppy with two paws up
on top of it, it looks weird. i want something cuter and less awkward
looking"), and the drawing up on its hind legs is gone from the theme; then
it sat square to him only while somebody waited, which he saw as a stare
(2026-12-15, below). Now it sits at ease by its mail and every few seconds
while she's awake does something of its own (Joel, 2026-12-15 19:39Z: "i
want more attention on the dog", "he just starees at me"): a wag, its ears
up, a look up at her, a scratch behind its ear, or lying down with its chin
on its paws until its next, each begun and ended in its sit and none drawn
past the end of her top; and as it is while she
sleeps or is kept still, since the shell draws nothing for an empty room
(`vm-desktop-shows-then-rests`); and while somebody waits on his answer to a
letter it sits up holding that letter out in its jaws, the pile's
outermost, until he answers or sends it off: sat turned to her, the letter
whole before its bag, where he sees all of it. It never puts that letter
down to bring another: one that comes meanwhile leaves the bag's mouth by
itself and slides under the pile's outer edge, two pixels a drawing, the
one time a letter moves with no nose on it, since somebody waiting is the
one thing that's never long off the ledge. The pile lies on the side of
her whose end of her window's top is nearer, so the puppy's way to it is
short, on the other where only that side has room for pile, bag and puppy,
and with something on it it keeps its side. Where the corner's things cut
her top short, their clear line is no end of it: the pile lies on her
other side where that has room, and the puppy never comes or goes by that
line. On a top too short for the puppy, the letter somebody waits on stays
on the pile, where he sees it. It lies where she sits, and
the puppy takes it after her when she leaves for another window (below).
Where the ground itself goes from under her, as niri slides the workspace
or scrolls her window off, in fullscreen, the overview or a shared screen,
all of it is gone at once with her, and the puppy keeps count of what it
had laid, to lay it out again at her next seat.
On an empty workspace she sits on the screen's floor, and it all lies
beside her there, the puppy coming from the screen's own edge, since what
needs him needs him with nothing open.
The margin says both as soon as they're true, whether he's typing or not,
which is the margin's design (docs/design.md) and held by the margin's
own cases (modules/quickshell/tests/marks.qml); the ledge waits on her
seat, as the cases below hold, never on his typing.
`the-margins-things-stand-level` reads the ledge and its scripts, and
those alone, for a name that hears his keys: what `MarginCatScreen.qml`
hands the ledge (her seat, what she's doing, the visit) is not read,
since that file hears his keys for her play. Super+O is not the cat's.
Super+N opens what needs him next by itself in the launcher, the things
the letters lie for among them (docs/design.md, The Next Letter).

- Held by `margin-cat-letters.qml`: "a letter for each thing that's for him, up to four"
- Held by `margin-cat-letters.qml`: "one pile: the top letter 14 pixels past her middle, a
  sliver of five of each under"
- Held by `margin-cat-letters.qml`: "the bag's mouth two clear pixels past a full pile, the
  puppy sat two clear of it"
- Held by `margin-cat-letters.qml`: "so the pile grows toward the bag and nothing else shifts
  as the count changes"
- Held by `margin-cat-letters.qml`: "each a whole number of her pixels from her seat, at 1.5
  and at 2"
- Held by `margin-cat-letters.qml`: "where both sides have room, on the side whose end is
  nearer, so his way is short"
- Held by `margin-cat-letters.qml`: "where one side alone has room for the pile, the bag and
  the puppy, on that side"
- Held by `margin-cat-letters.qml`: "short of the corner's things, or her top cut short by
  them, it's on her other side"
- Held by `margin-cat-letters.qml`: "he never comes from behind the corner's line, which is
  no end of her top"
- Held by `margin-cat-letters.qml`: "on a top too short for the puppy the letters lie, and
  none is held out unseen"
- Held by `margin-cat-letters.qml`: "one more as he holds one out: he keeps holding it, and
  it slides out to the pile"
- Held by `margin-cat.qml`: "its room ends before the corner: a seat that would reach it is
  just short"
- Held by `margin-cat.qml`: "across the top's middle it only walks, with nothing there to hop"
- Held by `margin-cat-letters.qml`: "with something on it the ledge keeps its side, as many
  as lie whole there"
- Held by `margin-cat-letters.qml`: "and there he sits, his bag beside him, for as long as a
  letter lies"
- Held by `margin-cat-letters.qml`: "he fetches the pile's outermost letter, takes it up, and
  sits up holding it out"
- Held by `margin-cat-letters.qml`: "sat, he wags or pricks his ears now and then; holding a
  letter out, he wags"
- Held by `margin-cat-letters.qml`: "or he looks up at her, or scratches behind his ear, his
  paw's three strokes"
- Held by `margin-cat-letters.qml`: "or he lies down by his crouch, chin on his paws, and is
  up and sat at his next"
- Held by `margin-cat-letters.qml`: "where her top ends at his sit he looks up at her
  instead: no paw or rump past it"
- Held by `margin-cat-letters.qml`: "answered, the letter he held out goes back in his bag,
  and he sits at ease"
- Held by `margin-cat-letters.qml`: "the ledge is laid beside her once she sits at her seat"
- Held by `margin-cat-letters.qml`: "with no edge to stand on it's gone with her"
- Held by `margin-cat-rounds.qml`: "the ground itself gone from under it, all of it is gone
  at once; he keeps count"
- Held by `margin-cat-letters.qml`: "on the screen's floor, with no window open, it lies
  beside her there"
- Held by `margin-cat-letters.qml`: "her report says the letters his to see, where they lie,
  and that he's offered one"
- Owed since 2026-12-14: a case of the view's own wiring (`MarginCatLedge.qml`), which needs
  Quickshell: that what the margin says reaches `settle()` as one want, that the pile is
  drawn above the windows' edge only and no further than her top goes, that under the
  launcher's card it stands at once with no frame drawn, that her way is read from where
  she's been, and that the pile is laid while keys come. The Qt cases hold only what the
  scripts choose.
- Owed since 2026-12-14: on nested niri, letters and the puppy read from her report beside
  a seated cat, packed as she walks to another window and laid beside her new seat, and
  gone with her in fullscreen and the overview.
- Owed since 2026-12-14: the ledge seen on his own screen at 1.5 and at 2. One letter has
  been looked at in the desktop VM's shots at both, beside her on a window and on the
  floor; a pile of several, the bag and the puppy's round only as drawn from the theme's
  rows by the scripts, a strip of every drawing in order.
- Owed since 2026-12-14: a walk in from the screen's right edge keeping off the corner's
  things, under which it's drawn on its way to its seat.

### The Puppy Brings the Letters, and Her Play Stays

Joel, 2026-12-14 00:54Z: "the puppy while walking looks like shit, text can
be quite distracting, but as long as it doesn't take up a lot of my screen
maybe it is alright. it still feels like only a light derivation and not
well enough thought through. i don't want to disable the animals playing."

Joel, 2026-12-14, of letters and a puppy that rose from behind the windows'
edge where they lay: "I want to make sure that things don't ever just pop
into view, I want them to be brought in." Of the page that showed the puppy
bringing one: "i like the puppy nudging the lteters in, i don't want them
looking like they will topple though", and "we also need to make sure
animation speeds feel right, transitions between frames are smooth. we need
to this to feel insanely polished and joyous."

Joel, 2026-12-15 about 19:39Z, of the puppy on his own screen: "i want more
attention on the dog. i hate how he just appears when the kitty picks a
spot, and he just starees at me. i also think he should have like a mailbag
and follow after the kitty when I move windows and shit like that."

The walk he said the first of was four drawings on legs a pixel thick, so
for a day the puppy never walked: it and the letters came up from behind
the windows' edge where they would lie. He saw that too, and it's gone:
nothing on the ledge appears. The puppy trots in along her window's top
from behind an end of it with its mailbag on, stops over two shorter
steps, and sets the bag down. It noses into the bag and comes up with a
letter in its jaws, carries it to the pile, lowers it, lets go, backs off
it, crouches and nudges it home with its nose, two pixels a push: to her
side where none lies, and else under the outer edge of the pile, from as
far out as lies clear of the bag's mouth, so the nudge is seen and the pile
never looks like toppling. Of several letters to lay at once it lays all
but the last out of the bag in one go, each sliding out from under the
bag's lip after the one before as its nose holds the flap up, and brings
only the last with the whole ceremony, so once it's in no laying takes
over seven seconds. With somebody waiting it comes in with that letter in
its jaws already, its bag on, shrugs the bag off its shoulder to the ground
before it with its jaws never letting go, and sits up holding the letter
out inside two seconds of getting there; the others come out of the bag by
themselves as it holds it. Come by her other side, it turns to her at the
bag's place with both, square on to him a moment, the letter laid over it.
Where it has no way in, her top ending short of the bag's place, or its bag
is on beside her with no letter held, that letter is the first thing out of
the bag. It backs no more than eight pixels: for a longer way it turns about
through its sit and trots forwards. A letter he reads or answers is gone
at once, the one in the puppy's jaws back into the bag, and one gesture of
its nose closes the pile up to her side, once its jaws are free. With no
letter left it takes its bag up and trots out by the pile's end.

When she leaves her seat for another window it packs up: the pile slid in
under the lip one letter after another, the bag taken up by its strap. The
letter somebody waits on stays in its jaws (Joel, 2026-12-14: "i need to
have some indication that something needs me"): it gets up and goes to the
bag with it, and only then, as it stands over the bag, does the pile go in
by itself, so the pile is gathered up by a puppy that came for it and never
by one sat still; it shrugs the bag on over its shoulder with its jaws
never letting go, and it goes, comes and walks along her top with both, so
that letter is out of his sight only for as long as the puppy is. It stands with the bag on until
she's off its top, so it never passes her, and goes out by the end on the
side she left by. At her new top it comes in by the end on the side she
came from, once she has sat, passing behind her where the pile lies on her
other side, sets the bag down and lays out in one go what he's seen laid
already. Where the end on her side is over five seconds off, it takes the
pile's. Called away mid-round, it stops at its next rest and packs from
there, never mid-gesture.

Where her seat only moves along the top it stands on, a window resized or
moved under her, it goes nowhere: it packs, waits with its bag on until
she sits, and walks to her along the top, turning about with its bag on
where she's behind it, never out behind an end and in again. It sets off
and stops over shorter steps, at her trot between, and lays out again
where the bag goes; the pile lies next on the side it stands on, where
that has room for it. A seat that moves again as it walks is followed
from where the bag goes, its bag on yet. Another window's top, another
ground line, or a top it stood past the end of, unseen, it leaves and
comes to by their ends as before.

Its motion is held to a bar. No pose changes without a drawing between,
every drawing holds a whole number of the display's frames at the theme's
pace, beside the pile nothing moves over two pixels from one drawing to
the next, on its way within 240 pixels of the pile nothing moves over two
pixels from one frame to the next, its trot's drawing turning every three
or four frames, and a letter moves only in its jaws, by its nose, or as its nose
holds the bag's flap up, but for those that go into the bag or come out of
it while it holds another out. Further off than that it goes at her
chase's pace, four pixels a frame, and past 480 pixels at ten, so no way
in is over five seconds on his laptop's top, or six across his monitor's.
At those two paces it gallops, in the four drawings the theme has of it
with its bag on: off in the first from whichever stride its trot was in,
and down to its trot from the last. Its trot's drawings skated there until
2026-12-16.

No words are drawn on the ledge. Her plays go on beside it: it keeps its
place whatever she plays from her seat, what she plays with stops short of
it, and her yarn lying where it comes to lie fades. The puppy's visit at
play waits while a letter lies and until it has trotted out after the
last, since there is one puppy and it's by its
mail, and one called to its mail mid-visit fades where it played and trots
in with its bag.

Its visit at play keeps its way in and out, since her play stays, and the walk
he said that of is gone: four drawings on legs a pixel thick, 24 pixels square
beside a cat of 32. It trots in eight drawings at her size and in her shades,
each fore leg going with the hind leg across from it, its trunk dipping as a
pair lands, its head nodding, its ear flopping and its tail wagging, so no part
of it is carried stiff, which the theme's check holds each drawing to
(`every-puppy-pose-reads-as-one-puppy`). It stops on all four paws, bows to her
with its fore legs out and its rump high, and sits square to him as she
answers. Her yarn is drawn at her size too, a third bigger than it was.
Whether the trot looks right now, his eye says on his own screen.

- Held by `margin-cat-letters.qml`: "nothing appears: he comes along her top from behind its
  end, facing her"
- Held by `margin-cat-letters.qml`: "in with his bag, the bag set down, the letter out,
  carried, set, nudged; he sits"
- Held by `margin-cat-letters.qml`: "the letter comes out of the bag in his jaws, seen
  nowhere before"
- Held by `margin-cat-letters.qml`: "an empty ledge's letter is carried to her side and
  seated with three short nudges"
- Held by `margin-cat-letters.qml`: "the last is set down clear of the bag's mouth and nudged
  under the pile's edge"
- Held by `margin-cat-letters.qml`: "of several he lays all but the last out of the bag in
  one go"
- Held by `margin-cat-letters.qml`: "once he's in, no laying takes over seven seconds to the
  puppy sat"
- Held by `margin-cat-letters.qml`: "he never backs more than eight pixels: any further he
  turns for"
- Held by `margin-cat-letters.qml`: "one read from the pile is gone at once, and one gesture
  closes it to her side"
- Held by `margin-cat-letters.qml`: "his last dealt with, the letter is gone and he takes his
  bag and trots out"
- Held by `margin-cat-rounds.qml`: "she leaves her seat: the pile goes into his bag, and he
  takes it up and stands"
- Held by `margin-cat-rounds.qml`: "she leaves as he holds one out: he's at the bag with
  it before the pile goes in"
- Held by `margin-cat-rounds.qml`: "he shrugs his bag on with that letter in his jaws, and
  stands with both"
- Held by `margin-cat-rounds.qml`: "he goes after her with it in his jaws, by either end,
  and he's seen it once gone"
- Held by `margin-cat-rounds.qml`: "along her top he walks to her with it in his jaws,
  turned about with both"
- Held by `margin-cat-letters.qml`: "come by her other side, he turns to her with his bag on
  and the letter in his jaws"
- Held by `margin-cat-rounds.qml`: "the outermost goes in first, and the one after it only
  once that meets the lip"
- Held by `margin-cat-letters.qml`: "he sets off only once she's off his top: past an end,
  off its line, sat elsewhere"
- Held by `margin-cat-rounds.qml`: "she left by her other side: he trots after her, out past
  the end on that side"
- Held by `margin-cat-rounds.qml`: "where she sits next he comes by the end she came from
  and lays out what he's seen"
- Held by `margin-cat-rounds.qml`: "a showing is cut short only where he rests, and planned
  on from there"
- Held by `margin-cat-rounds.qml`: "cut as he packs or as he lays out again, he keeps count
  of what he's seen laid"
- Held by `margin-cat-letters.qml`: "drawn where she sat before, the ledge keeps the column
  it lay on, not her new one"
- Held by `margin-cat-letters.qml`: "and it ends: read at its end it's done, and stands as it
  was planned to"
- Held by `margin-cat-letters.qml`: "a letter moves only in his jaws, by his nose, or as it
  holds the flap"
- Held by `margin-cat-letters.qml`: "the theme's slowdown stretches every drawing's hold"
- Held by `margin-cat-rounds.qml`: "his trot keeps its beat where two paces meet: three
  frames a drawing, then four"
- Held by `margin-cat-rounds.qml`: "no way in is over five seconds there, by the pile's end
  or the one she came by"
- Held by `margin-cat-rounds.qml`: "far off he goes at her chase's pace, further off he
  bolts: no way there over six"
- Held by `margin-cat-rounds.qml`: "past 240 pixels he gallops, his four drawings in turn,
  to his trot from the last"
- Held by `margin-cat-rounds.qml`: "a wide top's middle he gallops, off in its first
  drawing and down from its last"
- Held by `margin-cat-letters.qml`: "her plays go on beside it: a hop, her yarn, a wander and
  back leave it lying"
- Held by `margin-cat-letters.qml`: "so the puppy sat by his bag keeps his place whatever she
  does"
- Held by `margin-cat-letters.qml`: "the puppy's visit at play waits while he's by his mail,
  since there is one puppy"
- Held by `margin-cat-games.qml`: "so nothing it plays with lands on a letter: its yarn comes
  from the other side"
- Held by `margin-cat-scenes.qml`: "the other way where its letters lie, or the corner's things
  stand"
- Held by `margin-cat-puppy.qml`: "its trot all eight drawings"
- Held by `margin-cat-puppy.qml`: "arriving in a whole stride, the one before its stand,
  however far it came"
- Held by `margin-cat-puppy.qml`: "and stops two cells short of the cat, standing, as the cat
  notices it"
- Owed since 2026-12-14: a case of the view's wiring, that a puppy called to its mail
  mid-visit ends the visit and hands the scene its next beat, and that her yarn lying
  where the pile comes to lie fades; both are `MarginCatScreen.qml`'s, which needs
  Quickshell and niri.
- Owed since 2026-12-15: "i want more attention on the dog" past its wag and its pricked
  ears as it sits: its look up, its scratch and its lying down, drawn and not played yet
  (below).
- Owed since 2026-12-15: "follow after the kitty" by her own route, over the windows she
  crosses; it goes and comes by the ends of her tops, behind the one read its way is
  given through (`MarginCatRounds.js`'s `way`).
- Held by `margin-cat-rounds.qml`: "her seat moved along his top, he stands where he stood,
  counted from her new seat"
- Held by `margin-cat-rounds.qml`: "he walks to her along it with his bag on, and lays out
  again what he's seen laid"
- Held by `margin-cat-rounds.qml`: "he never goes out behind an end of her top on his way:
  only from where he stood"
- Held by `margin-cat-rounds.qml`: "drawn at her seat with nothing up, where it lay as he
  packs, hers as he walks"
- Held by `margin-cat-rounds.qml`: "between two stands no stride is skipped, none shown
  under two frames or over five"
- Held by `margin-cat-letters.qml`: "coming to somebody waiting, he has that letter in his
  jaws already as he comes in"
- Held by `margin-cat-letters.qml`: "he shrugs the bag off before him where it lies, the
  letter in his jaws throughout"
- Held by `margin-cat-letters.qml`: "once he's in, it's held out inside two seconds, however
  many more are in his bag"
- Owed since 2026-12-15: known wrong, a change to another window still takes the pile off
  the ledge while it packs, goes out, comes in and lays out again, some ten seconds. The
  letter somebody waits on is in its jaws all that time, and out of his sight only while
  the puppy is, between her old top's end and her new one's.
- Owed since 2026-12-16: a case of the view's wiring that her seat moved along its top
  draws the ledge at her new seat in the turn the puppy is counted from it, so nothing is
  seen to jump (`MarginCatLedge.qml`'s `settle()`), which needs Quickshell. Where it's
  drawn is a rule with a case now (`Letters.draws`), since a slip in the view's own lines
  left every ledge undrawn on 2026-12-16 and only the desktop's tests said so; that the
  view sets it and the puppy's stand in one turn is what's left.
- Owed since 2026-12-15: a letter that comes behind the lock is brought in there with
  the whole round, drawn for nobody; it should be laid at once, as under the launcher's
  card.
- Owed since 2026-12-15: his own eye on his own screen, at 1.5 and at 2, for "animation
  speeds feel right" and "insanely polished and joyous"; the round has been judged only
  as strips of every drawing in order, drawn from the scripts and the theme's rows.

### She Stays on Her Window Under His Fingers

Joel, 2026-12-14 23:15Z: "i'm noticing something else, when i use my touchpad to
move my window over and haven't committed to it yet, the cat stays fixed on
the screen instead of staying in the window position it was in."

niri's layouts say where each tile rests, and a view his fingers hold
rests nowhere, so niri said nothing until he let go and she waited where
her window had been. niri now says the drag in a word of its own
(`modules/niri/says-a-dragged-view.patch`): how far it has dragged a
workspace's tiles from where their layouts last said, how fast, and that
it was let go, before the layouts that say where the view slides to rest.
The windows daemon keeps it as a record of its own kind, and the shell
passes it on (`Niri.viewDragged`). She, her yarn, the puppy and what
lies on her ledge are drawn that far aside of her place, a little ahead
of niri's word by the speed it says while that speed is fresh, since her
frames show niri's a moment late. Let go, she goes on from where the
view was and as fast as it was let go, on niri's own spring, and with
the ride niri's layouts then set off that is one slide to her window's
rest. Her place stays her window's rest throughout, so her walks and
plays reckon as they did. Only a tiled window of the workspace dragged
carries her: on a floating window, or another workspace's, she stays as
the view goes by. Under the launcher's card she's put where niri says as
each word comes and draws no frame of her own.

A niri begun before it knew the word never says it, so she follows a
swipe only from his next sign-in after the update that carries this; until
then she waits as she did. niri's own saying is held by its check,
`niri-tells-a-dragged-view`, on a nested niri with a pointer dragging the
view in the overview, which moves the view as his touchpad does.

- Held by `margin-cat-one-screen.qml`: "under his fingers it's drawn as far aside as niri
  drags its window"
- Held by `margin-cat-one-screen.qml`: "ahead of niri's word by its speed, for as long as
  that speed is fresh"
- Held by `margin-cat-one-screen.qml`: "and drawn each frame only while it is"
- Held by `margin-cat-one-screen.qml`: "let go, it sets off from where the view was, as fast
  as it was let go"
- Held by `margin-cat-one-screen.qml`: "goes on the way it was thrown before niri's spring
  brings it back"
- Held by `margin-cat-one-screen.qml`: "on niri's own spring, damped just enough, less or
  more, and slowed"
- Held by `margin-cat-one-screen.qml`: "with the ride niri's layouts set off, one slide from
  where he let go"
- Held by `margin-cat-one-screen.qml`: "a view let go that it never saw held moves it nowhere"
- Held by `margin-cat-one-screen.qml`: "a clock stepped back draws it aside no longer"
- Held by `margin-cat-one-screen.qml`: "only a tiled window of the workspace dragged carries
  it with the view"
- Held by `niri-records.qml`: "a dragged view is read from the daemon's record and from
  niri's event"
- Owed since 2026-12-15: a case on a nested niri that the cat's own report says it drawn
  aside as a pointer drags the view and at its window's rest once let go, which is
  `MarginCatScreen.qml`'s wiring and needs Quickshell and niri; whether she keeps to her
  window to his eye under a real touchpad, which no nested niri has, he says on his
  laptop.
- Owed since 2026-12-15: a swipe between workspaces, up or down, is another gesture of
  niri's that it still says nothing of while held; she holds her ground through it as
  before.

### What He Saw on His Laptop: Her Corners, Her Drop and the Puppy

Joel, 2026-12-15 19:39Z, with the finer cat on his laptop: "she is looking pretty good. i do
fine her wrapping around window corners looking stupid, and when she climbs down the side of
something and drops to a window below, it looks very sloppy. also, i want more attention on
the dog. i hate how he just appears when the kitty picks a spot, and he just starees at me.
i also think he should have like a mailbag and follow after the kitty when I move windows
and shit like that."

Round a corner she was one rigid drawing snapped a quarter turn about its own middle, so
for a moment she stood out from the window like a board. She's now drawn bent over the
corner itself, in three drawings (`roundingA`, `roundingB` and `roundingC` in
`modules/theme/animals.nix`), a part more of her round it in each: her head tipped over the
edge, then her fore half down the side, then all of her on the side but a hind paw. Each is
set against the window's own corner (`Posed.rounding`), so the corner stays where it's drawn
under her and she's never slid along in a drawing. Going down she crouches at the edge
first. Coming up she climbs till her head is past the corner and comes over in the same
three, turned over the corner's diagonal: head first onto the top, a hind paw last off the
side. Walked or climbed up to, the corner takes her as long as her own length of ground at
her pace, and the walk or climb either side of it doesn't ease to a stop.

A drawing set against a corner has her square over the window's, so a case that keeps her
out of a window's face judges those frames by her ink (`tests/Seated.js`'s `faced`).

Down a side she went on past where it ends, on the air beside the gap under its window,
then let go stiff, slid level through the air and walked on. She now climbs down only as
far as the side goes. From there to the ledge under it, her own height below, or from
beside a ledge level with her across a lane no wider than she is, she steps down onto it in
three drawings she had, each planted where it's drawn and never slid (`Posed.alights`): she
dives off the side, reaches for the ledge with her forepaws and lands on it crouched.
Climbed down to in her stride, it takes her as long as that much ground at her pace and
she walks on; from a stand she lands first.

The same way taken up was as stiff: off the end of a ledge in a gap she slid out level
through the air, snapped upright beside the gap with nothing to cling to and climbed from
there. She now reaches up onto the side over the ledge in four drawings she had, each
planted (`Posed.boards`): stretched out past the ledge's end, upright with her belly to
the side and never her back, reaching for it, then on it in a stride of her climb. She
goes out and comes upright before she goes up, so nothing of her crosses the corner of the
window over her, and walked up to in her stride it's at her pace. Only a gap no taller
than she is, as his laptop has, is taken so.

Set off again while she was set against a corner, as when he moves the keys on before
she's round it, she was taken for a cat a window had grown into: shoved out of it crouched,
slid and snapped onto her new way, which goes against "things don't ever just pop into
view" (2026-12-14) as much as his words above. A frame of hers set against a corner now
says what's left of it (`Posed.remains`), and a walk set off from there finishes it first
(`Falls.finishes`): the drawings left, planted where they were, each for as long as it
had left, under half a second in all. Then she goes her new way from where the corner
ends, turning about there if it's back the way she came. A corner bent over, a step down
and a reach up are all finished so. Where the window under her closed or moved from under
the corner, she's still shoved clear, grabs or falls as before.

- Held by `margin-cat-journeys.qml`: "over each end of a top, down it and up it, she's bent
  over its corner and planted"
- Held by `margin-cat-journeys.qml`: "off a top's end and down its side, or up one and over
  its top, she keeps her pace"
- Held by `margin-cat-journeys.qml`: "round each corner her nose leads, no drawing 60 degrees
  on, no leap past a run"
- Held by `margin-cat-journeys.qml`: "set off again midway round a corner she finishes it,
  planted, then goes her way"
- Held by `margin-cat-journeys.qml`: "but not where the window's gone from under the
  corner: she falls as she did"
- Owed since 2026-12-15: a corner grabbed as she falls and a top's end with less than her
  length of side under it are still gone round in the old turned drawings, and onto a
  floating window's side from under it she still rears in them.
- Held by `margin-cat-journeys.qml`: "down a side to a ledge right beside her she steps onto
  it, planted, at her pace"
- Held by `margin-cat-journeys.qml`: "off a ledge's end up onto the side over it she reaches
  up, planted, at her pace"
- Owed since 2026-12-15: a ledge further from the side than her own length she still leaps
  to from a crouch on it, and a side with less than her height of it over a ledge, or over
  a gap taller than she is, she still leaps onto level. Whether her step down and her reach
  up look right to him he says on his laptop.
- Owed since 2026-12-15: "i hate how he just appears when the kitty picks a spot, and he
  just starees at me" and "he should have like a mailbag and follow after the kitty": the
  puppy now trots in wearing his mailbag, sets it down, and packs it and follows her when
  she goes, and has things of his own to do while he waits, turned from him (a look up at
  her, a scratch, lying down), which The Puppy Brings the Letters, and Her Play Stays
  holds. What's left is his word on his laptop that it no longer just appears or stares.
- Owed since 2026-12-15: whether her corners look right to him he says on his laptop.

[design]: ../../docs/design.md
