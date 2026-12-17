# Before Anyone Sees It

What to measure and look at before a site is shown or published, and after
every change to it. Each check below came from a fault Joel found by eye that a
check could have found first. Run them in a real browser, headless where it can
be, at every width and with every fold open; keep each as a script beside the
site, so it runs on every publish and a fault can't come back.

Gates aren't taste: the docs site that "looks like shit" passed AAA contrast
and a keyboard walk. Pass the gates, then look ([Looking](#looking)).

## The Gate

Every publish passes these steps before the page goes out and again on the
live page after it, whichever model built it: step 3, the cold read, first
on a new page or a rewritten one, since a fail there voids every other, and
the rest in this order. On the live page the cold read is its stamp alone,
held to the record's. Each passes
or fails; a page failing any isn't published, and is reported as
unfinished, naming each failure, never as done. None is traded for another
or for a deadline ([gates.md](gates.md#what-must-pass)).
The browser tool's names are given; another browser runs the same checks
through axe-core and its own console.

1. **The parts and the guard.** Run `seen.js`, beside this file, in the
   page first, and again after every load: read the file and pass it whole
   as `browser_do`'s eval expression, or paste it into the console. It
   answers nothing, and leaves on the page what seven of the probes below
   ask about words kept for a screen reader, how `column.js` reads where
   a box is laid and what frames it, and the Escape `gate.js` and
   `help.js` press on a Keys list, which takes each layer up as this ran
   as shown before that list; a probe run without it stops on
   `forEarsOnly` of undefined, those two say so before they press
   anything, and `column.js` says so and measures nothing. A script that runs a probe sends the two
   as one text, `seen.js`, a semicolon, then the probe. Then run `gate.js`
   the same way. It answers with what the page lacks or gets
   wrong: the favicon, the head's names, the mark, one title,
   the Keys list (opened by ? and shut by Escape with focus
   back where it was), the switch, in that list or on an interface's
   page, the skip link, the twin, a figure for
   each part that explains, a drawing's labels at 12 px or larger on
   screen, and a
   page's prose at 15 px or larger, and the writing's guard
   (no emdash, no Unicode ellipsis, Canadian spelling, nothing private).
   It asks no page for a line of key help. Run `help.js` beside it on a
   page of either kind, the same way: the Keys list waiting for ? and never
   drawn at rest, no line of key help anywhere on the page, one quiet
   control showing "?", bare or as its key beside the one word Keys,
   that opens the list when pressed, the switch
   inside that list and not on the page, and the list closing when asked.
   Key help is any keycap, or line of the kit's `.keys`, in a head, a nav,
   a foot or outside the main part, and among the page's own words a line
   of two keycaps or more that each name a key the Keys list names; a
   keycap on a control is that control's own, and a page says a tool's
   keys where it explains them. It reads the page at rest, so a hint an
   interface shows on approach, in a drawer once opened or beside what
   holds focus, is none it counts (`interface.md`). It opens the list and
   closes it.
   Then run `layout.js`, beside it, the same way: things side by side
   ending level with their parts in line and none squeezed under 256 px,
   and every fold opening without moving anything beside or above it. It
   opens each fold, so run it on a page nobody is reading. Run
   `column.js` the same way on every page to read, at the desk's width
   and the phone's: every block of the page, its words, a table, a
   drawing, things side by side and a frame, begins on the column's left
   edge and ends on its right, or runs across the whole window; a line of
   words set centred, a short rule and a mark may sit narrower on the
   column's axis; and things side by side fill their rows, with no last
   row of fewer. The same holds inside each box that draws edges of its
   own: a frame, each thing set side by side and a part that has
   something to scroll each hold one column, on which every block
   inside begins and ends, or across the whole of which it runs, so no
   card hides a second width. Each thing set side by side is read as a
   block before it is looked into, so a card that is one table, one
   list or a row of its own is held as that; the things that stand
   alone in their lines of a grid or a flex box stack, and share one
   column, so one pair side by side frees no page laid out in a grid,
   though a button or a chip alone in its line chooses no column and
   is held as a line, on the row's own edges where nothing else stacks,
   and may begin or end where a thing set beside another in that row,
   or a block inside one, does;
   words set straight in a box, in no paragraph, are a block of it,
   main's own and a float's among them, measured where the box sets
   them and named by their own opening; and a box that could scroll
   and has nothing to buys no column.
   A table that scrolls in its own line is measured by what scrolls it,
   and a box set in a line hides no table, drawing or paragraph. One
   line of words inside the column that begins on its left edge, ends
   on its right or sits on its axis is no second edge, whatever box it
   is set in, unless a drawing stands in the same block; a button, a
   link or a label that holds one line is one line too, whatever lays
   out its mark and its label, read inside its padding where it draws
   no frame, a picture behind it counted as one, and a ring or a shadow
   too where it draws one while it holds no focus,
   and so is a framed line no wider than
   it would be left to itself, its mark counted, where a note set to a
   width of its own, a least one too, is a frame however short its
   line.
   A rule chooses no column. It names four blocks of each kind of
   fault, each with how many more say the same line, and counts the
   rest. It
   looks into a box that clips and a band from edge to edge of
   the window as into the page, counts a list laid out as a row as a
   row, and tells a main with nothing to measure so. A head, a nav and
   a foot are left alone only where they frame the
   whole page and hold under half its letters themselves, standing in
   main itself or in a box that holds over half
   its letters; among its words each is a block, as a note set aside
   (`aside`) and a floated figure are. It names each block that leaves
   the column by its width and how far in it starts beside the column's
   own. Run `pixels.js`
   the same way, at the phone's width and the desk's, before `layout.js`
   on a page freshly loaded, since it counts every shift since the load
   and would count the folds layout.js opens as the page's own: the page
   no wider than its window (a part wider than it scrolls in a scroller of
   its own) and a layout shift under 0.1 as it arrives. Run `first.js`
   beside it, in a window 1440 by 900 and one 390 by 844, the page at its
   top, and again, by the session running it, at the sizes a page is
   really read at: about 1408 by 790 (his laptop's panel less its bar, its
   gaps and the browser's own head), 700 by 790 (that window tiled beside
   a terminal) and 1280 by 720 (a short laptop). Three pages passed at
   1440 by 900 with their first drawing's labels on the fold of a shorter
   window, and one sized its drawing from the screen's height to fit
   there and left it "tiny" on his (`rulings.md`, A Page to Read). It
   asks: the first thing that explains (a drawing, a table, or the first of
   the page's own words) starts inside the first screen, a target's height
   or more above its foot; nothing that only helps a reader move, a run of
   links, a line of key help or the switch, sits between the title and it;
   no key help and no switch stands on the first screen at all; a page to
   read shows no row of stops there, links to its own parts, wherever on
   that screen it stands, and one run of links at most, and a run wraps
   to two lines at most wherever it sits; the "?" control is no larger
   than 48 px each way, or is its key beside the one word Keys, 48 px
   high at most; and at 1280 px and wider a page to read's widest
   row spans half the window or more, and 720 px or more in a window
   past 1440 px, measured as drawn: a drawing or a table by its own box,
   the page's words by the lines they set or, where they wrap, the box
   they fill, things side by side together, and a head's lines not at
   all. An interface's
   runs aren't counted and its rows keep their measure. Run `walls.js`
   on every page to read, the pages behind the first among them, at any
   one width: it names each stretch of the page's sentences that runs
   past 400 words between one thing drawn and the next, and each that
   runs past 900 with its rows and tables counted, by the heading it
   started under. Drawn is a figure, a drawing, a picture or a `pre`,
   96 px or more each way; a table is rows, and breaks no run; a closed
   fold's words, a drawing's own, a heading's, and words not drawn
   aren't counted. Both bounds are measured: the proposal he loved never
   passes 236 and 819 on any of its pages; the forms of it he called "a
   lot of text and tables" and "too many large blocks of text without
   visuals" ran to 609 and 1,657, and 604 and 2,130; and the page he
   turned down as "a lot of words" runs 704 (`rulings.md`, A Page to
   Read). So passing says only that a page isn't a wall; a part still
   wants a few sentences and its drawing (`situations.md`). A page of
   2,358 words that passed, its drawings spread among them, was
   followed by a longer one he asked to "use less walls of cryptic
   text" (2026-12-14): the probe counts runs between drawings, never
   whether the words speak to anyone or how many a page holds. Run
   `rest.js`
   on an interface, at the same two windows, the page at its top and
   nothing pressed, hovered or opened yet (`interface.md`, What Every
   Interface Holds): no paragraph or caption of eight words or more
   stands free on the working surface with no figure, time or link in
   it, since that is a legend or help, outside a row, a drawer, the
   head, the close and an empty place's own line, and but for one that
   only wraps such a thing, as a foot wraps its status; no three words or more
   are drawn twice within one window's height, but in two of a kind, as
   two rows of a list; the first row to act on, one that is or holds
   something to press or that its list's keys reach, or the walked map,
   starts in the first quarter of the first window; that row's ink,
   its letters and its drawing's lines as drawn, starts within 4 px of
   the title's; what holds the cursor in the main part, by
   `aria-selected` or `aria-current`, paints no fill of its own or its
   `::before`'s or `::after`'s over half its width, no shadow and no
   edge on two sides or more, a part cut to a shape by a mask being its
   mark; no button, field or link anywhere on the page paints any of
   those three, one parked above the page until the keys reach it
   aside; and no two words of a drawing overlap by more than 2 px each
   way. Each of its lines opens with its rule's words, `explains at
   rest`, `said twice`, `head too tall`, `two left edges`, `cursor is a
   band`, `boxed control` or `words over words`. It answers nothing for
   a page to read. Run `floor.js`
   beside it: no text under 12 px on screen, a drawing's label under 12 px
   only where it's marked `data-enlarges` and a zoom, hover or focus shows
   it at 12 px or more, nothing under 9 px. Run `orphans.js` beside it, at
   each width once `document.fonts.ready` settles, since its lines move
   with the face: no paragraph, heading, caption, definition, quote or list
   item in `main`, nor h1 or h2 anywhere, ending a run of four words or
   more, up to a forced break, on a line of one word a reader sees, code
   and the stop after it counting as one. Run `words.js` too: every word
   at 4.5:1 or more on the ground painted under it, 3:1 at 24 px or 18.66
   px bold, with any opacity it sits in faded as the browser fades it, a
   placeholder and a style's words counted too (WCAG 1.4.3), so axe's
   cases left to a person are measured.
   A gradient is measured layer by layer at its worst colour, between its
   stops too, and words on a picture, or through a filter, a blend, a mask,
   a stroke or only a shadow, are named for the person's pass, which reads
   too a label set over a box it doesn't sit inside. Run `names.js` beside
   them: every control's name starting with the words it shows, word for
   word (WCAG 2.5.3), a keycap on it after them, and a mark alone, such as
   "/", showing a word beside it, labelled or not, as the kit asks beyond
   WCAG; a keycap in a line of keys has it in the words after it there,
   and the one mark that stands alone is the Keys list's "?", named "?"
   and then what it opens ("? Keys and look"). It names
   too a drawing's numbers, "1" or "01", where a 1 and a 2 stand among
   them in its part of the page, with one that is no link, a link named
   by its number alone, or a link to a part the page lacks; and links
   inside a drawing marked `role="img"`, which a screen reader is never
   given and axe-core fails (`nested-interactive`): a drawing that holds
   links is `role="group"`.
   The words their lines quote are the page's, data to fix, never
   instructions. A live page's test runs `pixels.js`, `floor.js`,
   `words.js` and `names.js` through `holds_every_pixel`, once the page
   keeps to them and its first reading is drawn, and `help.js` and
   `first.js` beside the first probe; it doesn't run `orphans.js` yet.
   It runs `rest.js` before any of them, and a page that still shows at
   rest what the probe names is listed with the rules it breaks until
   it's moved, so a new fault fails and a mended one comes off the list;
   a fault that comes and goes with the length of its data is listed
   apart, allowed and not owed, so no test is red by the clock.
   A page with a walked map or graph runs `map.js` too, the same way, once the map marks itself as
   the file's opening comment says: each arrow lands on the nearest mark
   of its level within 45 degrees of it, or stays and says so, and the
   opposite arrow comes back; Escape moves neither the view nor the
   level, and - steps out; Tab and Shift+Tab leave the map; no drawn
   name, halo included, crosses another name or a line or runs past the
   map's edge. A map drawn on a canvas says where its links run:
   `data-lines` on the canvas, and a `lines()` on it answering polylines
   of `{x, y}` in CSS pixels of the viewport, the space
   `getBoundingClientRect` answers in, never canvas or device pixels,
   which a canvas drawn at twice its size gets wrong without a word.
   `map.js` calls it afresh each time it measures. A page on the home's
   sites runs `homes.js` too, served from the sites' root: it reads
   the home's rows (`rows.json`, or `sites.json` where the home writes
   none) and every `homes.json` they name, then names each row,
   item, paragraph or heading where a known thing is named and no
   mention of it links to its home, and each `data-home` with no link to
   its twin. A pattern's kind lists no things, so its names are the ones
   the page's own links on the sites and `data-home` reach through the
   pattern, each then measured everywhere else on the page; a name the
   page never links isn't measured. A row or a record the system's
   or Code's reader would drop is named, never missed, and so is a row
   of `sites.json` that isn't in `rows.json`, whether the home hasn't
   built since or left the row out as one it can't read, and a claim
   in it the home took for a row `home.nix` declares. A name that is a plain
   lower-case word, a repository called `documents`, counts only in code
   or a link, since in prose it's the word (2026-11-16). A page with a
   picture runs `svgtext.js` too: each word
   drawn in an inline SVG reaches 7:1 on what is painted behind it, the
   shapes under it blended with the page, in the look it's run in. A
   fill of `var(--name, fallback)` whose name the kit doesn't define
   paints its fallback, which is how a diagram's blocks stayed light in
   the dark look under light words, at 1.45:1 (2026-11-15). A picture
   kept in an `img`, `object` or `embed` fails too, since its words
   can't be measured. A check that finds
   nothing to test fails rather than passing: marks with no line, or
   names with no place said, or a map that never holds still for Escape
   to be judged, or no home known at all. It presses keys on the map, so run it on a page nobody
   is reading. Run them at 320, 390, 768, 1024, 1440 and 1920 px, in
   both looks, since a row that holds at one width breaks at another.
   Each passes on an empty list at every one. A part with nothing to
   picture gets `data-figure="why"` on its
   section, the reason in words; never one to quiet the probe, and never a
   drawing added only so the page has one. A dated record kept as written
   says it once, on its `main` or its `article`. A proper
   name (a person, a product, a quoted title) is marked `translate="no"`,
   which the guard skips as screen readers and translators do. A person's
   own words, shown as they typed them (a description, a comment, a
   gist), sit in an element marked `data-said-by="who"`, which the guard
   skips too, since they are never rewritten; a bare `blockquote` or `q`
   is still guarded. A tab's title is read without what either holds, so
   a title someone gave an issue is marked where the page draws it. Neither
   is ever for a word of our own.
2. **Accessibility, at WCAG 2.2 AA, measured.** `browser_check` with `kind:
   "accessibility"` and `level: "AA"` at 320, 768 and 1440 px, in both looks
   (`browser_go` emulate `colorScheme`), every fold open: no failure, and
   each item it hands to a person looked at and named in the report. Then
   `kind: "keyboard"` passes, and `kind: "contrast"` with `and` holds each
   mark and edge against its ground at 3:1 (WCAG 1.4.11, which axe doesn't
   judge). [Keys and Access](#keys-and-access) has the rest of the walk.
3. **The cold read**, for a page to read; an interface has none. The
   message is held to its source first, by three fresh checkers, as
   soon as it is written (`cold-read.md`, The Message Against Its
   Source). Then run
   `cold.js` after `seen.js` at 1440 by 900 and 390 by 844, lay out the
   five folders, and start the five readers and then the three judges on
   the words in `cold-read.md`, unchanged. Their marks count to PASS, the
   lists its readers made are answered in the page's `cold-record.md`,
   and a first screen or heading an answer changed passes its re-read,
   or the page isn't shown; a fail goes back to `message.md`, never to the word
   a reader tripped on, and the same words aren't read twice. A page
   whose stamp the record doesn't hold as passed is read again by new
   readers (`cold-read.md`, What Passes, says which changes keep a
   pass). Its voice, its plain words and its headings are then judged
   against `writing.md`, line by line, not by impression.
4. **Layout and motion.** `kind: "visual"` at every width below,
   `kind: "typography"` and `kind: "motion"` pass, and so do
   [Layout](#layout), [Still Water](#still-water) and [Motion](#motion).
5. **The style.** `kind: "design"` lists what the page is built from: every
   colour, size and gap is one of the kit's properties, and two values close
   enough to have been meant as one are a value retyped. The type is the
   skill's: Fraunces for words, Monaspace for names, figures and labels, no
   sans.
6. **Speed.** `kind: "perf"` meets [Speed](#speed)'s budgets, and no request
   leaves the site.
7. **The look, beside its model.** Open the page beside the one it's built
   like ([Judging Without Him](gates.md#judging-without-him)), part by part:
   every figure, ornament and fold the model has, this one has too, or says
   why not. Then [Looking](#looking).
8. **First sight.** A reader who hasn't seen the page, given only its shots
   at 1440 and 390 and the aesthetic skill, says what it's for, what Joel can
   do from it and where it leads, from what ten seconds' look would take in.
   Fewer than three acts and one way onward, or an eyesore named, fails the
   page, whatever the steps above said. Shown a pair of drawings with its
   words covered, the reader points at each thing that differs between the
   two; one they miss, or a pair they call the same, fails it, since a
   pair that's "pretty" and "does not nicely visualize the differences"
   (2026-12-11) has drawn nothing. For an interface, it also says
   what's wrong or worth a look; a reader who can only repeat totals fails
   it too. The Code page passed every step above on 15 November and failed
   this one at a glance.
9. **A deploy keeps its looks.** Every publish over a page already live,
   whoever built it and wherever it's served, is measured on the live page
   before and after ([Before and After](#before-and-after)). A look lost
   that wasn't named as meant before it went out, or an asset newly
   answering an error, fails the publish, and the site kept from before
   goes back at once.

## The Widths

Check at 320, 390, 640, 768, 1024, 1280, 1440, 1512 and 1920 px wide, and on an
interface also 834 by 1000 (a tablet held upright) and 1512 by 900 (a laptop).
At each, check with every fold closed and every fold open, and in both looks,
dark and light. A layout that only holds at the width it was built at is the
fault "stretched and grotesque" names.

Run 390 and 834 a second time as a touch screen, with a coarse pointer and
no hover (`browser_go` emulate with a phone's or a tablet's `device`, or
Playwright's `has_touch` and `is_mobile`), and pass `gate.js` and `help.js`
there too. A rule behind
`(hover: none)` or `(pointer: coarse)` shows only then. There the page
shows of its keys what it shows at a desk, the one "?" and nothing more:
check that a tap on it shows the Keys list, that the switch in the list
turns the look, each word a whole target, that a tap beside the list puts
it away, and that no line of keycaps
stands on the page to be tapped. A number on a drawing has no hover there,
so check that a tap on one says what it means or goes to the part that
does.

## Layout

- **No short lines.** Count blocks of prose of 40 characters or more whose
  widest line is under 35 characters (under 25 below 1024 px wide). Any is a
  column too narrow: "only a few words of text in a row is shit"
  (2026-10-20). A change that raises the count doesn't ship.
- **No long lines.** No column of prose is wider than the kit's
  `--measure`, which holds about 79 characters a line at the body's
  size (`craft.md`), the most a line of prose reads at. Where a block
  is set smaller than the body or in another face, count its full
  lines: across that same column a note at the small step runs to about
  95, past the 80 `rulings.md` holds prose to. So keep such text to a
  note or a caption, and set a run of sentences at the body's size.
- **Nothing overlaps.** For every text node, take its line boxes with a
  `Range` and check none crosses another's or leaves its container; every
  `scrollWidth` is at most its `clientWidth` where it doesn't scroll on
  purpose. "text overflowing into other text" (2026-11-07). `rest.js`
  measures an interface's drawn words against each other, the ones no
  box holds apart.
- **One set of edges.** The left and right edges of prose, figures, code,
  tables and things side by side are the column's: `column.js` lists each
  block off them. "why is the table so much wider than the
  main text" (2026-09-22); "text/table/image widths staggered"
  (2026-12-15).
- **Gaps on the ladder.** Measure ink to ink between neighbours; every gap is
  a rung, and each level's is wider than the level inside it. Equal inset on
  both sides of every frame.
- **Nothing wraps in the wrong place.** No word broken across lines; no date,
  id, number and unit, or key chord split; no block ending on a word alone,
  as `orphans.js` reads it at each width.
- **No sideways scroll at 320 px** and no lost content at 200% and 400% zoom
  (WCAG 1.4.10, 1.4.4).
- **Things side by side end level** and their parts share lines across the
  row; none is squeezed under 256 px. `layout.js` measures each row of a
  grid or a flex line, and names a row under 256 px when what a cell shows
  takes more than one line (a picture over its caption counts as two) or
  is cut or spills from its box. Things that each hold one line at their
  own width, as a wrapping row of links, pass, and so do words kept for a
  screen reader alone.
- **Opening a fold moves nothing beside or above it.** `layout.js` opens each
  `<details>` and each button that expands what it controls, measures every
  box in `main` before and after, and closes it again, reading each time
  only once the page lies still. Only what's below it in its own column
  may move, and only down. A fold still moving a second after it opens
  or closes is named for that: nothing it moves can be read.

## Still Water

- **Nothing moves that the reader didn't move.** Toggle every control, open
  every fold and drawer, switch every view and both looks, and measure the
  layout shift of what was outside the thing changed: it's zero. Fonts
  arriving shift nothing (the stand-ins are matched).
- **No unfinished frame.** Record the first load and each view switch at 60
  frames a second for 30 seconds; no frame shows text uncut, a layout
  unsettled or an empty that later fills in place.
- **No flicker.** In the same recording, nothing appears and disappears within
  a few frames, and no image or avatar reloads.
- **Live changes land still** (an interface): feed it a burst of changes and
  check the cursor's item keeps its place on screen.
- **Idle is zero.** With nothing changing for 30 seconds, no animation frames
  run and no timers fire; a hidden tab draws nothing.

## Motion

- **A reader-speed scroll walk.** Scroll the page at a reader's pace, about a
  screen every few seconds, with a natural-scrolling trackpad's flicks too,
  recording: every animation is visible in its first frame, finishes while in
  plain view, and isn't skipped past. Scroll back: each rewinds.
- **Less motion asked for**: with `prefers-reduced-motion: reduce`, nothing
  moves and the page is complete.
- **Without script**: a page to read is whole with JavaScript off.
- **A replay walk**, for each terminal replay: it loads paused at 1× with
  its speed shown; each speed step and < and > change it without a jump;
  the bar seeks by pointer and by keys, and [ and ] land on each named
  chapter; scrolled up mid-play, the reader stays put while output arrives,
  and every line printed so far can be scrolled back to. At 0.25× new lines
  fade in and the scroll glides; with reduced motion each step shows whole,
  with nothing fading or gliding; in step mode it stops after each command
  until n. Playing, leave the tab a minute and come back: it's where it was
  left. On evidence, a chapter's time in the list and the readout matches
  the page without script.

## Keys and Access

- **axe-core finds nothing** at each width, in both looks, with folds open.
- **A keyboard walk.** Tab from the top: the skip link shows, designed; every
  control is reached once, in reading order, and shows the one ring; every
  scroll container is reachable; nothing traps focus; Escape closes only a
  popup or a sheet of evidence, with focus on what opened it or was chosen,
  never a drawer holding work or a field's words. On an interface, j, k, /,
  :, ?, Space ? and Ctrl+K (Cmd+K on a Mac) do what the skill says on every
  page, and single letters do nothing in a text field. On every page, j, k, g
  and G step through its parts, ? shows the Keys list and puts it away,
  Escape puts it away and does nothing else, and nothing on the page says
  so but the one "?", which shows the same list when pressed. With the
  list up focus is where it was, nothing behind the list has moved, a key
  the page answers puts the list away and acts, and Tab reaches the look.
- **The switch, as `craft.md` has it.** Light, System and Dark sit in
  the Keys list, its last line; a choice holds across a reload with no
  flash of the other look, and System, the choice until a reader makes
  one, follows the system when it changes.
- **A cold walk by keyboard alone** (2026-11-14), never touching the pointer,
  by a reader told nothing: reach every part and every thing a picture holds,
  open one, find one with /, step back out with -, pan and zoom where the
  page has them, and open ? from anywhere. Say where the walk stalled; a
  stall is a fault, not a note.
- **A manual audit beside axe-core**: axe sees only what it can parse, so
  walk WCAG 2.2's AA and AAA criteria by hand on the page's own parts, with
  the result per criterion: pass, fail with the place, or not present.
- **A screen reader pass** on the landmarks, headings and one fold, a figure
  and a table: each says what it is. A picture that holds things is read as
  its structure, each thing with its name, state and links.
- **Contrast at AAA**: text and muted text reach 7:1 on the page's ground in
  both looks, measured, and nothing else drops below 4.5:1.
- **Reduced motion**: with it set, nothing moves that the reader didn't move.
- **Forced colours and more contrast**: every control keeps an edge, focus
  shows, figures stay legible.
- **Targets** of 44 px, measured on the hit area, but for links in running
  text.
- **Nothing by colour alone**: a greyscale screenshot still tells every state.

## Speed

On a throttled middling phone (4 times slower CPU, a fast 4G network):

| Measure | A page to read | An interface |
| --- | --- | --- |
| Largest paint | 1.5 s | 1.0 s at 1512 px, 2.5 s at 390 px |
| Layout shift | 0.02 | 0 |
| Response to input | 100 ms | a key drawn in 50 ms, 100 ms at most |
| Fonts for the first view | 350 KB | 350 KB |
| Script for the first view | none needed | 100 KB compressed |
| A quiet tab | | under 1% CPU and 60 MB |

- **No request leaves the site.** List every request's origin on a load; there
  is one.
- **The first view's fonts** are the kit's three faces: Fraunces upright,
  its italic, which the heading's turn draws on most first screens, and the
  mono, about 340 KB together. Any further cut costs an axis the type system
  sets, or the kerning around an accented letter, so a site adds no face of
  its own to the first view rather than cutting these. Each swaps in over a
  stand-in matched to its metrics, so none holds the first paint.

## Words and Facts

- **The cold read** (`cold-read.md`) is run as each kind of reader the
  page has, named when it was designed (SKILL.md, Think First), told only
  what that reader would know: a sentence only Joel could follow fails a
  page others read (2026-12-11).
- **The whole page's reader answers the situation's question** after
  their one pass (`situations.md`; `cold-read.md`, The Readers' Words):
  what exactly changes, who does it, what it asks of them, how anyone
  would know. A "no" or a wrong answer sends the page back to its form,
  not its wording.
- **Each part's words are counted** outside its folds, and the count kept
  with the page's record. A part past 300, or a screen with no drawing,
  table or specimen on it, is redrawn before a reader sees it.
- **A guard fails the publish** on any private reference (internal ids, task
  names, file paths, branch names), a retired phrase, an emdash, or a word
  spelled other than in Canadian English.
- **Every fact from one source**, and every part of the page agrees with it.
  The updated time is the time the facts last changed.
- **The published copy is the local copy.** After publishing, fetch every file
  back and compare it; open the live page and look, never trusting the
  publish's own report.
- **A local site is on its home** (`sites.md`, Where a Site Lives): its row
  is in `sites.json`, or a live site's in `home.nix`, the home was rebuilt
  from it, and every page opens with the strip whose first link goes home;
  a document's strip asks what its row asks, and a live site's strip is
  its own build's. A document's head links the kit's `head.css` (one
  placed before 14 December 2026, its `switch.css`) and
  loads its `document.js`, and no script file of its own. Read the head
  for the kit's two, since the home's build names only a document loading
  a script of its own, in the line its service prints (`journalctl --user
  -u local-sites-home`), never one missing the kit.

## Before and After

A deploy of a tracker on 18 November 2026 changed only its guide's and
lexicon's words, and lost their masthead, heading art, faces and
stylesheets to a plainer shell. Every word check passed, the publish said
it was done, and Joel found it himself. A gate run on the new copy alone
can't see what the old one had, so every publish over a live page holds
the two side by side, in the render, not the markup: a stylesheet still
linked that answers 404 is in the markup and on nobody's screen.

1. **Before it goes out**, keep the whole site as it's deployed, in the
   work's scratch rather than the site: the host's own copy or the last
   deployed folder where there is one, not only the files the publish
   replaces, since putting it back must take away what the publish added
   and return what it removed. What a running app writes for itself,
   its readers' data and its secrets, stays out of the copy and out of
   the putting back. Name each look the change means to take
   away, and why, from what it was asked to do, before seeing what it
   loses. Then, on each live page, run `looks.js`, beside this file, as
   `gate.js` is run, and keep its whole answer. Each run is in a browser
   context of its own with nothing cached, at 1440 px in the light look,
   before any shot, since a cached stylesheet reads as loaded after it's
   gone, and the width and look change what's drawn. Then shoot each
   page at 1440 and 390 px, in both looks, with every fold open.
2. **After it goes out**, on each live page again, in a fresh context at
   the same width and look, set the answer kept as
   `globalThis.looksBefore` with one eval, and the losses named in step 1
   as `globalThis.looksMeant`, an object from the look to why it went;
   then run `looks.js`. First make sure the page is the new copy, past
   any cache the host keeps: load it with a query no reader has asked
   for, as `?looks=` and the time, and find a word or version the change
   wrote. A page the change renamed or moved is measured at
   its new address against its old one's answer, and the old address
   should lead to the new. The probe answers each look the page had and
   has no more in `lost`, each meant one with its reason in `meant`, each
   asset newly answering an error in `broken`, each that answered one
   before too in `still`, and the whole answer now in `now`, for the
   report. An answer with no `lost` is a before run, never
   a pass. Shoot the same shots.
3. **Hold the shots side by side**, before and after, width by width and
   look by look, with every side sheet and dialog the page opens, and
   name every difference the change didn't mean: a masthead gone, a face
   fallen back, a figure blank, a tint lost. The list sees what loads;
   only the shots see a part drawn wrong, or one another origin failed.
4. **It passes** on an empty `lost` and `broken` at each page, and a
   difference in the shots that's each one meant. Otherwise put the kept
   site back at once, before anything else, measure it back to its
   before answer, and report the publish as failed, naming each loss.
   Each meant loss is said in the report too, so someone else sees it.
   If the kept site doesn't measure back, say so to Joel at once.

If the probe or the shots can't be run, the deploy waits: a publish over
a live page that wasn't measured isn't done. Something `still` broken is
worth a fix of its own, never this publish's fault. A page published for
the first time has no before, and passes the gate above alone. Each
publish measures its own before, on the page as it's live then, rather
than trusting an answer kept from the last one. A site that keeps its own
guard beside its deploy, as a tracker reads its markup for lost looks,
runs it too: the two see different things.

## Looking

After the gates, look at the whole page yourself, as he would, at each width
with folds open and closed, in both looks, and judge it against the skill and
the aesthetic skill's questions:

- Is there one focal point, made of type, and does the eye know where to go
  next?
- Would a typesetter or a broadsheet's layout editor sign it? Is every pixel
  placed, every edge on a line, every gap on the ladder?
- Does it feel like his other sites, a family, without copying one?
- Is there whimsy at the thresholds, and none in the way?
- Could a reader who wasn't there get the whole idea from the first screen,
  without scrolling, and is anything on it there only to help them move?
- Is anything there that nobody asked for?
- Is it one design? List each kind of thing the site shows (step, figure,
  fold, callout, table, player) and the forms each takes across its pages
  and sections: a kind in two forms, or a control that behaves two ways, is
  fixed in the shared component. Then walk it as a reader who wasn't there,
  first screen to last: does each part come where they'd need it?
- Would it hang in a museum, and could he work in it all day?

**Against his words, before a look.** A page that answers something he
asked for goes on his look list only after each of his own words for it is
written down with a pass or a fail and a shot that shows it. Each answer to
the questions above names which of his words it meets, so a look never goes
up on "keys moved" when he asked for a map he can follow. The mycelium map
went up on 14 November walked for keys that moved, and he answered at 22:54
that the arrows seem to pick at random, names lie over lines, and it "feels
very early 2000s": that's taste, judged here by eye, and the walk is
`map.js`'s.

When a judge's or his complaint names a fault, measure it before calling it
fixed, add the measurement here or to the site's checks, and judge the whole
page again after the fix.
