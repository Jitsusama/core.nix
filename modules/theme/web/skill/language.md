# The Design Language

The materials a site is made from, as his loved sites use them. Load this
when choosing a site's world (SKILL.md, The Process, step 2). Each part
says what to choose, the range the loved sites span, and what the
engineered pages did instead. The CSS for each technique is in `craft.md`;
his verdicts behind each are in `rulings.md`.

## A World of Its Own

Every site takes a metaphor from its subject and lets it run through
everything. Write it as the stylesheet's opening comment, then make every
choice below come from it.

| Site | Its world | Where it shows |
| --- | --- | --- |
| The Ledger | a book with a seal; the log as a jade stem, readers as leaves | crest with a letter in a double ring, leaf joins between chapters, folds that hang from a stem to a gold bud |
| The Crossing | a harbour at night; new boxes in as old ones drain | a mark of a filled box over a draining one, azure ground, states named starting, accepting, draining, gone |
| The Spring | water held under stone | teal tint, wave rules, strata in the mark |
| Slack Water | slack water where rivers meet | teams as waters, status as a tide rising in a ring, priority as a wake, the chart as islands, one buoy for the keys |
| The Forest Floor | a forest floor at night; work as threads between cells | a mark of threads running to one knot, drawn again as a web; ember for what passes through one point, lichen for what grows as a web; two hyphae meeting at each join |

The world names states and empties too: Slack Water's empty Triage says
"The tide has turned; go build something." A site with no world falls back
to the kit's defaults, and every such site looks alike.

## Type

Type is the main material: most of what made the loved sites sing.

- **A display serif with character, set large and soft.** Fraunces at its
  display axes ("SOFT" 100, "WONK" 1, optical size high) at 4 to 6 rem for
  a page's title, weight 520 to 560, letter-spacing slightly tight, line
  height under 1. Slack Water sets its names in Instrument Serif instead. A
  site may choose another serif that beats Fraunces side by side in its
  world; it never sets a sans for reading.
- **The title has two parts: a plain lead and an italic turn in the
  tint.** The turn is lighter (weight 400 to 420) and coloured: "The log
  *is* the record.", "Start new, *drain old.*" Chapter titles repeat
  the shape, so each heading has one stressed phrase.
- **The lede is italic**, balanced, at 1.1 to 1.25 rem on a measure of
  about 33 rem, and it is the whole argument in two or three sentences.
- **Reading text is soft and quiet**: Fraunces at weight 380, "SOFT" 50,
  "WONK" 0, 17 to 19.5 px on a line of about 1.6, oldstyle figures in
  running text. Slack Water reads in Newsreader. Either way it's a serif.
  The kit's body is 18 to 20 px on a page to read and 15 to 16 on an
  interface (`craft.md`, Type Steps), and a new site takes the kit's.
- **Mono is furniture, small and tracked**: eyebrows, numerals, dates,
  labels and figures that are data, at 0.66 to 0.82 rem, often uppercase
  with 0.14 to 0.24 em of tracking, in the tint or muted. It never sets a
  heading, a row's title written in words, or a paragraph. Those
  are fractions of each site's own root, 17 to 19.5 px on the Ledger, so
  its smallest label is 11.2 px on a phone and 12.9 at a desk. No text
  goes under 12 px now (`floor.js`), so a new site's label takes the
  kit's small step (`craft.md`, Type Steps).
- **Figures that are results are display numbers**: lining and tabular,
  large, with the unit small, italic and in the tint ("23.6/s").
- **Rank by voice and weight before size**: roman against italic, cream
  against parchment, 560 against 380.

The engineered pages did the opposite: titles in mono at body size, every
label and status in tracked mono, the title broken huge over two lines with
an upright lede, and a sentence in place of a title ("Machines, Mycelium,
Network and Code are worth a look.").

## Colour

- **Turn the palette to the subject.** Each loved site has its own ground
  and tint: gold on forest green (the Ledger), azure on blue night with a
  warm cream for headings (the Crossing), teal from the kit's program hue
  (the Spring), buoy orange on bathymetric teal (Slack Water), spore gold
  on loam (the Forest Floor). With the kit,
  `--turn` rotates the grounds and `--tint` picks the emphasis hue
  (`sites.md`, The Kit); a site may also name its own pigments as
  Slack Water does, each with one job written beside it.
- **Text climbs in steps**: muted for captions and meta, a soft colour for
  prose, a lighter one for ledes, the strongest for headings. The heading's
  strongest is warm, never pure white.
- **The tint is rationed**: the title's turn, eyebrows, numerals, the
  crest, drop caps and ornament. Links are their own quiet colour with an
  underline that warms on hover. The accent, where it differs from the
  tint, is only where the keys are: the focus ring, the caret.
- **Every state is a colour and always a word**, the colours named in the
  world's terms (starting lavender and dashed, draining amber), never a
  legend to remember.
- **Two hues can carry an argument.** Where a site sets how things stand
  against what they become, one hue means the first and one the second on
  every page, in every drawing, label and bar: the Forest Floor's ember and
  lichen. A reader learns it on the first screen, and a page's colour then
  says whether it's a diagnosis or a plan.
- **One faint radial glow at the top of the ground** gives the dark look
  depth; skip it in the light look, where it reads as a smudge.

## Space and Layout

- **A page to read is centred and composed.** Crest, eyebrow, title, lede
  and standing line stack on one centre axis, and the one drawing starts
  under them inside the first screen; the body below
  is one column 36 em wide, the kit's `--measure`, and every block of it
  runs between that column's two edges.
- **The head is short.** At 1440 by 900 and at 390 by 844 the first thing
  that explains starts inside the first screen: "not having large header
  areas that require you to scroll to see any content" (2026-12-11). Where
  it doesn't, the lede loses a sentence, the gaps between the head's parts
  come down a rung, and anything that only helps a reader move goes,
  before the drawing moves down (`first.js`). The mark stays a mark and
  the title keeps its line: "i like having the big decorative logo and
  header text on linse by themselves" (2026-12-11). An interface's head is
  shorter still, a mark, a title and one sentence, with its first row in
  the window's first quarter (`rest.js`; `interface.md`, What Every
  Interface Holds).
- **Gaps of one kind are one size.** Between parts of the same rank the
  space is the same rung down the whole page, head included: "i don't like
  very disparate white space vertically separating things" (2026-12-11).
- **One column, and every block on it.** Words, a table, a drawing, a
  pair, a row of counts and a frame all begin on the column's left edge
  and end on its right: "i don't like how our web design skill leaves
  text/table/image widths staggered" (2026-12-15). Nothing is a little
  wider or a little narrower than the words. What needs the whole screen,
  a drawing with many parts or a band, runs across the window edge to
  edge, and that is the only other width. A line of words set centred, a
  short rule and a mark may sit narrower on the column's own axis. Things
  side by side fill their rows: never a last row of one (`column.js`).
- **A wide screen is used.** The column is as wide as a line of prose
  reads at, which at a desk is half the window, and things that compare
  sit side by side inside it, so information on a large screen is never
  one thin column down its middle. At 1280 px and wider a page to read's
  widest row, as it is drawn and not as the box round it, spans half the
  window or more (`first.js`).
- **A site of several pages puts every page in sight**: two named groups
  under spaced mono labels, each a run of italic links (the Spring), with
  the hero split as claim beside proof from about 1040 px.
- **An interface hangs its marks in a gutter** so every title, heading and
  headline starts on one edge, places sit as a quiet row of words at the
  top, and detail opens beside the list without moving it (Slack Water).
- **One unit, one ladder.** Spacing is multiples of a 4 px unit, each gap
  above a thing larger than the gap below it. Generous air on a page to
  read; scanned density in an interface.
- **Hairlines and space, never boxes.** No card, no filled row, no pill,
  no shadow round content. A selected row in an interface shows by weight
  and a quiet ground, never a bright box with rounded corners.

## Marks and Ornament

- **The site's mark is drawn in its world**: a letter in a double ring between
  gold flourishes, a box over a draining box between flow lines, strata.
  It sits centred above the eyebrow at about 200 to 260 px wide on a page
  to read, and its simplest form is the favicon. A 20 px glyph in the
  corner is not a mark.
- **Ornament at thresholds and joins**: a joining stem or rule between
  chapters, a drop cap, a fleuron for list items (`\2766`), a sprout at
  the close. Thin strokes, the tint, the world's own shapes.
- **Marks for kinds of thing**, in their kind's hue, telling by shape as
  well as colour (Slack Water's urgent mark is a planing hull).

## Figures

- **One drawing carries the idea**, on or just under the first screen,
  inline SVG in the page's faces and colours.
- **Strokes by class, not inline colour**: a stem, a vine, a gilt line, a
  hot dashed path; records filled with an edge, the next one dashed.
- **Labels in two voices**: a name in italic serif, a note in small muted
  mono; on a phone the notes go and the names grow.
- **Captions are honest and italic**: what's drawn and what's measured
  ("The order is illustrative; the counts are the CI's.").
- **An idea that changes is drawn twice**, side by side: how it stands today,
  then what it becomes, with the same things in the same places so only the
  difference shows. Each has its label over a hairline, and one rule set large
  follows the pair (the Forest Floor; the kit's `.paired` draws the two and
  their labels, and the rule after them is the page's own).
- **The pair shows what differs, before it's pretty.** What changes is the
  heaviest thing in both drawings: in the second hue, at more weight, with
  what stays drawn quiet and alike in each. What goes is shown going in the
  second, dashed or ghosted where it stood, never only absent. Where the
  changes are numbered, a change wears the same number in both drawings.
  Cover the words: a reader still points at each change. A pair that only looks alike twice
  "does not nicely visualize the differences" (2026-12-11).
- **A number on a drawing says what it means where it stands.** It is a
  link: resting on it, or reaching it with Tab, says what it stands for in
  a line kept under the drawing, and pressing it goes to the part that says
  more. No legend below repeats the numbers (`craft.md`, Numbers on a
  Drawing; `names.js` names each number that leads nowhere).
- **Words beside a drawing match it.** About as tall as the drawing and
  never taller, and about the drawing itself: its parts by the names drawn
  on it, in the order the eye meets them. Text that overpowers the picture,
  or speaks of something the picture doesn't show, makes both "confusing"
  (2026-12-11; `rulings.md`, A Page to Read).
- **A count is drawn as a block**: the figure large with its unit small and in
  the voice under it, what it counts in words beside it, a thin bar against
  the aim where there is one, and a quiet line saying where it was read and
  when (the kit's `.tally`, which leaves the bar to the site, drawn inside the
  words' block).
- **Something he would use is sketched as a screen**, never described: a
  hairline frame, short grey strokes for text, real words only where they
  decide, numbered badges, each a link to the row under it that decides
  and saying what it marks, at the size he
  works at. A line says the sketch is a shape and what in it is made up.
- **Names in a drawing are placed by a rule**, each one's box tested against
  every other name and mark, and dropped where nothing fits. Names placed by
  eye collide once the real faces draw them.
- **A stepped diagram** has Back, Next and Play, a count, and a caption
  that says each step in a sentence (the Crossing).
- **The proof can be the hero**: a real terminal replay beside the claim,
  captioned with its commit and linked to its raw log (the Spring).

## Motion

Things arrive once and settle: paths draw in, leaves bud, labels fade, on
arrival and never again. Nothing is scrubbed by the scroll, nothing loops,
nothing autoplays, and a page whose script doesn't run is complete
(`rulings.md`, Motion).

## Navigation and Keys

- **The way through earns its place.** A page read in one scroll has no
  row of stops: its headings are the contents, and j and k step through
  them. A site of several pages names them, as typography: the named
  groups of a several-page site, a row of place words, or a few pages that
  make one case as one numbered thread, the same line on every page with
  the page being read marked (the Forest Floor; the kit's `.pages`).
- **Where it's kept, it is one run of links.** It wraps to two lines at
  most at any width, scrolling sideways in its own line before it wraps to a third,
  and sits above the title or under the page's words, never between the
  title and what it explains (`first.js`).
- **The keys work unannounced.** j, k, g, G and ? answer on every page and
  no line says so. One quiet "?" is all the page shows of them: a control
  a target's size in the head's top corner, in the muted colour, scrolling
  away with the head, or at the end of the line of pages where there is
  one. It opens the Keys list, by a press or a tap as by the key.
- **The look follows the reader's system.** The three-way switch is in the
  Keys list, under the keys, for the reader who wants the other look. It is
  never drawn on the page.
- **What only helps a reader move takes next to none of the first
  screen**: that one run of links at most, and the "?". "navigation,
  controls key help, take way too much space and feel out of place"
  (2026-12-11; `rulings.md`, The First Screen).
- **Folds are the reader's questions** ("Can I still deploy my working
  tree to staging?"), opened by one quiet mark that turns.

## Words

- **Titles have a turn**: three to six words, Title Case or a whole
  sentence with its full stop.
- **Eyebrows say what this is and for whom**: "the ledger · a design for
  its engineers", "the project · its deploys · the crossing".
- **The standing line is one sentence with a glyph**: a half-filled gold
  dot, where the work is, and when it was updated. Where the page asks
  something of its reader, the ask is the sentence after it, in the same
  line or under it: what's wanted and how to give it ("Nothing is built
  yet. Say yes here and one week of it runs."). A page that asks nothing
  has none.
- **Each part ends on a lead that hands over**: "None of this is free. Here
  is what it costs."
- **It owns its limits** ("What the ledger won't fix on its own") and may
  close on a signature and a motto.
- **Rows label and decide**: a short label that recurs and a sentence or two
  beside it ("Retires", "Known when", "Missing"), in place of a paragraph (the
  kit's `.entries`; `writing.md`, Words That Label and Decide).

Everything else about words is `writing.md`.
