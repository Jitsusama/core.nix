# The Mycelium Map

The realm's map, served at `http://sites.localhost:8484/mycelium/` and drawn
live from the machine's mycelium node through the local sites'
`/feed/node`. It is built on the local sites' kit by [`site.nix`][site],
which leaves this note behind.

Every cell sits where its talk puts it: talk pulls two cells together and
every cell pushes every other away. No group, quest, machine or hub is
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
| `names.ts`     | what each cell is called, and its repository and tree       |
| `web.ts`       | the web of a reading: marks, pairs, makings, receptors      |
| `layout.ts`    | the web laid out whole once, by pushes and pulls            |
| `kept.ts`      | every place kept after: one that comes, one resized         |
| `placing.ts`   | the laying run in slices, and the places the page keeps     |
| `view.ts`      | the whole map, or in on one cell, and where its outline is  |
| `zoom.ts`      | how near the web is seen: a view moved and held in bounds   |
| `gestures.ts`  | the wheel, a pinch, a drag and a double press on the map    |
| `presses.ts`   | a press, a drag, a pinch and a double press told apart      |
| `follow.ts`    | the view that follows the keys, and their steps past it     |
| `glide.ts`     | the view going in to a cell, closer and back out            |
| `scene.ts`     | what is drawn of the web as it stands, lines and names      |
| `said.ts`      | which names are said, and where each stands clear           |
| `spots.ts`     | the spots a name is tried at, by its mark and off it        |
| `hairs.ts`     | the hair to a name stood off its mark, and what it crosses  |
| `lines.ts`     | a line knocked out round a name, and the lines as said      |
| `paint.ts`     | the lines painted on the canvas                             |
| `stage.ts`     | the map written into the page: marks, names, what is open   |
| `opened.ts`    | what a cell opens to: its purpose, rows, facts and ways out |
| `rows.ts`      | an opened cell and the outline's rows as markup, bars too   |
| `walk.ts`      | how the arrows walk the marks in sight                      |
| `address.ts`   | where the address lands, and what it says as a cell opens   |
| `foot.ts`      | the foot's one line, and a machine or builder in trouble    |
| `footing.ts`   | that line written into the page, its links among its words  |
| `outline.ts`   | the same cells as an outline, with balance and spend last   |
| `outlining.ts` | the outline view on the kit's walk: its folds, its drawing  |
| `tree.ts`      | the outline written into the page, and a row read back      |
| `finder.ts`    | the find's line                                             |
| `work.ts`      | new work's line, handing words to the launcher              |
| `sprout.ts`    | the link new work hands the launcher, and what it offers    |
| `page.ts`      | the page's parts, its window, and each change to that       |
| `reach.ts`     | whether the map reaches every cell, said when asked         |
| `health.ts`    | how a machine stands, and the balance in words              |
| `balance.ts`   | the balance service's latest reading                        |
| `spend.ts`     | what the cells spent today, most first                      |
| `when.ts`      | each time, said against the reading's own                   |
| `words.ts`     | a cell, a machine and a builder, and the counts' words      |
| `map-check.sh` | `mycelium-map-check`, asking the page this machine serves   |
| `index.html`   | the page, its styles `site.css`, `rows.css`, `outline.css`  |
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
- One green line for each pair that talks, on a canvas: as wide as the
  pair is strong and as bright as the two heard each other lately. The
  node's strength has no ceiling, so each doubling of it widens the line
  alike, up to a busy hour's talk. The ties of the cell the keys are on
  are drawn in the page's tint.
- One gold curve for each making, which pulls nothing.
- A dotted line from a receptor to each cell it fed in the last ten
  minutes: the node's `fed` kind is its one record of a cell taking what a
  receptor hears.
- Rings: a cell that needs him, a cell that is stuck, and where the keys
  are.
- Names only beside the cell the keys are on, each cell that needs him or
  is stuck, and the eight busiest others; a phone names three. A name at
  rest is cut at a word's end to 28 characters, three full stops after it;
  the one the keys or the pointer are on is whole, to 64. Each is tried at
  24 spots round its mark and takes the nearest where nothing lies: no
  mark, no other name and no line plain to see, which is one whose width
  times its brightness is half a px or more. One of the busiest with no
  such spot is not said until the keys are on its cell, so the web's dense
  middle keeps its lines. One that needs him is always said: with no
  clear spot by its mark it stands at the nearest clear place off it, out
  to the web's edge, on a hair of a leader back to its mark, and only
  where even that fails does it lie by its mark over the least of the
  web, which a phone, with no edge to stand it at, leaves unsaid. The
  cursor's own is whole where the whole of it stands clear, by its mark or
  off it on a hair, and else the longest cut of it that does; it may lie
  over a mark that talks with no one, and the names that stand give way
  to it. No name stands down where the ground thins out under the foot's
  line. Every line is knocked out round a name.

## Going Closer

The map goes closer as every map does. The wheel goes closer about the
pointer, and a trackpad's pinch, which a browser tells as a wheel with
Control held; two fingers on a touch screen pinch about their middle; a
drag moves the web; a double press on open ground goes a step closer
there. Plus, and the same key unshifted, goes a step of one and a half
times closer about the mark the keys are on, or the ground's middle where
that mark is out of sight; 0 shows the whole web; and minus, once nothing
is open and no name is being found, steps back out a step at a press,
going up to the sites' home only by a press of its own from the whole web.
A step by key glides as going in to a cell does, and is there at once
where less motion is asked for; the wheel and a drag are drawn in the
frame they are heard in. Plus at the closest view moves nothing, and the
foot says so, "The map goes no closer.", anew at each press as it says
an arrow with nothing its way.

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
motion is asked for, and never moves under a pointer held down. It
follows the keys alone: a drag or the wheel that takes their mark out of
sight leaves it there until a key next lands, and while no hand has put
the keys anywhere, a reading that rests them on another cell moves no
view.

Closer, more is named: the busiest others tried are four times as many
for each time closer, of those in sight, and from three times in every
cell in sight is, each still only where its name stands clear. A name
hides the same few px of a line however near the view, and the line runs
as many times longer, so a line must be that many times plainer for a
name to keep off it there. The view he has is kept while a cell is open,
and stepping out of the cell comes back to it; it is not in the address
and a reload shows the whole web. At the foot's right one quiet word says
it can be done, "Closer" with its key, and once the view is in on
anything, a cell or the web, "Whole" with its key in its place: a second
word beside it would wrap a desk's foot to two lines.

Opening a cell goes in to it and the cells it talks with, 1.9 times at a
desk and 1.5 on a phone; the rest recedes, the ground clears under its
outline, and the outline hangs from it by a thread: its name, what it
says and when; what it is for; a row for each plan it keeps; a row for who
made it, for its strongest tie, for how many more it talks with and for
its repository and tree; a line of facts; and its ways out, each a word
with its key.

The outline is as wide as its window gives it and never as wide as its
words: 40 rem where there is room beside the cell, the room there is where
that is less, never under 33 rem at a desk, and the page sets it so
(`view.ts`'s `wideOf`). Its name wraps inside it to two lines and is cut
there. What it says is whole under its name, however long, since this is
where a thing cut in a row is read. Each row is one line: its mark, what
it names, cut at its end where it doesn't fit, and what it says of that,
ending on the outline's far edge. A plan's bars and count are never cut;
its title is. A folder is cut at its start, so its last parts show: its
line is set from the right, and the layout does the cutting, no script
counting characters. The line of facts breaks between two facts and
inside none. The outline ends over the foot's line as that line stands,
measured each time, so a foot wrapped to two lines or three is never
under it; one taller than that room scrolls inside itself.

What a cell is for, and its plans, are its forage's (the node's `forage`
kind, read in `forage.ts`), which the node serves only for the cells of
the machine at hand that work on a quest, so a cell of another machine, or
one on no quest, says neither and leaves no room for them. They came here
on 12 December 2026 from a page of their own at `/forage/`, which went.

- Its purpose is the first sentence of its quest's Summary, under its
  name. A quest may write a paragraph there, so the page cuts it at two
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
- Both are its quest's own words, a stranger's: written as text, never as
  markup, and marked `data-said-by`, so the page's checks read them as
  quoted and not as its own; the purpose is a `blockquote`, since a
  paragraph of the page's own standing there would be the page explaining
  itself. Neither is a stop for the keys or for Tab: a
  plan has no page to lead to.

On a phone the outline hangs under its cell, and one taller than the room
there scrolls inside itself, down to its ways out, rather than rise over
the cell it hangs from.

With a cell open the arrows land only on those of its own a person can
see: one the map pushed off the window as it went in, or that lies under
the outline or the head's words where the ground is cleared, is passed by,
though a find or its address still goes to it and the arrows walk on from
there.

Machines and builders are not drawn. One of them in trouble is said in
the foot's line, which opens the outline at its row; more than two are
counted in one phrase that opens it at the first, so the foot stays one
line. A machine that isn't answering and holds no cell is no trouble: a
lent machine whose time ran out stays in the node's record. The realm out of
balance is one word beside it. The realm's balance and what was spent
today are the last two rows of the outline, closed, each opening in place.
Those two rows and that word are not in the drawing Joel said yes to: no
other page says either yet, so they stay here until one does. The foot's
line never cuts what it says at a desk: what one line can't hold wraps to
a second and a third, inside the room the map leaves it. It breaks before
the dot that leads a part and never after it, the space after the dot
being one no line breaks at and a part that is pressed kept whole, so a
line starts on a part and none ends on a dot. The words at the foot's
right stand on the line's first line and are a line tall, their press
still a target's, so a second line runs on under them and a part too long
for the room beside them lies under no word. A window under 1024 px
leaves out the pairs and when it was read, as a phone's does, so a fleet's
line with a machine in trouble named in 37 characters stands in two lines
beside the three words, down to 640 px.

## The Outline

The same cells as rows are walked by the kit's walk
(`modules/local-sites/kit/walk.ts`), as Code's outline is, so the two
answer the same keys the same way: j, k and the arrows step a row, Home
goes to the first and End and G to the last, Return opens the cursor's row
in place or shuts it, the right arrow opens it, and minus, the left arrow
and Escape step out a level. One row is open at each level; a fold opens to rows at
its own level and stays where it is. The walk holds where the reader is
and what is open; `outlining.ts` hands it the drawing, what a fold's press
does, the mark that fades on a row as another opens, and what stepping out
does with nothing open, which lets go of a name being found. Two things
are the map's own: h and l are its left and right arrows, as on the map;
and g is the key its window's way out wears on an opened cell, as the
drawing has it, so here g goes to no first row. The cursor's sprig is the
kit's file, masked from `outline.css`.

A row is one line, a target tall, in one grid the window wide to 72 rem,
set from the page's edge as the title is: its mark, its name, what it
says, and how long ago, the ages ending on one edge. Of what the marks
and the ages leave, a name has five parts in eleven and what the row says
the rest: about 30 rem of 72 at 1728 and 1280 px, and 25 of 61 at 1024. A
name or a phrase longer than its column is cut at its end by the layout,
so the page holds every word, and is whole one step in: an opened row
sets both in as many lines as they take, its first where it stood. What
a row holds once open stands a column in, in the same columns. A fold is
set as the theme's label, a group's name, with room above the first; the
row that counts the rest of a long list is one more row of that list. A
machine's row says its name whole, how many cells it holds and why it
wants tending, or that it is well; its figures are its facts, shown once
it is open. Under 1024 px a row is its name, then what it says under it,
each still one line.

## What the Page Says to a Test

- `#web` is the map, `data-map`, its `data-state` `settled` once a
  drawing has come to rest and `gliding` while the view moves, its
  `data-marks` how many marks it drew, and its `data-closer` how many
  times in the view he has of the web is, to two places, absent at the
  whole web and kept while a cell is open, since stepping out comes back
  to it. It is a listbox, and takes the keys, once it holds a mark.
- Each mark is a `g[data-key="c:<address>"]` with `data-level="cell"`,
  an `option` named by what it is; `data-here` is on the one the keys
  rest on, and `data-within` on those of an opened cell's own the arrows
  reach, the ones in sight; the rest of its own are the marks without
  the class `recedes`.
- `#lines` is the canvas, `data-lines`: its `lines()` answers every
  line as a polyline of `{x, y}` in the viewport's CSS px, a line knocked
  out round a name said as two; `data-strokes` is how many it painted and
  `data-paint-ms` how long the last painting took.
- Each name is a `text[data-name]`, and the hair to one stood off its
  mark a `line.hair`; the foot's word for the view is `#near-way`; the
  opened cell's outline is
  `#opened`, what it is for its `.for`, and a document's row the `.kid`
  holding a `.steps`, whose `.bars` draw a `.ticked` path of one closed
  shape a ticked bar and a second path of the rest, and whose `.count` is
  the words; a folder is the `bdi` in a row's `.says`, and each fact a
  `span` of the `.fact`; the outline view is `#outline`, a tree, shown
  while the root says `data-view="outline"`; the foot's line is `#asof`,
  the page's one live region.
- Opened with `?reach`, the page writes whether it reaches every cell on
  the root as `data-reach` (reach.ts), which `mycelium-map-check` reads.

[agents]: ../../local-sites/AGENTS.md
[site]: ../../local-sites/site.nix
