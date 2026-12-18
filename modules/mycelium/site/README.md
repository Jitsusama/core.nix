# The Mycelium Map

The realm's map, served at `http://sites.localhost:8484/mycelium/` and drawn
live from the machine's mycelium node through the local sites'
`/feed/node`. It is built on the local sites' kit by [`site.nix`][site],
which leaves this note behind.

Every cell sits where its talk puts it: talk pulls two cells together and
every cell pushes every other away. No group, hypha, machine or hub is
drawn. It was redrawn so on 12 December 2026, to a drawing Joel said yes to
that day, in the look he took for Code (the web-design skill's
`interface.md`, The Look He Accepted).

| File           | What it holds                                               |
| -------------- | ----------------------------------------------------------- |
| `site.ts`      | the page: its state, its keys and pointer, what is open     |
| `feeds.ts`     | the watches of the node, handing each reading on            |
| `model.ts`     | the node's records made into a reading, the one reader      |
| `cells.ts`     | each cell's record read into what the page holds of it      |
| `lineage.ts`   | which cell made which, as far as the node knows             |
| `forage.ts`    | a cell's forage: what it is for, and the documents it keeps |
| `looks.ts`     | his looks that wait, each under the cell that pointed him   |
| `talks.ts`     | the newest thing he said to each session, and how it stands |
| `waits.ts`     | each question waiting between two cells, and its ring       |
| `landed.ts`    | the work each cell landed today, and the cap it wears       |
| `buds.ts`      | which cells were just made, and the bud each one grows      |
| `strains.ts`   | which cells are overloaded, and the chevrons on their ties  |
| `talked.ts`    | the day's talk as the node tells it, and a moment read of it |
| `past.ts`      | a reading as it stood at an earlier moment of the day       |
| `once.ts`      | one read of the node, asked once and held by nothing after  |
| `day.ts`       | the scale of the day, at the map's other edge               |
| `playing.ts`   | the day played back: the moment drawn, and the day read     |
| `names.ts`     | what each cell is called, and its repository and tree       |
| `web.ts`       | the web of a reading: marks, pairs, makings, receptors      |
| `layout.ts`    | the web laid out whole once, by pushes and pulls            |
| `kept.ts`      | every place kept after: one that comes, one resized         |
| `placing.ts`   | the laying run in slices, and the places the page keeps     |
| `lent.ts`      | clear ground lent to a moment's cells that ended since      |
| `view.ts`      | the whole map, or in on one cell, and where its outline is  |
| `zoom.ts`      | how near the web is seen: a view moved and held in bounds   |
| `gestures.ts`  | the wheel, a pinch, a drag and a double press on the map    |
| `presses.ts`   | a press, a drag, a pinch and a double press told apart      |
| `follow.ts`    | the view that follows the keys, and what a glide owes them  |
| `seeing.ts`    | the view the map is seen in: hands, glide, follow, as drawn |
| `held.ts`      | what holds a cell: the keys once they take one, the pointer |
| `network.ts`   | the one network the map is opened on: its record, its cells |
| `keymap.ts`    | which key does what, on the map and in the outline          |
| `bare.ts`      | the map as its marks alone: its names hidden at a key, kept |
| `glide.ts`     | the view going in to a cell, closer and back out            |
| `scale.ts`     | the scale of the view's steps, at the map's edge            |
| `scene.ts`     | what is drawn of the web as it stands, lines and names      |
| `said.ts`      | which names are said, and where each stands clear           |
| `clear.ts`     | whether a place is clear for a name, and what it keeps off  |
| `grid.ts`      | the marks and lines near a box, from a grid laid once       |
| `own.ts`       | where the name the keys are on stands, the one always said  |
| `alike.ts`     | names cut to the same words, each cut to what sets it apart |
| `spots.ts`     | the spots a name is tried at, by its mark and off it        |
| `hairs.ts`     | the hair to a name stood off its mark, and what it crosses  |
| `lines.ts`     | a line knocked out round a name, and the lines as said      |
| `lit.ts`       | the lines a cell lights, read alone, the rings and chevrons |
| `paint.ts`     | the lines painted on the canvas                             |
| `dots.ts`      | a mark painted on the canvas, as the sheet draws its element |
| `layer.ts`     | one painting of the lines and one of the marks, in slices   |
| `painted.ts`   | a web past 400 marks painted from layers kept, its glide too |
| `pointed.ts`   | which painted mark a pointer is on                          |
| `stage.ts`     | the map written into the page: its marks, and what is open  |
| `labels.ts`    | the names written into the page, and an opened cell's thread |
| `made.ts`      | an element of the drawing, made                             |
| `opened.ts`    | what a cell opens to: what it asks, its ways out, the rest  |
| `rows.ts`      | an opened cell and the outline's rows as markup, bars too   |
| `walk.ts`      | how the arrows walk the marks in sight                      |
| `acting.ts`    | a press on an opened cell's act asked of the node, said back |
| `acts.ts`      | what he can do to a session, its answers too: word, key, when |
| `address.ts`   | where the address lands, what it says, what it has landed   |
| `foot.ts`      | the foot's one line, and a machine or builder in trouble    |
| `footing.ts`   | that line written into the page, its links among its words  |
| `outline.ts`   | the same cells as an outline, with balance and spend last   |
| `outlining.ts` | the outline view on the kit's walk: its folds, its drawing  |
| `tree.ts`      | the outline written into the page, and a row read back      |
| `strip.ts`     | a group's marks on its line: fitted, named, opened, walked  |
| `finder.ts`    | the find's line                                             |
| `talking.ts`   | the line he talks to a session on, said through the server  |
| `work.ts`      | new work's line, handing words to the launcher              |
| `sprout.ts`    | the link new work hands the launcher, and what it offers    |
| `page.ts`      | the page's parts, its window, and each change to that       |
| `reach.ts`     | whether the map reaches every cell, said when asked         |
| `health.ts`    | how a machine stands, and the flags the balance holds       |
| `balance.ts`   | the balance service's latest reading                        |
| `loads.ts`     | the balance drawn: a line a machine, its load on one scale  |
| `spend.ts`     | what the cells spent today, most first                      |
| `when.ts`      | each time, said against the reading's own                   |
| `words.ts`     | a cell, a machine and a builder, and the counts' words      |
| `map-check.sh` | `mycelium-map-check`, asking the page this machine serves   |
| `index.html`   | the page, its styles `site.css`, `rows.css`, `outline.css`  |
| `marks.css`    | a cell's mark wherever it is drawn: map, row, group's line  |
| `scale.css`    | the scale of the view's steps as it is drawn at its edge    |
| `day.css`      | the scale of the day as it is drawn at the other edge       |
| `loads.css`    | the balance's figure set: its columns, its bars, its inks   |
| `index.md`     | its Markdown twin, with `llms.txt` for a model              |
| `favicon.svg`  | its icon, tinted by the theme as the page is built          |
| `tests/`       | each reading tried in Node, and the page tried live         |

Many entries because a live site is flat: the sites' build ships only a
site's top-level files and the modules its TypeScript compiles to
([`AGENTS.md`][agents], Adding a Live Page), so each part the page is
made of is a file here beside the others, each decided apart from the
drawing so it can be tried alone.

## How It Is Laid Out

The web is laid out whole once, when the node has first said who talks
with whom, seeded by the cells' addresses, so the same record gives the
same picture on a reload. Each talking pair is a spring, the stronger the
pair the harder it pulls; every mark pushes every other within a reach;
the pull to the middle is weaker along the window's long side; and the web
is stretched to the window by no more than a half. A mark that talks with
no one is set in the open ground the web leaves. The whole laying is 582
steps, run in slices between frames, and the pushes read a grid as wide
as their reach, so a thousand cells lay out in about a second without
freezing the page.

After that every mark keeps its place. A cell that comes is settled alone
among the rest, by its talk where it talks with a cell drawn and else in
open ground; one that ends frees its place; a tie only changes its line;
and a window resized keeps the picture, each mark its share of the ground.
Until the node has said its ties the page draws no web: its head, its
sentence and its foot, which says it is reaching. A node too old to tell
them refuses the watch, and the foot says so once, in plain words, as a
thing that has stopped.

## What Is Drawn

- A mark for each cell, as large as the number of cells it talks with:
  filled when it is at work, hollow when it waits, small and faint when it
  talks with no one. A receptor is a square. A maker that has ended, which
  the node holds no cell for, is still a mark, a husk.
- A ring cut in two for a cell out of reach: its machine no longer
  answers, so the node says it stands `unreachable` and nothing is known
  of it until that machine does. The page drew such a cell as one that
  waits, which read as a cell at rest. Its ring is cut on one slant, by
  shares of its own length (`web.ts`'s `RING_LENGTH`, `marks.css`), so
  the cuts are as plain on the smallest mark as on the largest; it is in
  the soft ink, as large as its talk, in its place among its ties, and
  drawn so whether it talked or not. It never wears the alert's ink:
  what is wrong is its machine, whose row in the outline wears that
  once, and which the foot counts among what wants tending. Under its
  name, and to a screen reader, it is "out of reach"; opened, the line
  over its facts says since when, by the mark its record bears, and that
  it had parked where it had: "out of reach since 14:02; it had parked".
- One green line for each pair that talks, on a canvas: as wide as the
  pair is strong and as bright as the two heard each other lately. The
  node's strength has no ceiling, so each doubling of it widens the line
  alike, up to a busy hour's talk. The ties of the cell the keys are on
  are drawn in the page's tint.
- One gold curve for each making, which pulls nothing.
- A dotted line from a receptor to each cell that listens to it, faint
  and thin, and as bright as it was for the ten minutes after the
  receptor fed that cell (`web.ts`'s `heardOf`). A receptor says what its
  source asks of its person on a network of its own, `outside.<source>`,
  and every cell's record says the networks it joined, so the cells on
  that network are the ones that hear it: the one thing the node serves a
  page of who listens, with its `fed` kind, which holds a feeding for ten
  minutes. A receptor is pulled to each such cell as to one it fed, so it
  is laid beside who hears it; its lines are in talk's ink and are never
  lit as talk is. A cell that holds a sense on a unit of a receptor's
  source is told by no record a page is served, so no line stands for
  one: the node's `wanted` kind names units and no cell. Under a
  receptor's name, and to a screen reader, the map says how many cells
  listen to it, then those it fed in the last ten minutes as talk is
  said, "2 cells listen · talks with 1 cell" (`words.ts`'s `tiesOf`),
  and never that it talks with a cell that only listens.
- Rings: a cell that needs him, a cell that is stuck, and where the keys
  are, once they hold a cell.
- A small ember ring on a line for each question waiting between two
  cells (`waits.ts`), as the node's `unanswered` kind tells it: who
  asked, who owes, since when and its intent, and never what it says.
  Several questions between one pair are one ring. It is painted on the
  canvas over the lines, the line cleared inside it, just past the edge
  of the cell that owes, clear of that cell's own ring; none where the
  two marks crowd. It steps back with its line while another cell is
  open. A hold, a husk and a receptor have none. To a screen reader a
  cell says "owes 2 cells an answer" and "waits on 1 cell for one";
  opened, it says whom, two by name, and how long the oldest waited. The
  canvas says how many rings it drew (`data-rings`).
- A cap, a low dome above a mark clear of every ring it may wear, on each
  living cell that landed work on the reading's own day (`landed.ts`), as
  the node's `landing` kind tells it: when each landed and by which cell,
  never what or where. It is drawn in the mark's own strong ink, told
  from the rings by its shape. A husk and a receptor have none. To a
  screen reader a cell says "landed 3 changes today"; opened, its facts
  say how many and when the last landed. The canvas says how many marks
  wear a cap (`data-caps`), painted or not.
- A bud, a short curved hypha out of a mark's lower right edge ending in
  a round tip past every ring it may wear, on each cell the map can see
  that began less than ten minutes before the reading (`buds.ts`), by
  its own record's `since`, receptors too; none on a husk or a cell out
  of reach. It is drawn in the mark's strong ink, told from a tie by its
  curl and its round end, and the page draws again as the first falls.
  To a screen reader a cell says "just made"; opened, where no line
  names its maker and when, its facts say how long ago it was made. The
  canvas says how many marks wear a bud (`data-buds`), painted or not.
- Two small ember chevrons on each tie into a living cell overloaded
  (`strains.ts`), pointing at it, from each cell that sent it something
  this hour, as the ties' `hour` counts tell it: sixty or more from five
  cells or more, no sender counted past twelve, and four times the
  median other living cell, harness/lib/mesh/strain.ts's bar. They are
  painted on the canvas over the lines, 16 and 22 px past the cell's
  edge, clear of a question's ring; none where the two marks crowd. Each
  spans more than 5 px across (an arm of 5 px, 4 on a phone), since at
  3 px they read as dots at the whole view, not as pointing in. Round
  one cell the busiest senders' stand first, lit before stepped back, and
  a tie's whose chevrons would stand within three arms of one already
  there has none, so hundreds of senders read as many chevrons, never as
  one ember band. They step back with their line while another cell is
  open. A husk has
  none. To a screen reader, and opened, a cell says "overloaded by 75
  messages from 5 cells this hour". The canvas says how many chevrons
  it drew (`data-barbs`).
- Names only beside the cell the keys or the pointer are on, each cell
  that needs him or is stuck, and the eight busiest others; a phone names
  two and the one he is on. Marks
  first, words few and light: every name at rest is set in one light
  weight and size, in the page's full ink where its cell needs him and
  the softer where it doesn't, and says no note, since the mark's ring
  says which needs him and the foot counts them beside the key that
  walks them. Only the name the keys or the pointer are on is set
  heavier, in the page's colour, with its note and its line of facts:
  how many it talks with and, in a few words, what it says, a cell's own
  words cut at a word's end and the page's never cut, so a phrase of the
  page's longer than the room is the one word for how the cell stands. A
  name at rest is cut at a word's end to 28 characters, three full stops
  after it, and says two words or nothing: a cut that leaves one word
  and its stops is not said, but where a name's first word is longer
  than the cut holds, which has no word's end to be cut at and is cut
  inside that word sooner than never said. The one the keys or the
  pointer are on is whole, to 64. Where two or more of the names asked
  for in a view are cut to the same words, in any room one may be said
  in, each says what sets it apart (`alike.ts`): the opening they share
  goes, behind three stops, and what differs stands, so the cells of one
  piece of work never read alike; one that stands with none it was cut
  alike to is cut at its end, as any name alone is. Each is tried at
  24 spots round its mark and takes the nearest where nothing lies: no
  mark, nor the ring one wears, no other name and no line plain to see,
  which is one whose width times its brightness is half a px or more. A
  name keeps a line's room, 19 px, from every other, across and down, so
  two never read as the two lines of one name stacked under a mark, nor
  as one line where they stand in a row. And it starts by no mark but
  its own, no other within 16 px of its first letters, since a name is
  read as the mark's it starts beside; the sprig before the keys' own
  is where that one starts, and by a mark that talks with no one it may
  start, as it may lie over one. Nor does it end by one, no other
  within 24 px past its last letters, which is as far as a mark's own
  name ever stands from it: a name that ends beside a mark reads as that
  mark's. The keys' own, whole and long, may end by any. One of the
  busiest with no
  such spot is not said until the keys are on its cell, so the web's dense
  middle keeps its lines. One that needs him is said in its 28
  characters, then cut to 20, each tried by its mark before either is
  tried a short way off it, on a hair of a leader back to its mark: near
  comes before long. A hair
  runs 120 px at the most from the mark's middle to the name (`hairs.ts`),
  about what the eye follows home without tracing, and crosses nothing
  that is said: no other name, no other hair and no mark but its own; it
  does cross the web's lines, which being short keeps few, and lies on a
  wider line of the ground's colour so it is told from them. A cell that
  needs him is the one word he most needs, so its name is said though no
  such place is clear (`said.ts`'s `laidBy`): by its mark, over the
  fewest of the web's lines, at a spot that is over no mark, by no mark
  but its own and a line's room from every name; else one placed before
  it makes way, where both then stand (`madeWay`); else it stands off
  its mark on a hair, at the nearest such place (`laidOff`); and last,
  by its mark where it ends beside a mark not its own, starting by none.
  Only where there is none is it left to its ring, the foot's count and
  `n`: no name is laid over a mark, which is what the map is read by, and
  two laid over each other say neither. A phone stands no name off its
  mark, and tries each that needs him in turn till as many stand as it
  has room for; its whole web, a mark every 40 px, holds few. The
  cursor's own
  is whole where the whole of it stands clear, by its mark or on a hair,
  and else the longest cut of it that does, down to a name at rest's 28
  characters with its line of facts under it, where the two stand clear
  together, and without that line down to the 20 a name that must be
  said is cut to, sooner than lie over the web (`own.ts`); it may lie
  over a mark that talks with no one. The keys' own wins its place: it stands beside the names at
  rest where a place by its mark does, and where the only place beside
  them is off on a hair it takes the nearest clear of the web instead,
  and each name at rest within a line's room of it or its hair gives
  way, and is said again where another place holds it, keeping the spot
  it had for when the keys have gone. It takes no place from the name of
  a cell that needs him while any cut of it has one clear of those too:
  that name may have no other. Only where no cut of it stands
  clear, as on a cell of the dense
  middle, is it said by its mark over the least of the web, cut as a name
  at rest is so it hides little: the one name that is always said. A place off the mark
  is kept from one drawing to the next only while no spot by the mark is
  clear, so a hair outlives no reason for it, and a quiet name stands
  on one only where it came closer with him, or at the closest view. No
  name stands down where the ground thins out under
  the foot's line. Every line is knocked out round a name.

## A Web Past 400 Marks

Up to 400 marks (`stage.ts`'s `ELEMENTS`) the map is drawn as above: an
element a mark, and every line stroked at each drawing. That is a day's
250 marks and a fleet's 131, the drawing Joel said yes to. Past it the
page can't answer a key in time that way. At ten thousand cells and
twenty thousand ties a key took a second: each drawing wrote ten thousand
elements and stroked every line again, and the browser spends a tenth of
a second or more of its own each time every mark's element moves, steps
back or is shown. At a thousand, Return already took 88 to 106 ms.

So a web past 400 marks is painted (`painted.ts`). Its marks go on the
canvas with its lines, each painted as `marks.css` draws its element
(`dots.ts`, which says the same shapes a second time and must follow that
sheet). The lines and the marks are each painted once into a layer
(`layer.ts`) and kept for as long as nothing they are a painting of has
changed: the web, its places, the window, the view, the cell open, what
is found and the look. Where the keys are is none of those, so the keys
walking the marks paint nothing again: the lines the keys' cell lights
(`lit.ts`) are stroked over the layer's lines once for each cell, with
the rings of the questions waiting and the chevrons into a cell
overloaded. Two
layers are kept, the view
he has and the one before or the one a cell opens to.

A layer is painted in slices, 8 ms beside a drawing and 12 ms in a frame
that does nothing else, each slice read back from the canvas so the
clock counts painting and not the listing of it. Until a layer is whole
the last whole one stands in, moved to the view, and the map says
`settling`. A glide moves the layer it began on, as one painting, and
once the layer of where it goes is painted fades the one into the other,
each added by its share, so a mark and a line are exactly as they stand
at both ends and a frame of it is two paintings laid, with no line
stroked and no mark painted. A glide's first drawing, made in the key's
own turn, is left undrawn, since the one after it is the first seen; the
first seen lays the one layer; the next works out the layer of where it
goes, which at ten thousand cells is a frame's work by itself, and
paints none of it.

Only the mark the keys hold is an element then: its ring and what a
screen reader is told the keys are on, which says how many marks the map
holds (`aria-setsize`). The map is a `listbox` while a mark is held and a
`group` that takes the keys otherwise. A pointer finds a painted mark by
where it stands (`pointed.ts`), the one painted last where several lie
under it, and the map says `data-pointed` while it is on one, which sets
the hand. The soft clearings under the head and an opened cell's outline
are painted once and laid on each drawing, where each was a blur made
again.

Measured on 17 December 2026 in headless Chromium, 1440 by 900, on a
cloud machine of 48 cores, on a made-up web of 10,000 cells and 20,000
ties (`map_live.grown`): from Return to the next paint, by the browser's
own event timing, 24 to 40 ms over thirty presses with the machine
quiet, 32 the median, and 32 to 48 ms with it busy, where it had been
920 to 1,456 ms, 996 the median; and the laying of the web 35 s where it
had been 60, since open ground is asked of a grid (`layout.ts`'s
`Placed`). At 3,000 cells the median went from 356 ms to 32, and at
1,000 from 180 to 32. A web of 250 marks, drawn as elements before and
after, was 104 ms on that machine, which rasters without a graphics
card. What is still slow at 10,000 cells, and wrong:

- An arrow is 55 to 75 ms, and the first onto a cell of 800 ties 170 to
  215 ms: each is a drawing at rest, which places the names and weighs
  every line for them.
- One frame of a glide, the one that works out the layer of where it
  goes, is 50 to 100 ms late.
- The layer of the busiest cell opened takes about 280 ms of painting,
  so the map is `settling` for over half a second after its glide, and
  then changes to the exact picture with no fade.
- Every reading is a new web, so each layer is painted again, in slices;
  a find typed shows the old picture until its layer is painted.
- A screen reader is told one mark, where the outline lists every cell.
- A press that begins on a painted mark may begin a drag in a closer
  view, since a drag asks for a mark's element.
- Under a lit line lies the same line unlit, of which a quarter shows
  through at the most, where a web drawn as elements draws only the lit.
- About five paintings as large as the window are kept at rest, and two
  more in a glide.
- Nothing was measured on a browser that paints on a graphics card.

## Holding a Cell, and Letting Go

The keys hold no cell until a key or a press takes one (`held.ts`): a
first visit and a reload draw nothing ringed, no name whole with its line
of facts and no tie lit, so the web's middle is its marks and lines. A
walking key with nothing held takes the cell the page rests on, the
first that needs him, else the first stuck, else the busiest, and the
next walks from it, so he sees where the walk starts; Return goes in to
that cell, and plus goes closer about it and holds nothing. Escape lets
go: of a name being found, then, with nothing open, of the cell the keys
hold, and after that of the one network the map is opened on (below). A
press on open ground shuts what is open, and with nothing open lets go
too. The foot says "No cell held.", which a screen reader
hears. He read the map with the pointer having crossed a mark,
which kept its long name, the line under it and every one of its ties
lit until another took them, and asked how to have no selection for a
cleaner map.

The pointer holds none either. The mark it is on is drawn as the keys'
own, ringed, named and its ties lit, only while the pointer is on it;
moving off it gives the map back as the keys left it. A key pressed
meanwhile acts on that mark and so keeps it: Return goes in to it, an
arrow walks from it. A touch has no hover, so a finger points at nothing
and its tap is a press.

`m` hides every name on the map and brings them back (`bare.ts`): with
names hidden the map is its marks, its rings and its lines, at rest,
closer, with a cell open and while a name is found; the foot still
counts who needs him, and the mark the keys or the pointer are on still
says its one name, with no line of facts under it. The choice is kept
between visits where the browser keeps anything, as the theme's is, and
worn on the page's root as `data-bare`. No button stands for it: the
list of keys says it, and the foot says
each change, "Names hidden." and "Names shown.". In the outline `m` does
nothing.

## Opened on One Network

The launcher opens the map on one network, at `#network=NAME`: a
network's `name` as `mycelium networks -o json` gives it, escaped whole,
since a tree's holds a colon and slashes (`address.ts`). The map is then
that network's (`network.ts`):

- **Fitted to its cells.** The view glides as near as holds every cell
  of the network the map draws in sight, clear of the ground's sides by
  a name's width and under the head's words, and no nearer than three
  steps by key, since a view in on one mark alone shows nothing of where
  it lies (`follow.ts`'s `fitted`). A network that spans the web is the
  whole web. The view is his after that: a reading fits nothing again.
- **Every other cell and tie dimmed**, as while a name is found: a mark
  off the network is drawn at 30%, a tie with an end off it at 22%, and
  each is still there and still pressed. The network's busiest dozen say
  their names, in the soft ink.
- **The keys on its lead**, the cell the node says stands for it, where
  the map draws that one; else on no cell, as of the machines' own
  network, which holds no session. A network none of whose cells the map
  draws dims nothing.
- **Said in the foot's own line, and nowhere else.** How many of the
  cells drawn are on it, and its title, cut at a word's end as a name at
  rest is, are said in place of how many pairs talk, for as long as it
  is held, after who needs him and what wants tending, so a phone's
  line, cut at its third, loses neither: "131 cells · 9 need you · read
  14:02 · 20 on Rig The Harbour Before...". No control, line or label is
  added, and a screen reader hears it as it hears every change of the
  foot.
- **Let go a layer a press.** Escape, or a press on open ground, lets
  go of the cell the keys hold and, at the next, of the network; minus
  steps out of the closer view and then lets it go, before it goes up.
  The foot says "Every network shown.", the address goes bare, every cell
  is drawn as it stands and the view stays where it was.
- **Kept.** The address names the network while it is held, a cell
  opened taking its place until it is shut, so a reload opens it again.
  A reading that writes the map again keeps it, and follows its cells as
  the node tells them. The address changing while the page is open is
  followed. In the outline its cells lead each list, those that need him
  and each group, and every other cell stands back, its words in the
  quiet role and its mark at 45%, as what isn't on the way to an opened
  row does; Escape there, with nothing open, lets it go.
- **A name no network bears is waited on**, the web whole and the
  address kept, whether the node hasn't said its networks yet, tells
  none by the name, or told of one and stopped. Once it has said its
  networks the foot says "No network is named repo.wren." for as long
  as the wait stands. A network told then is held: fitted, the keys on
  its lead, the first time, and as it stood where it was held before,
  the view and the keys where he left them. His first act, a key, a
  press or a turn of the wheel, ends the wait and the address goes
  bare, since word that came later would aim again a view his hands
  have moved; a key held with Ctrl, Alt or the command key is the
  browser's, and so is a function key, so loading the page again
  either way keeps the name. The networks are
  watched apart from the cells, and the wait stands through a watch
  that breaks before its first answer too, since the page can't tell a
  node that refuses its networks from one slow to say them.

The node's feed passes four fields of a network's record, its `name`,
`title`, `cells` and `lead`, which are all `network.ts` reads of one
(`network-feed-passes-only-what-the-map-reads`).

## Going Closer

The map goes closer as every map does. The wheel goes closer about the
pointer, and a trackpad's pinch, which a browser tells as a wheel with
Control held; two fingers on a touch screen pinch about their middle; a
drag moves the web; a double press on open ground goes a step closer
there, where neither press let go of a network. Plus, and the
same key unshifted, goes a step of one and a half times closer about the
mark the keys are on, or the ground's middle where that mark is out of
sight; 0 shows the whole web; and minus, once nothing
is open and no name is being found, steps back out a step at a press,
going up to the sites' home only by a press of its own from the whole web.
A step by key is to the next of the view's stops (`scale.ts`): one and a
half times closer at each from the whole web, the last cut short by the
closest view, so the steps out retrace the steps in, wherever a wheel
left the view.
A step by key glides as going in to a cell does, and is there at once
where less motion is asked for; the wheel and a drag are drawn in the
frame they are heard in. One step is one glide: asked again for the view
it is going to, a glide goes on as it was (`glide.ts`), since one begun
again from where it stands slows and starts anew; a step by key ends
where the keys' mark is still in sight, so nothing has the view to aim
again; and 0 from an opened cell glides once, out to the whole web. Plus
at the closest view moves nothing, and the foot says so, "The map goes
no closer.", anew at each press as it says an arrow with nothing its
way; plus with a cell open moves nothing either, the view being in on
that cell until it is stepped out of, and the foot says that, "The map
goes no closer while a cell is open." What the foot said of a view goes
as a cell is opened or stepped out of, with the reason for it.

A press stays the page's and a drag is the map's (`presses.ts`). A
pointer held down becomes a drag once it has wandered 4 px and the web has
moved with it, so where a drag moves nothing, at the whole web or against
a view's bound, a press that wanders across its mark still opens it. A
pointer's lift is heard on the window, wherever it is let go, over an
opened cell's outline or a word at the foot as over the map, and one that
moves with no button held drags nothing. The ground wears the hand of a
drag only where one would move the view: closer, with nothing open. A
pinch on a trackpad that falls on the map is the map's whether a cell is
open or not: with one open it moves nothing, and the browser never zooms
its own page by it. On a touch screen the map takes every drag and pinch
that lands on it, so no pinch there magnifies the page: a name on the map
keeps its size however close the view, 13 px on a phone, and is read
larger in the outline, or in an opened cell's own, where a pinch is the
browser's still.

Only the view changes (`zoom.ts`): the web's places never move, and a
turn of the wheel lays nothing out. A view is from the whole web to six
times in. Closer, the web can be moved until a third of the window still
holds part of it, and the nearer the whole the less far, so going out
always ends on the whole web where it was laid. A mark grows with the
root of the view, as an opened cell's own do; a line keeps its width and a
name its size. The ground clears under the head's words, as it does while
a cell is open, so the web never runs behind them: at a desk the corner
the title's and the sentence's ink takes and the mark's line across the
top, each a soft edge's room past the words, since a clearing is half
cleared at its edge, the rest of the head's band being open ground the
web is seen in; on a phone the whole of the head.

Closer, the view follows the keys (`follow.ts`). An arrow lands on the
nearest mark in sight its way, as at the whole web. Where none in sight
lies there and the web has one past the window's edge, or under the
head's words, the keys step to the nearest of those and the view glides,
as near as it was, just far enough that the mark stands in sight with
room for its name: 240 px in from the ground's side, a quarter of a
narrow window at the most, and 48 px in from its top and its foot and out
from under the head's words. So an arrow says nothing lies its way only
where the web itself ends, and the opposite arrow comes straight back,
the view with it. The view follows wherever else the keys land on a mark
out of sight: a find and Return; stepping out of a cell that `n`, a press
or an address opened; a reading or a resized window that moves the mark
they are on. It glides as a step by key does, is there at once where less
motion is asked for, and never moves under a pointer held down, nor
while it glides: a reading that lands in a glide moves no view, and
the follow it or a resized window would have had is taken up as the
glide comes to rest, where the keys' mark was in sight as the glide
began (`follow.ts`'s `Owed`). So a window resized in a step about the
keys never leaves their mark out of sight, and a reading that lands in a
step he made by hand, their mark already out of sight, pulls no view
back to them. It follows the keys alone: a drag or the wheel that takes
their mark out of sight leaves it there until a key next lands, and
while the keys hold no cell there is nothing for a view to follow.

Closer, the web's middle stays the web's, and more is named only as the
marks part. Of the marks in sight a desk names a share that grows evenly
with the view, from the whole web's few to every one only at the closest
(`said.ts`'s `tried`), so two steps by key, two and a quarter times in,
name one mark in four: those that need him first, then those that talk
with most, and never fewer than the whole web's eight, which in a view
of few marks is all of them. A name that stood as he came closer stays
while its mark is in sight, on the ground the names stand in
(`scene.ts`'s `Came`): a view's share is of fewer marks the closer it
is, and a word he was given is not taken back as he goes closer for it.
It is placed before the view's own share, so it keeps its place where
that is clear still, and where it is not it is moved: to a hair in open
ground, or laid over the web's lines as a name that needs him is, and
never over a mark. A mark that leaves the view takes its name with it,
a step back out lets them all go, and a cell opened or a name being
found keeps them, with the spot each had, so stepping back out to the
view he had shows the names he left, each where it stood. At the closest
view every mark in sight is asked for, and a quiet one with no clear
spot by its mark may stand on a hair in open ground; one with none a
hair reaches, or within a line's room of the keys' own name, is still a
mark alone. A name the view newly shares still
stands only where its name is clear, and until the view is twice in
(`scene.ts`'s `OPEN_TO`) that is open ground alone: a name at rest keeps
off every line plain to see, as at the whole web, so none lies on a plate
across the middle's lines. Past twice in a line must be plainer by each
further time in for a name at rest to keep off it, since a name hides the
same few px of a line that runs as many times longer; the name the keys
are on, the one that must be said, is let lie so from the first. A phone
names none quietly at the whole web, and closer the share a desk does.
The view he has is kept while a cell is open,
and stepping out of the cell comes back to it; it is not in the address
and a reload shows the whole web.

How to go closer and back is said twice, and by no button. At the map's
right edge stands a scale of the view's steps (`scale.ts`, `scale.css`):
a plus, a tick for each stop with the one he is at marked, and a minus,
each a hair in the quiet ink, in the edge the ground keeps clear of
marks; closer, the ground clears under it (`zoom.ts`), so no tick ever
lies over a mark or a name. A press on a tick goes to that view, and on
an end a step that way, as its key does, and leaves the keys with the
map, where the arrows walk its marks. Tab reaches it after the map,
where it is one slider to a screen reader, "The view, step 2 of 6",
moved by the arrows, Home and End, the keys staying on it; it goes while
a cell is open, and a phone, whose two fingers pinch, draws none. And at
the foot's right "Closer" with its key says the way in, until the view
is the closest, and "Wider" with its key beside it the way back, once
the view is closer than the whole web; with a cell open the one word is
"Whole" with its key, the way back out to the whole web. One place shows
and hides the two words (`footing.ts`'s `writeNear`), the outline's
hiding of them too, so no frame of a glide still drawing brings them
back under the outline.

Opening a cell goes in to it and the cells it talks with, 1.9 times at a
desk and 1.5 on a phone; the rest recedes, the ground clears under its
outline, and the outline hangs from it by a thread.

An opened cell is set in the order the eye should meet it, on the map and
under its row in the outline alike. He read one on his fleet and found the
cell's title wrapped in a third of its row, what it asked of him the
smallest words there, and its ties, its folder and its turns as large as
the title: "text spacing issues that make less important text take over".
So:

- **Its name leads, whole**, across its outline, or across its row to a
  title's measure of 40 em, and is never cut there, since this is where a
  name cut in a row is read. It is a step larger than a row's and heavier,
  one size on the map and in the outline. On a phone it is set between
  a row's size and that one and takes two lines at the most, which hold
  a fleet's long names whole; one longer still ends there. Its age
  stands at that line's end, as on every row.
- **What it asks of him is the line under its name**, where it needs him
  or is stuck: at the reading size, upright, in the ink of who must act,
  whole in as many lines as it takes, and after it, small and soft, since
  when by the clock. Since when is said there and nowhere else. A cell
  that asks nothing has no such line and no room for one.
- **Its ways out come next**, each a word with its key, since they are
  what he does next; so Tab reaches them first. Where a narrow window
  can't hold them on a line a whole way goes to the next, its key with
  it, and the lines are balanced, so none stands alone under the rest.
- **What it is for and each plan it keeps** follow, a step smaller, a
  plan's bars in the soft ink its count is said in: nothing under the
  ways out is louder than what the cell is for.
- **What is said aside comes last, small and quiet**: a line each, at the
  small step in the soft ink, the serif. Who made it, by name, and how
  long ago. Who it talks with: the two it talks with most by name, then
  how many more, then what all its talk came to this hour; who made it
  is named on the line above and only counted here. A cell is said
  aside in its first words, twenty characters cut at a word's end as
  the map cuts a name, and whole where it is rested on, with the page's
  dot between two: each name is as wide as the words it shows, so the
  line reads as a list. Where it works: its
  repository, then its tree, a tree sprouted for new work said to its
  stamp; these are identifiers, so this line is in the mono, and in the
  soft ink, being plumbing and no one's name. Under it, tied to it, the
  folder it works in: the quietest line, one line, cut at its start
  where it is too long, since a path's end is what tells, and whole
  where the place is rested on. Each name is pressed to go there. Its
  press is its line's own box; under a finger a line that names
  something stands a target tall, so each name takes a whole target and
  no two share a px, the lines standing apart for it and nothing laid
  over a neighbour. Then how it stands, where it asks nothing: what its
  turn does, since when it has waited, what a receptor heard. Last one
  line of facts, its context and its turns.

A receptor opens to the cells that took what it heard and a husk to the
cells it made, each a cell's row, set as one that asks nothing is at
rest in the outline: its own mark, its name light at the reading size,
and small and aside what that cell does, in the ink of who must act
where it asks; in the outline what it asks stands under its name, on two
lines at the most, in the words' ink, as every row that asks does there.
That they took what the receptor heard is said once, in the fact under
them. Who listens to a receptor is one line said aside, over that
fact: "heard by", the first two by name, each leading to its cell, and
the rest counted, its mark a dotted line as the map draws one.

The outline is as wide as its window gives it and never as wide as its
words: 40 rem where there is room beside the cell, the room there is where
that is less, never under 33 rem at a desk, and the page sets it so
(`view.ts`'s `wideOf`). A plan's row and a line said aside are each one
line. A plan's bars and count are never cut; its title is cut where it
doesn't fit. Whatever the page cuts at rest it cuts at a word's end, one
way: each word is a box of its own (`rows.ts`'s `worded`), which the line
shows whole or not at all, the ellipsis where the first one hidden began;
only a word wider than the line by itself is cut inside. On a line of
one, a stop that ends a word, a comma or a colon, stands in the next
word's box, so no cut ends on it; and a text is given a box for each of
its first 48 words and one for the rest, since a peer writes these words
and no line shows more. So are a plan's
title, what a cell is for on its two lines (`lined`), and in the outline
a row's name and what it asks, each on two lines. Two names said aside, cut to their first
words already, stand whole on a desk's line; where a line is still too
short the last gives way first, by the layout, so the room a cut leaves
is at the names' end and never between two. On a phone the names keep
one line and what follows them, how many more and what their talk came
to, is set under them; a place breaks between its repository and its
tree and nowhere else, and a part too long for its line even so is cut
at its start, as the folder under it is. The line of facts
breaks between two facts and inside none, and no line of it starts or ends
on the dot between two: the dot is a space that draws it, and a space at a
line's break is gone. A screen reader is given the space and the dot as
the eye is, so two facts are never read out as one word. The outline ends
over the foot's line as that line stands, measured each time, so a foot
wrapped to two lines or three is never under it; one taller than that
room scrolls inside itself.

What a cell is for, and its plans, are its forage's (the node's `forage`
kind, read in `forage.ts`), which the node serves only for the cells of
the machine at hand that work on a hypha, so a cell of another machine, or
one on no hypha, says neither and leaves no room for them. They came here
on 12 December 2026 from a page of their own at `/forage/`, which went.

- Its purpose is the first sentence of its hypha's Summary, after its
  ways out. A hypha may write a paragraph there, so the page cuts it at two
  lines, as `mycelium forage` cuts it in a terminal; its whole text stays
  in the page, up to the node's own 280 characters.
- Each document it keeps is a row, plans first, then research, briefs and
  reports, as its forage lists them: its title, a bar for each step, the
  ticked ones filled, and its kind and count in the mono, as
  `plan · 7 of 12 steps`. The bars and the count say steps and nothing
  more, never that a plan is done nor a share of it, since a plan in build
  can have every step ticked. One with no steps says its kind alone. A
  strip draws twenty bars at the most: a plan of more draws twenty, filled
  in its share, with one ticked step still a bar and one left still a gap.
  Past seven documents, six are rows and the rest are counted.
- Both are its hypha's own words, a stranger's: written as text, never as
  markup, and marked `data-said-by`, so the page's checks read them as
  quoted and not as its own; the purpose is a `blockquote`, since a
  paragraph of the page's own standing there would be the page explaining
  itself. Neither is a stop for the keys or for Tab: a
  plan has no page to lead to.

A cell a steer reaches is offered Talk first, at `t`, but one that asks
him, which reads no talk while it asks. Talk opens a line under the head
that names the cell (`talking.ts`); Return says his words to its session
as the sites' server writes a talk, from him, and Escape says nothing.
Over everything else the cell keeps stands the newest thing he said to it
(`talks.ts`), as the agents daemon tells it on a feed of its own (`agents`,
the `talks` kind): his words, and how they stand in Talk's own words, or
what the session said back, each written as text. Only this machine's
sessions have any, and a machine with no such feed or daemon says none.

Under that stand the looks it pointed him at that still wait
(`looks.ts`): his look list, as the to-do daemon tells it on a feed of its
own (`to-do`, the `look` kind), which a machine with no such feed or daemon
just says none of. Each is a row of words, its title and what it says
happened, or else why it matters: a session's words, written as text and
marked `data-said-by`. A look leads nowhere from here, since only his
launcher opens or clears one, and the page never follows where it points.
The foot counts them, "2 looks wait", after who needs him, and that leads
to the first cell that holds one. A look whose cell isn't on the map, as
one ended on another machine, is shown nowhere and not counted.

On a phone the outline hangs under its cell, and one taller than the room
there scrolls inside itself, down to its facts, rather than rise over the
cell it hangs from; its ways out are in sight before anything is scrolled.

With a cell open the arrows land only on those of its own a person can
see: one the map pushed off the window as it went in, or that lies under
the outline or the head's words where the ground is cleared, is passed by,
though a find or its address still goes to it and the arrows walk on from
there.

Machines and builders are not drawn. Those in trouble are counted in
the foot's line, in one quiet phrase, "1 machine wants tending", which
opens the outline at the first of their rows and says each by name with
why where it is rested on, so the foot stays one line. The line is quiet
whole: how many need him and how many want tending are counts in its own
ink, since each cell says how it stands by its mark's ring and each
machine by its row; a lent machine's name of 37 characters and why, in
the ink of trouble, was most of the foot and the loudest words on the
page. A machine that isn't answering and holds no cell is no trouble: a
lent machine whose time ran out stays in the node's record. The realm out of
balance is one word beside it, which opens the outline at its Balance
row. The realm's balance and what was spent today are the last two rows
of the outline, closed, each opening in place.
Those two rows and that word are not in the drawing Joel said yes to: no
other page says either yet, so they stay here until one does. The foot's
line never cuts what it says at a desk: what one line can't hold wraps to
a second and a third, inside the room the map leaves it. The dot between
two of its parts, as between two of an opened cell's facts, is drawn by a
space of its own (`rows.ts`'s `part`, `rows.css`'s `.sep`), the one place
a line may break between them; a space at a line's break takes no room,
so the dot goes with it, and no line starts or ends on a dot, whatever the
width, with no script measuring a line. A part that is pressed is kept
whole. The words at the
foot's right stand on the line's first line and are a line tall, their
press still a target's, so a second line runs on under them and a part too
long for the room beside them lies under no word. What the page says of
an act, "Names hidden." or that the keys let go, takes the place of how
many pairs talk until the next act (`foot.ts`), so a fleet's line that
counts what wants tending and says the realm is out of balance is still
one line at a desk with it said. A window under 1024 px
leaves out the pairs and when it was read, as a phone's does, each with
the dot before it, so a fleet's line stands beside the words at its
right in two lines at the most, down to 640 px.

## The Day Played Back

The map can be drawn as it stood at any ten minutes of today. At its
left edge, in the edge the ground keeps clear of marks as the scale of
the view's steps has the right, stands a scale of the day (`day.ts`,
`day.css`): a hair for each hour since midnight, the first at its
foot and every sixth longer, so it grows through the day and now is its
head; a whole day is as tall as the other scale. The moment drawn is a
short stroke in the page's ink, at rest on now. A drag down it goes
back through the day and the map follows; its head is now again. `[`
and `]` go ten minutes earlier and later, `{` and `}` an hour,
from any moment and from now. Tab reaches the scale after the map,
where it is one slider to a screen reader, "The day, 14:10", which the
arrows move ten minutes, Page Up and Page Down an hour, Home to
midnight and End to now. The title's turn says the moment in place of
"Now", the foot says "as it stood at 14:10" where it says when it was
read, and beside the stroke the time is said while an earlier moment is
drawn, or the pointer or the keys are on the scale. Escape, with no
cell and no network held, comes back to now, and so does minus, as its
last layer before it goes up.

A phone's edge has no room for a press, and the system takes a swipe
from it, so there the same scale lies on its side, across the window
over the foot's line, where a thumb reaches it and it covers nothing of
the map: midnight at its left, a hair for each hour and the stroke at
the moment drawn, its time said over it. A whole day is as wide as the
window's ground at a whole number of px an hour, 15 of them at 390 px
wide (`day.ts`'s `pitchAcross`), and the scale is 44 px tall under a
finger, in a band the ground gives up to it: a phone's ground ends that
much higher (`layout.ts`'s `groundOf`), and the map thins out over the
band as it does over the foot at a desk. A press or a drag along it goes
through the day, and its right end is now again, as is a press on open
ground with nothing else held. It is still one slider to a screen
reader, said to lie across. Ten minutes are 2.5 px apart there and a
phone has no key to step by, so a finger lands within some twenty
minutes of the moment it meant, and the title says where it landed. The
outline, which lists a moment once it is shown, has no way in by touch
yet: its key is a desk's.

What is drawn of a moment is only what the node's record says of then,
from no log of the page's (`past.ts`, `talked.ts`):

- **The cells that were there:** each living cell from when its record
  says it began, or from its first talk of the day where it began again
  since. A cell that has ended since has no record now: it stands from
  its first talk of the day to its last, named by its address alone.
- **The ties, their hour and their strains:** the node folds the day's
  messages into spans of ten minutes when it is asked (its `talked`
  read): which pairs talked, how many messages each end sent the other,
  how strong the pair stood at the span's end, and who waited on whom
  for an answer. A tie at a moment is its pair's last span by then,
  faded to the moment as the node fades one; what each end sent in the
  hour before is the six spans before, so a cell overloaded then wears
  its chevrons then. The node folds only the day before the ask, so a
  tie in the earliest spans reads a little weaker than it stood.
- **The questions waiting** at the end of those ten minutes, each a
  ring; **the caps**, for work landed by then on that day; and **a
  bud** on a cell made in the ten minutes before.
- **Not how a cell stood.** What a cell asked, whether it was stuck and
  what its turn did the node keeps of now alone. A cell that sent a
  message in the ten minutes drawn is filled, as at work, every other
  hollow, and none is ringed as needing him. The foot still counts who
  needs him and which looks wait as of now, since those are his to act
  on now, and `n` comes back to now to open the next, in the map and in
  the outline.
- **Not a receptor's feedings,** nor his looks and talks, which are of
  now alone.

Nothing moves as the day is played. A moment's web is drawn on the
places the web keeps now (`placing.ts`): a cell that has ended since
is lent a place beside them, once, and the web's own places stand as
they were when it is now again. An earlier moment is drawn of the
reading as it stood when he left now, so no reading that arrives
meanwhile moves anything under it either.

An earlier moment reads as calmly as now, though a busy day ends more
cells than live (`lent.ts`). On 18 December 2026 his realm held 484
living cells and 824 that had ended since and talked that day, 116 to
146 of them at any moment, most of which had talked with the few cells
most talk passes through. The web as it stands now has left no room
there. Settled by the middle of who each talked with, as a cell that
comes now is, they lay over the marks in the web's middle and over each
other: six hours back 162 of 530 marks overlapped another, where now
none does. So each is lent the clear ground nearest that middle, on
rings walked outward from it:

- **Clear of every mark the web holds now,** by twice the gap the
  marks laid out part by (8 px at a desk), so what is lent reads as the
  web's open edge and not as more of its packed middle. On that day the
  marks of a moment three, six and eight hours back stood as far from
  their nearest as now's do, 9.7 to 10.6 px at the median for now's 9.3,
  with none overlapping, and the web's middle held as many marks as now.
- **Clear of every other lent a place that stood while it did.** A cell
  ended since stood from its first talk of the day to its last
  (`past.ts`'s `endedOf`), and two that never stood at one moment are
  never drawn together, so the ground about a busy cell is lent again
  and again through the day rather than once, and a cell of the morning
  stands as near who it talked with as one of the evening.
- **A maker that has ended** is a husk the web holds now, drawn at
  every moment: it stands throughout, whenever it last talked.
- **One that talked with no mark placed** rests in open ground, as a
  mark that talks with no one does; those that talked with a mark placed
  are lent their places first, so most have one to stand by.

Lending the day's 796 marks costs about a tenth of a second, where
settling them had cost five, so past a handful they are lent in slices
between frames, as the first laying is, and drawn once the last has its
place; a place once lent is lent again as it was while the window
stands, so only the first step back pays. A step then costs what a
reading does. What is still wrong: a cell ended since that talks again,
in spans read after its place was lent, keeps that place though it may
now have stood while another lent the same ground did.

The day is read from the node once, as the scale is first moved, by one
ask over the sites' server that nothing holds after (`once.ts`), and
after a minute a further step asks only for the spans since. The foot
says "Reading the day from the node." until it answers, and where the
node tells no day's talk, as an older one doesn't, why the day can't be
played, the map left at now.

A cell opens at an earlier moment as it does at now, by Return or a
press on its mark, and says how it stood then: its ties, the questions
it waited on and was waited on by, and its age, each of the moment
drawn (`opened.ts` reads the moment's web). It offers no act, since
what a cell is asked to do it does now: a reading of then says it is
one (`past.ts`), and Talk, a pick and every steer wait for now. Playing
the day with a cell open keeps it open, saying each moment in turn,
until a moment it wasn't there shuts it.

The outline lists the moment shown, as the map draws it (`outline.ts`).
A screen reader reads the map through the outline alone, so an outline
kept to now would leave the day unread to whoever reads that way. Turning
to it keeps the moment, and the brackets and braces play the day in it:

- **The cells that were there, folded as they stood then:** at work
  those that said something in the ten minutes shown, waiting the rest,
  and the receptors. A cell that has ended since is a row by its address.
- **Nothing the node keeps of now alone:** no row of a cell that needs
  him, since none stands so in a reading of then, no machine in trouble,
  no Balance and no Spent today. An outline of now with a troubled
  machine and one of this morning without it differ by what the node
  keeps, not by what was so.
- **The moment is said where the map says it,** in the title's turn and
  at the foot. The scale stays hidden over the outline: the edge it
  stands in is where the rows' marks and the cursor's sprig are.
- **Escape and minus come back to now** as on the map, as the last
  layer each steps out of: after a row open, a name being found and the
  network held. The left arrow steps out as Escape does.
- **A row opens as a cell does on the map at that moment:** how it
  stood then, and no act.

## The Outline

The same cells as rows are walked by the kit's walk
(`modules/local-sites/kit/walk.ts`), as Code's outline is, so the two
answer the same keys the same way: j, k and the arrows step a row, Home
goes to the first and End and G to the last, Return opens the cursor's row
in place or shuts it, the right arrow opens it, and minus, the left arrow
and Escape step out a level. One row is open at each level; a fold opens to rows at
its own level and stays where it is. A row opened low in the window is
scrolled into it whole, all it holds with it, and one taller than the
window from its own line down (the kit's `arrive`). The walk holds where the reader is
and what is open; `outlining.ts` hands it the drawing, what a fold's press
does, the mark that fades on a row as another opens, and what stepping out
does with nothing open, which lets go of a name being found. Two things
are the map's own: h and l are its left and right arrows, as on the map;
and g is the key its window's way out wears on an opened cell, as the
drawing has it, so here g goes to no first row. The cursor's sprig is the
kit's file, masked from `outline.css`.

The outline reads as the map does: marks first, words few and light. He
read his fleet in it and found it not very nice: a cell's title cut at 45
letters beside half an empty row while what it asked wrapped and was cut
beside it; three voices of type, a bold serif title, a machine's name in
the mono and tracked mono capitals for a fold; nothing of the map in it,
so 118 of 122 cells were a number behind a chevron; a machine's whole
name the heaviest thing on the page; and each age far off its row. So:

- **One grid, on one measure.** The list is 46 rem wide at the most, the
  column every redrawn page reads in, set from the page's edge as the
  title is (`outline.css`). Every mark stands on one vertical line and
  every first letter on the next, a mark's column in; a machine's name
  ends on a third; and every age ends on the measure's far edge, a row's
  inside a thing open too. Each line is its own grid of those columns,
  the last two as wide as what they hold, which is set to one width. A
  row's room is inside it, so two rows' words stand as far apart whatever
  each holds: one rhythm between entries, and a wider one, a group's
  room, between the three things the list holds, what needs him, the
  groups and the two quiet rows, and before a group that follows the
  cells another lists.
- **A cell that needs him is one entry, read down.** Its mark is the
  map's own, ringed in the ink of who must act, or of trouble where it is
  stuck. Its name is whole on a line in the page's reading face, wraps to
  a second before it is ever cut, and is cut only there, at a word's end
  (`rows.ts`'s `lined`). Under it, on the name's edge, what it asks:
  between the small step and the reading size, lighter, upright since it
  is read, in the words' ink, on two lines at the most. The ring wears
  the colour and the words none. Its age is small, in the mono's figures,
  on the name's first line.
- **One voice.** Every name and every sentence is in the reading face;
  the mono is for figures and a machine's name: an age, a group's count,
  what a cell spent, a machine. A group's name, and the two quiet rows',
  is the serif's italic in sentence case, as the head sets its turn.
- **A group shows its cells as marks.** Its line is its name, how many
  cells it stands for, a figure, the word kept for a screen reader, and
  after that a mark for each cell, in the order the group lists them,
  drawn as the map draws its own by the same roles (`rows.ts`'s `marked`,
  `outline.css`): filled at work, a ring where it waits, faint where it
  talks with no one, a square for a receptor, ringed where it needs him.
  They stand on one line, 12 px apart; those the line has no room for
  are hidden and counted at the strip's end, `+37` (`strip.ts`'s `fit`,
  again whenever the outline is written or its width changes). A mark is
  the cell. The pointer on it, or the keys, rings it and says its name
  beside it, in the page's colour on the ground's own, as the map names
  the mark he is on, and only while he is: after the mark where the
  window has room, else before it. A press, or Return, opens that cell:
  under its group's line, alone, while the group is shut, since a group
  opened for one cell would list eleven others; where it is listed, once
  the group is open, the rest of a long list unfolded for it
  (`outlining.ts`'s `pick`, `outline.ts`'s `foldOf`). Escape shuts the
  row, and again lets the cell go, the cursor back on its group's line;
  minus does the same, a layer a press. Tab on a group's line goes to its
  marks, which are no Tab stops of their own: there the arrows and h and
  l step from mark to mark, Home and End go to the first and the last,
  Return opens, Escape or Shift and Tab give the keys back, and any other
  key of the page's answers as on the line, the keys going back to the
  outline with it. A reading that writes the outline again leaves the
  keys on the mark they were on (`strip.ts`'s `fit`). A mark is a link
  to its cell's own address, named to a screen reader as its mark on
  the map is. The strip lies over its group's line and takes no press
  but on a mark, so the line is pressed at its name and wherever no
  mark stands. Under a finger a mark takes no press either, being too
  small for one and saying no name first: the whole line opens its
  group. A reading that moves a picked cell to another group moves its
  row under that group's line, where Escape and minus let it go as
  before. A picked cell that asks meanwhile is a row of its own, in
  no group: its open row stays open through the ask and back under a
  group's line, whatever group is opened or shut meanwhile, and is
  picked no more the moment it is shut. No chevron is drawn: every
  row of the outline opens, and nothing else says a fold does.
- **The cells out of reach are a group of their own**, "Out of reach",
  the first of the groups, under the row of the machine that no longer
  answers: never among "Parked", as if someone had parked them, nor
  among "Waiting". Each cell is in one group or needs him, so the
  groups' counts and the entries come to the cells there are.
- **Opened, a group lists its cells a line each**: mark, name, the
  machine it is on, and its age. One that asks nothing is named lighter
  than one that needs him, in the words' ink, and draws no phrase: its
  mark and its group say how it stands, and what it says is kept for a
  screen reader. Its name wraps to a second line where one can't hold
  it, since no row is cut while it has room to wrap: the one place this
  parts from a line a cell.
- **A machine's name is quiet and short**: the mono at the small step in
  the soft ink, eight characters wide. Where it is longer it is cut at
  its start and keeps its end, which tells one machine from the next:
  its line is set from the right and the name set apart from that
  direction (`rows.ts`'s `machineSaid`), whole in the markup, so a screen
  reader hears it whole, and whole where it is rested on. A machine's or
  a builder's own row leads with why it wants tending, the page's own
  words in the reading face, never cut, its mark in the alert's ink, and
  its name ends on the far edge; opened, its name stands whole under
  those words, over its cells and its facts.
- **On a phone** the grid is the same, a column fewer: a cell's machine
  goes under its age, the two on one edge, so a name has the line's room
  and every row of a group is two lines; a group's line shows the marks
  it has room for and counts the rest.

A cell's row inside an opened machine, and one a receptor fed, is a
cell's row: one that asks says it under its name, in the words' ink. A
row of what was spent today says what its cell spent where a machine
would stand, a figure in the mono ending on the far edge. An opened
cell's row is its name, whole across the row, and its age; what it asks
is the line under it (above). What a row holds once open stands a column
in, on the names' edge. The row that counts the rest of a long list is
one more row of that list.

The balance is drawn (`loads.ts`, `loads.css`). Closed, its row says one
short sentence: "even", or what is uneven in the fewest words, each kind
counted and never the flags joined, as "1 machine over its share, 1
stale". He opened it on a fleet where one machine was over while fifty
had room, which is a flag for each of the fifty, and read every flag's
sentence joined in the alert ink down a column. Opened, it is a figure a
reader takes in at a glance:

- **A line a machine** that takes work, on the words' edge: its name in
  the mono; a thin bar of its load against its room, the room a hairline
  as long on every line and the load a heavier rule on it, so one scale
  runs down the figure; then its load as a percentage and its cells busy
  and idle, each figure ending on its column's edge.
- **The machine that is over** is marked by its bar's ink and the one
  word "over". The alert ink is for that mark and nothing else, never
  for a sentence.
- **What is held of a machine** stands under its line in the quiet ink,
  a flag a line, wrapped by the page's measure: a machine over is said
  once, with the one machine that has room or how many do. What is held
  of the realm, or of a machine with no line, is a sentence under them
  all.
- **Twelve lines at the most**, unless more are marked: those over, then
  those something is held of, then the most loaded. The rest are counted
  with the most any of them is loaded, and those that take no work
  apart, in the row's line of facts, which ends on when it was read,
  said once.
- **On a phone** a machine's name takes a line of its own, whole, and
  its bar and figures the line under it.
- **A screen reader** hears each line as words, "skiff, 62 of 100, over
  its share, 3 cells busy and 12 idle", and none of what is drawn; the
  sentences under a line are read as written.

A machine's name and a flag's word are the node's, a stranger's: each is
set as text. A realm the balance service doesn't read keeps its one
quiet sentence and draws no figure.

## What the Page Says to a Test

- `#web` is the map, `data-map`, its `data-state` `settled` once a
  drawing has come to rest and `gliding` while the view moves, and of a
  painted web `settling` while it is at rest with its painting still
  going on; its `data-pointed` is there while a pointer is on a painted
  mark; its
  `data-marks` how many marks it drew, and its `data-closer` how many
  times in the view he has of the web is, to two places, absent at the
  whole web and kept while a cell is open, since stepping out comes back
  to it. It is a listbox, and takes the keys, once it holds a mark.
- Each mark is a `g[data-key="c:<address>"]` with `data-level="cell"`,
  an `option` named by what it is; `data-here` is on the one the keys
  hold or the pointer is on, on none while neither is on a mark, and
  `data-within` on those of an opened cell's own the arrows
  reach, the ones in sight; the rest of its own are the marks without
  the class `recedes`. Past 400 marks only the mark the keys hold is
  such an element, its `aria-setsize` how many marks the map holds, and
  the map a `group` while none is held.
- `#lines` is the canvas, `data-lines`: its `lines()` answers every
  line as a polyline of `{x, y}` in the viewport's CSS px, a line knocked
  out round a name said as two; `data-strokes` is how many it painted and
  `data-paint-ms` how long the last painting took.
- Each name is a `text[data-name]`, and the hair to one stood off its
  mark a `line.hair`, which takes no pointer; a part of the foot's line
  or of the facts' is a `.part`, and the dot drawn between two a `.sep`,
  no wider than nothing where a line breaks there; the foot's words for
  the view are `#near-way` and `#far-way`; the scale of the view's steps
  is `#scale`, a slider, each tick an `i[data-step]`, the one he is at
  of the class `at`, and its ends `span[data-by]`; the scale of the day
  is `#day`, a slider whose `aria-valuetext` is the moment drawn or
  `now`, as tall as the day has run at 8 px an hour, its hours'
  hairs painted and no element, the moment its `.at` holding the time
  as its `.when`, of the class `past` while an earlier moment is drawn,
  when the root says which as `data-past`, an ISO time, and the title's
  `em` says it; the
  opened cell's outline is
  `#opened`, what it asks its `.ask`, of the class `asks` or `alert`,
  holding since when as its `.since`, what it is for its `.for`, and a
  document's row the `.kid` holding a `.steps`, whose `.bars` draw a
  `.ticked` path of one closed shape a ticked bar and a second path of
  the rest, and whose `.count` is the words; a line said aside is an
  `.aside` of the class `made`, `talk`, `heard` or `place`, the words that
  lead it
  and what it names its `.named`, each thing it names an `a`, the dot
  between two of them a `.sep-said`, what follows them its `.rest`, a
  place's repository and its tree each a `.part`, its `title` its folder
  and its `.folder` that folder said under it; each word of anything the
  page may cut is a `.w`, and words kept to two lines are a `.wrap`
  inside what says them; how a cell that
  asks nothing stands
  is the `.fact.stands`, and each fact a `.part` of the `.fact` after it;
  an opened cell's row in the outline is of the class `whole`, and a row
  that asks or tells of trouble of the class `needs`; the machine a
  cell's row names is its `.on`; a group's marks are the `.cells` after
  its line, each an `a[data-cell]` of the class its cell is drawn in,
  those its line has no room for `hidden` and counted in its `.rest`;
  the name said beside the mark he is on is the `.beside` after the
  outline, made when a mark is first named; the outline view is
  `#outline`, a tree, shown
  while the root says `data-view="outline"`; the foot's line is `#asof`,
  the page's one live region.
- The root says `data-bare` while the map's names are hidden. The
  balance's figure is the `.loads` under its row, a machine's line a
  `.load`, of the class `over` where it is, holding its words for a
  screen reader as a `.sr`, what is drawn of it in a `.seen` hidden from
  one, its name the `.name`, its bar the `.bar` whose `.held` path is its
  load, each figure an `.n`, its one word the `.word`, and each sentence
  held of it a `.why`; a sentence of the realm is a `.note`.
- Opened with `?reach`, the page writes whether it reaches every cell on
  the root as `data-reach` (reach.ts), which `mycelium-map-check` reads.

[agents]: ../../local-sites/AGENTS.md
[site]: ../../local-sites/site.nix
