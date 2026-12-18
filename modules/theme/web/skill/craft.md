# The Craft Behind the Rules

The measured facts about Joel's faces and colours in a browser, and the CSS and
markup that carry out each rule of the skill. The kit already does what every
site needs (`theme.css`, `base.css`); this is for what a site builds on it.
Values are named by the kit's properties, never as colours or pixel sizes a
theme would change.

## His Faces in a Browser

Measured from the font files themselves.

| Fact | Fraunces | Monaspace |
| --- | --- | --- |
| The zero's width (`1ch`) | 0.643 em | 0.620 em |
| Average letter of English text | 0.461 em | 0.620 em |
| Cap height | 0.700 em | 0.730 em |
| x-height | 0.482 em | 0.513 em |
| Numeric features | none: no `tnum`, `onum`, `lnum`, `smcp` | tabular by design |
| Axes | `opsz` 9 to 144, `wght` 100 to 900, `SOFT` 0 to 100, `WONK` 0 or 1 | `wght` 200 to 800 (the kit pins width and slant) |

What follows from them:

- **Measure in `em`, never `ch`.** In Fraunces, `1ch` holds about 1.39 letters,
  so `65ch` runs to about 90 characters a line. `30em` is about 66, `20em`
  about 45, `34.6em` about 75, and the kit's `--measure` of `36em` about
  79, as `base.css` says beside it. Monaspace is exact: `1ch` is one
  character.
- **Figures that are data are Monaspace.** `font-variant-numeric:
  tabular-nums` on Fraunces does nothing at all; a column of Fraunces figures
  never lines up. Fraunces keeps figures in running prose.
- **WONK leans only at optical sizes of about 22 and up.** With
  `font-optical-sizing: auto`, headings drawn at 22 px or more lean; smaller
  ones stay upright whatever `WONK` says. A heading meant to lean is set big
  enough to.
- **Fraunces' axes go through custom properties.** `font-variation-settings`
  is one property, so an element that sets only `WONK` silently resets `SOFT`
  to its default. `base.css` sets both on the root from `--soft` and `--wonk`,
  and everything under it inherits what the root computed, so changing those
  two properties on an element further down changes nothing: read in Chromium
  on 5 December 2026, where a number given the title's `--soft` still drew at
  the words'. An element that wants another level's cut writes the whole
  property from that level's pair, as the live sites do:

```css
.ornate {
  font-variation-settings: "SOFT" var(--title-soft), "WONK" var(--title-wonk);
}
```

- **A label's tracking runs past its last letter**, which `base.css` takes
  back with a negative end margin, so a centred or right-aligned label sits
  true. Write labels in their real case and let `text-transform` set
  capitals, so a screen reader and a copy read words, not shouting.
- **Hanging punctuation is Safari's alone.** Elsewhere, a paragraph opening
  with a quotation mark hangs it by hand: `.opens-quote { text-indent:
  -0.4em }` (Fraunces' opening quote is 0.400 em wide).
- **Fraunces' and Monaspace's caps share a height** when the serif is drawn
  0.730 / 0.700 as large: `font-size-adjust: cap-height 0.73` on the serif
  beside a mono, as in a row of a name and a figure. `text-box: trim-both cap
  alphabetic` measures a band's padding from the ink, which is how a find box
  centres its text.
- **Matched stand-ins.** `theme.css` gives each face a local stand-in scaled
  to its metrics, so nothing moves when the real face arrives. Keep
  `font-display: swap`; `optional` would show the stand-in for good on a slow
  first visit.

## His Colours in a Browser

Contrast on the dark theme's ground, as WCAG ratios and APCA Lc, from the theme
files. The light theme's figures are in brackets.

| Colour | Ratio | APCA Lc | Fit |
| --- | --- | --- | --- |
| `--text` | 11.7 (10.4) | 78.9 (92.8) | body text |
| `--strong` | 14.3 | 91.6 | headings, emphasis |
| `--muted` | 8.5 (5.7) | 60.8 (77.3) | notes and labels at 15 px and up, never a fact's only copy |
| `--accent` | 4.9 (6.4) | 36.9 (80.1) | the focus ring only, never text |
| `--rule` | 2.9 (2.0) | | hairlines, which carry nothing alone |
| `--edge` | 1.75 (1.55) | | fails 3:1, so never a field's edge |
| `--action` | 10.4 (5.6) | | the default tint |

- **APCA's floor for body text is Lc 75 at 18 px and weight 400** (Lc 90
  preferred), Lc 60 for other text at 24 px and 400 or 16 px and 700. That's
  why a page's body is 18 px or more and muted text never carries the
  argument.
- **A field's edge is `--field`** (`base.css`), a mix of muted and the ground
  that passes 3:1 on both themes, for WCAG 1.4.11.
- **The ring on a selected row:** the accent on the selection ground falls
  under 3:1, so draw the ring with an offset outside the row, or inset with
  the ground between.
- **A site's tint stays within reach of the theme.** `--turn` keeps each
  colour's lightness, so contrast holds; check a large turn anyway, since chroma
  shifts with hue.

## Type Steps

The kit's steps are fluid between a 360 px and a 1280 px window, at ratio 1.2
narrow and the theme's 1.25 wide, in `rem` so zoom works. No step goes
under 12 px, whatever the root's size: each one's least is `max(12px, least)`,
so a phone or a browser that sets its root under 16 px can't take the
sites' smallest text under the floor, and a larger font still grows it.

| Step | A page, px | An interface, px |
| --- | --- | --- |
| `--step-small` | 15 to 16 | 12.5 to 12.8 |
| `--step-body` | 18 to 20 | 15 to 16 |
| `--step-large` | 21.6 to 25 | 18 to 20 |
| `--step-section` | 25.9 to 31.2 | 21.6 to 25 |
| `--step-title` | 31.1 to 39.1 | 25.9 to 31.2 |
| `--step-display` | 53.7 to 76.3 | 44.8 to 61 |
| `--step-hero` | 77.4 to 119.2 | 64.5 to 95.4 |

On a page to read, no prose is under 15 px on screen, `--step-small` at
its narrowest: a card's aside, a footnote, a table's head, a strip of
labels or a slide's number takes the step, not a fraction of it. Only
mono runs sit smaller, at 0.85 em and never under 12 px, so code matches
the serif beside it,
and text kept for a screen reader alone (`.sr`) has no size anyone reads.
The probe holds this at every width.

Each step's largest is under 2.5 times its smallest, which keeps 200% zoom
growing text (WCAG 1.4.4). Leading is unitless, 1.5 to 1.6 for reading and
1.33 to 1.4 for rows, and nothing has a fixed height, so a reader's own
spacing (1.4.12) never clips.

## Measure, Grid and Space

One page grid with named lines, so "this lines up with that" is declared, not
coincidence:

```css
.page {
  display: grid;
  grid-template-columns:
    [full-start] minmax(var(--screen), 1fr)
    [content-start] min(var(--measure), 100%) [content-end]
    minmax(var(--screen), 1fr) [full-end];
  row-gap: var(--groups);
}
.page > * { grid-column: content; }
.page > .bleed { grid-column: full; }
```

Two lines and no third: the column, which every block sits on, a table
and a drawing as wide as the words, and the window's own, for a drawing
or a band that needs the whole screen. No line sits between them
(`rulings.md`, Measure, Grid and Space; `column.js`). A table spans the
column (`inline-size: 100%`), and so does a drawing; a drawing taller
than it is wide sits beside its words in a row that spans it.

- **Values that line up down a list share columns through subgrid**, never
  fixed widths:

```css
.list { display: grid; grid-template-columns: [mark] auto [name] 1fr [figure] auto [when] auto; }
.list > .row { display: grid; grid-column: 1 / -1; grid-template-columns: subgrid; }
```

- **Columns come from the room**, set by a container query on the part's own
  width: one on a phone, two on a tablet or a laptop, three on a wide screen
  where that reads better, and never one under 256 px. A part changes shape
  by its own width, not the window's. Things that each hold one line at
  their own width, as a wrapping row of links, aren't columns and may sit
  narrower.
- **Things side by side are one grid row, ending level**: each spans the
  rows its parts need and takes them as a subgrid, so state, title, figure,
  line and fold each sit on one line across the row, and every box stretches
  to the tallest. Never padding or a fixed height to even them out:

```css
.steps { container-type: inline-size; }
.steps > ol { display: grid; gap: var(--groups) var(--items);
  grid-template-columns: 1fr; grid-auto-rows: auto; }
@container (min-width: 34em) { .steps > ol { grid-template-columns: repeat(2, 1fr); } }
@container (min-width: 56em) { .steps > ol { grid-template-columns: repeat(3, 1fr); } }
.steps li { display: grid; grid-row: span 4; grid-template-rows: subgrid;
  row-gap: var(--apart); } /* state, title, line, fold */
```

- **Space as hierarchy.** Gaps on the parent (`gap`, `row-gap`), each level's
  rung wider than the one inside it: `--tie` inside a mark, `--mark` between a
  mark and its words, `--apart` between parts of a row, `--items` between
  rows, `--groups` between groups, `--frames` between sections. A heading has
  more room above it than below, so it belongs to what follows. For vertical
  rhythm, `1lh` and `1rlh` are an empty line.
- **On a narrow screen a frame gives up its border and inset** and becomes the
  page (a container query under about 30em), rather than squeezing its text.
- **A drawer never moves the text.** Narrow, it slides over the page; wide, it
  docks into the margin the measure leaves, so the column neither moves nor
  rewraps. `scrollbar-gutter: stable` (in `base.css`) keeps a page from
  jumping sideways when it gains a scrollbar; an interface that opens drawers
  uses `stable both-edges`.
- **Sticky headers keep focus in sight** (WCAG 2.4.11):
  `html { scroll-padding-block-start: <the header's height> }`.
- **Centring on the ink, not the line box.** Flex and grid centre a line's box,
  which sits a little low or high against capitals. A mark beside words
  centres on their capitals, as the desktop's do: `vertical-align: calc(0.5cap -
  <mark height> / 2)` raises its foot so its middle meets the capitals' middle,
  or the mark is `1cap` tall on the baseline.

## Dark, Light and the Switch

Both looks are in `theme.css`. Give the page the scheme before the stylesheet
arrives, and the reader's choice before the first paint:

```html
<meta name="color-scheme" content="dark light">
<script>
  try {
    const t = localStorage.getItem("theme");
    if (t === "light" || t === "dark") document.documentElement.dataset.theme = t;
  } catch {}
</script>
```

The look follows the reader's system, and the switch that overrides it is
in the Keys list, its last line, never drawn on the page (`rulings.md`,
The First Screen). It is three words after the label Look: Light, System
and Dark, the one worn in the strongest ink over a rule in the page's
tint, the others in the words' ink, none of them a pill or a boxed
button. Until 14 December 2026 it was three marks; a mark is a sign to
learn, and the list is where words are read. Each word is the label of a
real radio in a `role="radiogroup"` labelled "Theme", which brings the
browser's own keys: one tab stop reaches the group and arrows choose
between them, and a screen reader hears three named radios:

```html
<div class="look">
  <h3>Look</h3>
  <div class="switch" role="radiogroup" aria-label="Theme">
    <label><input type="radio" name="theme" value="light">Light</label>
    <label><input type="radio" name="theme" value="system">System</label>
    <label><input type="radio" name="theme" value="dark">Dark</label>
  </div>
</div>
```

On a local site the kit draws and wires it, so a page writes none of
this, only its keys (the next section): `keylist.ts` writes the look as
the list's last line, `keylist.css` draws it (no page links that sheet
by name: the kit's build ends the head's sheet a page links with it,
`sites.md`, The Kit), and `theme.ts` checks the kept choice and keeps
what Joel turns it to, loaded by a document through
`/local-sites/kit/document.js` (`sites.md`, Where a Site Lives) and by
a live site through its own build. As the page starts it also reads a
layout and restyles the root once, so the first look worn moves nothing:
the root keeps a scrollbar's room, and a root first restyled reads the
window's width anew, which moved every line of a page when a look was
first worn. Choosing System removes the stored key
and `data-theme`. The kit's switch keeps still: the word worn takes the
strong ink and a rule, and focus rings the word. Under a finger each word
is a whole target that reaches no neighbour's. The one Joel kept before
it slid a thumb and swept the change
in (auto in the middle, the thumb on `cubic-bezier(0.3, 1.4, 0.5, 1)`,
applied before paint, a sweep on change: "nope, this is good, thanks!",
2026-10-02); motion like that belongs in the kit, never in one page. A
page off the local sites, with no kit to load, carries the list's sheet
and script itself, the switch with them, and its script rests the root
as the kit's does, before anyone reads a line:

```js
const root = document.documentElement;
root.getBoundingClientRect();
root.style.setProperty("--settled", "1");
```

The read is what makes the restyle count. Measured on 14 December 2026
in Chromium with a scrollbar that takes room, at 700 px wide: without
it the first look worn moved all 488 boxes of a long document, the
farthest 158 px as lines wrapped anew; with it, none. A restyle with no
layout read before it cures nothing, nor does a scrollbar always drawn
in the gutter's place, and dropping the gutter gives back the sideways
jump it stops (A Side Sheet).

## The Keys, the "?" and the Keys List

The keys work unannounced: j, k, g, G and ? answer, and no line on the page
says so. A page built to the older rule set a line of keycaps and the
switch under its contents, and he turned it down: they "take way too much
space and feel out of place" (2026-12-11). All a page shows of its keys is
one quiet control, the first thing in its head:

```html
<header class="head">
  <button type="button" class="help" aria-label="? Keys and look"
    popovertarget="keys">?</button>
  <!-- the mark, the eyebrow, the title, the lede, the standing line -->
</header>
```

```css
.head { position: relative; }
.help { position: absolute; inset-block-start: var(--inset);
  inset-inline-end: var(--inset); inline-size: var(--target);
  block-size: var(--target); border: 0; background: none;
  font-family: var(--mono); color: var(--muted); }
.help:hover { color: var(--strong); }
```

- **It is a target's size and no larger**, in the muted colour with no box
  round it, and it scrolls away with the head: never fixed over the page,
  never a bar. On a site with a line of pages it may end that line instead.
  On an interface it is the word with its key, `Keys <kbd>?</kbd>`, at the
  far end of the mark's line and as wide as that sets, since he found the
  bare mark there not "pleasant and obvious" enough (2026-12-11;
  `interface.md`, The Look He Accepted). `help.js` and `first.js` take
  either as the one control.
- **Its name starts with the mark it shows and says what it shows**, "?
  Keys and look", which `names.js` allows for this control alone. It is
  where the list's own key is said, to a pointer and to a screen reader,
  since the list spends no row on it.
- **It is the touch way in.** A phone has no keys, so the page shows one
  nothing to press but this, and no line of keycaps to tap. The list it
  shows there says the keys for a reader who adds a keyboard, and holds
  the switch, which is what a finger came for.
- **It shows the list without script**: `popovertarget` names the list,
  the browser's own doing, so a page whose script doesn't run still lists
  its keys. The ? key is the script's, and so is the switch: the script
  that makes it act draws it, so none is shown that would do nothing.

The list is one design on every page, a page to read or an interface: a
card low in the window and centred, as the desktop's map of the keyboard
and Vim's list of keys sit, cloudy over the page it belongs to. He said
of the list before it that it was "pretty crappy looking and often has
graphical glitches and lacks refinement" (2026-12-13). A page writes its
keys and nothing else:

```html
<div class="keylist" id="keys" popover>
  <div class="groups">
    <section>
      <dl>
        <div><dt><kbd>j</kbd> <kbd>k</kbd></dt><dd>Next part, previous part</dd></div>
        <div><dt><kbd>gg</kbd> <kbd>G</kbd></dt><dd>Top, end</dd></div>
      </dl>
    </section>
  </div>
</div>
```

- **The browser shows it, as a popover**, never a modal dialog: nothing
  is dimmed, nothing behind it is laid out again, and focus stays where
  it was with nothing ringed that nobody chose. A modal dialog made the
  browser lay the whole page out again as it opened, which showed as a
  twitch wherever a scrollbar took room.
- **The page's keys carry on under it.** ? shows it and ? puts it away,
  once for each press however long the key is held. A key the page
  answers, pressed with the list up, puts it away and acts: it is the key
  he looked up. A key the page doesn't answer leaves it up. Escape puts
  it away and does nothing else; a press beside it puts it away.
- **The look is two keys from anywhere**: Tab with the list up goes to
  the look worn, the arrows wear another, and Tab from there puts the
  list away with focus back where it was.
- **It takes little room and says nothing obvious.** It is as wide as
  its words and stands an em and a half above the window's foot, in the
  reader's own size of type on every page. It has no name drawn, no way
  out to press and no row for ?, F1 or what Escape does to the list. Each key and its meaning
  take one line; groups, each under a quiet label where a page has more
  than one, stand in as many columns as keep every meaning on one line:
  side by side where they all fit, in fewer columns where they don't,
  going down them in the page's order, and under one another where no
  two fit.
- **A key is written one way.** A key pressed twice is one keycap,
  `gg`. Two keys on a row are two things, their meanings in the same
  order with a comma between, "Next part, previous part": write
  "previous" where it is the previous one, never "last".
- **No key in the list is a button.** The list is read, and the key is
  pressed on the keyboard. A reader with only a finger acts on the page
  itself.

A part is each section under an h2; j and k scroll its heading
to the top and move focus to it, so a screen reader follows. `gate.js`
presses ? and asks that it show the list; `help.js` presses the control and
asks the same of it, that the list hold the switch, and that nothing else
on the page names a key.
On a local site the kit's `document.js` answers the
keys, g only when pressed twice, and draws the card and the switch in it,
so a document writes the control and its keys, and no script and no sheet
of its own for them. A document placed with its list written by hand, a
`<dialog id="keys">`, is shown the card in its place as it loads. The live
sites' head shows the same "?" and no more of its keys (`sites.md`).

## Numbers on a Drawing

A number on a drawing stands for something there was no room to name. It
says what where it stands, and leads to more: "the numbers on the diagram
should be clickable and on hover say what they mean instead of having the
legend below them" (2026-12-11). Each is a link in the SVG, named for what
it means by a `<title>`, with one line kept under the drawing that says the
same on hover and on focus:

```html
<figure class="keyed">
  <svg viewBox="0 0 640 280" role="group" aria-labelledby="flow-t">
    <title id="flow-t">A change passes three gates before it lands.</title>
    <a href="#gate-review" aria-describedby="flow-says">
      <title>1, the review: two people read every change</title>
      <circle class="badge" cx="120" cy="90" r="14"/>
      <text x="120" y="95" text-anchor="middle">1</text>
    </a>
    <!-- 2 and 3 the same -->
  </svg>
  <p class="says" id="flow-says" aria-live="polite">Rest on a number, or
    press it.</p>
  <figcaption>Drawn from the pipeline as it ran on 9 December.</figcaption>
</figure>
```

- **The link's `<title>` is its name and the browser's own hover text**, so
  it holds without script: the number, then what it stands for in a
  sentence's worth of words. `names.js` fails a drawing that holds a 1 and
  a 2, or shares its part of the page with one that does, with a number
  that is no link, is named by its number alone, or goes to a part the
  page lacks; a count or a scale's ticks say so in `data-numbers`.
- **A drawing that holds links is `role="group"`**, with its label. An
  image's parts are never read out, so links inside `role="img"` are lost
  to a screen reader and fail axe-core's `nested-interactive`; the probes
  read a group as the drawing it is.
- **The line under the drawing is room kept**, a line tall at every width,
  so filling it moves nothing. Script copies the resting or focused
  number's title into it and leaves it there until another is chosen.
  The two drawings he has liked for this, "i do like the selection
  hovering parts of the first image" (2026-12-11) and "like how they
  work and show up" (2026-12-12), say it nearer: one small caption just
  under the part pointed at, above it where there's no room below, its
  name in the strong ink and a sentence under, taking no pointer and
  moving nothing. Either is one caption at a time, never over the part
  it names, and never a card with controls in it, which he turned down
  as hover cards (2026-11-04). A site picks one and every drawing on it
  does the same.
- **A press goes to the part that says more**, by its id. On a phone, where
  nothing hovers, the press is the whole of it, so the part it lands on
  opens with that number and its name.
- **Each number is a target**: the link's hit area reaches 44 px though the
  badge is drawn smaller (a transparent circle under it), and focus shows
  the one ring.
- **No legend below repeats them.** Rows under a sketch that decide
  something (`writing.md`, Words That Label and Decide) are the page's
  words and stay, each opening with its number so the link has somewhere
  to land.
- **Numbers that are the drawing's own data**, a scale's ticks or counts
  that happen to run 1, 2, 3, say so on the drawing or a group in it:
  `data-numbers="a scale of days"`.

### What Lights Together

A number on a drawing and its line in the words beside it light both
ways: point at either and both wear the halo. He compares the two, so
they are one size on screen (`rulings.md`, A Page to Read). A halo sized
in the drawing's own units grows and shrinks with each drawing's scale,
which is how one page showed 14 px beside 4. Two custom properties hold
it, used at both ends:

```css
:root { --halo: 8px;
  --halo-tint: color-mix(in oklab, var(--tint) 22%, transparent); }
/* On the drawing: a ring at the number's own edge whose width is in
   screen pixels, whatever the drawing's scale. */
svg a .hit { fill: none; stroke: transparent;
  stroke-width: calc(var(--halo) * 2); vector-effect: non-scaling-stroke; }
svg a:is(:hover, .lit) .hit { stroke: var(--halo-tint); }
/* What a finger lands on is a larger circle, never seen. */
svg a .reach { fill: transparent; }
/* On the words: a shadow of the same reach round the line's number. */
.said:is(.lit, :target) .n { box-shadow: 0 0 0 var(--halo) var(--halo-tint); }
```

```js
// Both ends of a pair wear one class, from a pointer or from visible focus.
const together = (ends) => {
  const light = (on) => () => ends.forEach((end) => end.classList.toggle("lit", on));
  for (const end of ends) {
    end.addEventListener("pointerenter", light(true));
    end.addEventListener("pointerleave", light(false));
    end.addEventListener("focus", () => {
      if (end.matches(":focus-visible")) light(true)();
    });
    end.addEventListener("blur", light(false));
  }
};
for (const mark of document.querySelectorAll("svg a[href^='#']")) {
  const line = document.getElementById(mark.getAttribute("href").slice(1));
  if (line) together([mark, line]);
}
```

- **Every pair on the site is tied**, the first drawing and its key as
  much as a part's drawing and its sentences. A shape that lights in one
  place and not in another is the fault he named.
- **Links beside their sentences stay out of the Tab order**
  (`tabindex="-1"`) when the sentences follow straight after: nine
  drawings would otherwise add thirty stops, and the keyboard reader
  loses nothing.
- **A halo round a part that is words**, a named region and not a
  numbered disc, is built from the part's measured box: read each
  label's rendered box in a browser at a wide and a narrow width, keep
  the boxes in a file, and draw the halo from them with one padding.
  Placed by eye, every one is off somewhere. Check at each width that a
  halo encloses its part, crosses no neighbour and stays inside its
  drawing.

### Drawn Twice, Wide and Narrow

A drawing shrunk to a phone puts its labels under the floor of 12 px, so
it is drawn again for a narrow column from the same data, and the two
are switched by the room there is. The kit's `parts.css` holds the
switch (`sites.md`, The Kit): a wrapper of class `twice`, and in it the
two forms, `wide` and `narrow`, turning at 32 rem of the wrapper's own
line. A drawing that needs another width writes its own query, after
the kit's sheet:

```css
@container (inline-size < 54rem) {
  .twice.loop .wide { display: none; }
  .twice.loop .narrow { display: block; }
}
```

The wrapper is the drawing's own, never its figure: a figure that is
measured and is also a subgrid item ends the subgrid. What is measured
takes no width from what it holds, so the kit gives the wrapper its
whole line; a site that narrows it sets a width, never `fit-content`.
Each form is a `role="group"` with the same label, and the one not
shown is `display: none`, so a screen reader meets the drawing once.

## Disclosure That Looks Like a Door

```html
<details class="branch">
  <summary>Why not keep both?</summary>
  <div>...</div>
</details>
```

```css
.branch > summary { list-style: none; display: grid; grid-template-columns: auto 1fr;
  gap: var(--apart); align-items: baseline; }
.branch > summary::before { content: ""; inline-size: 1.25em; block-size: 1.25em;
  border: 1px solid var(--tint); border-radius: 50%;
  background: /* a drawn plus, in --tint */; transition: rotate var(--arrive) var(--spring); }
.branch[open] > summary::before { rotate: 45deg; }  /* the plus becomes a cross */
```

- The summary is the reader's question, in their words, with no "open" or
  "fold". `base.css` grows the content open; nothing beside it moves.
- Several may be open at once; never an exclusive accordion that closes the
  one being read.
- `hidden="until-found"` on a long fold lets find-in-page open it.
- Whatever measures the page measures it with every fold open too.
- **Opening one grows only itself, downward**: nothing above moves, nothing
  beside resizes, and only what's below in its own column moves down.
  `layout.js` opens each fold and measures every box before and after. A fold
  inside one of several things side by side would stretch the whole row and
  move its neighbours' parts, so it opens a side sheet instead.

## A Side Sheet

Evidence too long to open in place, or asked for from one of several things
side by side, opens over the page in a sheet, so the page under it never
moves, once its root is at rest:

```html
<button type="button" aria-haspopup="dialog" aria-controls="proof-3">The evidence</button>
<dialog id="proof-3" class="sheet" aria-labelledby="proof-3-title">
  <header><h2 id="proof-3-title">Suspend and resume</h2>
    <button type="button" class="close" aria-label="Close">...</button></header>
  ...
</dialog>
```

```css
.sheet { margin: 0 0 0 auto; block-size: 100dvh; max-block-size: none;
  inline-size: min(100vw, var(--measure) + 2 * var(--inset)); }
@media (max-width: 40em) { .sheet { inline-size: 100vw; } }
```

- **It opens with `showModal()`**, so focus goes in, the page under it is
  inert, and closing returns focus to the button that opened it. The
  Keys list is a popover and this is not: a sheet fills a phone's
  screen, and a popover lets Tab carry focus on behind it.
- **The page under it holds still only where the root is at rest.** A
  modal dialog restyles the root, and a root first restyled reads the
  window's width anew (Dark, Light and the Switch). At 700 px wide a
  sheet opened first moved 485 of the 487 boxes under it; on the same
  page with the kit's switch resting the root as the page starts, none.
  A local site has that from the kit; a page off it runs the three
  lines given there.
- **Escape closes it**, as it closes the Keys list, since a sheet of
  evidence holds nothing to lose; so do its close button and :q. A sheet
  holding work (a form, a draft) cancels its `cancel` event and closes only
  by its own control or :q, as `interface.md`'s Keys rule says.
- **From the right on a wide screen, the full screen on a phone**, sliding
  in on `--arrive` and still under reduced motion. The scrollbar's gutter is
  kept, so the page under it doesn't shift sideways.

## Motion

- **Arrival on a page to read, once:** gate it on a class the script sets only
  when motion is allowed, so a page without script, or asking for less, is
  whole and still.

```js
const quiet = matchMedia("(prefers-reduced-motion: reduce)").matches;
if (!quiet) {
  document.documentElement.classList.add("motion");
  const seen = new IntersectionObserver((entries) => {
    for (const e of entries) if (e.isIntersecting) {
      e.target.classList.add("arrived");
      seen.unobserve(e.target);
    }
  }, { rootMargin: "0px 0px -10% 0px" });
  document.querySelectorAll(".arrives").forEach((el) => seen.observe(el));
}
```

```css
.motion .arrives:not(.arrived) { opacity: 0; translate: 0 1rem; }
.motion .arrives { transition: opacity var(--large) var(--ease), translate var(--large) var(--ease); }
```

- **A scroll story** ties a drawing to the scroll with no script, which
  rewinds by construction: a tall section (200 to 300 vh) with a sticky stage
  and `animation-timeline: view()`, `animation-range: entry 0% cover 50%` (it
  ends while the stage is in plain view), `animation-fill-mode: both`, and a
  first frame that already shows the subject. Where `animation-timeline` isn't
  supported the static frame is the whole picture.
- **Never take the scroll**: never change its speed with script; lengthen the
  distance instead. Snap, if at all, `scroll-snap-type: y proximity`, never
  `mandatory`. Joel turned down snapping that jumped past the text.
- **State changes are transitions**, which reverse from wherever they are when
  interrupted; keyframes restart. Between two states of the page, a View
  Transition.
- **Animate only `transform`, `translate`, `opacity`, `clip-path` and
  `filter`.** Never `width`, `top` or `margin`, which lay the page out every
  frame, and never layout as a side effect.
- **Durations** are the theme's: `--leave` 100 ms, `--arrive` 150 ms, `--large`
  250 ms, on `--ease` or `--spring`. Feedback to a key is immediate, with no
  transition on the cursor at all.
- **Numbers change in place**, at once; at most their colour marks the change
  for a beat, and a live figure is announced politely, not on every tick.

## Keys

- **Roving focus in a list**: the list is one tab stop; j, k and the arrows
  move a real DOM focus (`tabindex="0"` on the current row, `-1` on the rest),
  so screen readers and the ring follow.
- **Single letters never fire in a text field**, and a setting switches them
  off:

```js
const typing = (e) => e.target.closest("input, textarea, select, [contenteditable]");
addEventListener("keydown", (e) => {
  if (typing(e) || e.altKey || e.ctrlKey || e.metaKey || keysOff()) return;
  // j, k, /, ? ...
});
```

- **: opens the palette** outside a text field, and **Ctrl+K or Cmd+K** opens
  it from anywhere, text fields included, with every command and its key. ?,
  Space ? and F1 open it at its list of keys.
- **Escape** closes the topmost popup the reader opened (the palette, a menu,
  a hover card, a question it answers "no" to) and returns focus to what
  opened it; with nothing open it does nothing. A native `<dialog>` closes on
  Escape by itself, so one holding work cancels its `cancel` event. A drawer
  holding work closes with its own control or :q. A sheet of evidence, a
  drawer of a chosen thing's details with no field in it, closes on Escape
  too and clears the choice, and focus stays on what was chosen, so Return
  opens it again; the moment it gains a field, Escape stops closing it.
- **Keycaps follow the platform**, and chords are drawn as keys in Monaspace,
  joined by + with `--tie` either side:

```js
const mac = /Mac|iPhone|iPad/.test(navigator.userAgentData?.platform ?? navigator.platform);
const mod = mac ? "⌘" : "Ctrl";
```

## Tables

- **One-line cells only**; a row of sentences becomes a heading with labelled
  facts.
- **A wide table scrolls inside itself**, never the page, and the keyboard
  reaches it:

```html
<div class="table" role="region" aria-label="Fetch times by repository" tabindex="0">
  <table>...</table>
</div>
```

- **When narrow, a comparison stacks** rather than squeezing its columns:
  each row a small block, its cells labelled from the header through
  `data-label` and `content: attr(data-label)`, by a container query on the
  table's own width.
- Ratios as bars in CSS from a property (`--r: 0.42`), with the figure beside
  them in Monaspace.

## Diagrams

- **Inline `<svg>`, never an image**, so it takes the page's faces, colours
  and properties: text in `--serif` or `--mono` at a named level, and never
  under 12 px on screen at any width, once the drawing is scaled to fit;
  strokes in `--rule` or `currentColor`, marks in their kind's colour, the
  accent nowhere but a focusable node.
- **Hairlines stay hairlines**: `stroke-width: 1; vector-effect:
  non-scaling-stroke`.
- **Drawn twice**, wide and narrow, chosen by a container query, or with its
  labels as HTML over the drawing, so text never shrinks with it.
- **Labels placed, never only on hover**, with leader lines to their things,
  and nothing overlapping at any frame of an animation.
- **Accessible**: `role="img"` with a `<title>` and `<desc>` for a simple
  figure, `role="group"` where it holds links; a `<figure>` with a
  `<figcaption>` and a table or list of the same facts for a complex one.
- **Ornament is drawn the same way**: strokes in `--tint` at 1 to 1.2 px, never
  filled, drawn in once with `pathLength` when it arrives.

## A Deck

A talk kept as slides is a page to read that a big screen shows one slide
at a time.

- **A deck only where it reads.** It runs as slides only at a window
  large enough that, scaled to fit, no prose falls under 15 px,
  found by measuring rather than guessed (git's runs from 1240 by 790 px).
  Below that it reads as one page in normal flow, with nothing scaled.
- **Its software is the site's own.** The deck's script and the kit's fonts
  come from the deploy, never another server, with transitions off under
  reduced motion.
- **Each figure has two forms**: the drawing for the deck, and for the page
  either the drawing again narrow or, when it's only boxes in a row, a
  list or a table. A container query shows one and sets the other to
  `display: none`, so a reader hears it once, in the same words.
- **Its keys are Vim's**, as the deck's own already are: h and l step
  from slide to slide, unannounced; Keys lists h j k l, Space, the
  overview, the speaker's view and full screen, and Escape closing Keys
  leaves the overview shut. q does nothing.
- **It is dated as a record**: one muted "A talk, as of" line on its title
  slide, from its last change, and its twin is the slides with what's said
  over each.
- **Its controls and progress are text too**: the slide's number, a strip
  naming its acts and the arrows sit in one band off the slides, at
  `--step-small` and 4.5:1, covering nothing.

## A Terminal Replay

A recorded terminal session is a player the reader drives (`interface.md`,
Replays).

- **Recorded or scripted, as an asciicast.** `asciinema rec` records a
  real run, with `--cols` and `--rows` set to the size it will show at.
  A scripted one runs the real commands from a script that types each at
  a reader's pace and writes the cast itself (an `o` event per output, an
  `i` per keystroke, an `m` per chapter), so the same script makes it
  again after a change. Keep the script beside the site's source.
- **Trimmed before it's shown**: idle gaps capped in the cast, not only in
  the player; output no reader needs cut; and every line read for a
  secret, a home path, a host name or an id before it's published.
  Evidence is the exception (`interface.md`, Replays): its cast stays as
  recorded, gaps shortened only by the player's `idleTimeLimit` with a note
  on the frame, and a secret masked in place, as `[masked]`.
- **It can be a part's figure.** The gate counts drawings and tables, so a
  part a replay carries says so on its section, as `data-figure="a replay
  of the deploy"`.

- **asciinema-player does half of it.** It takes `speed`, `idleTimeLimit`
  (cap idle gaps at about 2 s) and `markers`, the chapters, which it draws
  on its progress bar and jumps between with [ and ]. Give it
  `autoplay: false` and `speed: 1`. It draws no control for speed and
  keeps no scrollback, showing only its terminal's rows, so the site draws
  both.
- **Speed is a control of the site's own**, a button in the player's band
  showing "1×", stepping through 0.25×, 0.5×, 1×, 2× and 4×, and < and >
  step it too. Changing it remakes the player at the same time with
  `startAt` and the new `speed`, so nothing jumps.
- **Scrollback is a terminal that keeps it, or a log beside one.** Either
  play the cast into xterm.js, which keeps scrollback: write each event's
  output as the clock passes it, and seek by resetting and writing every
  event up to the new time. Or keep the player and set a log under it, in
  the kit's mono, appended with each line the cast prints, scrollable and
  holding its place while the reader is scrolled up. Either way k and j
  scroll it and G returns to the latest.
- **Gentle arrival is the log's.** A terminal's canvas draws text at once
  and can't fade it, so text that fades in is a log of lines in the page:
  each new line enters with `opacity` from 0 on `--arrive` and `--ease`,
  and the log follows it with `scrollTo({ behavior: "smooth" })`, only
  while the reader is at the latest. xterm.js's `smoothScrollDuration`
  glides its own scroll but fades nothing. Under reduced motion, drop both
  and write each step's output whole.
- **Step mode pauses on a marker per step**: a marker at each command's
  start, from its input event or its prompt, and `pauseOnMarkers: true`.
  n resumes to the next one; the band says "step 3 of 12" while it's on.
- **Its clock counts only what's seen.** A page's own clock, driven by
  `requestAnimationFrame`, stops while the tab is hidden, and the first
  frame back carries the whole time away: cap each frame's step, as
  `Math.min(now - last, 100)`, so a reader who comes back finds it where
  they left it. asciinema-player keeps its own time and needs none of it.
- **Evidence keeps the recording's clock.** Where gaps play shortened,
  map the time played back through the cast's events to the time
  recorded, and show that in the chapter list and the readout, as the
  page without script does; how long it takes to play is said once, in
  the head, as "0:18 recorded, 0:09 to play".
- **Chapters are named in the cast**, as its `m` events, so the bar's
  markers, the Keys list and the twin's headings come from one list.
- **Its band is text too**: play state, the speed, the time played and the
  whole and the chapter it's in, at `--step-small` and 4.5:1, off the
  terminal, covering none of it.
- **Its twin is the whole transcript**, chapter by chapter, step by step.

## Live Data, Still

- **Hide hints with `visibility`, never `display`**, so showing them moves
  nothing.
- **Redraw only what changed**, keyed by id; the cursor stays on its item at
  its place; arrivals are batched to at most one redraw a second; a new item
  that would land in view waits behind a quiet "one new".
- **Presence with hysteresis**: someone appears on the first beat and leaves
  after two missed ones, fading over 200 ms; nothing flickers.
- **Fit before painting**: measure and cut text before the first frame, so no
  unfinished frame is ever drawn.
- **A new build never reloads a tab**; old clients keep working against the
  new server.
- **Idle means zero**: no frames, timers or polling while nothing changes; a
  hidden tab (`document.visibilityState`) checks but draws nothing.

## The Head and the Mark

Every page's head names it for a tab, a shared link and an agent, and points
at its mark:

```html
<title>Harbour in a bottle.</title>
<meta name="description" content="The lede, in one or two sentences.">
<meta property="og:title" content="Harbour in a bottle.">
<meta property="og:description" content="The lede, in one or two sentences.">
<meta property="og:type" content="website">
<meta name="theme-color" media="(prefers-color-scheme: dark)" content="...">
<meta name="theme-color" media="(prefers-color-scheme: light)" content="...">
<link rel="icon" href="favicon.svg" type="image/svg+xml">
<link rel="alternate" type="text/markdown" href="index.md">
```

The mark is drawn once, in the page's way of drawing ornament (strokes in
`--tint`, never filled), inline at the masthead's top with
`aria-hidden="true"`, since the title beside it names the page. The favicon
is the same drawing reduced to its plainest lines on a 32 grid, at 2 px
strokes, so it holds at 16 px. A favicon can't read the page's properties,
so it and `theme-color` are the one place a site writes a colour's value:
each look's `--tint` and `--background`, copied from the kit's `theme.css`,
and copied again when the theme moves.

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <style>
    * { fill: none; stroke: #...; stroke-width: 2; stroke-linecap: round; }
    @media (prefers-color-scheme: dark) { * { stroke: #...; } }
  </style>
  <path d="..."/>
</svg>
```

## The Twin for Agents

Beside every page for people: the same facts as Markdown and JSON (`/page.md`,
`/page.json`), an `llms.txt` at the root saying what the site holds and where,
stable anchors on every section and item, and error text written as people
will paste it.

## Support

The kit and these patterns use what current Chrome, Firefox and Safari all
support, except: `hanging-punctuation` (Safari only), `text-box` and
`interpolate-size` (recent), scroll-driven animations (recent in Firefox and
Safari) and relative colour (the tint's turn). Each is written so a browser
without it gets a page a little plainer, never a broken one.
