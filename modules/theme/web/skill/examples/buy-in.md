# A Proposal for Buy-In: The Rehearsal

The Rehearsal is a site of seven pages that proposes a tool, before any of
it is built, to the people who would use it, review it and be asked for
work by it. It is a real site Joel loved, and its design is as it was. Its
subject is changed here to a tool that plays a written load against a
service before its users do, and its names and counts are made up. He
asked for it so he could "propose this to [his lead] and the team and get
their feedback before devoting effort to it" (2026-12-11), said of its
tenth version "i love the site." (2026-12-13), posted it to his colleagues
four minutes later, and that evening pointed another session at it as a
model. It got there through ten versions and what he said along the way,
which What It Got Wrong keeps. What makes it sing is that its first page
is the whole case in eight short parts, seven of them a claim, a figure
and a way deeper and the last a question for each group of readers, so a
reader who gives it two minutes leaves with the proposal and one who gives
it twenty finds every answer one step on.

Load it for a proposal other people will weigh, or a plan that asks them
to change how they work (`situations.md`). For a one-page proposal read
`proposal.md` instead.

## What to Steal

- **A world from what the tool does.** It plays a load before the house is
  full, so the site is a rehearsal room: rosewood for the ground, vellum
  for what speaks, brass for what the tool strikes or makes, and
  verdigris, brass grown old, for what already stands. Five ruled lines
  carry whatever happens in order, a bar line parts one stage from the
  next, and a double bar closes what is sealed. Every drawing is a staff.
- **Two hues that carry one distinction on every page.** Brass is what is
  proposed and verdigris is what exists. A reader weighing a proposal asks
  of each thing "is that new, or ours already?", and the colour has
  answered before they ask. Each caption says it once in words.
- **Page one is the case, and says so.** The standing line reads: who it's
  from, the date it stands on, "I plan to build this, and nothing is built
  yet", then "This is page one of seven: the whole case, in short. Each
  part leads to the page that goes deeper", and a link to where to say
  it's wrong.
- **Eight parts, in the order a colleague asks.** Why (what production
  found first, with one count), what it is, how it runs, how it's kept
  safe, what builds it, the order it comes in, what it costs and what it
  asks, and where to argue. About 1,600 words in all, 130 to 280 a part.
- **A part is one shape.** A drawn join, a mono eyebrow of a word or two,
  a heading that is a whole sentence with its full stop and its turn ("A
  load test *is a file.*"), three or four opening sentences under a drop
  cap, the drawing with an italic caption, a short paragraph or a list,
  and the way deeper.
- **The way deeper is two lines.** Where in the eyebrow's voice ("Go
  deeper · 3 File"), what in the lede's ("A file: how one is written, and
  what the worked files ask"), centred, a whole target.
- **The pages in one run, always in reach.** Seven numbered names in small
  tracked mono on one line at the window's top, the page being read
  underlined in brass. It stays as the reader goes down, on the page's own
  ground with no rule under it, because he found "it is not immediately
  understandable that there is more than one page at first" (2026-12-13).
  It is the one run a site of several pages earns (`rulings.md`, The First
  Screen), and it's above the title, never between the title and the
  drawing.
- **Limits beside the claims they limit.** Where a count comes from a
  model's reading, the caption and the next paragraph say so: "No person
  has scored them, nothing has been run". A part of its own for what isn't
  proven was turned down.
- **A rule only where a part has one, and each one operative.** Three of
  the eight parts carry a rule, set large in italic and centred: "No run
  is sent at production until its owners have named who approves one." A
  reader can hold the proposal to it. A rule on every part reads as a run
  of morals (`situations.md`, A Plan to Change How People Work).
- **A real specimen where a drawing would lie.** The part that says a load
  is a file shows a few lines of a real file, highlighted at build time
  from the file itself by line range, so the listing can't drift from it.
- **It ends on the readers, by name of their group.** "Tell me *where it's
  wrong.*", then a line for each group with the question put to it, and
  the writer's name.
- **A twin in words that says the drawings.** Each page's Markdown gives
  every drawing as a described block, so an agent reads what a person
  sees.

## The First Screen

At 1440 by 900 the run of pages, the crest, the eyebrow, the title, the
lede, the standing line and the whole of the one drawing stand inside the
window. The head is set against the window's height as well as its width,
so its words never push the drawing off a short laptop screen. Trimmed,
with the subject's made-up names:

```html
<a class="skip" href="#main">Skip to the proposal</a>
<nav class="places" aria-label="Pages"><ul role="list">
  <li><a href="index.html" aria-current="page"><span class="n">1</span>
    proposal</a></li>
  <li><a href="evidence.html"><span class="n">2</span> evidence</a></li>
  ... </ul></nav>
<header class="hero">
  <!-- the one "?" that opens the Keys list, as craft.md draws it -->
  <svg class="crest" viewBox="0 0 260 72" aria-hidden="true"> ... </svg>
  <span class="eyebrow">tempo · a proposed load tool</span>
  <h1>Find the Limit, <em>on purpose.</em></h1>
  <p class="lede">The service has met most of its limits in production
    first. Tempo is a way to meet them on purpose: a file describes the
    load, and one command plays it.</p>
  <p class="standing"><span class="open-note" aria-hidden="true"></span>
    From its author, as it stands on 13 December. I plan to build this,
    and nothing is built yet. <em>This is page one of seven: the whole
    case, in short. Each part leads to the page that goes deeper.</em>
    First, <a href="#ask">tell me where it's wrong</a>.</p>
  <figure class="plate keyed">
    <svg viewBox="0 -14 1034 284" role="group"
      aria-label="One file is written, played against the service, and
      kept as a record that reports are read from."> ... </svg>
    <p class="says">Rest on a part of any drawing, or press it.</p>
  </figure>
</header>
```

```css
/* The Rehearsal: a room where the load is played before the house is
   full. Rosewood for the ground and vellum for what speaks. Brass is what
   the tool strikes or makes; verdigris, brass grown old, is what already
   stands. Five ruled lines carry whatever happens in order, a bar line
   parts one stage from the next, and a double bar closes what is sealed. */
:root { --page: 39rem; }
.hero, .part, .close { display: grid; justify-items: center;
  grid-template-columns: minmax(0, 1fr); }
.hero > *, .part > *, .close > * { inline-size: min(100%, var(--page)); }
.hero { padding-block-start: min(var(--frames), 3vh); text-align: center; }
.hero > .plate { margin-block-start: min(var(--frames), 3.4vh); }
.places { position: sticky; inset-block-start: 0; z-index: 5;
  padding-block: 0.4rem; background: var(--background);
  box-shadow: 0 0 0 100vmax var(--background);
  clip-path: inset(0 -100vmax); }
```

One page width and one inner edge hold everything: prose, a listing, a
table and a drawing are each as wide as the page. The body's type grows
with the window past a laptop's width, so the page and every drawing on it
grow too and the margins stay a steady share of the window. That answers
his "to get even margins we shrunk the images, I think I would like the
margins to scale better with width so images don't get shrunk so much"
(2026-12-11).

## Drawings That Answer

Every one of its sixteen drawings behaves the same way, and that took
three of his verdicts to reach.

- **A drawing is a list of named parts, and each part is a link.** Its
  label opens with the words drawn on it, and its target is exactly what's
  drawn, never two things in one area, at least 24 px across.
- **Resting on a part, or reaching it with the keys, lights that part
  alone**: a soft fill of brass behind it. Nothing else steps back,
  nothing is underlined and nothing moves.
- **One caption says what the part is**, under the part, built from its
  label, the same on every drawing, set on the page and never inside the
  SVG. One line under a page's first drawing says a part can be rested on
  or pressed, and on touch says tapped.
- **A halo is measured, never placed by eye.** A script reads each part's
  rendered text in a browser at two widths and writes its box to a file;
  the build draws the halo from that box with one padding. A probe fails
  the page when a halo doesn't enclose its part, crosses a neighbour or
  leaves its drawing, at six widths.
- **Drawn twice, wide and narrow**, switched by a container query, so no
  label is under 12 px on a phone and a drawing may be held wider than its
  column there.

His words on the way to it: "i don't like a lot of the hover effects and
how many things sometimes hightlights on them" (2026-12-11); "I still want
hovers on the diagrams, the problem is the area map for the first one has
reports as part of the record link and we had previously underlines on
their text which makes no sense" (2026-12-11); and of the ninth version,
"i don't like how the various images have different levels of interactiviy
and how their hover glows and halos are not well aigned and enclosing what
they should" (2026-12-13). He liked another proposal's way better still,
where a number on the drawing and its line in the key light together
(`rulings.md`, A Page to Read): "i like the image hover highlights better
in [that one] ... like how they work and show up. I do love the [Rehearsal]
site oteherwise though." (2026-12-12). `craft.md`, Numbers on a Drawing,
gives both.

## The Chapters

Six pages stand behind the first, one for each part that needs more: the
evidence, a file, a run, the target, the build and the order. Each opens
on a composed head of its own, draws before it writes, and writes only
what its drawing can't say. A chapter closes with the page before it and
the page after, side by side under a hairline, in the same two voices as
the way deeper. The last chapter holds the things its author most wants
argued with.

## What It Does Not Do

- No part for what isn't proven, and no claim without its limit beside it.
- No comparison with a tool nobody could vouch for. Its first version drew
  how the work is done today, and he had it out: "the today view is
  inaccurate, no one knows how to use it so it provides no value to even
  compar, take that out" (2026-12-11). A baseline is drawn only when
  someone can say it's true.
- No table where a drawing would carry it, and no block of prose without
  one: "there is a lot of text and tables on that, i'm worried that it
  might make it harder for people to connect with it" (2026-12-13).
- No hover outside a drawing that lights more than the thing pointed at.
- No dates as targets, no size it can't back: "none is sized or dated
  yet".
- No question put to him. Counted claims were scored by cold readers
  holding the source, more than once, the lowest answer standing, and the
  page says who scored: "i have no clue if the readings are accurate or
  not, you will have to figure it out" (2026-12-13).

## What It Got Wrong

Each of these was a version he sent back. A site modelled on it starts
where it ended.

- **One long page.** It began as a single scroll. A proposal for buy-in
  is a first page that is the case, and chapters.
- **Chapters of text and tables.** Once it had its pages it had "too many
  large blocks of text without visuals" (2026-12-13). Each
  chapter was redrawn to lead with its drawing.
- **Padding and page widths that differed** from part to part: "i don't
  like our inconsistent padding and page widths" (2026-12-11). One page
  width, one inner edge.
- **Code without highlighting**: "i don't like our lack of syntax
  highlighting on code" (2026-12-11). The kit has none for most
  languages, so the build made it.
- **Drawings shrunk to even the margins**, where the margins should have
  grown.
- **Hover three ways.** Some drawings had links, some hover alone, some
  nothing; he caught it in three forms. One behaviour, decided before the
  second drawing is made.
- **A section owning its limits**, read from "owns its limits": limits go
  beside claims.
- **Halos by eye.** Every one was off somewhere until they were measured.
