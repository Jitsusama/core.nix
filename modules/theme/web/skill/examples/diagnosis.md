# A Diagnosis and Its Plan: The Forest Floor

The Forest Floor is a site of five pages that says where a system falls short
of its own idea, and orders the changes that would close the gap. It is a
real site Joel loved, and its design is as it was. Its name is made up here,
and so is each count it took of the system: how many counts its first page
holds, what share of messages pass through how many cells, how many machines
and threads its first drawing joins, and how many changes it orders. No cell,
machine or owner is named. The rest is the site's own: its subject, kept
because its world comes from the subject's own name (the mycelium, core.nix's
own network of working agents, `modules/mycelium`), its finding that the work
still runs through one point, the numbers that belong to its design (five
pages, seven threads in its mark, a thousand cells folded into forty), and
what Joel said of it and when. The site holds the system to the fungus: where
the work still runs through a few points, what a mycelium does instead, how
he would talk to it, the changes in order of importance, and its map redrawn.
Its readers are Joel, who decides from it, and the owners of each part, who
build from it. He said of it, "i really love the visuals and style ... they
are beautiful and the text is pretty nice to read", and asked "how can we make
everything default to those design and text, and layout concepts?"
(2026-12-05). It got there
through his corrections as well. After its first two pages, all counts and
models, he said "what i have looked at so far did not visualize what you are
talking about" (2026-12-05), and every page after that drew what he would see
or use. What makes it sing is that each idea is drawn twice, how it stands
today beside what it becomes, in two colours that mean those two things on
every page, so the argument can be read from the drawings alone.

## What to Steal

- **A world from the subject's own name.** The system is called a mycelium, so
  the site is a forest floor at night: loam for the ground, pale hyphae for
  what speaks, spore gold for the turn and the numerals, ember for whatever
  still passes through one point, lichen for what already grows as a web. Five
  pigments, each with one job, written as the stylesheet's opening comment.
- **Two colours that carry the argument.** Ember is always what is wrong
  today, and lichen is always what it becomes or the aim. A reader learns that
  on the first screen and never needs a legend. A page mostly ember is a
  diagnosis; a page turning lichen is a plan.
- **One mark, drawn in both states.** Seven threads running to one ember knot
  head the pages about today. The same seven cells, joined to each other in
  lichen, head the pages about what follows. The mark is the whole argument at
  220 px wide, and its simplest form is the favicon.
- **A pair of drawings for each idea.** On the left, today; on the right, what
  it becomes. The same cells sit in the same places, so only the lines differ.
  Each drawing has its label in its colour over a hairline. Under the pair
  comes one rule set large, then the decision it turns.
- **A count is a block, never a number in a sentence.** The figure is large in
  the serif, with its unit small and italic in gold. What it counts is in
  words beside it, with a thin bar against the aim, and under that a quiet
  line saying where it was read and when. A fold says how to read it again.
- **Every change says what it retires and how anyone would know.** The plan is
  a ladder of rungs, one change each, filled where it's moving and dashed
  where it hasn't begun. Each rung has the same rows: who owns it, what it
  retires (struck through), "Known when" (what a person would see once it's
  true) and where it stands. A rung with nothing to retire isn't a change.
- **A field of marks for what goes.** Above the ladder, every timer, relay and
  errand the changes retire is one small mark, grouped by kind and tied to the
  rungs that remove it. The cost of today is seen before the plan is read.
- **Rows in place of paragraphs.** A short label in the mono and one or two
  sentences beside it, parted by hairlines: "You see", "You find", "Missing".
  The labels recur, so a reader learns them once and scans.
- **The pages as a numbered thread.** Every page carries
  the same italic line of five numbered stops, the page being read underlined
  in gold. There's no bar and no menu, and each page closes by handing to the
  next. It shipped with the thread under the standing line, between the
  title and the drawing; a site modelled on it sets the thread where each
  page hands on, under its words, and lets the eyebrow say which page of
  how many this is (`rulings.md`, The First Screen).
- **Interfaces sketched, never described.** Where the site proposes something
  he would use, it draws the screen: hairline frames, short grey strokes
  standing for text, real words only where they decide, and numbered badges
  tying each part to a row under it. A line says the sketches are "shapes, not
  designs" and that the names in them are made up.
- **Drawn at the size he works at.** A list sketched with five rows hides the
  hard part. He said he would run "hundreds and possibly thousands of cells"
  (2026-12-05), so every sketch is drawn at a thousand, and shows how a
  thousand fold into forty.
- **His words, quoted where the page answers them.** A part that answers
  something he said opens on his sentence, and the standing line says what he
  answered and when.

## The First Screen

At 1440 px the mark, the eyebrow, the title, the lede and the standing line
stack on one centre axis, and the one drawing runs full
width under them. At 390 px the stack is the same, and the drawing's mono
notes go while its names grow. Trimmed, and shown as a site modelled on it
is built: it opens with the kit's `.skip` and the one "?" that opens its
Keys list, and its thread, drawn with the kit's `.pages`, closes the page.
As it shipped it had no skip link and no Keys list, its thread stood
between the standing line and the drawing, and the thread's numerals were
set at 0.72rem, under the floor of 12 px. What It Got Wrong says so:

```html
<a class="skip" href="#main">Skip to the page</a>
<header class="page-head">
  <button type="button" class="help" aria-label="? Keys and look"
    aria-haspopup="dialog" commandfor="keys" command="show-modal">?</button>
  <svg class="mark" viewBox="0 0 220 140" role="img"
    aria-label="Threads running to one knot">
    <path class="thread hot" d="M110 70 Q61.6 55.4 29.2 52.9"/> ...
    <circle class="cell" cx="29.2" cy="52.9" r="3.2"/> ...
    <circle class="hub" cx="110" cy="70" r="9"/></svg>
  <p class="eyebrow">the forest floor<span class="sep">·</span>one of five
    <span class="sep">·</span>read saturday 5 december</p>
  <h1>Today, <em>Still a Funnel.</em></h1>
  <p class="lede">Nine counts of where your work system is not yet a
    mycelium, each with the way to read it again tomorrow.</p>
  <p class="standing"><span class="glyph" aria-hidden="true"></span>Seven
    messages in ten pass through four cells.</p>
</header>
<figure class="hero"><svg viewBox="-520 -395 1040 800" role="img"
  aria-label="One machine in the middle, eleven others each joined to it
  by one thread, and two dashed threads from one to its siblings"> ...
<!-- the page's parts, then, where it hands on to the next page: -->
<nav aria-label="Pages"><ol class="pages">
  <li><a href="index.html" aria-current="page">where it stands</a></li>
  <li><a href="model.html">what a mycelium does</a></li>
  <li><a href="talk.html">how you talk to it</a></li>
  <li><a href="sequence.html">the order of changes</a></li>
  <li><a href="map.html">the map, redrawn</a></li></ol></nav>
```

The CSS that sets it, trimmed:

```css
/* The Forest Floor, at night. Loam for the ground, pale
   hyphae for what speaks, spore gold for the turn and the numerals, ember
   for whatever still passes through one point, and lichen for what already
   grows as a web or marks where it should. */
.page-head { text-align: center; padding: 4.5rem 0 1rem; }
.page-head .mark { width: 220px; margin: 0 auto 1.75rem; }
h1 { font-size: clamp(3rem, 8.2vw, 5.6rem); font-weight: 540;
  line-height: 0.98; letter-spacing: -0.02em;
  font-variation-settings: "SOFT" 100, "WONK" 1, "opsz" 144; }
h1 em, h2 em { font-style: italic; font-weight: 400; color: var(--spore); }
.lede { font-style: italic; font-size: 1.22rem; max-width: 33rem;
  margin: 0 auto; text-wrap: balance; }
.standing .glyph { width: 0.62em; height: 0.62em; border-radius: 50%;
  background: linear-gradient(90deg, var(--ember) 50%, transparent 50%);
  border: 1px solid var(--ember); }
/* The thread is the kit's .pages, held to one line that scrolls sideways
   on a phone rather than wrapping to a third. */
.pages { flex-wrap: nowrap; justify-content: safe center; overflow-x: auto; }
```

## Type and Colour

Two faces from the kit: Fraunces for everything read, and the kit's mono for
labels, numerals and the notes in drawings. The title runs from 3 to 5.6 rem
at weight 540, soft and wonky, with its turn italic at 400 in gold. The body
is 18 px at weight 380 on a line of 1.6. A part's heading is 2 to 2.9 rem with
the same turn, centred over an italic lead. The pigments are the site's own,
each named for what it is on a forest floor:

```css
:root {
  color-scheme: dark light;
  --loam: #14110d;   /* the ground */
  --humus: #1c1812;  /* a surface lifted from it */
  --thread: #f1e8d4; /* what speaks: titles, names, live lines */
  --prose: #cfc5b0;
  --quiet: #958b77;
  --hair: #3b3428;   /* hairlines */
  --spore: #dcb85c;  /* the turn, numerals, labels */
  --ember: #e5743b;  /* what still passes through one point */
  --lichen: #a3c984; /* what grows as a web, and the aim */
}
```

A light look turns each to its day value under the reader's system: parchment
ground, bark text, and the three hues darkened until they hold on it. The dark
look alone has a faint radial wash of gold at the top. Each page links the
kit's `theme.css` and `base.css` and then its own sheet, which names these
pigments, as Slack Water names its own, where it could have turned the kit's
with `--turn` and `--tint`. That cost it the three-way switch, which reads the
kit's looks, so a reader gets the look their system asks for and can't pick.

## Pairs, Counts and Sketches

Every drawing is inline SVG, with strokes by class: a `thread` is a pale line,
`hot` turns it ember, `laid` dashes it in lichen for a link that exists on
trial, `gone` dots it for one that's been removed, and `web` is a settled
lichen line. Cells are small filled dots, a hub is a large ember one, and a
husk is a hollow ring for something dead and still listed. Labels are in two
voices, a name in italic serif and a note in small mono capitals, each with a
halo in the ground's colour so it reads over a line it crosses.

```css
svg .name { font-style: italic; font-size: 19px; fill: var(--thread);
  paint-order: stroke; stroke: var(--loam); stroke-width: 6px; }
svg .note { font-family: var(--data); font-size: 11px;
  letter-spacing: 0.08em; fill: var(--quiet); }
svg .thread { fill: none; stroke: var(--thread); stroke-width: 1.1;
  opacity: 0.55; }
svg .thread.hot { stroke: var(--ember); opacity: 0.8; }
svg .thread.laid { stroke: var(--lichen); stroke-dasharray: 5 5; }
.pair { display: grid; grid-template-columns: 1fr 1fr; gap: 0 3rem;
  max-width: 46rem; margin: 2.6rem auto 0; }
.pair .was .label { color: var(--ember); }
.pair .is .label { color: var(--lichen); }
.rule { max-width: 38rem; margin: 2.6rem auto 0; text-align: center;
  font-size: 1.32rem; color: var(--thread); text-wrap: balance; }
.count { display: grid; grid-template-columns: 13.5rem 1fr; gap: 0 2.5rem;
  border-top: 1px solid var(--hair); }
.count .fig { text-align: right; font-size: 4.6rem; line-height: 0.9; }
.count .fig .u { font-size: 1.15rem; font-style: italic;
  color: var(--spore); }
.ledger div { display: grid; grid-template-columns: 11rem 1fr;
  padding: 0.9rem 0; border-bottom: 1px solid var(--hair); }
```

The kit now carries the pair, the count, the thread of pages and the rows as
`.paired`, `.tally`, `.pages` and `.entries`, so a new site starts from them
and turns them to its own world.

A sketch of a screen is a hairline frame with rounded corners. Text in it is
short grey strokes of uneven length, and gold strokes mark where a tool ran.
Words are spelled only where they decide something: the name of the cell in
hand, the three lines that say where it stands, a count of how many need him.
A float is set apart by its shade and never by a line round it, as his editor
draws one. Marks in a sketch are the marks of the map, so a cell at work looks
the same in the list, the terminal and the web.

The map's cells are placed by a force layout run once over real talk between
cells, seeded, so the picture doesn't move between builds. Names are placed by
a rule and never by eye: each name's box is tested against every other name,
every mark and every badge, tried inside its knot, under it and over it, and
dropped where nothing fits.

Things arrive once. The first drawing's threads draw in over a second and a
half, and nothing else moves. Under reduced motion nothing moves at all.

## How It Moves the Reader

Five pages, in the order a sceptic asks: is it true (the counts), what should
it be (the model), how would I work with it (the doors), what do we do first
(the ladder), and what would I see (the map). Each page opens on a composed
first screen, and each part under it has the same shape: a mono label, a title
with a turn, an italic lead of a sentence or two, the drawing, one rule set
large, then rows. A small drawn join, two hyphae meeting, parts one part from
the next.

The titles are verdicts, a plain clause and then an italic turn in gold:

- "Today, *Still a Funnel.*"
- "Five Habits *of a Fungus.*"
- "Where You Talk, *a Funnel Forms.*"
- "Nineteen Small Changes, *in Order.*"
- "The Map, Redrawn *From Cells.*"

A part's title names who acts: "Software Moves the Work, *Not a Session*", "A
Link Forms *Where the Talk Is*", "The Dead *Stay Listed*". A rung's title is a
sentence of what will be true: "A Line Crosses Room to Room", "Every Cell Says
Who Made It".

Each page closes by saying what waits on him, which is most often nothing:
"Nothing to pick. Look at the four sketches and say where one is wrong for how
you work; the three first slices do not wait on it."

## What It Does Not Do

- No cards, no bar, no menu. Hairlines part rows, and the only frames are
  sketched screens.
- No number without where and when it was read, and none that says worse than
  is so. A count that nobody has answered yet is said as asked and not
  answered.
- No dates as targets. The changes are in order of importance and nothing
  else: "i don't like dates, they force you to get lazy. just sequence of
  importance." (2026-12-04).
- No pick put to him unless the choice is his. The page says what's
  recommended and who is already building it.
- No commands and no paths in the running page. A fold says in words how a
  count was read, and the commands sit in one text file a link away.
- No machine on the map. He asked for none (rulings.md, A Network, and the
  Ways Into It).
- No history of its own making. A sketch he turned down is gone from the page,
  and its builder is kept beside the site.

## What It Got Wrong

Each of these cost a round with him or with the cell that looked at it for
him. A site modelled on this one starts where it ended.

- **Two pages told and didn't show.** The counts and the model were drawn as
  threads and dots, and nothing on them was a picture of what he would see or
  use. "what i have looked at so far did not visualize what you are talking
  about" (2026-12-05). When a page proposes something he would look at or work
  in, sketch that thing on the page, as a screen, before writing a word about
  it.
- **Three options to pick from.** The first sketches were options A, B and C
  with a pick asked of him. He answered with none of them: he lives in the
  terminal, finds things through the launcher and sees things on the web, and
  wanted all three over one model. Draw alternatives cheaply to learn from his
  answer, but ask what's wrong with them, never which one.
- **A sketch that ignored the medium.** The terminal was drawn with a finder
  in a left rail. "terminals cannot have left bars, i abhor that"
  (2026-12-05). Before sketching in a medium he works in all day, read how he
  has that medium set up, and draw something congruent with it.
- **Five rows where he has a thousand.** The first list was drawn with a
  handful of cells, and a board was offered that could never hold his numbers.
  Draw at his scale from the first sketch.
- **Commands and paths on the page.** The first pages showed each count's
  command in the open. They moved into folds, and then off the page.
- **Text over text, five rounds of it.** The pages were built on a machine
  without the faces, and names placed by eye collided once the real faces drew
  them. Build with the kit's fonts beside the page, run the skill's
  `svgtext.js` before sending, and place names by a rule that tests their
  boxes.
- **Gates not run.** It shipped with no skip link and no Keys list, so no
  way to its keys or to the other look, with labels at 11 px under the
  floor of 12, and without the
  probes run on it. He loved it in spite of what it skipped, never because of
  it. A site modelled on it runs every gate: the skip link, the Keys list
  behind one "?" with the switch in it, the floor of 12 px and the probes.
  That it drew no line of key help and no switch on the page is no fault:
  since 11 December 2026 no page does.
- **The thread between the title and the drawing.** Five pages' names stood
  under the standing line on every page, ahead of the one drawing. A row
  like it was
  turned down on 11 December 2026 (`rulings.md`, The First Screen): the
  thread goes under the page's words, where the page hands on.
- **A count that said worse than was so.** A figure read from one machine's
  view undercounted what another could see, and was corrected. Every count now
  names the view and the minute it was read from.
