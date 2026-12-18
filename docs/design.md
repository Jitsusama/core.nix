# Design

How everything Joel sees and touches is meant to look, read and behave, from
the boot menu to a shell session, Neovim, pi, a browser or a chat app. Every
module that puts something on a screen follows this document, and the
`AGENTS.md` of core.nix and of every repository built on it points at it, so
an agent builds to it rather than to its own taste.

It's a living document. No existing example is purely what Joel likes, so the
aesthetic was found surface by surface, and what each surface taught is
written here. It's written so that it can be applied without him: a new
surface is judged against [the aesthetic skill][taste] and the rules here, not
handed back to him to look at. The document records the aesthetic that was
found, not the one that was assumed.

## The Taste

Joel's brief in his own words, the character of the design, what he's liked
and turned down, and the questions a design is judged by are in [the
aesthetic skill][taste], which the theme module gives every agent on the
machine, so an agent working anywhere reads it before designing. This
document is the system built from it.

## The Principles

Every surface is held to the same twelve, and a surface isn't done until each
one is answered for it in [the surfaces table][surfaces].

1. **Keys first.** Everything can be done with the keyboard alone, and done
   comfortably: a popup, a notice, a menu, the margin, a prompt, every
   surface. Each is designed around the keys and then given the pointer,
   never the other way round, and nothing can be reached only by pointing.
   In the launcher the pointer never moves the selection, so there's no
   hover selection (Joel, 2026-10-29: "the launcher window is not meant to
   be mouse navigated").
   Chords are short, keep to the hands' strong positions and favour a
   mnemonic letter, which keeps its meaning on any layout.
2. **Act or wonder.** Something is shown only if Joel would act on it, or
   wonder about it if it were gone. What passes is precise and quiet; what
   doesn't is one step away, behind the thing it belongs to.
3. **One home.** A fact is drawn once on what can be on screen at the same
   time.
4. **The door.** Whatever is shown opens its own detail and controls, by Enter
   or a click.
5. **Found by typing.** Every action can be found by typing what it does, in
   its layer's palette, with its key shown beside it.
6. **Hints in place.** Keys sit beside the actions they trigger, in muted
   type, and each surface can turn them off once they're learned.
7. **Modal, as vi is, and never hidden.** Every list and text box has vi's
   modes, each with one purpose ([Vi's Keys][vi]). A mode other than normal
   always shows that it's on, and Escape always leaves it.
8. **One gesture per meaning.** j and k move, Return goes in or confirms
   and - goes up, the only keys that step a level, Ctrl+O goes back, /
   finds, : names a command, and each layer has one "what's here" key.
   Where vi has a key for it, the key is vi's.
9. **Collapses on purpose.** As space shrinks, a surface gives way in a
   written order, never by truncation.
10. **The theme, whole.** Type, colour, marks, space and motion come from
    the theme and change with it.
11. **Customisable at no cost.** Every choice is an option, rendered into the
    program's own files when the machine is built.
12. **Fast.** Inside the latency budgets, at the panel's full refresh rate,
    with nothing spawned or polled that needn't be.

## Written for Joel

Anything put in front of Joel to read is written for him, not for the
agents that made it: a look on his look list, a page, a brief, a landing's
line, a notice. Joel, 2026-11-11, of a research synthesis sent him: "anything
that is sent for me to look at needs to be written for me, like what the UX
canon says is not written for humans to read. i tried, it is too hard for
me to parse."

- **What it means for him comes first.** It opens with what changes for him
  or what he's asked to do, then why, in short sentences of plain words.
- **An example of his own.** Each point carries one thing from his own
  machine (a row, a count, a window), never an abstract case.
- **The working stays one step away.** Citations, identifiers, codes,
  numbered rules and field names stay out of what he reads, kept in a
  record for agents beside it: a research document, a drawer's facts, a
  page's text twin.
- **Why it's there comes with it.** A look says what it is, why it matters
  to him now, what he's asked to do, or that nothing is and it's just to
  see, and which hypha it belongs to, so he can place it days later.

## The Quality Bar

A surface is done only when all of this is true, and nothing is shown to Joel
for judging before it's been judged here first.

- **Driven by keys.** Everything it does has been done with the keyboard
  alone, from the chord that reaches it to :q, and its check does it
  that way too.
- **Designed first.** Its three tiers, the facts it owns, its collapse order,
  its palette entries and its keys are written in the surfaces table before
  it's built, and judged against [the aesthetic skill][taste].
- **Seen in every state.** Each state it can be in (empty, one item, many, too
  many, long text, an error, two monitors, a monitor plugged in and out, after
  suspend, every theme) at every breakpoint, as a full-size screenshot, read
  pixel by pixel: alignment to the grid, optical spacing, baselines, how the
  ligatures fall, whether anything could be taken away.
- **Measured.** Its first frame and latency against the budgets, its motion at
  the full refresh rate without a dropped frame, no CPU at rest, no process
  started where one isn't needed. Measured with the defaults and again with a
  heavily customised configuration.
- **As deep as the deepest.** Every program, device and service the desktop
  touches is integrated with the same care as the best of them (Joel,
  2026-11-07: "every integration has an insanely high bar of nerdiness and
  integration and each should be given the same care"). It shows every true
  figure its source has, live and in its own units, in its place, its
  drawer, its : commands and its command line; it's found by typing as the
  rest are and laid out to this document, none a thinner cousin.
  **Check:** every figure the source gives is shown or named as
  left out with a reason, and it holds up against the deepest integration
  of its kind, row for row. Printing is left out whole, with no printer
  set up (Joel, 2026-11-07: "i don't really care about printing at this
  point"), so a print dialog shows only what GTK and Qt give it.
- **Whole.** A theme switch leaves nothing of the old theme behind, the
  legibility check passes, and its keys are in the map without a clash.
- **Proven.** Every bug found gets a check before its fix, and the check is
  seen failing first.
- **Tried as he works.** It's been used the way Joel uses it and at his
  scale: dozens of windows over many workspaces, on the laptop's keyboard and
  on the ErgoDox. A design that only holds up for a few things isn't done,
  however tidy its reasons.
- **Better, where a habit changes.** A key, a gesture or a flow he already
  uses changes only for something clearly better by this document's own
  terms, and the change is said plainly when it ships: what moved, where it
  went, and why.
- **Accounted for.** Every check in [Every Pixel Accounted For][pixel] has
  its answer, and the answers are shown with it.
- **Judged whole, before it merges.** A change that moves anything on a
  surface carries its shots at 1.5 and 2, cropped where it changed, and a
  table of what it changed measured to the ink: each gap by its rung, each
  edge by its column, each baseline by its pitch, each run by its level, each
  ink by its colour. A design review judges type, space, alignment and
  colour together on those shots and answers within half an hour, and the
  change merges on its pass (Joel, 2026-11-05: "you are not considering
  enough design elements when changing things"). If no answer comes within
  half an hour of the shots, it merges on its owner's checks and is judged
  after, a miss fixed forward, so nothing waits on the review. A change that
  draws nothing differently says so and needs none.
- **Said, where it's unfinished.** Whatever hasn't met all of this is called
  unfinished when it's shown, never done.

## Every Pixel Accounted For

Joel's bar for everything he sees and touches, set on 2 November 2026,
after the second look at the desktop's keys and type failed:

> i want greater emphasis on typography as well as excellent use of colour,
> insanely tasteful UI design and UX. I want something you could put up in
> an art museum that is also insanely functional, that fits my aesthetics
> for form and function. no detail can be ignored. every pixel of
> whitespace must be accounted for. alignments, available space, all
> interactions, each must be amazing. the same story with how i interface
> with a keyboard.

The quality bar says when a surface is done. This section says how each part
of it is shown, so a design arrives with its proof rather than a claim. Each
check is answered with a measurement, a file and line, or Joel's own words.
A check left unanswered is a fault, not a gap to explain.

Measurements come from full-size screenshots at the scales Joel's screens
use, 1.5 and 2 today and any he adds, cropped to the part being measured
before they're read, never judged by eye. A grey is read as the mean of a
flat patch of it (`-colorspace gray -format '%[fx:mean]' info:`). Ink is
found by thresholding the crop midway between the grey of its ground and
the grey of the faintest ink in it, so muted text and hairlines count,
then trimming it and printing what's left, in device pixels, as width,
height and offset (here at 30%):

```sh
magick crop.png -colorspace gray -threshold 30% -trim -format '%wx%h%O\n' info:
```

On the wallpaper, where no ground is flat, ink is found by its colour
instead: `-fill white -fuzz 6% -opaque '<ink>' -fill black +opaque white`
before the trim. A baseline is the bottom of a crop holding only letters
that don't descend, such as capitals and figures. A line's pitch is the
distance from its baseline to the next line's: a surface names the pitch
of each kind of line it sets, and a row's pitch is its height.

### Typesetting

- **Type carries the design.** Hierarchy comes from the type levels (size,
  weight, face, case and colour, each with its own job), set as a
  typesetter sets a page, never from a stock
  template's sizes and boxes (the first look, 2026-11-02: "the typography is
  middling ... not leveraging type and typesetting enough"). **Check:** a
  table of every run of text on the surface, giving its face, step, weight,
  colour, OpenType features and line pitch, and why it differs from the
  run nearest it. Two runs that differ for no written reason are a fault.
- **Set, not styled.** Figures, case, ligatures, punctuation and breaks are
  chosen: tabular figures where a number changes in place, a face's case
  forms beside capitals, real punctuation, a name cut only at a whole word,
  no widow and no hyphen break. A figure keeps three significant digits,
  taking the next unit past 999 ("370 Mb/s", "1.20 Gb/s"), and a negative
  one the real minus ("−48 dBm"), never a hyphen; a figure that names
  rather than measures keeps every digit and gains no zeros (a mode's
  "120.001 Hz", a channel's "5,745 MHz", a version, a charger's offered
  "5 V · 20 V at 3 A", a learned set point's "2 klx"), while a measure keeps
  its zeros ("0.500 A", "96.0 ppi") but no more places than it's read to
  (a temperature's tenths: "5.2 °C", "−0.2 °C"), and a measure at zero
  reads 0 ("0 lx"). Sizes are decimal, worked out
  from bytes ("1.52 GB of 4.08 GB", "915 MB"), never a GiB beside a GB;
  thousands take a comma ("4,000 K", "2,400 rpm"); a scale reads "2×",
  never "200%"; and a pair says which is which ("12 kB/s in · 0 B/s
  out"), in and out at this machine's own links, down and up only for
  the internet line's speed, as every speed test says it. A range reads
  "118 ms to 136 ms", and one that holds still "127 ms · steady". A
  moment reads as When writes it: today its bare time ("15:20"), then
  "yesterday 23:40", a weekday within six days, "28 Oct", and forward
  the same ("tomorrow 00:10"), with "at" only before a bare time. A
  count says what it counts, never its source's name ("24 known · 15 on
  Wi-Fi"), a part of it that's zero gives way, and one its row
  already says isn't said again ("all on Wi-Fi" under "9 devices"). A run
  of items joins with dots, never a comma beside a dot, and a qualifier
  follows its figure after a dot ("−60 dBm · strong", "Wed 2 Dec · a
  guess"). **Check:** each feature named in the table
  and seen in a crop at the device scale.
- **At least what it replaces.** A redesign keeps whatever today's surface
  does better (2026-11-02: "the existing launcher design has better
  typographic presence in some ways than what you have presented").
  **Check:** today's and the new, cropped side by side at one scale, with
  what each does better written beneath them.
- **What he likes stays.** A face, a size or a weight he hasn't turned down
  changes only for a reason he gave (2026-11-02: "the lock clock font face
  is nicer as is, why the font change?"). Where this and a change he'd feel
  pull apart, this wins: the change is made in what he hasn't liked.
  **Check:** every change to something already on his screen names its
  reason and whose it is.

### Colour's Use

- **Every pair measured.** **Check:** each pair of ink and ground on the
  surface, by colour, with its contrast in every theme, measured on the
  colours the screenshot shows, since a floating ground is translucent.
  Each passes what the theme's build holds (`modules/theme/home.nix`, which
  [Themes][themes] describes): 4.5:1 by WCAG for text, and by APCA Lc 75
  for text and strong, Lc 60 for muted and Lc 45 for a mark's hue. On the
  raised and selection surfaces muted isn't drawn, as [Colour][colour]
  says, so what would be muted is measured as text there.
- **Colour says something.** The accent marks only where the keys go, once
  per screen state; a mark's hue says its kind; text keeps to the text
  colours. **Check:** a list of every coloured thing on the surface and the
  kind or state it says. Anything coloured that says nothing is a fault, and
  so is a second accent.
- **Structure in type, warmth in colour.** Colour gives the focal point and
  the warmth, never the structure. **Check:** a greyscale render of the
  surface, in which the runs ranked by grey and weight fall in the type
  table's order of hierarchy.

### Whitespace

- **Every gap has a name.** Every space between two inks, inside a frame
  and outside it, is a rung of [the ladder][space], a level's pitch, a
  number of beats, or what a row leaves above and below its text once the
  text is centred in it, measured to the ink (a capital's top, a baseline, a
  mark's edge), never to a text box. **Check:** the screenshot with each gap
  measured in device pixels and named by its rung. A gap off its rung by more
  than a device pixel, or one nobody can name, is a fault.
- **Equal where it says it is.** The room round a thing is the same on every
  side, measured to the ink: a frame's padding, a notice's, a band's room
  over and under its text. **Check:** its four measurements, within a device
  pixel.
- **Space groups.** What belongs together sits closer than anything else
  does to it: each gap is its level's rung, and every rung is wider than the
  one inside it, so two levels never share a space and nothing inside a thing
  is wider than the space round it. **Check:** each group's inner and outer
  gaps, by rung. A pair equal or inverted is a fault, and the surface reads as
  cluttered.
- **Never cluttered.** A surface has only what Joel would act on or wonder
  about (2026-11-02, of the notices: "whitespace issues ... feeling quite
  cluttered"). **Check:** every element listed with what he'd do with it or
  wonder about it. An element that answers neither goes.

### Alignment

- **Few edges, every one named.** Every left and right edge lies on a named
  column: the frame's inset, the mark column, the text edge, the flush-right
  edge. **Check:** the columns listed, and every ink edge on one within a
  device pixel. Where a shape's optical edge differs from its ink (a round
  letter's overshoot, a mark drawn small in its cell), the column takes the
  optical edge, and the check says so.
- **Baselines on the pitch, marks one height.** **Check:** every baseline
  measured against the surface's line pitch, and every mark's ink one optical
  size, centred on the capitals' middle, as the skill's "Marks one height"
  asks. One size is equal area, not equal height, since a wide mark made as
  tall as a narrow one turns heavy: each is scaled so the square root of its
  ink's width by height is 15, no wider than its cell and no taller than 15,
  measured at load from the font, with no table.
- **Shared across neighbours.** A surface beside another (the launcher and
  its drawer, a notice and the margin) lines up with it. **Check:** the
  shared edges named and measured.

### Space Available

- **Room used on purpose.** Every region is content or a named space. An
  empty region taller or wider than huge needs its reason written beside
  it, and text cut short while room is free beside it is a fault.
  **Check:** the screenshot with its empty regions marked and their reasons.
- **At every size.** **Check:** every state at every scale his screens use,
  the longest name, the empty list and the full one among them.

### Interactions

- **Every interaction written before it's built.** **Check:** a table of
  every state and every key in it: what it does, what the screen does in
  answer, how long it takes against [Latency Budgets][budgets], and which of
  the theme's motions carries it. A mode Escape can't leave, a key with no
  visible answer, or an answer that waits is a fault. So is a surface with
  no way out, which :q, ZZ and Space w don't close, and so is one Escape
  closes.
- **Felt, not just correct.** **Check:** each transition timed frame by
  frame at the panel's full refresh rate, from the program's own frame
  times or a screen recording stepped through a frame at a time, with no
  dropped frame, no jump and no jitter.

### The Keyboard, on Both Keyboards

- **Every key named where it sits.** **Check:** each key a design uses,
  with its place on the laptop's keyboard (a letter from
  `modules/keyd/colemak-dh.conf`, any other key where the laptop's keyboard
  has it) and on the ErgoDox (layer, hand and finger, from
  `modules/ergodox/keymap/keymap.c`).
- **The ErgoDox's facts.** On its base layer each hand's home row is
  tap-hold: held, the little finger is Ctrl (A and O), the ring finger Alt
  (R and I), the middle finger the symbols (S and E), the index finger Super
  (T and N) and the key inside it the number pad (G and M). Super is bare on
  both thumbs as well, beside Space and Backspace, and Escape is bare in
  both top corners. Shift is bare on each outer column, under the little
  finger, so Ctrl and Shift held on one hand ask one little finger for two
  keys. F1 to F10 are bare across its top row; the laptop reaches them as
  its own keyboard does.
- **Neovim's way: modes and a leader, not new chords.** What's done often
  is a single key in a mode, or Space and then a letter, as in his Neovim
  (2026-11-02: "all of those ctrl keys do not feel very vim to me"). On the
  ErgoDox a Ctrl chord pins the weakest finger on a letter, where Super's
  index finger is the strongest, which is why the desktop's Super chords are
  comfortable. A key held to repeat, such as a motion, is never a home-row
  letter there, since those are modifiers when held. **Check:** every chord
  led by Ctrl or Alt in the design, each with its reason. Neovim's own (the
  Ctrl+D, Ctrl+U, Ctrl+F and Ctrl+B that [Vi's Keys][vi] keeps), the
  desktop's copy and paste, Super's second modifiers ([The
  Keyboard][keyboard]) and the terminal's Ctrl+Shift layer, which he uses
  and which waits for its own review against the little-finger rule, stand;
  a new one for something done often is a fault.
- **Bare keys first.** What's done often ends on a key both keyboards have
  bare, as [The Keyboard][keyboard] lists them. **Check:** each key for
  something done often, and that both keyboards have it bare.
- **Only the keyboards plugged in show** (Joel, 2026-11-07: "seeing ergodox
  layouts and shit when it isn't plugged in is weird as fuck"). Every
  surface that names or draws one keyboard's keys (the layout card, the
  glance's layer mark, the Keyboards place, hints, key lists, the guide,
  the greeter and the lock) reads one list of the keyboards connected now,
  asked of the input stack rather than guessed from config, and the
  laptop's own is always on it. A keyboard not plugged in is absent, never
  listed as not connected; a key only it has is named only while it's
  there, and keys are otherwise named as the laptop has them. Plugging one
  in or out changes an open surface within a second, with no notice, so
  Super+K shows the laptop's Colemak keys while the ErgoDox is away and the
  ErgoDox's layers while it's in.

### Where Each Choice Came From

- **Every choice has a source.** **Check:** each choice names where it came
  from: Joel's words with their date, his configuration by file and line,
  his keyboards, this document or [the aesthetic skill][taste], or research,
  cited. A choice with none is marked as the designer's own, so he sees it
  (2026-11-02: "what actually has impacted your design choices? you don't
  seem to have dug very deep").
- **Changed enough to feel.** A redesign is shown beside what it replaces,
  with the differences he'd notice at a glance listed first (2026-11-02:
  "the UI still doesn't feel materially changed"). **Check:** that list. If
  it holds only measurements, it isn't a redesign yet.

### Who Judges

A design is still judged without him, by this document and [the aesthetic
skill][taste], and never handed to him to find its faults. A reviewer checks
facts, measurements and these rules, and nobody stands in for his eye: a
panel judging in his voice passed the second look, and he failed it. Once
every check here is answered and its designer would hang it in a museum, a
design that changes what he sees is shown to him, and his verdict stands
over any reviewer's.

## Type

Two faces do the work: Monaspace, a monospace, and Fraunces, a serif. Beside
them, a script face draws the letters neither has, and Mona Sans is kept only
for other people's programs.

- **No sans-serif unless it earns it** (Joel, 4 November: "I don't like
  seeing sans-serif fonts in the launcher, the current one feels so out of
  place. like if the sans serif has some more class to it maybe, but
  generally, not a fan of sans-serif"). Nothing of ours sets a sans: what
  the mono doesn't set, the serif does. A sans comes back only if it has real
  class and beats both, side by side in shots at 1.5 and 2. The shell's
  theme gives it no sans to name, so one can't come back by accident.
- **Monospace** lives where characters line up or the content is code: the
  terminal, Neovim, a launcher's input and a row's name, numbers that change
  in place (a clock, a volume, a battery), keyboard chords, paths and commit
  hashes.
- **Serif upright, for words to read** (Fraunces roman, weight 380, opsz 14,
  SOFT 50, WONK 0, as the reader's page sets its text): a launcher row's
  words and notes, a notice's words, the lock's day and what it says, the
  greeter's words and the words of a password prompt. It's at the name's
  size, on the mono's baseline, so a row stays one line: the name leads by
  its weight, and the words follow by face and colour. A line holding a
  strong span (a prompt's owner, the greeter's
  name) sits at Regular 400 with the span at SemiBold 600, since Qt's span
  styles can't move the weight axis and Fraunces names no 380 or 500.
- **Sans** (Mona Sans) stays only where another program draws its
  own interface: GTK and Qt programs, Spotify, GIMP and web pages that ask
  for a sans, whose layouts are built for one. Programs whose words we set
  (mpv, zathura, swayimg, the boot screen, the camera, inlyne) move to the
  mono and the serif too.
- **Monaspace's own art, on purpose.** Texture healing and the coding
  ligatures wherever monospace is drawn, but for texture healing in kitty,
  which shrinks a glyph wider than its cell to fit it. The other Monaspace
  voices only where they mean something, such as a second voice for italics
  so comments read as handwriting, chosen by looking.
- **Serif italic, the voice** (Fraunces, italic, weight 380, soft and wonky, drawn for 24
  points) is the desktop's voice: what the launcher says to Joel rather than
  what he typed, such as its words when nothing is shown. A field's hint
  isn't: it's set as typed letters are, muted, the caret at its start, so
  it reads as something he could have typed (Joel, 13 November). Upright,
  at the Title level below, it names a place and the thing a launcher's
  drawer is about. Joel, 2 November: "i love serif, i'm willing to give
  fraunces a try".
  It's sized by capitals, not by its em: Monaspace's stand 0.730 of an em
  and Fraunces' 0.700, so it's drawn 0.730 / 0.700 as large and sits on the
  line Monaspace would, aligned by baseline.
- **Script** (Noto Sans Hebrew, Noto Naskh Arabic, Noto Sans CJK) draws the
  letters the other faces lack, script by script, such as a calendar's date
  in its own script. A letter missing from the face a surface names comes
  from it, before any other font. Words a surface knows are in one script
  name that script's cut beside their face, `Theme.script.serif.hebrew` or
  `Theme.script.mono.chinese`: serif cuts beside Fraunces, sans beside
  Monaspace, and Chinese in its own cut, since a fallback would give its
  Han the Japanese forms.
- **Numbers are typography too.** Tabular figures wherever a number changes
  in place, so it never jiggles; units set smaller than the number; the same
  precision for the same quantity everywhere.
- **One scale.** Sizes come from one base and one ratio,
  `jitsusama.theme.type`, so every surface draws from the same few steps. The
  ratio is a major third, 1.25, from a 10.5 point body. Only some powers are
  used, so every step taken reads: a surface that seems to need a size
  between two of them needs a weight or a colour instead. No level of the
  shell's takes section; it's kept for the reader's page.

  | Step    | Power | Size (pt) |
  | ------- | ----- | --------- |
  | small   | -1    | 8.4       |
  | body    | 0     | 10.5      |
  | large   | 1     | 13.1      |
  | section | 2     | 16.4      |
  | title   | 3     | 20.5      |
  | display | 6     | 40.1      |
  | hero    | 8     | 62.6      |

### The Levels

Joel, 4 November: "our typography game is still weak. we are not levraging
different weights and sizes enough to build a good hierarchy of information."
The scale had been used as a zoom, one size for a whole surface, so within a
surface everything was one size and one weight, and colour alone ranked it.
Now every run of text names one of eight levels, and the levels rank it.

- **Each dimension has one job.** Size says the tier: a title over content,
  content over a surface's furniture. Weight says what to read first in a
  line. Face says what kind of thing it is: the mono for a name or a figure,
  the serif upright for words to read, its italic for the voice. Capitals
  with tracking say "label". Colour says focus and state; it never ranks
  alone. Space groups.
- **Two cues a step.** Neighbouring levels differ in at least two of size,
  weight, face, case and colour. One 1.25 step of size alone, or 100 units of
  weight alone, reads as texture, not rank, and light ink on a dark ground
  hides it further. **Check:** the typesetting table names the two cues
  between each run and the one nearest it.
- **At most four levels on a surface** at once, and three in a row, since
  working memory holds about four things.
- **Selection never changes weight.** The fill and the strong colour show it,
  so weight means only a level.
- **One strong for each state.** Strong is the one focal thing: the selected
  row's name, a drawer's title while it's shown, or a notice's sender.
- **Figures are the mono's**, the lock's clock and a drawer's time among
  them; figures inside a sentence are the serif's.
- **Optical size follows the size drawn.** Never a poster cut (opsz 72 or
  144) at a title's size or below.
- **Italic means the voice**, nothing else, in the shell: not emphasis,
  not a clock's seconds. A document the reader shows keeps a document's
  italic, its emphasis and its third-level headings.
- **No raw size or weight.** A run of text names its level, never a step, a
  size or a weight; `type-is-set-by-level` fails on one that doesn't.

The serif's sizes are the mono's grown by 0.730 / 0.700, so both share a cap
height. Weights are Monaspace's (it has 400, 500 and 700) or Fraunces' wght
axis.

| Level   | Face and setting                                         | Step    | Case                | Colour                                                   | What goes at it                                                                                                               |
| ------- | -------------------------------------------------------- | ------- | ------------------- | -------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Display | Monaspace 400, tabular figures                           | hero on the lock and greeter, display on a plate | as is, -0.01 em | text on a wallpaper, strong on a plate                 | a clock or a time shown large                                                                                                 |
| Title   | Fraunces upright, wght 640, opsz 14, SOFT 100, WONK 1    | large   | sentence            | strong                                                   | a drawer's title, a place's name in the launcher's head, a dialog's heading, a page's section                                 |
| Name    | Monaspace Medium 500                                     | large   | as written          | text; strong when selected or as a notice's sender       | a row's name, a notice's sender, a window's title                                                                             |
| Figure  | Monaspace 400, tabular figures                           | large   | as written          | text; strong while typed                                 | a fact's value, a figure in a row, the typed query, and muted, a field's hint while nothing's typed                            |
| Words   | Fraunces upright, wght 380, opsz 14, SOFT 50, WONK 0     | large   | sentence            | muted beside a name; text alone                          | a row's words, a notice's words, a drawer's prose, the lock's day, a prompt's ask                                             |
| Voice   | Fraunces italic, wght 380, opsz 24, SOFT 100, WONK 1     | large   | sentence            | muted as a hint; text when it speaks                     | what's said when nothing is found, the drawer's line on what needs him                                                       |
| Note    | Monaspace 400                                            | body    | as written          | muted; text on the selection and for a chord             | a row's side note, the count, chords and their hints, the foot, a fact's label, a notice's program and time; units at small |
| Label   | Monaspace Medium 500, the `case` feature                 | body    | capitals, +0.16 em  | muted                                                    | a drawer's eyebrow, a group's heading in a list                                                                               |

Label is Note told apart by case, so a surface counting its levels counts
them as one. Label's capitals are for our own words: a name from the world,
an address, a repository, a folder or a file, is never re-cased, nor is a
figure's unit ("on 2.4 GHz · network"), so an eyebrow carrying one
is set in Note as written ("8IDU4E · core.nix · since 21:52"). A
terminal table's column, which has no second face for it, puts its unit
after its name as written instead (POWER dBm), as
[docs/commands.md](commands.md) says. The
eyebrows of one place share one shape, where the thing
is and then its kind ("via Example ISP", "eero Pro 6 · node", "on Study
· Wi-Fi"), and say no state, which its first fact says. Nothing the
launcher shows names a daemon: it says where a thing came from ("set by
hand · location", "via Wi-Fi · location", "via cell towers ·
location"), never what told it, such as GeoClue, and never a source it
can't tell ("found · location"). Short of room,
an eyebrow gives way by whole items from its end, as a note does. Each
surface says which levels it shows, in the surfaces table.

## Space

One unit and a scale built from it, `jitsusama.theme.space`, so the padding in
a menu, the gap between windows and the margin of a notification are the same
few values. At a display scale of 2, every edge lands on a whole device pixel.
The unit is 4 logical pixels, and the steps sit one unit apart where a pixel
shows and further apart as they grow:

| Step | Units | Pixels | Taken by                                           |
| ---- | ----- | ------ | -------------------------------------------------- |
| xs   | 1     | 4      | the tie rung                                       |
| s    | 2     | 8      | the mark rung                                      |
| m    | 3     | 12     | the apart rung, the beat                           |
| l    | 4     | 16     | the items rung                                     |
| xl   | 6     | 24     | the inset rung, the large pitch, niri's gap        |
| xxl  | 8     | 32     | the frames rung                                    |
| xxxl | 12    | 48     | the screen rung, a row of the launcher or a prompt |
| huge | 16    | 64     | the bound past which empty room needs a reason     |

Whitespace groups things before borders or boxes do. Start with too much space
and take it away. Density follows the moment: dense and scannable where Joel is
mid-task (a launcher, a status line, a prompt), roomier where he reads (a
notification, a dialog, the greeter).

### The Ladder

A step says how big a space is; a rung says why it's there. Joel, 2026-11-05:
"do more research on design, particularly around not just how typography but
white space gives topology and hierarchy awareness." Space is how the eye
learns what belongs together and what outranks what, ahead of colour or a box,
so every gap belongs to one level of structure, and **each level's gap is wider
than the one inside it**: inner at one level is outer at the next, from a mark
to the screen's edge, the same on every surface (Bureau Gorbunov's inner and
outer; NN/g on proximity). A surface names the rung, `Theme.space.rung.items`,
never the step, and `space-is-set-by-rung` refuses a step where a rung belongs;
the theme refuses a ladder that doesn't widen outward.

| Rung | Pixels | Between |
| ---- | ------ | ------- |
| tie | 4 (xs) | the parts of one token: a chord's keys, "Space ?", the gutter's numbers and the ground |
| mark | 8 (s) | a mark and its text, a key and its word, "? keys", a dot and what it joins |
| apart | 12 (m) | two runs of one thing: a name and its words, typed text and its count, a title and its hint, chord and chord |
| items | 16 (l) | things on one line: hint and hint, fact and fact |
| groups | 20 | groups on one line (the facts, the state, the hints), and column and column |
| inset | 24 (xl) | a frame and its text, on every side, to the ink |
| frames | 32 (xxl) | floating frames that belong together: the launcher and its drawer, notices in a stack |
| screen | 48 (xxxl) | a floating frame and the screen's edge, every frame alike |

Groups take 20, the one rung off the scale, since the ladder needs one between
things on a line and a frame's own room: no gap inside a frame passes the room
round its text. A drawn boundary outranks space, so a region may take a hairline
rather than a wider gap, and tiled windows, each bounded by its border, keep
niri's gap between them with their own text at the inset.

Down a surface, space counts in lines, as a page's does (Bringhurst;
Müller-Brockmann). The **beat** is 12, half the large pitch, and every space between
blocks is a whole number of beats, so a row (48), a drawer's line (24) and
home's group gap (12) fall on one grid and lines at two pitches side by side
meet on it. Each level carries its **pitch**, baseline to baseline,
`Theme.level.note.pitch`: Note and Label 20; Title, Name, Figure, Words and
Voice 24; Display 56. A Title is its line's size, told apart by weight and
colour, never by size (Joel, 2026-11-06: "use weights and not size for
that"), so a head is a band like the rows.

- **Lines of one thing** sit at their level's pitch.
- **Things of a kind** sit a row or a pitch apart, and a beat further where any
  can take two lines, so a wrapped line is nearer its own thing than the next
  thing is.
- **Groups** take a beat more between groups of rows, an empty line between
  groups of lines. A group's heading sits a pitch above its first thing, its
  group's gap above it: a heading belongs to what follows.
- **Regions** of a frame part at a hairline: the head over the rows and the
  foot under them alike, the foot's baseline a row below the last row's. The
  hairline runs inset to inset, the width of the ink, and never meets the
  frame, since a rule that meets it cuts the card into boxes. A
  plate's head is a region of its own: its eyebrow a Title pitch above the
  title, the body two below it, back on the beat.
- **A frame's bottom is set**, never what whole lines happen to leave: where
  a status line closes it, the bottom falls where that band's text centres.

The rest follows from the ladder:

- **The frame's edges keep the inset; text in a band centres in it.** The
  inset is measured from the frame's inside edge, its border left out, to the
  ink: the side's first and last ink always, and the first cap's top and the
  last baseline where no band edge is drawn. A band, the room between two
  edges (the frame and a hairline, or two hairlines), sets its text optically
  centred between them: its baseline at the band's middle plus a quarter of
  its capitals and x-height together (Joel, 2026-11-05: "the launcher find
  box text is not vertically aligned within its box, it is more heavily top
  aligned"). A band's height comes from the rows' rhythm, the head's
  baseline a row above the first row's, so the head, a field and the status
  line read alike. A head with no rows under it, a prompt's or the picker's,
  has no rhythm to size it, so its capitals sit the inset under the frame
  and its hairline falls where the text centres, the same room under it.
- **A mark's column is its cell and the mark rung.** A mark sits in a
  square cell one line pitch wide, its text the mark rung after it, so a
  list's names start at `Theme.level.name.pitch + Theme.space.rung.mark`
  from its marks, an indent is the same again, and the column follows the
  type.
- **A stroke isn't a space.** A meter's bar, a wave's bars and the room in a
  texture are counted in hairlines, `4 * Theme.border`, never named by a rung,
  and each says in a comment that it's a stroke or a texture.

- **One baseline a line.** A line's pieces share one baseline, found by
  centring its largest level's capitals in the line; a smaller level takes that
  baseline, never the centre of its own capitals. A note beside a head sits on
  the head's baseline (Joel, 2026-11-05: "which? &etc. need to be baselined
  with the text to their left"). In a band, a line centres the largest level
  it holds now, so the head's line settles a few pixels as a place's Title
  arrives with the rest of the change, and every state stays centred; the
  band and the rows never move.
- **Held room at the far end.** A place that keeps the widest room it's needed
  keeps it after its cluster's last item, never between items, so every gap is
  its rung. Return's slack sits inside its own place, between the dot that
  joins it and its key, so the dots run evenly a rung from each hint, and as
  the selection moves and Return's words change, nothing before the dot moves
  (VKCF3Z, 2026-11-08).
- **Rows tile, as Vim's lines do** (Joel, 2026-11-06: "rows in the launcher
  should have padding instead of margins"): a row is a band with its room
  inside it, and bands meet with no gap. A one-line band is 48, its line
  centred by the band rule; a taller row keeps an apart (12) over its first
  line and under its last. The cursor row's ground fills its whole band,
  from one inside edge of the frame to the other, gutter included, square,
  while its ink stays on the inset. The list's first band starts a tie
  under the head's hairline and its last ends a tie over the foot's, so a
  ground never touches a rule. One shape for the launcher's rows, the
  command line's and the drawer's lines. A selection inside a
  line covers its characters exactly, as Vim's Visual does, and so does a
  find's wash.
- **One hairline**: a logical pixel snapped to the device, inset to inset as
  Regions says, never touched by a ground.

## Colour

The palette's colours are given meanings that hold on every surface, and a
surface names a meaning, never a colour value:

| Colour     | Meaning                                                      |
| ---------- | ------------------------------------------------------------ |
| background | behind everything: windows, the terminal, menus              |
| sunken     | below the background: a sidebar, an inactive tab, a list     |
| deepest    | the very back: the overview's backdrop, a tab bar            |
| raised     | above the background: a hovered row, an indicator            |
| selection  | behind what's selected                                       |
| text       | what he reads and acts on                                    |
| strong     | text that stands out: a heading, a selected row, the cursor  |
| muted      | text that gives context: labels, units, hints                |
| rule       | separators and marks that aren't read as text                |
| edge       | the outline of what isn't focused: a window, a field at rest |
| shadow     | the shadow under a floating surface, drawn faint             |
| accent     | where Joel's attention is: one focal point per screen state  |
| on_accent  | text drawn on the accent or on a state colour                |
| alert      | something that needs him: a failure, an urgent window        |
| warning    | something that will need him soon                            |
| success    | something that went well                                     |

Nothing else gets the accent, so it always means "here". The wallpaper is
never dimmed or faded to make room for text: text set straight on a picture
is lifted off it by the theme's text shadows (`wallpaper.shadows`), a crisp
one set off down and right and a soft one around it. The things in the
margin's corner take none: each is drawn inside a dark outline of its own,
as the margin's animals are, which holds it off whatever the picture is
there. Text that may lie over a
window as well gets no box either: the theme's halo
(`wallpaper.halo`) holds it off whatever is behind, shadows of the letters
in the shadow colour, centred, stacked from tight to wide so the shade is all
but solid at the ink and feathers out with no edge of its own. Muted text
sits only on the background, sunken and deepest; on the raised and selection surfaces hints
switch to text, since a muted that read there would be too bright to be
muted.

**Colour goes on marks, never on text.** Text keeps to the text, strong and
muted colours, so it always reads, and marks carry the colour, which is where
the whimsy is. Each mark's hue is a kind of thing, the same kind on every
surface:

| Colour  | A mark for                     | In Osaka Jade | For example                     |
| ------- | ------------------------------ | ------------- | ------------------------------- |
| action  | something to do                | gold          | "Open a terminal" in the launcher |
| program | a program                      | aqua          | kitty's cat, a browser's notice |
| machine | the machine itself             | rose          | the padlock, power, the volume  |
| person  | a person                       | orchid        | a message from someone          |
| voice   | the desktop speaking for itself | turquoise    | an empty list, nothing found    |

The accent is never a mark's: it stays where the keys go, on a border and
the caret. Marks' hues are held to the same contrast as text.

A terminal program draws with the terminal's sixteen ANSI colours, which
carry no meaning of their own, and something that draws in shades, such as a
graph, takes the theme's eight shades from the background to the brightest
text. A command of ours names the theme's colours instead, drawn in 24-bit
colour where the terminal draws it, as [Commands][commands] sets them.

## Marks

One mark per idea, in a single table in the theme that every surface draws
from, aligned to the text's baseline and never decoration. The seed is pi's:
its interface spells its marks in one place, a small geometric set (`▸ · ◆ ◇ ◈
✕ ●`) chosen because it exists in the monospace font and keeps columns
aligned, and its package tests refuse any surface that spells one itself. That
idea holds everywhere now: a mark is looked up by meaning, never typed.

The console's font holds 256 glyphs, since a font of more costs the console its
bright colours, and none of Nerd Fonts' marks, so each mark also has a
stand-in the console can draw, and a surface running on a console (the prompt
in an emergency shell) uses those. The consoles signed in on are kmscon's,
which draws the face itself, so the prompt there has its real marks.

The table is `jitsusama.theme.marks`, each mark with what it means and its
stand-in. Every program that can read it is given it: Quickshell as
`Theme.glyph`, Neovim as `require('theme').marks`, and anything else through
`~/.config/jitsusama/theme.json`, which holds the whole theme.

## Shape and Kinds

Shape is a language too. Every visual property means one thing, the same
thing on every surface, so a glance says what kind of thing is on screen and
where the keys go. Different things look different, drawn from the same few
words, so Joel never wonders what he's talking to.

| Property                    | What it says                                                    |
| --------------------------- | --------------------------------------------------------------- |
| a border, `shape.border`    | this is a thing; its colour says where the keys go: the accent holds them, the edge doesn't, the alert needs Joel |
| the radius, `shape.radius`  | a whole thing: a window, or anything floating; square at its foot where it stands on another, as the launcher's drawer over its card |
| a part's radius             | a part of a thing, always the radius less the border and `shape.inset`, never below square; at one unit's radius, square, since a smaller curve inside a small one wobbles |
| square                      | not a thing at all: text, a hairline, a bar's fill              |
| a hairline across a surface | splits what's typed from what comes back                        |
| cloudy, lifted by a shadow  | it floats above the windows, which stay opaque                  |
| clear by a little           | a terminal's page, which hints at the picture behind the desktop |
| monospace                   | typing, or the machine being precise: commands, chords, figures, programs' names |
| the serif upright           | words to read: what a thing holds or says                       |
| the serif italic            | the system speaking to Joel                                     |
| size                        | the tier, by level: a title over content, content over a surface's furniture |
| weight                      | what to read first in a line, by level; never a state           |
| colour                      | focus and state, and pushing back; never a rank alone           |

No surface picks a radius or a border width of its own; a check refuses any
that does. The kinds that follow from it:

| Kind    | For example            | Border                    | Where                 | Type              | What sets it apart |
| ------- | ---------------------- | ------------------------- | --------------------- | ----------------- | ------------------ |
| window  | a program              | the accent when focused, the edge otherwise | tiled | its own | opaque, but for a terminal's page |
| palette | the launcher           | the accent                | centred on its screen, as far from the foot as from the top, Super+S's line in the same frame; its command line over a picture or a video low, a twelfth of the screen up, so what it acts on stays in view | large, monospace  | a command line over a list |
| prompt  | polkit, the lock screen | the accent, the alert after a wrong answer | dead centre over windows; the lock screen and the greeter low, a twelfth of the screen up, so the picture's sky stays clear | large | a scrim stops what's behind it; who asks and why, in words, then the padlock beside the dots |
| notice  | a notification         | the edge, the alert when critical; it never takes the keys | nowhere over his windows as it comes: a letter beside the cat where it wants him, and its row in the launcher; on a machine set to draw it (`notices.reach`), the one that waits on the arrival line, a step inside the top of the focused screen, centred on the launcher's line as Super+S's line is, and what's playing there too, for its moment | large, both | three groups, the room from frame to ink the same on every side: who first, then the message, then a signature of what sent it and when; Super+N opens those on screen in the launcher, a row each, and with none there what needs him next, a letter at a time |
| meter   | the volume, the microphone, the brightness, the charge when power comes or goes, dictation while it's on, a session's copy to the clipboard as it's made | the edge | bottom centre | body, monospace | reads a level back while it changes; dictation's says what it's doing in a word, with a wave rather than a bar, so it's never the microphone's volume; a copy's sign says which session copied and how many bytes, in one line and no bar, for four seconds, a frame above where a meter stands, taking no pointer |
| map     | the keyboard's layout  | the edge                  | bottom centre         | body, monospace   | the keys where they sit, their layer named, following the board while typing carries on |

**Floating surfaces** are the deepest colour at `floating.opacity`, cloudy
enough to hint at what's beneath without showing it, over a blur of the
windows there. Each asks niri to blur exactly its own rounded shape, so the
blur never spills past a corner. Two light shadows lift it
(`floating.shadows`), and a prompt's scrim is the deepest colour at
`floating.scrim`. The launcher's selected row is the selection colour at
`floating.selection`, an inset inside the border.

**A terminal's page**, the ground its text is typed on, is the terminal's
background at `window.opacity`, 0.88 in Osaka Jade: clear by so little that
the picture behind the desktop shows through as shapes, spruce against the
mist, and never as something to read round. Nothing blurs it, since a blur
turns the shapes into a smudge and the hint is the shapes. Only the page
clears: its text, its cursor and any cell a program colours are drawn
whole, and so is every other window. A theme says the lightest and the
darkest its picture gets (`wallpaper.lightest`, `wallpaper.darkest`: the
most and the least red, green and blue anywhere in it), a check reads the
picture to see that it's so, and the terminal's words are held to Lc 75
through the page over both, so they read over every part of it. A theme
that doesn't say is held over white and black, and by default clears 8%,
the most that holds there. What a theme says of its picture is for that
picture alone, as core's own lock of the wallpapers holds it: a machine
that names another picture is held over white and black and clears 8%,
whatever its theme said, until it says that picture's own ends and how far
its page clears, which nothing reads. The picture is what lies behind a
page in a column. A terminal lifted to float lets the window under it
through instead, and that isn't held: over a white one Osaka Jade's words
read Lc 73.8. Nor is what the margin's cat draws under the windows: a few
cells of its lightest shade pass under a page's edge for a moment, where
the words read Lc 74.6. The page another machine is drawn on, the
terminal's own a little towards the machine's hue and so lighter, is held
the same way: its words are drawn a little towards the
strong text, which keeps them at Lc 75.1 over the lightest the woods get,
where the terminal's own read 73.2. What is made to just hold on the page
itself gives a little up over the picture's brightest part and isn't held
through it at its own bar, which no page that clears at all could keep.
The hold on the words bounds it: in Osaka Jade over the lightest its woods
get, muted text, Lc 60.8 on the page, reads 57.4, and a program's blue,
yellow and bright black, 4.5:1 to 4.8:1 on the page, 3.5:1 to 3.8:1, and a
page any lighter would be refused for its words. Holding those four at
their own bars would mean lightening Omarchy's jade and pine and our reed
and sage across the whole desktop, for the moon and one lit window. Where a theme has no
picture behind the desktop the page is opaque, and on a Mac, whose
terminals draw their own tile inside the window, it's as it was.

**A mark leads a line only when the line is something to act on:** a field,
such as the padlock beside a password or the magnifier on the command line,
or a result in a list, where the marks form a column. In a list a row's
mark says what sort of row it is, so a thing to do never reads like a
figure. An act (a thing with verbs, a verb, anything Return does) wears its
own mark, or else its thing's, in its hue. A row that holds more (an
answer, whose parts are a step in, a row of rows, a collection) wears its
mark muted, since what it's for is inside, and so does a row of Agents that
does nothing and holds nothing, a part nothing reads yet, since it is no
act and would be the one colour on its page. A cell's row, whose Return is
an act of its own (it goes to the cell, answers it or talks to it), is an
act that holds more besides, so it wears its mark in its hue: a live cell
and one that isn't are told apart by their marks, not only by the word at
the right, the first thing a narrow row cuts. A figure, a value an answer's
part only says, wears none, even where Return copies it, and its words keep
the column's edge; a colour's swatch stays, since it is the figure. A row
that says how it stands by its mark, as a budget and its windows do, keeps
a warning's or an alert's hue on it, holding more or not, and a figure of
those wears its mark. Return's own Copy wears the copy mark, as every
Copy row does, never its row's. In a
block of text a mark never starts a line, since it would leave a hole under
itself or push the text off its edge. It sits inline before the word it
marks, or in a signature, as a notice signs what sent it: its mark in a
column of its own, then its name, and the time at the right. Edges line
up to the ink, not the box, so a mark's left edge and the letters above
it share a column.

**Chords are drawn key by key:** a key's own mark where a proper one exists
(⇧, ↵ and the arrows), its name where none does (Super, Ctrl, Alt, Esc,
Tab, Space), and a letter as itself, joined by + with the same room on each
side, all muted, even on the selected row. A chord is spaced the same
wherever it's drawn, in a row, the foot or a drawer's last line ("17 more
· Ctrl + W l"), by one piece that draws every chord, never as a string
typed out (VKCF3Z, 2026-11-07). Super is named, since the NixOS
mark at Note's size reads as a gear (Joel's shot of 2026-11-06 read "⚙ +
0"), and a chord's figures take Monaspace's slashed zero (`cv01`), in
chords, the foot's keys and the key list alone, so Super + O never reads as
a zero. A chord sits at the right of its row, at least `space.xxl` from the
name, but a place's row, at home or in Desktop, hands its chord to the
foot, which teaches Now's "Super + O next time" while the cursor is on it,
furthest from Return and first to give way, since its right says how it
stands. Nothing says what Escape does, since it only ever leaves a mode.

**A row says what it is.** A thing's row (a program, a window, a pi
session, a network, a device, a copy) says its kind at its right edge, muted:
`program`, `window`, `pi`, from one closed list, so a kind is learned once.
Its detail, a window count, a workspace or what the program is, follows its
name, muted. How it stands goes at its right, the state first and then
its figure ("paused · 9:50", "ready · short of memory", "this machine ·
−75 dBm"), never after its name. The key that carries an act ending
something is the foot's alone, never the row's, so the cursor row says how
it stands as its neighbours do (VKCF3Z, 2026-11-09). A note is a run of items, lowercase
where the words are ours, never a sentence with a capital and a stop
("found by its meaning"), written most-needed first, so that short of
room it gives way by whole items from its end, never to an ellipsis
(VKCF3Z, 2026-11-08). A run that wraps, in a drawer or a plate,
breaks between its items, the break taking the dot's place, so no line
ends or starts on one. An identifier wraps at its own marks, each dot
kept with the part before it ("com.onepassword." over "OnePassword"),
and a run of 20 or more letters and digits with no mark, a hash, may
break at any letter once no slash or hyphen fits (VKCF3Z, 2026-11-09).
Short of room, a side of several parts gives way first, by whole parts
from its last back, as a window's "Foot · workspace 2" loses "workspace
2" and then "Foot"; then the words after the name go, by whole items
from their last, and the note with them, and only then does the name end
as a long name does. What's dropped is still in the drawer (VKCF3Z,
2026-11-14). A side of one fact ("256 × 256 px") keeps its share, and a
need (a player's "paused · 0:00 of 1:00") is said whole. Two rows that
would read alike (one track in two players) each say in their note what
tells them apart, and a file's name kept there gives way from its middle,
keeping its start and its ending ("second-…take.mp3"), as a path does;
that is the one "…" a note holds. A file in the Nix store is named
without its hash. A row for an act or a set already says what it is in its name
("Lock the screen", "Windows"), so its chord stays at the right. A thing's
chord is taught in the foot instead, "next time" and the keys. Inside a
collection the path in the field says the kind, so its rows don't. What
the rows say at their right takes one column's room, as wide as the widest
said there since the last key and growing only, within each row's share,
so where a name is cut holds still as "working" becomes "needs you" and
back.

**A long name reads on.** A name too long for its row ends in an ellipsis,
and once the selection rests on it, it reads on in place: after half a
second it slides until its end shows, rests a second, then glides back to
its start. It reads on twice, then rests at its start, ellipsis showing,
until the selection moves, since motion that never ends ranks nothing and
costs frames while he reads; the start is what names the row, moving off
and back reads it again, and the drawer holds the whole name where the row
has one. Only a selection at rest sets it going, so holding an arrow never
does. The slide is a reading motion, not an
arrival: a steady twelve characters a second with soft ends, gathering
speed from rest and settling back in at most a fifth of a second each, so
the eye follows one speed and nothing starts or stops hard. It moves on
the render thread, so a busy shell never stutters it. Only the name
moves, inside its own room, so nothing beside it does, and given up by
the selection it's back at its start at once (Joel, 2026-10-25: titles
"get elipsed really quick"; 2026-10-29: the slide stuttered, was too
slow and started and stopped abruptly). What a row says at its right,
cut to its share, reads on the same way, by the same piece, and never
opens the drawer to be read (VKCF3Z, 2026-10-30). With both cut they
take turns, the name first and then what it says, so only one thing
moves at a time. While it moves, its words fade out over a mark at each
end of their room rather than end cut through a letter, and its end stops
a mark short of the edge, clear of the fade; the fade at its start comes
in only as it slides off it, and goes as it glides back, so no letter
dims at once (VKCF3Z, 2026-11-14). At rest it's drawn as it always is,
with no fade to pay for. Nothing reads on unseen: a closed launcher keeps
its selection, but its rows rest at their start until it opens again.

**Text that doesn't fit reads at a glance** (Joel, 2026-11-11: "i hate
gross line wraps, particularly wheen they make it hard to parse
information"). What's too long is made shorter by design, in a written
order, so every line still says one whole thing:

- **A row is one line, always.** Short of room its note gives way by whole
  items from its end, then its right shortens to its short form ("about
  $604 in all" to "$604"), then its name ends at a whole word in an
  ellipsis and reads on at rest. How it stands never gives way.
- **A source's raw text is made a name before it's a row.** A mail's
  subject, a meeting invite or a window's title loses what the row says
  elsewhere or the drawer holds: "Accepted:", "Invitation:", "Re:" and
  "Fwd:" become the row's state; a schedule after "@", a time zone or a
  sender in brackets, an address and a program's name after a dash go to
  the drawer. "Accepted: Joel / Chad 1:1 @ Every 2 weeks from 11:30am to
  12pm on Monday (AST) (Chad Cromwell)" is the row "Joel / Chad 1:1",
  its right "accepted · 2 Nov". An agent's window is named by its
  session, never its title's "π - " and folder.
- **A link reads as what it points at.** A pull request is "world#2396409"
  and a review on it "world#2396409 review", a page its site and title; the
  address itself is in the nerd fold, whole, where y copies it.
- **Only the drawer wraps, and only where a line is prose or a value.**
  Its title takes two lines at most, broken between words and balanced,
  never one word alone below, and past two ends at a whole word in an
  ellipsis, its whole kept in the nerd fold. A fact sits beside its label
  while it fits, else under it, whole, breaking between words or at an
  identifier's marks; a label never wraps. A bit in the fold whose value
  holds a word too wide to sit beside its name stands under the name at
  the full measure, so a hypha's id is never broken (VKCF3Z, bfdad751).
  Its why and its body wrap as prose at the serif's measure, five lines
  at most, the rest in the fold. With the fold open, the prose keeps the
  whole lines that leave it room, and the last one's end fades over a
  mark, as a long name's does as it reads on, so cut text looks the same
  everywhere; shut, the prose comes back whole (VKCF3Z, 448f6cc6). Acts
  too wide for one line split evenly by width, the longer line first,
  never inside an act and never one alone on a line where another split
  has none: "↵Talk Go To Pause" over "Stop Close".
- **Nothing that reads as one is split.** A figure and its unit, a date's
  parts, a chord's keys, a name and its count, and a time and its zone are
  joined so no break falls between them.
- **Never wrapped:** a row, the foot, the path, a head, a label, a
  figure, a key.

**A figure with a range draws a graph,** set in braille in the monospace
face and always ten characters wide, so every graph is the same size: a
bar for a level (the charge, a light, the volume), filling from the left;
a spark for a history, filling from the right with the newest last, a step
brighter; a strip for a reading of each member, such as each core, from
the left. Every dot lies under it in the edge colour at half its opacity,
so an empty graph and a full one both show where they'd end. It's muted,
text on the selected row, and the warning colour goes on a reading of 95%
or more, or all of it when the row says it warns; a row that's never a
warning however high, as a full battery isn't, says so. While a row says it
warns, what it says at its right takes the warning colour with its graph, one
rule for every such row: an update waiting, a device's charge running low, a
short disk. Its mark keeps its kind's hue, or it stops saying what it is, and
its note in the foot stays plain, since the words already say it. A row's graph sits
between its words and what it says at the right, and the graphs in a list
stand in one column, clear of the widest of those, the name giving way to
it before anything else does. A side of several items beside a graph gives
way first, though, by whole items in the order it keeps them, to a column
of at most three tenths of the row, so a row's name reads whole and the
items left read on in its drawer. A name too long for that keeps its graph
beside the items that still fit, out of the column; the graph goes only
where not one item fits beside it, and only then is the name cut (B3QV1X,
2026-12-14, of a machine's name cut to four letters by its own figures).

**The space from text to its frame is the same on every side, and on every
surface:** the inset rung, measured to the ink, so letters start the same
distance from every frame (a row, a field, a footer, a notice's message, a
drawer's facts). Nothing is nudged by a number off the scale to even out the
ink. Large type sits in rows of `space.xxxl`, as a meter's row does; lines of
one thing sit at their level's pitch, Note's 20 and the large levels' 24. A
footer is a region, a hairline over it, its baseline a row below the last
row's in the launcher and a large pitch below the last line on a surface with
no row pitch of its own, as the picker, the keyboard map and the prompts.

**A notice sits the frames rung inside the window under it,** a frame on a
frame, so it lies on one window and never over the wallpaper or across the
border between two columns, and never nearer the screen's edge than the
screen rung; with no window there, or one too narrow, it sits the screen
rung from the corner. Notices in a stack sit the frames rung apart. The
margin's things stand in the top right corner instead, a step inside the
windows' edge.

**The margin** is how the desktop shows the state Joel is in and what's for
him, without covering a window or taking a pixel from one, and with no word
or sign to learn (Joel, 2026-12-14: "i want a simple screen", "i don't like
squinting to make thiyngs out", "i need to have some indication that
something needs me and the importance of that something"). It isn't a
surface at all: it's pictures set straight on the wallpaper in the gap the
windows already leave above them. Nothing true, nothing drawn, so an empty
strip says all is well.

What's true shows one of three ways, by one rule (`Marks.stands`). **A
thing stands in the top right corner as itself** where its picture is the
whole message: a camera on its tripod while a program reads one, a
microphone while he's in a call, a small screen while his screen is shared
or recorded, a moon while notices are held or he's marked away, a battery
while it runs low. **A letter lies on the focused window's top edge, beside
the cat,** for what wants him and needs words: one for each thing in For
You that needs him, and one each for mail that wants him, Slack to him, a
meeting coming, a sign-in, a disk full or a writer frozen, a Bluetooth
device running low, AI spend's finding, tokens running out and a timer
rung. One thing is one letter: a thing that shows at the top itself, as
tokens running out do, lays no second for its notice put away unread,
though For You holds that too. **The rest is the launcher's to say**
(Joel, 2026-12-14: "perhaps more needs to just be in the launcher and i
just need better indication when somethiyng needs my attention"): Keep
Awake, caps lock, the microphone muted, a locked keyboard layer, music
playing, a power profile, a password on the clipboard, a timer running, a
network ailing, the desktop kept waiting and Slack's posts to the many.
Each of those is its mark at the end of the launcher's foot whenever the
launcher is open, and its row in Now. On a machine without the margin's
cat nothing lays letters, so there what wants him is worn in the foot
with them rather than counted and drawn nowhere.

**The puppy says somebody is waiting on his answer.** While an ask in For
You is waiting on him, what an agent asks, a thing to do that blocks a
session or sessions to reopen, the puppy that sits by the cat's letters
sits up and holds that letter out in its jaws, the one Return
goes to, until he answers or sends it off. What sending one
off means, and whether some asks go ahead without him and so bring no
puppy, are settled with what reaches him and how much it needs of him, not
here. Where no card is drawn as a notice comes, the puppy holds one out for
a meeting he's in with others too (one he said he'd come to, or might, or
holds with somebody else asked), from its start until its call opens
or five minutes on:
the people in it are waiting on him, and nothing else then says it has
begun (2026-12-14: "maybe even introducing the puppy more for certain
things"). A letter the puppy doesn't hold out is something for him that
nobody waits on, and it lies there until he has read it. How the letters lie and how the
puppy moves are the cat's, below.

What comes, comes at once, whether he's typing or not (Joel, 2026-12-14:
"I really don't want my typing stopping anything"). A letter, the puppy's
holding one out and a thing in the corner each begin as soon as they're
true, none waits for his keys to go, and the margin hears none of them. What still waits
there waits on something other than his typing: a thing lingers once
it's gone, a thing or a letter is held back while its program's card is
up, a letter lies where the cat sits, once she sits and the puppy has
brought it, and where she's on no screen the corner's
letter stands once she's been gone two seconds. The cat herself still
hears his keys, for her play.

The corner's things are pixel art, drawn 24 pixels square by the theme
(`modules/theme/things.nix`) and stood in the animals' square of 32, as
the letters and the puppy are, so each keeps its size beside a cat drawn
finer. They stand 22 rows tall on the cat's ground line, which is two of
their pixels above the windows' top edge where the gap has them to spare,
as on his monitor, and the edge itself on his laptop, so the corner is
level with her. Each of their pixels is hers: two device pixels on his
laptop, where one was too small to be seen as one, and one on his
monitor, whole at both scales, so a thing is as sharp at 1.5 as at 2.
The last stands with its ink the mark rung inside the right window's
right edge, a step in so it lines up with nothing by chance, and each
before it four of its pixels to its left, ink to ink. They read from the
edge inward by how much each asks: what's on air nearest the corner (a
camera, a share or a recording, a call), then what wants Joel (the
battery), then what was left on (the moon), and within each in the
overview's order. Two facts drawn as one thing stand once: a share and a
recording are one screen, do not disturb and marked away one moon. A
thing is drawn in shades of the text inside a dark outline, as the animals
are in shades of the voice, so it holds on any picture and takes no shade
from it. What's lit on a thing says how it stands, and nothing is told by
colour alone: a thing on air has its lamp lit, in the alert; a call that
only rings is the microphone with its lamp out, since nobody hears him
yet; one that has
just gone stays fifteen seconds in its place with its lamp out
(`margin.linger`), so a camera that was on for a moment is still seen to
have been on, and nothing else lingers; a battery's charge is the warning
while it runs low and the alert once it needs him now. No thing carries a
badge or a count, and one coming or going moves the others without a
slide: a thing that came true by itself rises from behind the windows'
edge, one his keys turned on stands at once, and either is gone at once
as it goes. A card or a picture, never both: while a program's
notice is on screen saying the same thing, as pi's want or a call ringing
does, its picture waits for the card to go. What comes true by itself, a
camera a program opened or the battery running low, arrives as one notice
of its own, signed with its mark and name and carrying what can be done
about it, and again, urgent, when it comes to need Joel now; what his own
keys turned on, and what was already true as the desktop started, says
nothing, since he knows. Every battery runs low at 20% and needs him now
at 10%, the laptop's and each Bluetooth device's alike: each device is a
notice and a row of its own, signed with its name and drawn with its
kind's mark, so a headset running low never reads as the laptop. Its row
in Now is its own row in Bluetooth, saying "12% · running low" at its
side, never a second way of drawing it. Once low, a battery only goes
deeper until it charges or rises five points past the mark, so a charge
wavering about a mark is never said twice. The desktop or its apps kept
waiting on the same thing, memory, the disk, the processor or niri, for a
minute is held for the launcher to say, as something left on, from
lag-watch's windows; a moment's wait never is, since Joel feels it
himself, and the launcher's "lag" says what waited.

What each is, in words, is the launcher's Now, opened by Super+O on its
first row, For You, or by clicking a thing, on that thing's row: a row
each, its mark, its name, how it stands at the right, and what more there
is to know in the footer, grouped by how much it asks with what wants Joel
first. Return does there what it does on that thing's row anywhere, and
Ctrl+] goes to it in its own place. Nothing grows: anything past the gap
would lie over a window. The corner stays while the overview is open,
which draws nothing of the desktop's own, and it shows in a screenshot or
a share: niri can only black out a layer it's asked to keep from a
capture, which would put a black patch at the top of every one. The
letters and the puppy stand on a window's edge, so they are gone where
there's none, in fullscreen and the overview, and while his screen is
shared.

**The margin's cat** (`modules/margin-cat`, a machine's by importing it)
is the one thing in the gap that says nothing. It is pixel art 32 pixels
square (the theme's `pixels`, in `modules/theme/animals.nix`), and the
launcher's empty places show the same cat at the same size, sitting a cell
above the top
edge of the column Joel is in, over the middle of what's seen of it; the
cell of air keeps its feet off the border, whose accent is too near the
voice in both looks to tell them apart. It's drawn in shades of the
desktop's voice and no other hue: the voice for its coat, a shade, a
deeper shade and a darker outline mixed toward the look's darkest, a
light, a highlight and a glint mixed toward its lightest, and the darkest
itself for its eyes and nose, so a look that changes the voice changes
all of it. Each of its pixels is whole device pixels in the gap of 32:
two at 2, where it sits 56 of the gap's 64, four of its rows clear over
its ears, and one at 1.5, where it sits 28 of the gap's 48, so it's sharp
at both and takes a good portion of the gap and never all of it (Joel,
2026-12-14: "i don't want her to completely take up the margin, but i
don want her to take up a good portion of it"). It steps by cells of two
of its pixels. Its room ends before the made things standing in the
gap's corner, since they say what's true: a seat that would reach them
is just short of them instead, and nothing it plays with goes among them.
It hopped across the row of marks at the top centre until that row went
(Joel, 2026-12-14: "I am not a fan of the icons on the top of my
screen"). It takes no keys, and the pointer only
over its own cells: moved onto it as it sits and resting there 300 ms, it
leans into it, eyes shut, toward the pointer's side, until 600 ms after it
goes, and a click on it does nothing. It's gone wherever the gap can't
hold it (fullscreen, the overview) and while a call shares the screen; a
screenshot shows it, as it shows the corner's things. At rest it draws no
frame.
Once the keys rest a third of a second on another column it goes there,
never for keys passing through, so h and l tapped along the columns leave
it sitting. A walk is animated, moved a
whole cell of its own art each frame the screen draws, with character
(Joel, 2026-11-12: "we need proper smooth animations with character to
them"): it stands and turns its head the way it's going, stops a moment
to think, draws back a cell crouched, then walks, easing in and out, its
four strides stepped by the ground it covers so its feet never slide. It
walks on a cell and a half past its seat, steps back onto it and crouches
a moment as it stops. The walk's own curve eases in as well as out, the
one exception to the theme's ease-out, since a cat gathers speed from a
standstill; its crouch and its steps back are on the theme's curve, and
all of it stretches with `motion.slowdown`. Its walk is eight drawings,
each stride drawn as itself and then a step on, and in every one its
feet move and so does its head, its back or its tail (Joel, 2026-12-14:
"i don't want any part of her to look stiff when she is moving"); where
it stops to turn or think it stands on all four paws. It walks at one of
two paces and nothing between: an amble over a way of up to five of its
lengths, under two lengths a second, and a trot over a longer one, under
four lengths a second, so a window half his laptop's screen away is six
seconds off. Its place steps by its drawing's own pixels, and each pace
puts a step on whole frames of a screen at 60 Hz or 120, where a pace
between the two steps unevenly and shudders (Joel, 2026-12-15: "i want
to make sure we have a good amount of frames and consistent animation
speeds, particularly when traveling over distances"). It goes after
the window he switches to (Joel, 2026-12-14: "definitely chasing after
whichever window is active when switching") at that trot and never
faster (the same day, shown it running: "i don't want her running at an
insane pace unless she is chasing somethiyng"). A gallop, four drawings
turning by the clock at seven and a half of its lengths a second, is only
for what it chases, its butterfly and its dash: it never eases, at its pace
from its first frame and stopped dead in a crouch, so it never slides in
a held drawing and its paws turn for as long as it moves. A scene's own
strolls amble. Its column
moving under it carries it at once, and a seat moved on the way has it
go on there without stopping. Between, it plays, gently and at
random, more the less Joel is engaged (Joel, 2026-11-12: "play a bit more
and not wait too long. it's play should be a bit random, gentle, but
playful"; 2026-12-14: "i want her to also be more active"): while he
types, about twice a minute, a single small move one time in three, a
quiet play where it sits another, a lick of its paw, a wash of its face,
a scratch behind its ear or a yawn, and the third a stroll, off along
its window's top one to four of its lengths, a sit of about four seconds
and back (the same day: "she should feel free to move around even while
i am typing"), one stroll in three over the gap onto the top next door
instead ("she needs to jump over window bridges"), never two of either
running; once
he pauses, a play in place every 3 to 8 s, those four or a tail flick,
batting at nothing, a stretch or looking about; once he's left the keys
a minute, every 2 to 5 s, half of them a move: a hop, two or three hops
along its window's top, a dash to the far end of it and back past where
it sat, a butterfly that flies in, flits away each time it's pounced at
and flies off, a wander of up to 128 cells and
back, half of them a trip next door, a pounce at nothing, or its ball of yarn rolling up to it, batted
off, pounced on and sent away (Joel, 2026-11-12: "bat balls of yarn and
stuff"; 2026-12-14: "licking herself, scratching, hopping around,
chasing string, dashing around"; the string drawn for that he took for a
snake, "not a fan of that", so what she chases is a butterfly, which she
never catches). The dash rests one to three minutes
before it comes again and the butterfly three to six, so the fastest things
it does stay rare at the edge of his eye. A hop is five of its cells high, and a leap in a gap no
deeper than it is tall still rises, its square over the screen's top as
far as its leap's drawings are clear in theirs (Joel, 2026-12-14: "the
cat's jump looks very low"). A move leaps and lands as its walks do, in whole cells, each
drawing held two frames at 60 Hz, and keeps to its window's column, off
the corner's things and off the letters beside it; all but a trip next
door, which leaps the gap to the nearest top level with its own, goes one
to three of its lengths onto it, sits about three seconds and leaps
back, and where no such top holds it is a wander along its own. A top
that moves or goes under it there has it walk home. A pounce or the yarn
thinks a moment first and walks back after. It bats with the paw on the
side it faces, and lands with its
front paws on the ball, drawn over it. The yarn is drawn in the cat's
pixels and shades, a ball with wound
lines across it, turning as a wheel does as it rolls, and its thread
lying flat along the ground from the edge it came out from to the ball,
as long as it has rolled and wound back up as it rolls back (Joel,
2026-12-14: "having a trailing string that stsays the same length makes
no sense"), never a strand
standing up, which beside the bar's music reads as a note. It rolls out
from behind its window's column's edge (or from short of what it keeps
off, where that's nearer) and is sent back behind it, drawn only within
that room, so it
never appears or goes in open space; faster from further off, slowing as
a rolling ball does, and turning a drawing for each two cells it rolls,
or more where two would show a drawing under two frames. A key cutting
it short fades it where it lay.
Each beat is drawn a quarter either way, no play comes twice running, a
key ends any at once but a stroll or a wander, which walks on there and
back whether he types or stops, and it keeps still in Do Not Disturb, on a call,
locked, and where no screen draws it. After three
minutes with no keys (`jitsusama.quickshell.cat.dozes`), when Joel is
away, it curls up asleep
in a pose of its own, a z above it, one frame and then none; a key wakes
it at once, with no animation in the way. As the lock lets the screens go
it stretches, then sits. A stretch, there, after a yawn or by itself while
he reads, is gone into and come out of, never one pose snapped to (Joel,
2026-12-14: "the current cat will sometimes go into a cat stretch and it
looks very unnatural"): she turns half round and stands, her fore paws step out, her chest sinks
as her arms reach, and she's down in a bow, chin on her fore legs, rump
high, tail curled forward; she rises the way she came, each drawing
between held an eighth of a second, a second and a third in all.
Between her sit or any sat pose, where she faces him, and anything in
profile, a stand, a crouch, or a walk or run set off straight from it,
she's drawn half turned for four frames, still sat with her head half
round, her chest up and her tail half lifted, so she never snaps from one
to the other (Joel, 2026-12-14: "ensure every frame transition looks
beautiful").

**The letters, and the puppy that brings them,** are on the cat's ledge
(Joel, 2026-12-14: "I love the idea of integrating the kitty into this,
maybe even introducing the puppy more for certain things"). Each thing
that's for Joel and has no picture of its own is a letter, an envelope
seen flat in shades of the text with its seal in the voice, lying on her
ground line beside her seat in her own pixels. Up to four lie in one
fanned pile (Joel, 2026-12-14: "i would like to see the letters
overlapping when there is more than one, with new ones getting pushed by
the puppy below other ones"): the top one whole and nearest her, a sliver
of each under it showing on the side away from her, and every letter its
full size wherever it is ("the letter should remain the same size"). Past
the pile lies the puppy's mailbag, its mouth to the pile, and past the bag
the puppy sits for as long as a letter lies, at ease, and every few
seconds while she's awake does something of its own (a wag, its ears up, a
look up at her, a scratch behind its ear, or lying down with its chin on
its paws until its next), and stays as it is while she
sleeps or is kept still (Do Not Disturb, a call, the lock), since the shell
draws nothing for an empty room. While somebody waits on his answer to a
letter it sits up and holds that letter out in its jaws, the pile's
outermost, until he answers or sends it off (Joel, 2026-12-15, of a puppy
that sat square to him while somebody waited: "he just starees at me").

Nothing on the ledge appears (Joel, 2026-12-14: "I want to make sure that
things don't ever just pop into view, I want them to be brought in"; and
2026-12-15, of the puppy rising from behind the windows' edge: "i hate
how he just appears when the kitty picks a spot"). The puppy comes from
off the screen with the bag on, never out of bare desktop at her
window's corner: over the screen's edge where her window's top ends near
it, down from over the screen's top where it doesn't. It trots along her
top to where the bag goes, sets it down, takes a letter out in its jaws,
lowers it, backs off and nudges it with its nose to her side or under
the pile's outer edge ("i like the puppy nudging the lteters in, i don't
want them looking like they will topple though"). Of several it lays all
but the last out of the bag in one go, so once it's in he never waits
over seven seconds for a count.
With somebody waiting it comes in with that letter in its jaws already,
shrugs the bag off its shoulder before it and sits up holding the letter
out, the others coming out of the bag by themselves as it holds it. A letter
he's dealt with is gone at once and the puppy closes the pile up; with
none left it takes its bag and trots out. When she leaves for another
window it packs the pile into the bag, waits with the bag on until she's
off its top, and follows by the way she went, to lay it out again where
she sits next ("he should have like a mailbag and follow after the kitty
when I move windows"). Where her seat only moves along the top it stands
on it never leaves: it packs, waits until she sits, and walks to her
along the top with its bag on. Every pose changes through a drawing between,
every drawing holds whole frames, and nothing beside the pile moves over
two of her pixels from one drawing to the next, nor on its way near it
over two from one frame to the next ("transitions between
frames are smooth. we need to this to feel insanely polished and
joyous"); only far along a wide top does it run, so its way in is never
over five seconds on his laptop or six across his monitor. Her plays go
on beside the ledge (Joel, 2026-12-14: "i don't want to disable the
animals playing"): nothing she plays with lands on a letter, and the
puppy's visit at play waits while a letter lies and until it has
trotted out, since there is one puppy. The margin says both as soon as they're true and the ledge waits
on her seat, never on his typing, so a letter is brought as he types
too. On an empty workspace, where she sits on the screen's floor, it all
lies beside her there, the puppy coming from the screen's own edge,
since what needs him needs him with nothing open. Where she's gone, in
fullscreen, the overview or a shared screen, it's gone with her, at
once.

What takes the keys appears on the next frame, a notice slides in from its
corner, and a prompt's scrim fades in.

## Motion

`jitsusama.theme.motion` holds the curves, durations and springs, and every
program that animates renders them, so one change retimes everything.
Anything a gesture can carry rides a critically damped spring (stiffness
1600, 98% of the way in about 150 ms), which keeps a swipe's speed and never
wobbles. Everything else runs on one ease-out curve (0.23, 1, 0.32, 1), mostly
there at once, for 100 ms when leaving, 150 ms when arriving and 250 ms for
something large and rare. `motion.slowdown` stretches all of it at once, to
look at one movement closely. A list moved by keys never glides: the
launcher's selection, its row's lit words and the list's scroll land
together in the frame after the key, as Vim's cursorline does, for j and k,
counts, gg, G and pages alike. A 30 ms glide put the bar a row behind the
words that lit at once (Joel, 2026-11-13: "the selection can drag behind
what is actually currently active"; VKCF3Z ruled it out for every move,
9d5caf24). Nothing
moves in a way that delays input or focus, every animation holds the panel's
refresh rate, the first frame of every surface is complete, and nothing jumps
when its content changes size. Anything that stutters is a bug.

Motion ends, with one exception, at Joel's word: a line in Super+S still
waiting on its answer breathes, down to a fifth of its ink and back, for as
long as the line is up and it waits (2026-11-13 17:46: "the breathing should
be more pronounced and continue while waiting"). It says something is still
being done for him, which a still line can't, and it stops the moment the
answer comes or the line is put away.

## Latency Budgets

Joel types the moment he presses a chord, so a surface that takes the keys
has them before his first letter lands, and every key after shows its result
in the next frame. These are the budgets the principle and the quality bar
hold every surface to:

| From                   | To                             | Budget                                   |
| ---------------------- | ------------------------------ | ---------------------------------------- |
| a chord                | the surface has the keys       | 30 ms, one round trip with niri          |
| a key                  | what it changed, drawn         | 50 ms, and 100 ms at the 99th percentile |
| a key                  | the launcher's search answered | 4 ms, leaving the frame for drawing      |
| a program started      | its first window               | 300 ms                                   |
| its last window closed | its process ended              | 200 ms                                   |
| a daemon started       | it says it's ready             | 1 s                                      |
| pi started             | its first session shown        | 3 s                                      |
| a service stopped      | it's ready again               | 5 s, as a switch restarts it             |

A surface meets the first by never being made at the chord. The launcher's
surface stays mapped, a clear pixel that takes no keys while closed, and a
chord reaches it over the desktop's own socket rather than a program started to
carry it. On the laptop it was measured on, a bare surface built that way
had the keys 17 to 26 ms after the chord, where the launcher making its
surface at the chord took 122 to 401 ms and lost the first letters to the
window below. niri hands a surface the keys a frame after it asks, so a
letter typed within that frame still goes beneath; the desktop check holds
that none is ever lost between the two.

A program opening and quitting are held to the improvement system's specs
for them (2026-11-11), timed by the windows daemon from the process's start
and from its window gone, since niri never says the key that asked; health
says them each day (`health launches`). A daemon is held to the specs'
second for serving again, from the line it says once it's ready, such as
dictation's "ready in 1065 ms", which health reads from any program; pi
is held to its own 3 s from its "pi: ready in 889 ms". A service a switch
restarts is timed from systemd stopping it to its ready line, or to its
start where it says none. The launcher starts a program through niri, so
the program's opening stands for its spawn to first frame; the trip from
the launcher's ask to niri starting it goes untimed, held by the chord's
round trip above.

## First, and Light

The shell is how the desktop is driven, so it answers before anything else
wants the machine, and it asks little of the machine in return (Joel,
2026-10-29: "it is the main control interface for this OS, so it needs to
always be responsive over anything else. it also needs to use a small
amount of resources so it doesn't put too much load on the system").

**First.** The shell comes before every program, build and agent for the
processor, memory and the disk, and after niri alone, which draws it. Its
share is a weight above theirs and its memory is protected from being
reclaimed, so the budgets above hold with every core busy, memory under
pressure and the disk saturated. That's measured, not assumed: a key's
frame and a chord's keys are timed while the machine is loaded that way,
and a check fails when either passes its budget. Coming first is never a
cap on anyone else; what's idle is theirs.

**Light.** Coming first is only fair while the shell takes little, so
what it takes is held to numbers, measured on the running desktop:

| Measure                                  | Holds to                                      |
| ---------------------------------------- | --------------------------------------------- |
| processor, launcher closed, nothing live | under 1% of one core, over five minutes       |
| frames, launcher closed, nothing live    | none from any window, over 30 seconds         |
| wakeups, launcher closed, nothing live   | under 5 a second on the shell's main thread   |
| processor, launcher open and still       | under 3% of one core, over a minute           |
| processor, a key typed                   | its work done inside the 4 ms search budget   |
| memory resident                          | under 300 MB, and no more than 10% over a day |
| threads and open files                   | the same after a day as after an hour         |

What isn't on screen isn't read: a reading is taken while something shows
it, no more often than it changes, and stops when it goes. Anything that
keeps the shell busy while nothing changes is a bug, found by profiling and
given a check that fails without its fix.

## What Matters: Three Tiers

Every surface sorts what it could show into three tiers and draws them the
same way:

1. **Always:** the few things needed to act right now, such as the directory
   in a prompt, the file in an editor, the query in a launcher.
2. **When it's true:** state that changes what Joel would do, shown only while
   it holds: a failed command, a dirty tree, a low battery, do not disturb, a
   muted microphone, a failing test. Each has its mark and its colour.
3. **On request:** everything else, one consistent step away, behind the thing
   it belongs to.

Importance shows by order and by the type levels, never by boxes. Calm never
means empty: tier 1 is generous with what's genuinely useful, numbers
included, and made quiet by typography rather than by removing it. A surface
with nothing in tier 2 is calm. Something that merely interests (a temperature
while nothing is hot) sits in tier 3 and moves into tier 2 by itself the
moment it matters (the machine throttling). A thing that matters never hides in
tier 3, and a thing that doesn't never climbs into tier 1.

## One Home for Each Fact

Redundancy is the same fact drawn twice on what can be on screen at once. Two
surfaces that can never be seen together may each show it: a prompt and an
editor can both name the branch, because the editor covers the shell while it
runs, unless the shell runs inside the editor, and then only one of them says
it. Owners go by layer:

- **The desktop's facts** (the time and date, battery and power, the network,
  Bluetooth, audio, brightness, do not disturb, Keep Awake, notifications
  waiting) belong to the desktop alone. No terminal program, editor, prompt or
  app repeats them. The lock screen and the greeter show the time because
  they're never on screen with the rest.
- **A window's facts** (where it is, the repository and branch, the file, what
  failed) belong to the program in charge of that window. A program nested in
  another knows it (Neovim sets `$NVIM`) and leaves out what its host shows.
- **Frames repeat nothing their content says.** The compositor draws no title
  bars. A terminal's tab bar appears only with two tabs or more and names the
  tabs that aren't in view. An editor names a file once. Old prompts in
  scrollback collapse to their folder and mark.

| Fact                                                                   | At a glance                                        | In detail, in the launcher   |
| ---------------------------------------------------------------------- | -------------------------------------------------- | ---------------------------- |
| Time, date                                                             | the launcher's foot; the lock screen and greeter, when they're up | "time", a place's time |
| Battery, power                                                         | a battery in the corner, only when low; the launcher's foot | "battery", "charger"; Now |
| Network, Bluetooth, audio devices                                      | the network in the launcher's foot, in the warning colour when something's wrong | Wi-Fi, Bluetooth and Sound |
| Volume, brightness                                                     | an overlay while it changes; the volume in the launcher's foot | Sound                |
| Do Not Disturb, marked away, recording, sharing                        | its thing in the corner, while true: a moon, a small screen | Now; the session's rows |
| Keep Awake, mic muted, caps lock, a power profile                      | nothing at the top of the screen; its mark in the launcher's foot, while true | Now |
| Keyboard layer                                                         | its mark in the launcher's foot, while locked; nothing while a key holds it | Keyboard            |
| Music playing                                                          | its mark in the launcher's foot while it plays; a notice for a moment when the track changes or a media key is pressed | Now |
| What needs Joel now: an agent's want, a to-do he can do now, a source's to-do, a critical notice unread, sessions to reopen; a look or a landing to try only once its deadline is within the day or it blocks a session | a letter on the focused window's top edge, beside the cat, for each that needs him, up to four, and the puppy with its paws on the first while an ask is waiting on him; a look or a landing to try that only waits counts in For You's row and lights nothing; an agent's want a notice once | For You (Super+O); Agents ("pi" finds them) |
| A camera open, and by what                                            | a camera in the corner, while a program reads one, and fifteen seconds after with its lamp out | "camera"; Now               |
| In a call                                                              | a microphone in the corner, while in one           | Programs › Tuple; Now        |
| Notifications waiting                                                  | one letter beside the cat, however many, for those Desktop lists, where no card is drawn as they come, and nothing where one is; a critical one is For You's | Now's Desktop; Super+N where the machine is set to the list (`notices.opens`) |
| A password or one-time code copied                                     | its mark in the launcher's foot, until the clipboard clears it | Passwords' foot; Now |
| A password reused or breached                                          | nothing, and nothing guessed, until Joel presses Check Every Password, which reads every password, so never on its own | Passwords › Needing Attention, counted, shown again after the vaults in its manager's program; each entry's Health in the warning's colour, "reused in 3 other entries", "seen in 1,204 breaches" |
| Disk space                                                             | a letter beside the cat while a disk is full or a writer is frozen; its mark in the launcher's foot while a disk is short of room or nothing watches it; a notice once a disk is nearly full, again when the guard has made room or can't, and when it freezes a writer, each saying what to do or that nothing is needed | Now |
| Another machine gone down while it holds work                          | a critical notice from Machines once it has read unreachable for ten minutes, waiting in For You until read, replaced by one saying it's back; nothing for a machine asleep with no work, one with a battery or power unread, or when none still reads ready and this one may be cut off | Machines, where one out of reach dims and says since when |
| RAM type, speed, maker and part                                        | nothing, since it never changes                    | Memory's Type                |
| AI spend and its caps                                                  | a letter beside the cat, only while a finding wants a look; a notice once when one starts to; a line each morning; the launcher's foot | AI spend, a part of Agents (Super+U); Now |
| AI tokens running out                                                  | a letter beside the cat, only while they run out within four hours at the last hour's rate, or are out; one notice, its words following the minutes in place, rising again only as the time left steps down | Now; AI Spend, a part of Agents |
| Directory, repository, branch, git state                               | the program running the window                     | nobody                       |
| Window titles                                                          | a terminal's unseen tabs; the launcher's windows   | the launcher's windows       |

The margin is the one always-visible desktop element: a thing in the
top right corner or a letter beside the cat for what's true (Shape and
Kinds), nothing at all when nothing is true, so the screen is calm by
default. The launcher's foot is the other
glance: one line, its keys on the right, and on the left how things
stand, always, whatever's typed, held or asked, since Joel looks there
for the battery and the network; what the selection has to say goes at
the field's right end instead. It's the
quietest thing in the launcher, below the field, the rows and the keys:
all muted but a fact that wants Joel, each fact its mark and the least
that tells him something, as a key hint is its key and what it does, at
the hints' size and step. The battery is its charge, and its time left
while it drains; the network and the volume are their mark alone while
all is well; the agents are what's moving. It's the time, the date, the
battery, the network, the volume, the day's AI spend and the agents, the
last two both AI's and so under the agents' mark, drawn once for both.
After them, as its mark alone, comes each thing lit that the top of the
screen leaves to the launcher, Keep Awake, caps lock, the microphone muted
or music playing, so a mode Joel could forget is seen each time the
launcher opens, and one the foot already says is never said twice.
Short of room, each says its least first, the battery its charge
alone; then each shrinks to its mark alone by collapse rank, the
volume first, so every fact still shows it's there, and a mark never
gives way: the marks have first claim on the foot, and the keys make room
for them, the arrows said by their marks alone (Joel, 2026-10-28: "i
want icons to be able to be there as much as possible"). One thing
comes before a mark: on an entry of For You, Return with its word, dd
clear and ss later, since a foot that names no way to clear an entry or
to save it leaves him guessing what his keys do (2026-12-18: "not all
things react to a dd"). Every other key gives way to the marks first,
Space ? the last of them; only where those three still lack room beside
every mark and the time do marks go, to those three alone, the lowest
collapse rank first and the time last, each staying gone until the
launcher closes, and no other key ever takes a mark's room. The margin
draws the same pieces, so what leaves the foot is still on screen. The
date, with no mark, goes where it would shrink, and but for that the
time never goes. Each
keeps the room it has needed since the launcher opened, so one that
reads shorter, the battery going from 100% to 99%, moves nothing after
it. The volume and the date shrink first since they're not what Joel looks there for, and
each fact's detail is a word away ("battery", Wi-Fi, Sound, Agents). Both draw from the same pieces,
and a piece with a mark is in one or the other, never both. The overview draws nothing of the
desktop's own: it's for finding windows (2026-10-21, at Joel's word: "having
any widgets on Super A can be abolished, it is fucking annoying relying on
it for anything i care about outside of cool window navigation shit.").

## Collapsing

Every surface writes down how it gives way as its space shrinks (a narrow
terminal split, a third-width column, a small monitor, a short editor window,
a full menu). Tier 3 goes first, then tier 2 shortens to its marks, then tier 1
abbreviates in a designed way (a path to its last parts, never cut mid-word).
The most important thing is the last one standing, and nothing wraps, overlaps
or jumps on the way down. Each surface is shown at each of its breakpoints.
The launcher's field gives way in its path's steps: a folder's path is cut
first, in its middle, so the program's ask and the place he's in stay whole
until the paths can give no more (VKCF3Z, 2026-11-04).

## Intuitive Without Memory

Nothing may depend on remembering it. Everything is learnable on the spot and
works the same way everywhere.

- **Everything is found by typing.** The launcher is the desktop's command
  palette: every action, mode, menu and setting the desktop and the compositor
  offer is a result, found by what it does in plain words ("do not disturb",
  "rotate screen", "Bluetooth headphones"). Each result shows its key, so keys
  are learned by use rather than by study. Each program does the same inside
  its window: Neovim through which-key and its picker, pi through its command
  list, a browser through its own palettes, a chat app through its quick
  switcher. A key bound anywhere on the desktop that the palette can't find is
  a failing check.
- **Few rows, and learned.** A query leaves the handful of things it could
  mean, not a wall: each word typed has to start a word, its letters
  unbroken, so nothing is found by letters scattered through it.
- **One row a thing.** A thing found several ways is one row: a program and
  its windows are the program, saying how many, with its windows a step in;
  a pi session's window, its hypha and its Agents row are the session. A
  window is found by its own title, and two titled alike say where each is.
  A desktop check types everything Joel has picked for, and fails on a thing
  listed twice.
- **The same letters land on the same row.** The name typed whole comes
  first, then a name it starts, then a later word typed whole, then one
  only started, so "void" is The Void before Roxanne Voidonicolas; a name
  it had counts as its name, so "caffe" is Keep Awake. Then a word that
  only finds it, typed whole before only started: an act's name starts
  with its verb, so "quiet" is do not disturb before the volume's
  "quieter". Last is what's found only by what it holds, a screenshot by
  its words or a person by their mail, after every name (VKCF3Z,
  2026-11-12). Stepping into a place from what's typed is a pick of it, as
  doing something is. What's
  picked most for what was typed, counting the longer words it starts, is
  first there once it's been picked two more times than anything else, so
  "sl", "sla" and "slac" all mean Slack, and "l" means what its words were
  picked for most, never what one stray pick for "light" was. One slip
  teaches nothing: it neither takes a place nor loosens one, and another
  row takes the place only once it's been picked there two more times than
  the row holding it. A name typed whole is first over anything else
  learned, unless that was picked for exactly those letters twice, so
  "slack" is Slack. A row that's gone (a notice, a closed window) counts
  for nothing, and its picks are forgotten once it's been gone and unpicked
  for a half-life. Learning only orders: every match still shows.
  Something that can't be taken back, such as powering off,
  is learned only once its first word is typed whole. When fewer letters
  would do, the field's end says so ("sl is enough"), so the habit gets
  quicker by itself, and there are no aliases to set up or remember.
- **One word each.** Every name and word the launcher knows is said
  once, in its vocabulary (`modules/quickshell/launcher/words/`, the
  option `jitsusama.quickshell.launcher.words`): each thing's name as
  shown, the place it's in and the mark it wears. A thing is named by
  its context's one term for it, the glossary's (`docs/glossary.md`), and
  that term is what finds it: there are no synonyms and no hidden words
  (Joel, 2026-10-25: "i don't want 1,000 synonyms for similar ideas").
  A rename never loses a row: the names it had (`once`, each one the
  glossary replaces) still find it, never shown, and its note says "Once
  called Caffeinate." so the new name is learned as it's used. A word
  may mean its own thing in another context, the crumbs saying which. A
  set is a plural noun ("Windows", "Hyphae"); an act is short, in
  Title Case, saying what it does ("Lock", "New Window", "Bring
  Here"), and a switch is named for what it is ("Keep Awake", "Read"),
  never for what it will do next. Implementation names are never shown or typed. An
  answer is asked by its term, or a part's name after its thing's
  ("battery health"). A word finds one thing at each strength (a name
  typed whole, an answer's question), or the vocabulary lists it as meant
  to find several ("pair" is a call and a Bluetooth device), and a check
  fails on any other. Return's word in the footer is one: the act's own verb (go,
  start, lock, mute, close, copy, set, off), a turn by the way it goes.
  Going to anything already open, a window, a program, a session or a
  notice's program, is Go To, its name never changing shape, with where
  it goes at its side ("Go To · Slack"); Open only starts what's closed.
  Show opens a place or a program on one thing it holds ("Show in
  Bluetooth", "Show in 1Password"), and it's the one word for looking, so
  no act says See. An act naming one part of its thing takes its article
  ("Copy the Title", "Copy the Link", "Copy the Password"). A password's
  Return copies it, since that's its use rather than a copy of what
  describes it, so Copy last doesn't move it; the secret itself reads
  "hidden", and nothing shows it. A login's Open the Website opens a
  web page in the browser its password manager's extension fills in,
  wearing that browser's mark, and the launcher never fills it: where
  the manager can't be asked to fill it, as 1Password can't from outside
  its app, the foot says the extension offers to ("1Password offers to
  fill it on the page"), and no secret passes through the launcher. With
  no such browser, it opens in the default one with the globe's mark,
  and the foot says nothing more; it's one act either way, never a
  second beside it doing the same (VKCF3Z, 2026-11-08).
  A hypha's Go To Its Session is the one that names where, as it pairs
  with Start a Session.
  Ending the session asks once more, saying what it closes ("Reboot now,
  closing 14 windows").
- **Things hold their parts.** A thing is one place for all of it, and
  what's part of it is inside: Agents holds the mycelium whole, as eight
  parts that never grow or change places (Cells, Networks, Machines, AI
  Spend, Footprint, Health, Landed, Start New Work), and Hyphae, Runs
  and the Queue are found from the cell, the spend or the check they
  belong to, and by typing; the Keyboard holds its layout and keys, the
  keyboards plugged in and every shortcut; Slack holds its theme, so
  "slack" is Slack and "slack theme" the theme. A part is still found
  from anywhere by its own name. A program holds what controls it, the
  same for every program and each only while it applies, made as it's
  stepped into: first what can be done (Go To the window used last,
  New Window, New Window Below, and its desktop entry's own actions such
  as Chrome's New Incognito Window), then what it has open now, each
  the thing it is (a file, a site, every tab behind the front one too),
  newest looked at first, saying so first at its right and where it is
  after ("open in 2 windows · ~/Downloads"), so a side cut short loses
  where and never the state, then its other windows by title, only
  those no open thing stands for, then its Recent, only what's closed,
  its Notifications, newest first, its Shortcuts, any part of
  its own, such as the theme, and Quit, asked once
  since a window may hold unsaved work. Media while it has a player
  (Play or Pause, Next, Previous, and what's playing) and Sound while it
  has a stream open (Muted, Louder, Quieter, and its volume as a
  bar) come last, since they come and go. Next, Previous, Louder and Quieter keep the
  launcher open to be pressed again, its figures following; Media, Sound
  and Notifications are found only inside it.
  A setting is a part saying how it's set, its choices a step in, so going
  into a thing lists a few parts rather than every choice: a
  display's Scale "1.75×", Refresh, Resolution and Rotation, then what
  its EDID says (Colour depth "10 bit"). What's typed beside them finds
  their choices too, so "scale 1.5" finds 1.5× without a step in, the
  setting's name a hidden word on each of its choices.
  A part is found from the top by its name, three letters or more,
  saying where it lives (Rotation, Machine › Screens › Built-in screen;
  Health, Machine › Power › Battery), and Return goes there, the path
  filled, so - climbs back out. A part named as something
  asked whole at the top (the processor's Cores) is that answer instead.
  Only what a thing reads or holds is found so, never what it does,
  except a program's own acts (Meet's New Meeting), each found by its
  name with the program's mark and its path (Programs › Meet), below the
  program itself and below anything else found as well, as a call's
  copied link is. Return does the act, and Tab goes into the program
  onto it. A program found by its name lists what it holds under it, a
  few of each in its page's order: Chrome's open tabs and recent sites,
  kitty's folders, Calendar's next meetings, Mail's newest. Each sits one
  depth in under the program,
  so the program stays first and Return still switches to it in one press
  (Joel, 2026-11-07: "keep"). Its say counts what it holds by kind ("1 tab
  · 2 recent", "3 today") and names one ("next 14:00 · Design Review") only
  where none is listed under it, so it never says a row below it again.
- **Recent means one thing.** Recent is the last nine things Joel did
  with a thing, newest first, each once, by what it is (a file by its
  path, a site by its page), never what's open now or already shown
  above it (VKCF3Z, 2026-10-30). A program's holds what it opened or
  saved and has closed since, a person's what he had with them (a
  meeting held, a call, a conversation), Capture's what he took, and
  each is laid out by the one rule (Recent.js). Calendar's holds the
  meetings he had in the past 30 days, never one he said no to, a
  series once at its latest, its drawer saying how many came before;
  Mail's what he sent or read, a conversation once by its newest and
  none still waiting on him, one he sent naming who it went to but
  him, two at most and then how many more, giving way by whole names
  to one and how many more, then to how many in all, "to 3 people",
  before its name gives way, while its time never does. A meeting
  over says when it was, "yesterday 15:00", and notes nothing (VKCF3Z,
  2026-11-09). What a program holds now,
  its open rows or today's meetings, comes before its Recent, in its
  note and in the rows under it found from the top. It always
  stands where its thing keeps any, so it never arrives late at the
  bottom: how many at its right, "none" while it holds nothing and an
  ellipsis while its source first answers, nothing after its name, the
  names it holds newest first in its drawer, and "Nothing yet." stepped
  into empty. Every part inside a thing that holds things, Unread too,
  is a place's row: nothing after its name, how many at its right, its
  members in its drawer, nothing in the foot (VKCF3Z, dafc2199).
  What waits on Joel is
  never Recent. A person has no Recent, which named when rather than
  what: their page says what's between them by what it is. Waiting
  (their mail he hasn't read, and a conversation owing either an
  answer) comes first, above the ways to reach them, since it needs
  him; then their next meeting, Last Met (meetings and calls, its
  side when the last was, "yesterday · 1:1" for the two of them),
  then Messages (its side "they wrote · 14:02"). Each stands only
  while it holds anything, and one thing alone stands as itself, its
  own act on Return, saying at its side what its heading would have:
  "needs you · mail · 14:02", "met · yesterday" (VKCF3Z, 0cea8a93
  and 17e0f150, 2026-11-12).
- **Acts in one order.** Every kind of thing lists what's inside it in
  the same order, so three anchors are all there is to learn: the top row
  does it, what ends it comes near the bottom, and Copy is last. Between
  them, what leaves the thing as it is comes before what changes it,
  then who and where it's with (a mail's sender, a window's program),
  then its parts, settings before readings; then what ends it (Quit,
  Stop, Forget, Close), each asking once when it can't be taken back,
  saying what it ends; then Copy. A switch is one row that keeps its name
  as it flips, its note saying how it stands (Keep Awake, "on, lid shut
  too"; Night Light, "on"), and a setting's two states are never
  a place holding both. Return flips it and the launcher stays; one that
  would cut off something in use asks once first ("Turn Bluetooth Off,
  Disconnecting the Keychron"). An ask names the act on its thing, from
  the act's own words, never a place's name joined to it: "Reboot the
  Machine, Closing 12 Windows?", never "Reboot Power?". A choice is said by its value alone
  ("100%", "60 Hz", "Upright"), the setting it's for named in the path
  above it, the one chosen saying "chosen", whoever picked it; its
  note says only what marks it out ("preferred", "custom", the default's
  name), and its foot "↵ set", never the value again. "In use"
  is only ever what a program holds, as a camera Chrome has open. Rows
  that come and go, such as Media, sit at the end of their group. A check walks every row to hold
  the order.
- **Each kind of list keeps one order.** With nothing typed, a list
  moves only by what Joel does, never by a guess, and a choice never
  moves when it's chosen; only typing ranks, and what's picked is
  learned wherever typing searches, inside a thing's page too, for that
  page alone (RSCH-20261030-GB56HX). Every list is one of these kinds:

  | Kind               | With nothing typed                            | Where                             |
  | ------------------ | --------------------------------------------- | --------------------------------- |
  | A fixed set        | the order it was designed in                  | home, a thing's parts, its acts   |
  | Things returned to | open or favourite first, his last act, A to Z | Programs, People, Code            |
  | A stream           | newest first                                  | Recent, Notices, Clipboard, mail  |
  | Live states        | how each stands, then when it started         | Cells, Windows, devices, Wi-Fi    |
  | Amounts            | the worst first                               | Processor, Memory, Traffic, disks |
  | Choices            | their natural order, the chosen one said so   | Scale, Refresh, sound's devices   |
  | A search           | the same letters land on the same row         | everywhere typed                  |

  A to Z is only ever the last tie, or the order of many peers alike, as
  a large folder's files. Open and last act are Joel's own: in the rows
  the programs daemon serves, an agent's window opens no program of his,
  and Code goes by the folder he was in last, as zoxide heard it, never
  by git's last write.
- **A level's page is the same parts.** The mycelium is one thing at four
  levels: the whole, a network, a machine, a cell. Each answers with the
  same parts in the same order, only those it has, and never one more
  for a new need: Standing, Work, Cells, Networks, Machines, AI Spend,
  Footprint, Health, Landed, then its names to copy, then its acts. The
  whole is the eight rows Agents opens on; a cell's page leads with how
  it stands and what it works on, and its Cells are those it talks with,
  was started by and started; a part that applies and holds nothing says
  "none" and keeps its place, and only one that doesn't apply to the
  level is left out. A new fact joins the
  part it is a fact of, at every level that has it, so a figure learned
  of a cell is asked of its machine, its network and the whole in the
  same breath (Joel, 2026-12-14: "get fucking nerdy on any part of my
  ai, whether at a cell, network, computer or entire mycelium level").
  Nothing sits under anything: no cell is drawn a step in beneath
  another, since the mycelium has no middle (Joel, 2026-12-10: "we are a
  fucking mycelium ffs"), and who started a cell is a fact on its page.
- **No list holds every cell.** Joel, 2026-12-14: "we have so many
  sessions now that giving me a list of them is not helpful". Cells
  answers with the ones that need him, his favourites, the ones he was
  with lately (twenty at the most, a week at the longest), and then a
  count for each way a cell can stand, each a step in. Every other list
  of cells, a network's, a machine's, a count's, is one lens: one order
  (needs you, stuck, paused, moving, quiet, dormant, out of reach,
  ended; inside one, last spoke first), twelve rows and then one row
  that counts the rest and opens them. Typing finds any cell from
  anywhere, fifty at the most. The top's Cells row is where the cursor
  rests, and its drawer names up to three that need him and the three
  he was with last, so the place opens on his work and not on a census.
- **A cell stands one of eight ways,** said by one rule everywhere a
  cell is drawn (its row, a count, a strip, For You, the foot): needs
  you, stuck, paused, moving, quiet, dormant, out of reach, ended. The
  first that holds wins, but out of reach wins over dormant, and a cell
  out of reach never counts as needing him: its ask is shown as last
  asked, and its Return is Peek. Colour marks only what is wrong: the
  alert's hue for needs you, the warning's for stuck and for a limit
  near, the muted for paused, dormant, out of reach and ended; every
  other row wears its kind's hue, the program's for a cell and what is
  the agents', the machine's for a machine and what is measured of one.
- **Every figure is a door.** A row that names another thing goes to
  that thing in its own place, by Return or Tab, and Ctrl+O comes back:
  a cell to its machine, its networks, its hypha, its tree in Code and
  its budget; a machine to the cells it holds and the networks it feeds;
  a budget to the cells that draw on it; a check of Health to the place
  that holds what it judges, which is why a check goes by that place's
  name. A thing is drawn the same wherever it is met, so a cell's row in
  a network's list is its row in Cells. Return on a cell is its ask
  where it asks, answered where it is; else Go To, which raises its own
  window on this desk, else has the ostiole he used last show it, else
  opens one. The Void's Return opens the talk line.
- **A machine goes by the name he says.** A machine a provider made is
  named for its place there, thirty letters and digits nobody reads.
  Its node says what it is called, and that is what Agents says
  wherever it names the machine: its row, a cell's Machine, a page's
  headline, a drawer's title and eyebrow, a note, a line of Health or
  Footprint. A machine whose node says no such name goes by its whole
  one. The whole name is a fact of the machine and not its label: it
  stays in the machine's drawer, is what its page's Name copies, and
  typing it still finds the machine and the cells on it. Two machines
  called alike each go by their whole name, since two rows that read
  the same are one row he can't tell apart, and the word they share
  still finds them both. A machine the node lists no more is said as
  it was named: what it was called went with it.
- **A cell's row says what is wrong first.** One past 80% of its context
  says how full first ("84% full · moving · $4.20"), its mark in the
  warning's hue, the
  figure kept longest while room runs short and the money giving way
  before how it stands, since its drawer says the spend. One waiting on
  Joel, parked with his want still open as much as at work, since For
  You lists both, wears the waiting mark, the person with a clock in the alert's
  hue, in place of the agent's mark or its network's shape and ahead of
  the warning's, since the word saying so is the first a narrow row cuts
  (Joel, 2026-11-20: "no clue how to see from that view that a thing is
  waiting"). Agents' own row at home wears it while any cell waits on
  him. A want Joel put off keeps the
  person with a clock on its own row, but in the cell's own hue, until
  its hour is up, since he chose to leave it for now. For You keeps each session's own
  mark and hue, the warning's as its limit nears, since every row there
  waits and the person with a clock is a to-do's. Its drawer's
  first screen holds what matters of it, never only its title (Joel,
  2026-11-07), as a glance of six facts at most (VKCF3Z, 2b03e43c):
  Needs You For where it needs him, else Doing, what it says it does
  now, else its step alone ("edit Drawer.qml"), since how it stands is
  its row's, and none where it says neither; Waiting On, what it says
  it waits on; its Last Landing with when, in its own words where it
  has said them no earlier than the change landed, or where that change
  was recorded with no words, else the change, and
  where it has landed nothing its Last Turn; Spent Today, its councils
  and fleets on that line; Context; then Its Sessions for an
  orchestration, or its Machine where it isn't on this one, never Host,
  which is pi's host on a session given back (VKCF3Z, b6631488). One
  with neither stops at five. Its own words are the three lines it pins
  above its input, which the harness says into its presence, each said
  with when and set as words under its name: Joel typed "where are we
  at?" 453 times in 12,166 lines of his own while nothing here read
  them, and a tool's name or a turn's seconds say how the machine ran,
  not where the work stands (Y2YBTS, 2026-12-10, on TCX6YP's count). What
  its hypha is about is the prose under them, with no name and without
  the title the drawer already says, drawn whole with its title, as a
  landing asking Joel something is, since z a opens the fold rather than
  reading on: at 47 to 282 letters it is prose, not a fact, and as a fact
  it wrapped past the first screen (VKCF3Z, a2101591, e3bb38e5); what
  runs past the card is its more line's. Where its record says a
  mission, what it is for is that prose in its place, the one line its
  cell or its starter wrote, and its row's note says the same line,
  since what a hypha is about is the same on every session of it; what
  its hypha is about is folded last then. The rest is folded
  under z a, in order: its Last Turn where its landing took its place,
  its step where what it says it does or what it needs him for took
  Doing's place, since the step is measured and its words may be hours
  old, the change it landed, with when, where its own words took Last
  Landing's place, so its ref is never lost,
  Model, Turns Today, Tokens, Cache, its Session, Context Rebuilt, what
  it Hears, its Budget, its Hypha, how that stands said only where it
  isn't active,
  Its Own, and its Machine; one at the top, whose prose is what it
  stands for, folds what its hypha is about last, and says what it is
  for on its row alone. A row's note says no title again either,
  and gives way at a whole word, never a letter and an ellipsis. Agents
  is a place with sources, as Passwords is (Joel, 2026-11-07: "password
  management should be a universal concern with 1password being a
  particular implementation. same with agents"): a session's source is
  named only while two or more are on the machine, first in its note and
  never in its name, its mark always the agent's, whatever runs it; its
  drawer's eyebrow always says it; typing a source's name finds its
  sessions; and an act its source can't do is absent, never dimmed.
  Its figures go by
  OpenTelemetry's gen_ai names: Context ("142k of 200k") in the glance,
  and Last Turn where it has landed nothing, since they move as it
  works, and Model, Turns Today,
  Tokens and Cache folded, today's only on the day the harness counts
  them; none is money, so sharing hides none.
  Context draws Meter's stroke of how full after its value, in warning
  from 80%, and its own spend today Graph's spark of its hours, scaled
  to the day's busiest hour of any session, so a quiet one reads quiet;
  Context Rebuilt says what rebuilding its context cost today, an amount
  hidden while sharing and unsaid under a cent. A drawer's fact may carry a figure so, a stroke or Graph's
  spark, after its value on the value's baseline, its room counted in
  how the drawer lays out; where it still won't fit, it gives way before
  the value. It is no line for the cursor.
- **Places are levels.** Desktop, Machine and Network gather what
  they're about, split as hardware and not (Joel, 2026-11-11: "we have
  hardware, we have not hardware"): Machine holds the machine's parts
  and how each is doing, its screens, sound, cameras and desk light
  among them; Desktop holds what's on the screens and what's done there,
  windows, tabs, what's copied or captured and what's playing; and
  Network its connections. A place may hold a smaller one, as Machine holds
  Power (Battery, the power profile, Sleep, Lock, Log Out, Reboot and
  Power Off), with Keep Awake beside it rather than in it, one row of one
  name whatever its state. Each is a row found by its word, stepping in
  lists what it holds, and its word and a space steps into it, through
  the places it sits in, so what's typed after it searches only inside
  it ("machine " and then "heat"). When a name goes on from the word and
  a space, as Power off does from Power, it's searched for where it's
  typed instead, so nothing moves under the keys; Power found by its
  name opens as Machine, then Power. A place named as a thing is gives way to the thing, and its word
  and a space still step into it; what's typed after the word that asks
  something whole ("time in tokyo", "time left") is given back whole, as
  the question it is. A place lists last the typed commands whose
  answers it gives, each with its form muted ("ip ⟨address or network⟩", "time in ⟨place⟩", "⟨amount⟩
  ⟨unit⟩ in ⟨unit⟩"), and Ctrl+Y or Return on one puts its start in the
  field, out at the top, to finish there. A command is the one row
  written as it's typed, in lowercase; every other row's name, and every
  step of the path, is in Title Case as the glossary sets it, and what an
  empty list says is a sentence, above the one act that fills it where
  there is one ("No cells running.", then Start New Work), or above
  the one way elsewhere when that is all it holds ("Nothing unread from
  the desktop.", then History). The sentence is never a row the cursor
  lands on.
  The-launcher-means-one-thing-a-word holds the vocabulary to it.
- **Nothing moves that Joel didn't move.** Rows that arrive late go below
  the ones of their kind already shown, the selection stays on its thing
  as rows come and go, and the list keeps the height it opened at, so the
  foot never jumps. Only what he types orders a list by rank: a list that
  changes while he looks at it (the agents starting and stopping work, a
  window renamed) refreshes in place, each row saying what it says now in
  the order it's shown, a new one at the end and one gone staying, dimmed
  and saying so, until the list is opened again, so no row slides up
  under the keys; the selection stays on the same row, and the list
  scrolled where it was. A category held, as Agents in "ai", refreshes
  the same way. A collection says it changed only when what its rows show
  did, not each time what they're made from moves.
- **Home is a few places.** With nothing typed, the launcher shows Now,
  then after a gap the places, each a context with its own words: Agents,
  Programs, People and Passwords, what Joel works with; then Desktop,
  Machine, Network and Keyboards, what he works on; always in that order,
  nine rows, so home's shape never changes, and Passwords only on a
  machine with a password manager, beside People (VKCF3Z). Disk is a
  place in Machine, beside Processor, Memory and Heat, with Lag after it,
  since what slowed the desktop is one of them, and a disk filling
  fast shows in Now. Now's top never changes: For You first, always,
  nothing after its name, as a place's row, its side how many each of
  its menus holds as a run ("3 need you · 2 important · 14 of
  interest"), or "nothing now";
  then its own
  rows, always there in this order: the time, the date, the location,
  the weather and the next meeting, with no Today to step into, each the
  one row that thing is anywhere it shows, never a version Now draws of
  it. Then, each only while it holds something, come Lately's rows,
  what came for Joel that asks nothing of him: Mail, Slack and Now's
  Desktop, the notices'. Below them, only while true, come what else
  wants Joel (a low battery), what reaches other people,
  what's playing and the modes left on, by name within each (the power
  profile only once picked by hand over the one the machine chose for
  the charger and the battery, since its own choice isn't a mode Joel
  left on). For You is a place, so Return steps into it whatever it
  holds, and Return on what's first goes where it's done; Super+O,
  Return, Return reaches the pressing thing, each press foreseen, and
  what sessions ask stands in Needs You among his own, each an entry
  named for what it asks with its session in its note, never a row of
  the agents' at For You's top (Joel, 2026-11-25 21:52: "it also makes
  no sense for the agents to be top level"). A look a session left is
  not its ask: it stands by its own title, among his own while it
  needs him now and else in Might Interest You, never among its
  session's entries, where
  one with his choices stood unfound for half an hour (Joel, 2026-12-12
  01:55Z: "what is causing extreme lag or failures with sessions
  putting things on my look list?"). Every place
  and list opens on its first row, Now and For You included, so the same
  keys land on the same row every time: what's pressing earns the top by
  order, never by the selection travelling to it (Joel, 2026-10-29:
  "when opening the launcher it selects seemingly random things"). A
  place's row says nothing after its name, not even "none", as no other
  row does there (Joel, 2026-11-09: "they still have a lot more text
  right beside the title than most do"; VKCF3Z, dae7fb67). What it holds
  is in its drawer, which comes out as it's selected, so one key shows
  it: its eyebrow "place", then its members by their own names in its
  own order, a run of middle dots laid as a fact's run is, breaking
  only between members with the dot going with the break, so no line
  ends or starts on one ("Power · Bluetooth · Sound"; VKCF3Z,
  8e0712aa). Its members are what it holds, never
  what it does: Passwords holds "1Password", not Check Every Password. A
  place holding things of one kind says what they are in a sentence
  instead: Keyboard's "Every key on the keyboards plugged in, by its
  names, and its layout" (VKCF3Z, 00ca9231). At its right, in Note, it
  says how it stands, as that row reads inside its parent (Processor's
  "99% busy", Passwords' "locked", how Agents' sessions stand, "none
  running" with none), else "none" or "nobody lately" while it holds
  nothing, a lowercase run and never the sentence that stays inside it,
  else how many it holds ("78 keys"); a place that only groups others
  (Machine, Network, Desktop) says nothing there. What's pressing leads
  that run: Timers reads "rang 21:20 · 1 running" once one has rung and
  "paused · 1:00 · 1 running" while its first is held, else "2 running ·
  23:44", the soonest's time left (VKCF3Z, 158ac71f). Return on a place
  opens it, and its foot says so ("↵ open"). A thing keeps its detail
  after its name, as every row does: a call names who's in it, a
  meeting its time, a track its artist. Only a row that opens a list of
  its own goes bare (VKCF3Z, 2026-11-09). Now's right names the
  first thing waiting on Joel, its minutes and how many more he can do
  now ("Answer the ask · 2 min · 2 more"); short of room its title gives
  way by whole words behind an ellipsis, its minutes and counts never
  (VKCF3Z, bd5cb965). Calm, it says how many the menus after Needs You
  hold ("2 important · 14 of interest"), and nothing only when both are
  empty; For You's own row inside Now counts by menu, needed most first
  ("3 need you · 2 important · 14 of interest"), its first figure the
  one the bar, the tray and the portal say, of interest giving way
  first and then important, and as a place's row
  says nothing after its name, its drawer naming the heaviest it holds
  in a fact, Heaviest ("Answer the ask · 2 min"; VKCF3Z, a31a0e1b,
  3a92c450, 16efb1dc). Now's drawer is its moment plate, holding only
  the moment (the date, the clock, the week), never what waits, which
  home's Now row already says, and nothing more when all is calm
  (VKCF3Z, 8e0712aa, 25c253d3). A place's
  row is the same row at home and inside its parent, made by one
  function (Joel, 2026-11-08: "i don't like how the title and values on
  the home screen differ from every other sub-menu"; VKCF3Z, 2a429f67),
  and home's head is a place's: its mark, then "Home" in Title where
  what's typed goes.
  What a row holds, and a found row's note ("1 window · 14 tabs"), is set
  in the serif upright at the name's size, on its baseline and a step after it,
  while the name stays in the mono, so the eye finds the name first; it's
  muted, and the text colour on the selection, where muted reads under Lc
  60. What's on the right, a kind, a chord or a count, stays in the mono.
  Inside a place, things come by importance and relation, by their
  kind's order, A to Z only the last tie, and a typed command comes
  last in the place whose answer it gives (Network's "ip ⟨address or
  network⟩").
  Tab goes to the next row, as in his Neovim's completion menu, but into
  a row that holds parts, a program or anything else with a page of its
  own, since Down and Ctrl+N already go to the next row (VKCF3Z,
  2026-11-07), so "chrome" and Tab reach Chrome's page.
- **For You is the one place for Joel's attention, fed by sources**
  (Joel, 2026-11-08: "Why would we not just have a single place to grab
  my attention from that grabs data from various sources?"). Sources
  plug in as Passwords' do, each giving items of one shape, so a new
  source adds rows, never a place for him to watch. A source raises one
  item for each thing that happened, never one for each thing it found,
  so nothing floods it: a password check finding fifteen logins is one
  to-do, "Change the Passwords the Check Found", its side "3 breached ·
  12 reused", Return opening Passwords' list of them. What needs him now
  stands in Needs You, one by one, by weight, heaviest first, so "the
  most critical stuff bubbles up": what sessions ask him, to-dos, what
  only he can do, each raised by the session that needs him through the
  one tool every session uses, and any look or landing that blocks a
  session. A menu is the only row in For You that holds rows, so each
  thing is one entry one step into its menu, under no row of its kind
  and no heading (Joel, 2026-12-18: "the sub-resource types were not
  thought through"). Might Interest You holds the rest as one run: what
  a session points him at, never opened for him; landings whose line
  asks him to try something, each a day from when it landed, then put
  in History as not tried, though Agents › Landed still lists it; and a
  look that asks nothing of him, only to be seen, never lifted, and put
  in History as expired 24 hours after it came (VKCF3Z, 2026-11-12).
  Inside each menu, by weight, ties oldest first.
  Weight comes from what it holds up (a session parked on him counts
  most), a deadline near, its source's urgency and, slowly, how long
  it's waited; the order is
  worked out as the place opens and holds still while it's open. A row's
  mark and eyebrow say its kind ("from Reef Quest · look"), and its side
  the strongest reason it's there, state first ("session ended · 12 min
  ago", "blocks 2 sessions", "due 15:00", else "12 min ago", and before
  today its day, "yesterday"). For You
  wears an in-tray, full while it holds something and empty when it
  doesn't; an entry wears its kind's mark, an ask a reply, a to-do and
  History the person and clock, a look an eye and a notice the bell,
  and a source with no mark of its own
  the tray (VKCF3Z, 2026-11-08). A row of Lately's, what came, never
  stands in For You: a notice that is critical, unread and off the
  screen is an entry of its own in Needs You, ahead of everything else
  in it, the newest first, and home's row names it, so a low battery
  leads (42P0R4 and Y2YBTS, 2026-11-20). Lately's rows are
  among Now's own rows (Joel, 2026-11-19: "I almost never know what I
  am supposed to do with it"). Each is a place per source, reading
  "Mail", "Slack" and "Desktop" (Now's Desktop), nothing after its
  name, its side "12 to read", its drawer
  its senders newest first (VKCF3Z, 2026-11-09), ordered by its
  heaviest. A message inside is one row wherever it shows, Search
  Slack's hits included: named by its sender, its note its first line,
  or from the first word a find matched, its side its time, its eyebrow
  where it came ("in #deploys · message", "direct message").
  Then Later, what was put off or can't be done yet, each
  saying what for; then History. A source may raise one to-do of its own
  for what one of its checks found, never one a finding, so a check can't
  flood For You: Passwords' Change the Passwords the Check Found, "3
  breached · 12 reused", stands until a later check finds none (VKCF3Z,
  WCJQSG).
- **For You keeps itself true, and forgets nothing.** Nothing in it times
  out. An item leaves the moment its source says it no longer needs him:
  a check passes, a sign comes (a boot, a switch, a sign-in, a device
  seen, a file written), a pull request merges, a meeting ends, a
  message is read where it lives, or he clears it with dd; where nothing
  can tell, only Joel saying so, which its drawer says. History keeps
  everything resolved for good, no timer clearing it; a store short of
  room lets its oldest read item go first, never an unread one, as the
  desktop's notices keep their last 1,000. It reads newest first, each
  side saying how and when ("merged 14:02", "read in Slack 14:02",
  "cleared by you 13:10"),
  and `/` finds any. A kind or a source is a step-in, never a mode:
  `:filter look` or `:filter slack` goes in, Tab completing the kinds and
  sources present, each with its mark, its name and its count, the head
  names the kind by its name ("For You › Looks", "› To-Dos", "›
  Asks"), and - comes back out. Every row has a drawer, "nerdy and
  useful" (Joel, 2026-11-08): its why whole in the serif; Weight, as a
  figure and its parts ("82 · blocks 2 sessions · waiting 2 h · due
  15:00"), so he sees why it's where it is; Takes, Waiting Since, Last
  Checked and Clears When; its source's own facts (a pull request's
  checks and lines, a mail's sender and labels); its session, the hypha
  being the eyebrow's; identifiers last. Every moment in it reads as
  When writes it, forward as back ("tomorrow 15:00"), one moment one
  way. Return on a look opens it in its own program, or, where it
  waits on a pick of his, steps in to its answers, Open after them; one
  a session on another machine laid at a place of the launcher's is
  shown that place inside the launcher, as a door goes through ("Show
  in Agents"), and stays his to press where the place isn't here; on a
  to-do it steps in, where the first act is where it's done: Go To its
  window when it names one, else Deal With It, bringing its session
  forward with a prompt filled in and never sent; then Mark It Done, Put
  It Off and Open Its Hypha (VKCF3Z, 2026-11-08).
- **Ctrl+Y only completes.** It takes the grey completion the field shows,
  as his Neovim's completion menu takes its selection, and does nothing
  while none shows; Tab moves through the rows, as that menu's does, but
  for going into one that holds parts. The
  field says no keys of its own: it holds only the find and how far it
  narrows, and its hints are the foot's, by key and lowercase word
  (VKCF3Z, 2026-11-05). So the aside ends at the field's end, where the
  rows' sides end (Joel, 2026-11-04: "the text in being inset left from
  the right edge of the launcher"). Nor does an arrow clear what's typed
  or step anywhere: the arrows move the caret, Return goes in and - goes
  up. The aside has all the room the path and what's typed with its
  completion leave it, and says less as they grow.
- **Every row is a thing with verbs.** Return goes into a thing that holds
  more, as oil's Return opens a folder, so a few letters and Return reach
  inside a thing from anywhere: what can be done to it,
  searched the same way, each with its chord, and a verb needing a target
  asks for it in the same field. What was typed found the row, so going
  in takes it away, and everything inside shows. Where Joel is shows as
  one path in the field, each step named as the row he picked was, joined
  by a muted › ("Shortcuts › Desktop › Workspaces"), and a step named as
  the one before it (the Shortcuts category's Shortcuts) is said once, so
  it reads as a place, not as tags side by side. In normal mode - goes up
  to what holds it, onto the row it came from with what was typed before,
  as oil's and netrw's - do; Ctrl+O and Ctrl+I go back and forward through
  every place been in, and Ctrl+] on a row found from elsewhere goes to it
  in its own place, Ctrl+T coming back (Joel, 2026-11-05: "where in vi
  does that step into shit?"). h, l and Backspace step nowhere: on a row
  they mean nothing, and the foot says so with Vim's way, "l not here · ↵
  open". On the find line the arrows move the caret, as in Vim. Escape
  cancels, then closes the launcher (Vi's Keys), and only in the launcher:
  the window behind never hears it. The foot names
  every key that works on the selection by its letter: what Return does,
  and - wherever there's somewhere to go up to. A step in lists what
  Return does first, where the row's own list left it out, so going in
  never hides the act Return would have done (Joel,
  2026-10-28: "enter is supposed to be the default action, but that means
  that action should be selectable within"). Every row has a Return act,
  the same wherever the row shows, and a check walks every row to hold
  it. A thing with one obvious act that does no harm does it: a program
  or a window is gone to, a mail or a file opens, a closed orchestrator
  carries on where it left off. Anything else goes in on Return, its
  likeliest act first inside, so Return twice does it: a person, a hypha,
  a device, a network, a setting, a place. A network's Return only shows
  it, since connecting to one lets go of another. Return never calls
  someone or starts something new by itself: a call in Tuple's Recent
  goes in, Call Ada Again first, so Return twice rings her (VKCF3Z,
  2026-11-08). A row with nothing under it but acts never opens a step of
  them (Joel, 2026-11-11: "we have a number of menu items that i open to
  only see verb:copy ... if they have nothing under them, we shouldn't
  open a submenu for them"). Return does its act, y copies it, and any
  other act is named in its drawer and its foot by its key, so Return never
  lands him on a list of verbs alone. Where the act mustn't happen on one
  key, as a call or something new, the first Return arms it and the foot
  says so, "↵ again calls Ada", and any other key lets it go; Return twice
  still does it, with no list between. A check per place fails on a step
  whose rows are all acts. A meeting joins on Return
  only from ten minutes before it starts, and
  before then goes in, Join first, so Joel is never made to join early
  (2026-10-26: "they force me to join, and what if I want to cancel");
  the foot says which. A value copies on Return only where it holds
  nothing more; one holding more, as the battery's answer or the
  weather's Rain, goes in, copying it a row inside: "rain" asked alone
  and Rain inside the weather work the same. Copy is never the first row
  of a step, and is always the last. Return
  closes the launcher only
  when its act takes Joel out of it: to a window, a program or a file, a
  call, or something copied to paste. An act that changes something (the
  volume, a screen's brightness or scale, Wi-Fi, Bluetooth, Do Not
  Disturb, Keep Awake, the power profile, the desk light, a keyboard's
  light or layer, a program's playing) keeps it open, and its row says
  the new state at once (Joel, 2026-11-07), before the system confirms
  it. A refusal, or no answer in 5 s, puts the row back and says so in
  the foot until the next key, naming the act that didn't happen and
  why: "Home-5G not disconnected · not connected", or "Home-5G not
  disconnected yet · no answer", the yet saying it may still come.
  The failure's mark and what didn't happen are in alert and the why
  muted, and short of room the why gives way from its end. A look's
  answer is the one exception: it's said at the look's side until Joel
  answers again or the look is settled, "Keep It not answered yet · no
  answer", since he comes back to a look later rather than at the next
  key. Its choices stay away while no word of it has come, so a second
  can't follow one on its way; the node answering or going brings them
  back, the yet saying where it may still come. Going into a row lists
  its acts, led by Return's own, which there does it and closes, so
  there's no Ctrl+Return to learn (Joel, 2 November: "all of those ctrl
  keys do not feel very vim to me"); a power profile's stays even there,
  since a pick lost to a closing launcher goes unseen (Joel, 8
  November). **An act that ends or takes away
  never runs on Return**, from any mode: Disconnect It, Forget It, Close
  It, Turn Off, Stop, an agent's Close, Done, and the session's Lock,
  Sleep, Log Out, Reboot and Power Off. An agent's Close asks while it
  leaves something behind, unless the agents daemon says closing it costs
  nothing, naming the session by its address, since the path above says
  its title, and its ask says what stays, "Close 8IDU4E? Its worktree and
  1 to-do stay.", so ending one never reads as losing its work.
  Return on its row puts its command on the command line,
  `:disconnect`, the menu saying what it acts on, and a fresh Return there
  runs it; the row and the foot name the key that carries it, "d
  disconnect" where d's table gives it, else ": disconnect", as Vim's
  changes are operators and commands, never Return. Which acts end comes
  from the language's `ends`, never a list kept by hand. A copy closes
  saying so: the keys go back to the
  window at once, and the card stays a moment with "copied" where
  Return's key was, its done mark in the success colour, then leaves. A
  password's copy closes too, so it pastes at once, and while the
  clipboard holds it the launcher's foot wears its mark until it clears. What the
  foot says is lowercase, as a said value is ("copied", "told reef").
  A refusal names the thing, what wasn't done, then why: "GitHub's
  password not copied · 1Password is locked", "HP Z27 not unplugged ·
  the last lit screen". The thing is what was asked ("1.3× not set · HP
  offers 1× to 3×"), and the why is the world's own words, the first
  letter lowered and no closing full stop; an act that gave up says so
  the same way, "didn't install · stopped waiting after 30 min". Asked
  for what already holds, it says what's true, as Vim's `:set` does:
  "HP Z27 is plugged in".
- **Answers first.** A sum is answered in grey right after what's typed,
  and that's its only home. Sums, bases, bits ("0b1011 << 3", "~5", "5
  xor 3"), "20% of 50", "3 squared" and measures worked out together ("5
  ft + 3 in in cm") are libqalculate's, asked in the shell's own process
  on each key, and a measure alone ("25ms") is said in its kind's base
  unit. A base, a measure in another unit, a colour in its other forms, an
  address or network (its subnet's parts, whether it holds an address, the
  subnets it splits into), a character and its codes, a hardware address,
  money, the time or the weather somewhere, or how the machine is doing is
  one row
  first in the list, named by what it says and saying it's an answer at its
  right edge, with its parts a step in, so a question never lists a column
  of bare figures. The weather's parts are Conditions, Rain, then the
  seven days from today, and away from home Local Time follows Conditions
  ("22:45 Saturday"). Conditions holds every figure of this moment: the
  temperature, what
  it feels like, the humidity, the dew point, the precipitation, the wind
  and its gusts, the cloud cover, the UV index, the visibility and the
  pressure. Rain says when it next rains ("from 15:00 · 70%") beside the
  next twelve hours' chance, and holds those hours; with no rain due in
  them, it gives up its place rather than saying so. A day holds its own
  figures, its high and low, the most it rains and blows and its sun, then
  its hours; an hour ("14:00") holds its figures, the same thing in Rain as
  in its day, and a day never says a figure its hours do. "rain",
  "umbrella" or "when will it rain", here or in a place, answers with the
  next rain, its hours a step in. The time
  here is the clock's, which follows the laptop into another zone once a
  fix says it's there to within a region's fifty kilometres and the zone
  keeps its time all round the fix's circle, never for a fix a country
  wide, nor one whose circle crosses a zone's line; the time then says
  so ("clock moved to Edmonton time, as the laptop is in Kelpwater"), and
  Put It Back leads
  what's inside, holding the zone it kept until the laptop is somewhere
  else. The time here holds the clock and never the date: its Zone, a
  thing saying its offset, abbreviation, next two changes and tzdata's
  version, then UTC, Unix time, TAI, GPS time and sidereal time, each to
  the second and counting while it's shown, then how the clock is kept.
  The date holds the calendar alone: the ISO date, ISO week date and
  ordinal date, the quarter, the Unix day, the Julian day and the
  modified one, then the season where the laptop is and the moon, each a
  thing. Nothing one says, the other does (VKCF3Z, 2026-10-30), and each
  reads the same on Now's rows, its plate and in a search, from one
  place (`launcher/Moment.js`). So is the
  machine itself, in its own words: "battery" or
  "charger", "temperature" or "fans", "date" or "epoch", "brightness",
  "volume", "keyboards", and "lag" or "slow" for whether anything waited
  in the last ten seconds. The machine's own things answer the same way,
  each with its parts a step in: "cpu" (its Cores, one reading each in
  order, which are Maxed, the Clock, the Temperature as "temperature"
  says it, the programs Using It, the Load, the Kinds of core and the
  Model), "memory" (Used, Pressure, Swap, Cached, Using It and the Type
  read at boot), "disk" (the Space the disk guard says, Speed, Busy,
  Latency, Temperature, Health as UDisks has it, and the Model), "speed"
  (what the cards carry In and Out now, the Connection as the shaper last
  measured it and how full it is, the Round Trip while it's quiet, each
  server a step in, what's Dropped, and each of the Connections, VPNs
  too), "work", "warp", "vpn" or "tunnel" (the Work Network, Joel's
  link to work through WARP: its switch first, Disconnect WARP or Connect
  WARP, which :disconnect and :connect name and which leave a switch the
  organisation holds as it is, saying who holds it, and say when WARP
  always on comes back; then WARP's State and why, an Emergency Disconnect
  while one holds, the network's Health as WARP judges it, its state
  alone at the side and its note saying it's "WARP's measure" before the
  figures, so whose gives way last, its Settings a step in, the Mode,
  Always On and Split Tunnel first, each saying who set it, the split
  tunnel's every host and network a step further, then where names are
  looked up, sign-in pages and what the organisation allows, an override
  among them, the tunnel's Round Trip and Loss
  as WARP estimates them, what's Waiting on the way through it as the
  network shaper hears it ("75 ms", none under 5 ms, unknown while the
  shaper isn't running), its Protocol, Data Centre, Endpoint and Last
  Handshake, its Traffic each way ("1.52 GB in · 312 MB out"), Round
  Trip, Loss and Traffic sparked while shown, each with a drawer whose
  eyebrow says once whose figures they are ("via WARP · tunnel"), its TLS a
  step in, what its DNS proxy answered, each count a step in, and
  Through, WARP, named once, listed in Network after the Home Network
  where the system runs WARP) and "uptime". The
  queue is Agents', beside the sessions whose heavy work it holds, and
  "queue" finds it: each job named in words, its time against its last
  run or what it waits for, and its hypha and memory below. The devices hold as much: "heat"
  (each part against its critical point, the processor's Cores, the fans
  against what they're rated for, and how often it Throttled), Bluetooth
  (each device's Battery, Signal and Link Quality, Codec and Connection,
  and the Adapter), Sound (each speaker's or microphone's Level, its Volume
  or Gain, whether it's Muted, what's Playing through it, its Port where
  it has several, its Tuning and its card; an unplugged port isn't listed),
  each camera
  ("built-in camera": In Use, its lights, Streaming, Sensor and Modes),
  "keyboards" (each one's locks, Repeat and Lights, which are its own and
  not Light's, and the ErgoDox's Layer as a setting), "ip" (each
  connection's Address, Gateway and DNS, and a joined network's Signal,
  Speed, Protection and Access Points) and "battery" (its Charger, Health
  and Charge Limit). A part answers alone by its own
  words, "disk speed", "ram type" or "ping". A rate is the difference between two reads, read again
  once a second while it's shown and never for a key, and the footer says
  whether it's just now or since last asked. A figure copies what it
  shows on Return when it holds nothing more, one holding more steps in,
  and one still being read copies nothing. The start of one of those words, three letters
  or more, asks it too: "batt" shows the battery, the rest of the word in
  grey, and Ctrl+Y finishes it. A row whose name starts the same way is
  chosen first, so "pow" is still Power Off. A colour's first row wears
  it, and so does the theme's nearest pigment. Return copies a sum, Ctrl+Y
  puts it in place of the question, and Return goes into
  an answer with parts, each copied the same way. A level typed after its name, "brightness 40" or "volume
  40", is an answer that does: Return sets it. The field's end says where
  an answer came from. An answer that comes to nothing says why once, as
  its one quiet row with the nothing-found mark, where its asking row
  stood; the field finishes nothing, and its end says nothing more.
  Nothing leaves the machine unless the question needs the network, never
  for a private address, and never with the launcher's `lookups` off.
- **Large sets are one row each.** The clipboard's history, past notices
  and the Wi-Fi networks in reach are too many to mix into the search: each
  that has a match adds one row, its best match with a count of the rest,
  so there's no haystack and no mode to enter first. Return uses that
  match, and Ctrl+] goes straight inside it, the set's crumb above it
  saying where it lives; Ctrl+O or Ctrl+T comes back to the search, since
  it goes where Joel came from. The whole set is found by
  its own name. The row sits below the other matches. Emoji add none, since a
  name like what was typed ("turkey" for "tu") is a row to rule out; they
  are found in their own place. A collection is found whole by its name or
  what a person would call it ("audio" is Sound, "notices" the
  Notifications), and Return goes into it; found that way, it stands alone for
  what it holds, so neither its members nor things that live in it, nor the
  shortcut that opens it, sit beside it. Each thing's row says what kind
  of thing it is at its right edge (Shape and Kinds).
  The windows, the copies and the notices are whole at home, and most have
  a chord that opens them: Super+V the
  copies, Super+E the emoji, Super+N the notices on screen, on the one in
  front, while any are up, and what needs him next when none are,
  Super+Shift+/ the shortcuts.
- **A key's action is its row.** A key's action that a row already does
  is that row, drawing the key's chord: Super+L is the session's Lock,
  Super+Return is kitty, and Shift+Print and Alt+Print are Capture's rows.
  A row draws the shortest key that does it from where Joel stands, so in
  Capture the whole screen's row reads Print.
- **A capture key takes the screen as it is.** Print and Super+P never
  change what's on the screen first. With nothing of the shell's open they
  open Capture, the whole screen first; pressed again there, they close it
  and take what's underneath, so Print twice always captures the work. Over
  the launcher showing anything else they take the screen with the launcher
  in it, and it stays as it was, the keys on the same row. Ctrl+Print
  records the screen as it stands, the launcher included, and stops on the
  same chord; the corner's small screen stands the moment it's pressed,
  and the recording begins once it's drawn, so every frame holds
  it. A call's share shows the launcher too, since Joel shows people his
  desktop through it, though a copy in Super+V then says only its kind
  and age. Polkit's password, askpass's PIN, 1Password, the notices,
  Chrome's sharing bar and Slack's huddle are kept out of a share;
  polkit, askpass, 1Password and the notices out of recordings and
  screenshots too.
- **Return pastes where the launcher opened.** On a copy in Super+V or an
  emoji in Super+E, Return puts it on the clipboard and pastes it into the
  window the launcher opened over, Ctrl+Shift+V in a terminal and Ctrl+V
  elsewhere (Pasting.qml); a step in are Paste and Copy, for only copying.
  Over no window, Return only copies, and the foot says which it does.
- **Copies stay in memory.** One program hears every copy for the session,
  text and pictures, and the desktop asks it for them. Each copy it keeps
  is a file of its own in the runtime directory, which is memory too, only
  his account's to read, with a list of them beside it, so none is written
  to disk, and that program started again in the same session, as an
  update starts it, takes up the copies it kept, numbered and timed as
  they were, where the list began empty again (until 2026-12-11). They
  go as the session ends, since his account's runtime directory outlives
  a logout and they stood there until the next session began (until
  2026-12-11); a list another session left all the same goes with its
  files as that program next starts, so no session is shown another's
  copies, and none is kept that a password manager marks secret. What
  goes is that program's own directory: a picture he opened in GIMP from
  a copy is a file GIMP's act made beside it, which stays in the runtime
  directory until the machine goes down. A copy's mark says what it is:
  several lines, a link, an address, a path and a number each wear their
  own, plain text the clipboard's, and a picture a picture's. A picture's
  row is named by its size, and the picture itself shows in the drawer
  while it's selected, in its own shape with a part's corners.
- **Every row says a little more beside it** (Joel, 2026-11-11: "i would
  like to have side drawers for just about every item giving me more
  details, not as much as if i opened it up, but enough to give me
  slightly more than we could fit in the line and to reduce how often i
  feel i need to dive in deeper. in fact, this is a concept that should
  probably be universally applied"). Every row's drawer gives what its
  line couldn't fit and a glance would want next, so he steps in less:
  Weather's tonight and next days, Date's week, moon and season,
  Location's how it knows, a disk's rate and when it fills, a person's
  next meeting with him. It's a little more, never the place itself: a
  handful of facts and a line of words, while the whole list stays
  inside. A drawer that would only repeat its row is a row still missing
  its facts, never a reason to show none. Now's rows come first, then
  every place's, and a check per place fails on a row with no drawer.
- **The drawer is the card continued** (Joel, 2026-10-28: "it should come
  out of the right side like a drawer, making sure it never passes the
  bound of the screen"). What a row has to show beyond its line (a
  picture, a notice's whole words, a mail, a meeting's details) shows
  beside the card's right side, a floating surface like the card, top
  aligned and as tall as it, 12 (m) from it. It's set as a plate, a small
  page about the selected thing (look 3): an eyebrow saying where and
  then what kind of thing it is, as Type says, at Label while every word
  is ours and in Note as written once one is the world's, a notice's
  sender by the name its card signs it with;
  the thing's name at Title, strong; its facts as a name at Note and a
  figure at Figure, the names whole and the
  figures on one edge 24 (xl) beyond the longest, a figure wrapping with
  each number kept to its unit and a run of items between them, never
  inside one ("38 s · 4.1k out ·", then "0.9 s first token"). A drawer
  lays its facts out one way: each beside its name while every one fits,
  else each under its name, since a mix reads as neither a table nor a
  list (VKCF3Z, 2026-11-07); a fact that's a sentence stands under its
  name as a paragraph and doesn't decide which. A figure's spark or meter
  draws in its text's ink on a muted track, in warning only past its
  limit's warn, as Context's past 80%. The facts run from what moves
  most, through what describes the thing, to its identifiers last in the
  Name face (a node, a bus name, a model's code, the name Linux gives a
  part, "Linux Name coretemp"), so the first screen
  holds what he came for (VKCF3Z, 2026-11-07). A fact still being read a
  fixed placeholder, and none that only says again the name, or what the
  row's side or note already says: a speaker's row saying "volume 100%"
  leaves its Volume fact "0 dB", and a fact equal in every part says it
  once ("stereo · balanced"). Said once runs the other way too: a row
  says what its neighbours' rows say, and what more only its own would
  is the drawer's, so with the drawer out the selected row's side reads
  as the rows around it ("9 devices", its backhaul in Backhaul), and a
  note leaves out what its drawer's facts say (a cap's "$0 spent", its
  Resets in the drawer). What's the same on every row of a list, as a
  folder every screenshot shares, is said once, in the eyebrow. A thing
  has one drawer wherever it's reached: Now's Microphone opens Sound's
  drawer for it, and Now draws its own only for what no place holds,
  as Disk or Lag (VKCF3Z, 2026-11-08). What kind of thing it is goes in
  its eyebrow, never a fact named Mode or Kind ("time server", "reference
  clock"), and a state of ours is lowercase wherever it's said ("normal",
  "off"). A figure takes the unit that fits it, "3.00 mV", never "0.00300
  V"; then its words,
  a notice's in the serif upright its card reads them in; then its
  picture, only one that is the thing itself (album art, a screenshot, a
  photo), never a program's own icon, for which its mark stands, and
  never on a notice's card, while History keeps a notice's words alone,
  since a picture can hold what's private (VKCF3Z, 2026-11-09). Its
  text is as far from its frame as the card's (the inset, l and the
  hairline) on every side, its foot included, so it ends at the last
  whole line inside that, and every line lies on one of
  the card's, so the two read as one page: the eyebrow on the field's
  centre, the name on the first row's baseline (the serif's own line box
  would set it 1.72 lower), and the rest on a pitch of 24 (xl), half a
  row, so each line falls on a row's baseline or halfway between two,
  one empty line between the name, the facts and the words. A name that
  wraps sets its lines 32 (xxl) apart, a heading's leading tighter than
  the pitch, so it reads as one title, and its block ends on the next
  whole line of the pitch, so what follows stays on the card's. Home's Now
  has a plate of the moment instead (look 3): the date as its eyebrow;
  the time at Display, in the mono as the lock's clock is, its capitals
  centred on Now's row, and its seconds counting after it at Note,
  never what waits, which home's row says (VKCF3Z, 25c253d3); and the
  facts behind the moment in two groups that follow the card's,
  the weather, the next meeting and where Joel is from Programs' line,
  the clock's keeping and the week from Desktop's, each figure's
  qualifier muted after a dot, and each fact in its place's words, as
  Time says synchronised. A group with nothing to show gives up its
  place to the next, so no empty lines wait in the middle for it; a
  row that's missing sets its part one empty line below the one before.
  The card's room and the drawer's are worked out for the screen as
  the launcher opens, the card centred unless the screen is too narrow
  for the drawer beside it, so the card never moves and never changes
  size for what's selected. A screen without room for even the
  drawer's least beside the card shows it only once the keys go in
  with Ctrl+W l, in the card's place and at its width, as Vim's preview
  opens in the one window there is, never squeezed until a word breaks.
  It's out only while the selected row is a thing (a program, a session, a
  hypha, a mail, a meeting, a person, a file, a folder, a notice, a
  window, a device, a network, a copy, a value with a history) or a
  place, whose drawer names what it holds, and the drawer holds
  something the row doesn't already say: facts, a picture,
  words beyond its name, side and note, or more. A drawer that would
  only repeat the row is never shown (Joel, 2026-10-29: "we should
  never show the side panel when it is just repeating the currently
  selected text"). It's the same at home, in a search and in every
  place, and a switch or a choice has one saying what it changes and
  since when; only an act alone, which its row says whole, has none (Joel,
  2026-10-29: "the side drawer shows when it's not needed, and only
  shows in certain places"; and 2026-11-11, in Every Row Says a Little
  More). Between two things it stays and what it
  shows changes in place; onto or off one it fades in place once the
  selection rests, so holding an arrow never flickers it. It's Vim's
  preview window, a split the keys go into: Ctrl+W l takes them in, or
  Ctrl+W and the right arrow, as Vim's own does, or his Neovim's Space
  and the right arrow over it, where its frame takes
  the accent, an accent rule in its left margin marks the cursor's line
  as the reader's does, and the reader's keys move it (j k, counts, Ctrl+E Ctrl+Y and the rest), the
  view following at his scrolloff by whole lines, its eyebrow and title
  among them, so no line is ever shown cut at its top or foot. It stops
  above the card's foot, which stays and, while the drawer has the keys,
  reads "Space ? keys · Ctrl+W ← back", the way out at the right end as
  Return is on the card, named by its arrow, since every layout reaches
  that and his has h, j, k and l on no one row (Joel, 2026-12-10: "hjkl
  really don't work for me"). Ctrl+W h, the left arrow or w, Space and
  the left arrow, :q, ZZ or Space w bring them back, and Escape and q do
  nothing there. Inside,
  the arrows move as j and k do, as in any Vim buffer (Joel, 2026-11-05),
  and Shift with an arrow scrolls nothing. Another program's words are shown plain, never as markup.
- **A file picked shows what it is** (Joel, 2026-11-03: "i see no
  previews for files ... no clue about sizes or when last updated"). In
  the file picker, a row in the folder shown says its size in SI units,
  three significant digits ("940 kB", "2.41 MB"), or a folder its count, and
  when it changed, as the launcher says when on a row: "just now", then
  minutes ago under an hour, its time today, "yesterday", its weekday
  within six days, its day this year, and its day and year before that,
  the locale's names for days and months, muted in the side slot. A
  row listed away from its folder says its folder instead. The drawer is
  its preview (VKCF3Z, 2026-11-03): the eyebrow its kind with its numbers
  ("PNG · 2400 × 1600", "PDF · 12 pages", "MP4 · 3:41", a text's by
  its kind's own name, "Markdown · 4 lines", or "over N lines" past
  the first 64 MB), its name, then
  a picture as wide as the plate in its own shape (a picture itself, a
  PDF's first page, a video's frame a tenth of the way in), a text's
  first whole lines or a folder's first items, quiet, in the mono on the
  pitch, then Size (a folder's Items, its number alone), Changed, said
  as its row says it so the two never read as two dates, and Where.
  Anything else shows its facts
  alone, with no stand-in. The facts draw at once from the folder read;
  the preview fades in once it's made, kept by path and change, and no
  key ever waits on it, nor starts a program: one file-preview answers
  the whole ask, a line at a time, and what it's made is pruned past
  128 MB, the longest unshown first. Every word the rows and the plate
  say is the launcher's own, in its words.
- **A picker says what it takes** (Joel, 2026-11-03: "no clue when
  something only accepts one file what happens"). In every folder of
  the file picker, the field asks for what the program takes, in its own
  word where it gives one: "open which file?", "open which files?",
  "open which folder?", "attach which files?", or "save it where?".
  Taking one, Return on a file picks it and closes, as the foot says
  ("↵ open"), with no mark: opening is undone by opening another, so
  nothing asks first (VKCF3Z, 2026-11-04).
- **What's gathered is in sight** (Joel, 2026-11-03: "it is hard when
  marking files to know what to do once mmarked"). Where a program takes
  several files, Return takes the cursor row's file and answers, and
  :arga gathers the cursor row's file, or a range's, across folders, as
  Vim's argument list does (VKCF3Z's vi-paradigm spec, The File
  Picker). A gathered row's mark is `marked`, in an act's hue, the one
  colour on its row, and Return then answers what's gathered, the foot
  saying how many ("↵ open 2"). :args steps into Gathered: the files,
  each with its folder, then Forget Them, then Copy the Paths, its plate
  counting them with their Size together. A folder's Copy the Path comes
  after its files and filters, held back until the folder's read so it
  never heads the list.
- **A folder lists in the order he chose** (Joel, 2026-11-03: "no ...
  ability to sort by anything"). :sort name (A to Z), :sort changed
  (newest first) and :sort size (largest first) list every folder so,
  :sort! turning it round, the folder shown made afresh on its first row,
  since a list shown otherwise keeps its rows where they are. Name is A
  to Z, case aside, 2 before 10; a folder sizes by its items. Folders
  come first in every order and what was opened lately stays apart on
  top. One order serves every ask and outlasts a restart, starting on
  name (VKCF3Z, 2026-11-04). :set hidden lists the hidden files and :set
  nohidden leaves them out; :e and :cd go to a folder, their paths
  completed from folders already read, as if the ask opened there; :e
  a file opens it; :mkdir makes a folder; :q answers nothing.
- **A save is named on the line** (VKCF3Z's vi-paradigm spec, The File
  Picker). Asked to save, the line holds the name the program gave, a
  prompt's words in insert rather than a find, the caret before its
  extension so typing renames it; Ctrl+W, Ctrl+U and Ctrl+H edit it, and
  Escape gives normal on it, where h l w b e 0 $ x dw cw and u edit it
  as Vim's do. The line is the row Return stands on, above every
  folder's rows, as an answer's headline is, so the name is never said
  again below it, and the rows are never narrowed by it: j goes down
  into the folders and k back up to the name, Return on a folder opens
  it and - steps out, as oil's do, the name kept, and Return on the name
  saves there. A name already there asks once in the line's place, "Replace
  notes.md?", as Vim's :w says E13: Return saves over it, as it does an
  armed row, the foot saying "↵ confirm", any other key lets it go, and
  one in its first 300 ms does nothing. :w [name] and :x save from
  anywhere, asking the same, and :w!
  saves over a name already there without asking.
- **Google Drive is a folder among his own** (Joel's Mac mounted it for
  every dialog, 2026-10-29: "i've used the folder a little bit but not a
  lot"; here it comes through the google program's own sign-in, never a
  client of its own, a mount or a second sign-in, 2026-11-07). Home lists
  Google Drive after its own files, apart, and typing finds it from any
  folder: My Drive, Shared with Me (not when saving, since another's
  folder takes nothing of his) and Shared Drives once he's on one. Each
  folder there lists as one here does, folders first, a row saying its
  size and when it changed as a file here says them, a folder only when,
  since Drive counts no folder's items; its plate's eyebrow says where it
  is then its kind, as Drive's own drawer does ("in My Drive/Trips ·
  PDF"), then its name, Size, Changed and Drive's Owner, with no
  preview, since nothing is fetched to be looked at, and nothing Drive
  doesn't give. Google's own kinds are the one row each is everywhere,
  noted "as .docx", ".xlsx" or ".pptx", the file a program is handed,
  its side saying when it changed, as every row in a folder does, and
  left out where the program takes none of those (VKCF3Z, 2026-11-08). Return
  fetches it and hands its path, the foot saying "Fetching it."; gx opens
  it the same way in its own program, one of Google's own kinds by its
  link in its program's window, never one that runs. A file fetched is
  kept in the cache home's google/drive/<id>/<name>, as Drive last
  changed it, so one asked again while Drive's modifiedTime holds is
  never fetched twice, and past 2 GB the copies handed out longest ago
  go. It's readable only, since nothing written to it goes back to Drive:
  a program opening it says so rather than losing a change. Saving into
  Drive is the picker's own save, never the cached copy: a name in My
  Drive or a shared drive's folder is staged in the state home's
  google/drive-saves and sent up once written, a new version of a file
  this program made, and a notice says if Drive wouldn't take it, since
  Joel's sign-in grants replacing only those.
- **Ctrl+C copies the selected row.** Any row with a Copy inside copies
  it with Ctrl+C from wherever it's listed, without stepping in, as
  Ctrl+C copies everywhere else on the desktop; while text is selected
  in the field, it copies that text instead.
- **A notice gone is not lost.** Every notice of the session stays in the
  desktop's memory. One clicked, or withdrawn by its program because it was
  read there, was seen; one that left by itself was missed, and the notices'
  row at home says how many until they're opened. One from a conversation
  with one open, the same program saying the same title, takes its place,
  so a conversation holds one card, its side saying how many came; the one
  it took over is in History, read "into a newer one" (Joel's wish that
  notices clear themselves, 2026-11-12). Return on one goes to the
  program that sent it, its window when one is open. Its row is named by
  its title alone, or by its words' first line when it has none; its note
  is the line of its words holding what's typed, else their first, giving
  way by whole words from its end, so one notice reads the same in every
  list. Its words are found but never its name (VKCF3Z, 2026-11-08). Its
  drawer's eyebrow says who sent it, then its kind ("from Slack ·
  message"), a kind the glossary doesn't name left out. Among the notices its
  row's acts are in the notices daemon's order (`modules/notices`' row.rs):
  going to what it's about,
  what its sender offers, Mark It Read (Mark It Unread once read), an act
  with nothing at its side, Forget It, and
  Copy What It Said last. Held, a card's acts are commands, never a row
  stepped into: the cursor card names what its sender offers under its
  sender, ":reply · :play", and : puts them first in the menu, after
  Return's going to it; d, :forg and yy do the rest. A
  notice on screen waits while Joel's away, thirty seconds with nothing
  typed or moved (`notices.away`), whatever keeps the screen awake, so one
  that comes while he's gone is there when he's back, counting again in
  full. The machine is kept to how far any notice reaches
  (`notices.reach`), and his to a count: none is drawn as it comes,
  urgent or not, each still kept, counted and sounded as its program's
  level says, as if its card had shown. Each
  program can be kept to how far its notices reach (`notices.senders`):
  the history alone, counted as waiting but never shown, a card, or, when
  it's critical, a card that stays; a notice asking for less reaches less
  far, and none reaches further than its program is kept to. A chat
  program judged by who he is in it (`notices.senders.<name>.addressed`)
  is shown only for what's for him: a person's direct message or a
  mention, which are to him, and a reply in a thread he follows; its
  every other post, and a bot's message, is counted without a card. A
  channel's notice is a mention where its words hold one of his names,
  in any case, @here, @channel or @everyone, a direct message where it
  names a group by its people, and otherwise a reply in a thread he
  follows, unless he set the channel to tell him every message. A
  channel's notice says a post and a reply in his thread alike, so the
  program's daemon is asked which it was
  (`notices.senders.<name>.posted`). In a channel he reads every
  message of, a reply, or no answer within 3 seconds, is a thread's
  reply as any other. In any other channel a post is one he was told
  of for a reason its words don't show, as a group's handle, so it's to
  him, and a reply or no answer leaves it the reply it read as ("A
  post Slack told him of", under [Decisions][decisions]). Only what's
  to him sounds,
  since only there may someone be stuck until he answers: a thread's
  reply is kept, counted and lies as a letter as one to him does, and
  makes no sound ("Of Slack, only what's to him knocks", under
  [Decisions][decisions]). One in a shape the daemon doesn't know is to
  him. What's to him knocks once, a soft, short knock on
  wood (`sounds.addressed`), once for a burst, never while notices are held
  or a call is on, nor while what holds the bell below holds (he's away,
  his screen is locked or his keys have been still an hour), when the
  journal says why none was made, and never taken for the bell. One held
  by held notices is held by the notices daemon before the shell hears
  of a knock, and leaves no such line unless it is urgent. Someone
  stopping his
  agents with his safe word (a critical notice in `pineapple.stop`)
  knocks the same way even then, since it can't wait: a knock held, or
  one made a moment before, takes no sound from it. A message inside
  two seconds of his safe word's knock makes no second one. A burst is two
  seconds by both the shell's running clock, which nothing sets but
  which stands still while the machine sleeps, and the wall's, which a
  sleep moves on but which is set: where the two disagree the knock
  sounds, so neither a clock set back or on nor a sleep takes one by
  itself. A sleep the wall's clock was set back across by its length,
  or wasn't moved on by at the wake, still does, and a wall's clock
  stepped inside a burst knocks a second time. A knock whose clock
  can't be read, its read throwing or answering no time on either
  clock, is inside no burst and begins none: it knocks, the journal
  says so with why, and the burst that stood is left as it was, so a
  good read behind it is held as before where one stood, and knocks
  too where none did. A clock that is never read so knocks for every
  message, with no bound, each behind its line; a knock held is still
  held. That guards a clock to come: the notices' line is read
  on the same clock first today, and a throw there stops the notice
  before its knock. The desktop
  makes one other sound, softly, and it means something needs him now: when a
  pi session first stands stopped on his keys, a question or a yes
  (`sounds.wants`), never for a run that ended blocked while he was away
  or an item For You lists, and never while notices are held. A yes left
  unanswered is taken back by its session, which then says a mark in its
  place that asks nothing new: the mark keeps its session on his list
  (`unanswered`) and makes no sound where the yes it stands for reached
  this desktop before it, which is read from the asks kept, so a start
  of the daemon between the two changes nothing. Where that yes never
  reached here, the machine asleep or the session's out of reach for
  its ten minutes, the mark is the first he hears of it and sounds
  once, as any yes. Nor does the desktop
  sound while he's away (his words, 2026-12-10: "when i am away it
  should be silenced"), which two things say: his own word, from the
  one that he's leaving until the one that he's back, as the machine's
  node says its mark; and the desktop itself, once nothing is typed or
  moved for an hour, whatever keeps the screen awake (his words,
  2026-12-11: "i am fine if our logic for away gets extended, any time
  i do not interface with the computer for an hour, but then, we need
  to have logic to auto-discover when i am back, and it can't be tied
  simply to agentic use"). His first key or pointer after it says him
  back, with nothing typed to any session. A shell that starts where
  the one before said his keys still, and finds no key in its first
  second and nobody marked at the machine, says them still from when
  that one said, so a switch's restart starts no new hour. The
  desktop's word is a reading of his words and not his naming: the
  mark says only what he told a session, and on 2026-12-11 it read
  "here", unwritten for fifteen hours, as the bell rang at 06:25Z with
  nobody there, so either holds it. Ten still minutes held it for a
  day, which cost the bell he would have heard from across the room.
  The hour still costs one: sitting an hour by the machine with no
  key; or typing after he came back and told no session so, since the
  mark's "away" holds the bell whatever the keys say. It leaves one
  ringing to an empty room for the hour after his last key, where
  something keeps the screen unlocked. Nor does the bell sound while
  the screen is locked, from the lock being asked for until it is let
  go (his words, 2026-12-11: "my machine being locked would be another
  example. under any of those we should be silent"), so the desktop
  locking itself at five still minutes holds it from then. The desktop
  says both in `$XDG_RUNTIME_DIR/quickshell-still`, for what outside
  it asks whether he's at the machine: a word, which is here or still
  and turns still at ten minutes with no key, not at the bell's hour;
  the word's times; and whether the lock is asked for or up as the
  line is said. Keys at a locked screen are a password being typed, by
  him or not, so they move neither the word nor its times: a stillness
  lasts through them, ten minutes under a lock are still from its
  asking, and he's here again from the lock let go with keys in use,
  or from his first key after one let go with none. Someone pressing
  keys as a program lets the lock go is taken for him. A machine asleep
  says no line, so one that went unsaid ten minutes or more is a
  stillness from its last saying, and the first shell of a session says
  him here from its start. The line holds
  no key he typed nor the window it went to, and Still.qml says how a
  reader takes one that is old, unreadable or without the lock's word.
  What gathered is listed in For You, and none of it
  rings as he sits down. Of where he is, away, notices held and the
  lock are the three silences he named, and there are no others (his
  words, 2026-12-10: "otherwise, let the bell ring"). The bell rings
  for each thing a session asks him, never once for the session: a look
  laid while its question stands rings by itself, and the notice says
  the thing rung for. Each is put off by itself too: what else its
  session asks still rings, and what he put off there before stays put
  off. An ask raised over another of its kind is known by itself, so
  it rings though the first rang and still needs him though he put the
  first off; the one beneath it, coming back up once he answers, rings
  for nothing. Three wants
  never ring whoever is there: one he put off, one
  he can't act on from here, and one that stood before the shell
  began, which the seconds of a switch can make of a new one. A reply to
  a line he wrote that lands where no window shows it is a want too,
  but one to read: it strikes once where the bell strikes twice, shorter
  and softer (`sounds.answered`; his words, 2026-12-11: "softer sound
  makes sense, and a slightly different one"), and is held and silenced
  as the bell is. The single strike is for the very want that rang and
  no other: the session's word that it's a reply is believed only of a
  question, and only where it was said of the same moment as the want
  the desktop rings for, so anything it can't be sure of rings the bell
  in full. A machine that turns the bell off (`sounds.wants` set to
  nothing) hears no single strike either, unless it names one. A session
  he's looking at as it stops has nothing to ring for and raises no
  notice: the window with the keys is its own, or a portal showing its
  cell, a session on another machine as one of this machine's. No
  window is one he's looking at while something of the shell's stands
  over it: a layer that holds his keys, as the launcher, the talk line,
  a question or the region picker, or the lock. An ask that comes under
  a layer rings, whichever window is beneath, and its notice goes as
  the last layer gives his keys back onto its window; one that comes
  behind the lock is held as every sound is there, and its notice
  stands for his return (DM2UB0's rulings, 2026-12-18: a look silences
  a bell only for what is in front of him). A want's
  notice
  says its session and what it asks, its first act going to its window,
  so Super+N and Return take him there, and goes once he's there or the
  ask ends.
- **Connecting waits to say how it went.** Return on a Wi-Fi network
  connects it and the launcher stays, its footer saying how far it has got,
  until the network takes it or says why not; connected, a password asked for
  is put away and the network's row says it's connected. Join is a call's
  word, never a network's. A locked network met for the first
  time, or one whose password changed, asks for the password in the field,
  the padlock beside the dots. The radio looks for networks only while the
  launcher is open.
- **Signing in is one door.** A network that wants a sign-in turns the
  network's piece to a warning saying so, one notice says it once for that
  network, and Sign in to it comes after the focused window at home. Each
  opens the sign-in window; nothing opens it by itself.
- **Awake on purpose.** Keep Awake, in the launcher, stops the machine
  sleeping so work left running goes on, and it keeps running with the lid
  shut, on battery as on the charger. Away from a desk, a shut lid locks the
  screen, as the sleep it holds back would have. While it holds, Keep Awake shows in Now,
  saying it's on, and the launcher's foot wears its mark.
- **What's shown is the door to its detail.** The battery opens the power
  menu, the network opens its list, a notification count opens the history.
  Nothing keeps its detail somewhere else.
- **Hints in place.** Wherever there are actions, their keys sit beside them in
  muted type, part of the design rather than a cheat sheet bolted on.
- **No hidden modes.** Do Not Disturb, Keep Awake, recording, a resize, an
  editor's modes, a waiting gate: each shows that it's on, and Escape leaves.
- **One gesture per meaning.** A surface that needs a gesture of its own is a
  design problem to solve, not a feature.

## The Keyboard

Every layer's keys speak one language, so a key known in one layer tells the
key in the next. A chord says three things, in order: who hears it, what
comes along, and what to do.

- **Who hears it is the modifier.** Super is the desktop (the compositor and
  what it shows). Ctrl+Shift is the terminal. Inside the terminal each program
  has its own: Space starts Neovim's keys, and pi, where everything typed is the
  message, keeps the plain Ctrl keys every text box has. Neovim and pi sit
  side by side, never heard at once, so one may use a chord the other does. A
  chord a lower layer needs is never taken by a higher one. Print and the
  media keys do their one job bare, and each has another way in.
- **What comes along is a second modifier.** Nothing moves only focus. Shift
  carries the thing at that level, Alt just the smaller thing inside it, and
  Ctrl reaches across to another screen.
- **What to do is the same word in every layer:**

  | Key          | Means                                    | Desktop        | Terminal          | Neovim, after Space |
  | ------------ | ---------------------------------------- | -------------- | ----------------- | ------------------- |
  | arrows       | that way                                 | windows        |                   | splits              |
  | Tab          | the one used last, the others by typing  | windows        | the tab used last | the file used last  |
  | Page Up Down | the level above                          | workspaces     | tabs              |                     |
  | 1 to 9       | that one, by number                      | workspaces     | tabs              | tabs                |
  | Return       | open a new one                           | a terminal     |                   | a terminal          |
  | T            | tabs                                     | column as tabs | a new tab         | tabs                |
  | W            | close the one in focus                   | the window     | the tab           | the split           |
  | Space        | find anything here                       | the launcher   | the scrollback    | anything            |
  | ?            | what's here: every key, by what it does  | every layer's  | the terminal's    | Neovim's            |
  | Escape       | cancel and leave a mode, never close     | everywhere     | everywhere        | everywhere          |

- **Friendly on every keyboard Joel types on.** The laptop reaches Page Up,
  Home and End through Fn, and the ErgoDox reaches the symbols and Print
  through a layer, so what's done often ends on a key both have bare: a
  letter, an arrow, Tab, Return, Space or Escape. Page Up, Home, Print and
  the symbols are for what's done rarely, and anything on them has another
  way in (Super+P for Print). A chord holds its modifiers on one hand and
  presses its key with the other, and never asks one little finger for two
  keys, which is why the terminal opens a window on N rather than Return.
  On the ErgoDox, Ctrl and Alt are held on the little and ring fingers'
  home keys and Super on the index finger's, so nothing new for what's done
  often is a Ctrl chord ([The Keyboard, on Both Keyboards][pixel]).
- **One "what's here" key per layer,** the same shape on each, showing that
  layer's actions and keys drawn from the real configuration, never a
  hand-kept copy.
- **The map is generated.** The whole map is built from the compositor's
  binds, the terminal's maps, Neovim's keys and pi's, and a check reports any
  chord two layers both claim.

In Neovim, Space and then a letter opens a group (b the open files, c code, f
files, g git, s search, t tests, T tabs, u looks), and the group then Space
finds among what it holds: Space b Space finds an open file, Space g b Space
a branch. Inside a group the shared words keep their meaning, so Space b w
closes the file, Space T Return opens a tab and Space g b Return makes a
branch. A capital letter is that letter with Shift, and does more of the
same, or more forcefully: Space b W closes the file without saving it. [ and
] step to the one before and after (a problem, a git change, a test), and a
key that only makes sense somewhere, in code a language server reads or a
file git tracks, is there only then. A window a plugin opens, the outline,
the file browser or the problems list, uses the pickers' words: Return opens,
Ctrl+S below, Ctrl+V beside, Ctrl+T in a tab, Escape and :q close it and ?
shows its keys; q closes nothing ([Vi's Keys][vi]).

Each program's shortcuts are data: a chord, what it does in plain words, and
the program's action, in `jitsusama.niri.binds` and `jitsusama.kitty.keys`,
and in Neovim's and pi's own `keys.nix`, rendered into each program's own
file. They gather in `jitsusama.keys`, layer by layer from the desktop down,
which refuses to build a machine where two layers claim one chord, a
sequence starts on a chord a layer above takes, or one layer claims a chord
twice in the same place, and writes the whole map to
`~/.config/jitsusama/keys.json` for the launcher and the "what's here" views.

Any key is found by what it does. Super+Shift+/ opens the launcher's
collection of every layer's shortcuts in levels, each flat, and opens it on
the program Joel came from (Joel, 2026-10-24: "ideally context aware with
the app open"): over Neovim, Neovim's groups; over a terminal, the
terminal's, a terminal running Neovim or an agent counting as that
program. At its top the layers (that program's first, then Desktop, then
the rest), each with its count and its first groups; inside a layer its
groups, by what a chord acts on (the desktop's Windows, Columns,
Workspaces, Displays, Launcher, Typing, Capture and Sound; Neovim's by its
leader's letters, and GitHub's by the window a key works in); inside a
group its chords, each with its chord and where it works, or, for one too
big to read whole, groups of its own. A level aims at the card's eight
rows, a group never holds fewer than three chords, and no layer is more
than two levels of groups deep; one chord doing one thing in several
places is one row naming each. A group found by typing below the next
level says what holds it. A layer of eight chords or fewer is its chords
alone. The groups come from a small table
(launcher/KeyGroups.js) reading each chord's action, so a new chord falls
into one without being told, and a bind the table puts wrong names its own
(`group`). Typing at any level finds a group below it by its name, then any
chord below it by what it does, flat. Inside a layer its own "what's here"
shows only its keys: Ctrl+Shift+/ in the terminal, Space ? in Neovim.
A program holds its own layer as Shortcuts, a step into its row, Neovim's
by its desktop entry since its windows are the terminal's; found from the
top beside a layer named as it is, the program stands for both, so one
Neovim is listed.

Nothing the desktop shows is reached only by pointing. Super+O opens Now,
the margin's things and letters in words, and Super+N opens what needs him
next in the launcher, and pressed again the one after. Where the machine draws
notices' cards (`notices.reach`), while any wait on screen, it
lists those alone, On Screen, in the order the arrival line takes them,
the cursor on the one it shows, so j and k go through them and Return
acts on one there; a notice read or come while it's open keeps its
place, the new at the end. With none on screen, or while notices are
held, it opens the next letter (The Next Letter, below), or on a machine
set to the list (`notices.opens`) Now's Desktop. A notice is a launcher
row like any other: Return goes to who
sent it, as the quickfix list's Return goes to where a line came from,
its acts and drawer are beside it, and d and y take it as they take any
row. The arrival line never takes the keys: what a notice offers, a
reply typed in the launcher's field, copying what it said and forgetting
it are its row's acts, commands on the : line as any row's are.

### The Next Letter

Super+N opens the next thing that needs Joel by itself, a letter at a time
(Joel, 2026-12-14: "i love the ability for me to actually go through that
backlog going one at a time. i think Super+n might be better than Super+o
for that"), in place of a list called Desktop (the same day: "i don't
really want the concept of a list of desktop things though, they are never
related to my desktop anyways. also, i really only care to step through
the important stuff"). A letter is a place of the launcher's, in For
You's Needs You, so -, Escape, d, the drawer and the foot are the
launcher's own.

- **What opens.** What waits on his answer first, the one that has waited
  longest leading, then what only he can do, then what is only to read.
  Among what only he can do, what people wait on him for leads the
  machine's own, so a meeting begun opens before a battery about to go.
  What a thing wants of him sets which it is, never where it came from.
  Only what can say all of a letter's parts opens as one: what a session
  asks, a thing to do it left him, a meeting begun that he's in with
  others, and the machine's own urgent things (a battery about to go, a
  disk full, a timer rung, tokens running out). Anything else opens where
  it came from, For You with the cursor on its row, and Super+N there
  goes on to the one after, so such a thing never ends the walk; with
  nothing waiting Super+N opens For You on its first row. A meeting is a
  letter only while the one its notice tells is the one people wait on
  him in: where an invitation he hasn't answered starts first, no letter
  names it or joins its call.
- **What it says, each in its place.** The path names where it's filed
  and what triggered it ("For You › Needs You › Receipts Filed by
  Trip"), and after it, where a place's hint stands, where it is among
  those waiting ("· 1 of 4"), muted. A path too long is cut from its
  root first, then the name from its end; never Needs You, a step the
  path keeps, nor the count, whose room the head keeps whatever the
  path's length. Under the head's hairline and over the
  rows, in the card itself, stands what led to it in its source's own
  words, on the names' column at Words, whole wherever its card can
  hold it, or plainly that its session left that out, in the launcher's voice (Joel,
  2026-12-11: "the iteeem tells me nothing about what they are wanting to
  let me know"). Under those words one line at Note says how it stands:
  what it holds up at the left, or that its own work waits where that
  would only name the thing again, and since when at the far end, the
  time with how long ago ("22:32 · 12 min ago"); for a meeting begun, who
  it's with and when it began; for the machine's own, only what happens
  otherwise, what he's to do standing after its line. It's in the card
  and in no drawer so that it stays as he moves onto an answer, where a
  drawer goes with the row it belongs to (Joel, 2026-12-14: "it is also
  super important if I am given a choice dialog that I have the context
  needed to handle it in that dialog"). Room for it is found in one
  order (E6N55C, 2026-12-16: "what led to the question is never cut
  below three lines, and the question and every answer are on the glass
  without a scroll for up to four answers"). A card that holds its words
  and all its rows at the height it opened at stands as it opened. One
  that doesn't stands taller by what is missing, as tall as its screen
  lets a card be, before anything is cut; it's the one place whose card
  isn't home's height, and it's laid once as the letter opens and never
  moves while he's on that letter. Where the screen's room ends first,
  an ask's rows after its answers, Deal With It and Save It for Later, go
  below the fold, the last first, the card standing at whole rows. Only
  then are its words cut, to the lines its question and answers leave
  them and never under three, at a whole word with an ellipsis after
  it, and only then does the row saying what it is hold a drawer, those
  words whole in their paragraphs. On a screen too small even for three
  lines over them the lines stay and an answer scrolls. No part names the thing again
  or says nobody: a part it doesn't have isn't said, and nothing is said
  twice, so the row saying what it is has nothing after its line.
  The first row is what it is, its line, the card's one strong, and it
  carries no number, since it's his to stand on and none of what he
  chooses among: the rows under it count from one, so the answers read
  1, 2, 3 and a count reaches the row drawn with it. Under it stand what
  ends it, the rows the thing has in For You or in Now: the answers, the
  recommended one first and said so in words, then Deal With It, then
  Save It for Later. An answer says what follows it after its name, muted, on
  every row at once and not only under the cursor, so he compares where
  each leads from the question (Joel, 2026-12-14: "the context needed to
  handle it in that dialog"). It's the one note in the launcher that
  stands off the cursor, and the one that wears an ellipsis: one its row
  can't say whole is cut there at a whole word, the mark saying there's
  more, as the card cuts what led to it, and is in its drawer once he's
  on it, whole and nothing else, while what led to them stays above. Where
  a session serves no answers but lists its options, those and the one
  it would choose are said under what led to it, as it labelled them:
  the one it would choose first, half a line under what led to it, since
  it's the thing he may just agree to (E6N55C, 2026-12-16: "«I'd choose:
  …» stands FIRST, right under what led to it, then «Options:»"), then
  the options' label half a line under the choice, so the choice stands
  alone, and each option on a line of its own where its session parts
  them with a semicolon: begun with a capital, without the semicolon, a
  wrapped one hung by a rung so it doesn't blur into the next, with no
  mark. Where such an ask takes his own words and says the one it
  would choose, its first row under what it is agrees to that, Go With
  Its Choice, the choice said after its name as what follows an answer
  is, and one Return on it sends his yes with the choice as its
  session wrote it (E6N55C, 2026-12-16: "an ask he can only answer by
  leaving the card is the very thing the card is for"). The choice is
  then said there alone, the options' label following what led to it
  (the same day: "the choice is said once, on the row"); an ask with
  no such row, as one kept while its session is unheard, says it above
  still. It's an answer,
  so it never goes below the fold; In Your Own Words, after Deal With
  It, may.
  The one row that is the way in isn't listed, being the first row's own
  Return, nor is the door to its cell's page, which is one more way in.
  While one stands after it the foot names the key that opens it,
  "Super+N next", among its keys.
- **Return never answers unread.** The cursor opens on what it is, never
  on an answer, and Return there is the way in: its session, where a
  thing is done, a meeting's call, a place of the launcher's. Super+N
  then Return went to a notice's sender before, so the habit sends
  nothing. An answer goes by one Return once he has moved onto it. A
  letter with no way in holds Return still and says why on the foot.
  A letter that opens by itself, the one he stood on having left, holds
  the Return pressed next, once, and says why on the foot, so a Return
  meant for what left never goes into the next one's session or joins
  its call (Joel, 2026-11-04, of a list that changed under his Return:
  "it is quite dangerous"); any other key first, and Return acts.
- **An answered letter goes at once.** A session's ask leaves the pile
  the moment the node says his answer is in that session's inbox,
  whichever row or place gave it, and the next letter opens; it doesn't
  wait for the session to stop asking, which a parked or slow one does
  late (E6N55C, 2026-12-16: "at the node's word that his answer is in
  the session's inbox, not at his Return; a failed send leaves the card
  with why on the foot"). It's back where its session says it took
  nothing of the answer, asks something else or asks again. An ask he
  has written to, in its card, a Talk or its session's own window, is
  out of the pile the same way while its session says so, which it does
  until its reply settles the ask; one it then asks again as it was is
  in the pile again, never kept out by the answer it took (E6N55C, the
  same day: "never silently kept out"). That its session took his
  answer and that the ask is written to reach the launcher by two
  roads, so an ask stays out for twenty seconds after the first is
  heard: a letter never comes back between the two to leave again.
  The card that returns so says it, on one line last under what led to
  it and before its question: "You answered The First Trip, 17:58 ·
  it asks again.", the time as the launcher says a moment, with its
  day where that wasn't today, an answer by its label and his own words in quotes,
  cut at a whole word; where what led to it is cut, that line never is
  (E6N55C, the same day: "A card that comes back after he answered it,
  saying nothing of that, will read to him as a card that ignored
  him"). With no answer kept, as after the shell started again, it says
  nothing of one. Where the
  last letter left so, For You opens and the foot keeps what he did,
  "answered …"; it says nothing more needs him only once For You
  lists that ask no more, never over a row that says one does.
- **One press ends it and the next opens.** Answered, done or put off,
  a letter leaves and the next opens in its place; with none left For You
  opens and the foot says nothing more needs him. Super+N on a letter
  opens the one after and leaves that one lying, so going through them
  is the key that opened them; past the last it opens For You, the foot
  saying that was the last, and there it closes. ]b and [b step to the
  letter beside, and at either end the foot says so. Super+N's pile holds
  its order while the launcher is open: a newcomer joins at the end, where
  the last letter's Super+N and ]b find it, and a letter that left is
  counted no more, so the one after an answered "1 of 3" is "1 of 2".
  Shut, it is let go, and the next opening counts from its first.

On the desktop, windows sit in a grid: columns side by side, each holding
windows stacked above and below. Super with the arrows moves focus through
it, and focus carries on over an edge the way niri lays things out, up and
down into the next workspace, left and right onto the next screen. A
modifier says what comes along:

| Held       | Carries         | With the arrows                                  |
| ---------- | --------------- | ------------------------------------------------ |
| nothing    | focus           | to the next window, workspace or screen          |
| Shift      | the column      | along the row, or onto the workspace past it     |
| Alt        | just the window | into the next column, or up and down and past it |
| Ctrl       | focus           | to the next screen, past any window              |
| Ctrl+Shift | the column      | to the next screen                               |
| Ctrl+Alt   | just the window | to the next screen                               |

The numbers take the same modifiers to the workspaces. Page Up and Page Down
walk through them, and with Shift carry the workspace itself, since it's
the thing at that level; Ctrl+Shift carries it to the screen before or
after. Super+A shows every workspace, and Super+Tab finds a window in the
launcher: every other window, the one used last first, so Super+Tab and
Return go back to it and a few letters find any other, with nothing held. A
letter keeps its meaning whatever is held: F fills, R sizes, M widens (and
with Alt stretches the window to the edges), C centres (a floating window
too), T shows a column as tabs, G lifts a window out to float, and Shift
turns a width into a height. A window opens in a column of its own, as
niri opens it; Super+Shift+Return opens a terminal just below the focused
window instead, and Super+Alt+Return does that for whichever window opens
next, from the launcher or anywhere else.

### Vi's Keys

Every surface of ours is a Vim buffer, and a Vim user is at home on each
with no training (Joel, 2026-11-04: "i want a vi user to feel at home in
every interface without a bunch of training"). The keys go by letter,
wherever they sit on Colemak Mod-DH.

**When vi and a key here disagree, do what Vim does, as his Neovim has
it** (Joel, 2026-11-04: "fuck, vi like ffs"). The answer is his config in
`modules/neovim` where it gives the key a meaning, and Vim's own where it
doesn't. Where a surface has no exact Vim equivalent, it takes the whole
behaviour of the nearest kind of Vim buffer, never half of one, and a key
that departs from Vim is in the Departures below with its reason. No such
call goes to Joel: it's already made. His Neovim's values are kept: a key
that could begin a pair waits his timeoutlen, 300 ms, and in the portal for
as long as he likes, as it does under his which-key; which-key lists what
can follow after 200 ms; the mode is named in the accent when it isn't
normal; and what's copied flashes for 200 ms. Where his status line names
it in a word, ours name it in three capitals at the foot's start (Joel,
2026-11-05: "the mode should be 3 letters, in caps, and in a place where
they are more obvious and not lost with other things"). The portal names
it so too, at its line's start; for a day it named it as his status line
does, a word in small letters and none in Normal (Joel, 2026-12-12: "the
mode is no longer caps and 3 letter").

The surfaces move to these keys a piece at a time. Until a surface's piece
lands, its own paragraphs above say what it does today; where they
disagree with this section, this section is the design.

**What each surface is, in Vim:**

| Surface | In Vim, it's |
| --- | --- |
| the launcher | an oil buffer over a tree, home its root and a place a folder, found through Vim's `/` line |
| the file picker | the same buffer over real folders, its first line the name when it saves |
| the notices | the quickfix list, a row a notice |
| the reader | a help buffer, read-only, with a cursor |
| the drawer | the preview window |
| the gallery, a PDF, a video | a buffer whose lines are pictures, pages and seconds |
| a question, the lock, the greeter, a Wi-Fi password | `inputsecret()`: a secret, with no modes |
| a reply, a new name, a save name | a prompt buffer |
| the launcher, which-key, a menu | popups, closed by :q, never by Escape |

The launcher is oil rather than netrw or Telescope. netrw's keys are
one-letter shortcuts that aren't Vim's, and Telescope's pickers are right
for how it looks but have no levels, ranges or operators. Oil is already
his (`keys.nix`, `inWindow "files"`), and its listing is a buffer, so dd,
yy, V and :3,5 mean something.

**Each mode has one purpose** (Joel, 2026-11-04: "we need the modes to be
separate and have separate purposes"):

| Mode | Its one purpose | It shows by |
| --- | --- | --- |
| normal | standing on a thing and acting on it | no caret; the cursor row's ground; relative numbers in the gutter |
| the find line, `/` | typing what to find, the rows narrowing | the accent's `/` at its start; the mono's bar caret |
| the command line, `:` | naming a command from a menu of every one | the accent's `:`; the bar caret; the menu |
| insert | writing a prompt's words | the bar caret; INS |
| visual, `v` `V` | choosing several things | the selection's ground; VIS, and "3 chosen" |
| operator-pending | an operator waiting for what it acts on | the cursor row tinted; "d · disconnect Home-5G" |

This is Vim's own split: `/` and `:` aren't insert in Vim but its command
line, and his status line names no mode for them, since the command line
says its own (`status.lua`).

**Normal.** Nothing types, and no caret shows: the cursor row's ground is
the cursor. A list shows relative numbers in a gutter at Note, muted, the
cursor row's own absolute and in text, as his `number`, `relativenumber`
and `cursorlineopt=number` draw them; Space u l switches them to absolute.
On the find and the command line the numbers are absolute, as his
numbertoggle draws them in insert, so a list is never shown without them
(Joel, 2026-11-05: "when not present it looks like shit"). The numbers
are a block starting on the card's inset, on the x where the head's mark,
the hairlines and the mode word start, as wide as the digits this place
needs now and right-aligned in it, as Vim makes room only for the largest
(Joel, 2026-11-06: "why leave constant room for three when we often have
only 1?"): one figure on home in normal. A find holds the digits of the
most rows it lists at opening and only grows within that find. The mark
column stays where three figures and a tie would put it, on every page and
in every mode, so the spare room lies between the numbers and the marks,
never before the numbers, and no page or mode moves a mark or a name
sideways (Gutter.qml, Columns.js). The head's mark, its Title and what's
typed stand on the rows' mark and name columns. While a find narrows the
rows, the head keeps its count after what's typed: "/ Home slack · 3
found". The status line says where the cursor stands ("1 of 3"), so the
two never both read "of".

- **Moving:** j k, gg G and {n}G, H M L, Ctrl+D Ctrl+U Ctrl+F Ctrl+B, and
  { } to the next and previous group of rows, each taking a count. Only a
  motion repeats while its key is held.
- **In and out, by Vim's own keys:** Return opens the cursor row, going
  into a place or a thing as oil's Return opens a folder; - goes up to
  what holds it, onto the row it came from, with its find; Ctrl+O and
  Ctrl+I go back and forward through the jump list, every place reached by
  Return, -, :e, :b, Tab, Ctrl+] or a mark; Ctrl+] on a row that lives
  elsewhere goes to it in its own place, and Ctrl+T comes back.
- **Tab goes in** on any row that holds parts, where Return does the row's
  own act, as switching to a program: Tab reaches the program's page, its
  tabs, folders and recent files, with Go To first (Joel, 2026-11-07:
  "keep"). Ctrl+] is its twin, for Vim's sake, and no hint names it. On a
  row that holds nothing it says "Tab not here". Ctrl+I alone goes forward
  through the jump list, beside Ctrl+O; the two keys are one in a terminal
  Vim, but Neovim under kitty tells them apart, as the launcher does.
- **h and l move along a line, and nothing else.** A row has no column to
  move along, so on a list they say "l not here · ↵ open" and "h not here
  · - up"; Backspace is h, as Vim's is. No surface steps in or out on h, l
  or Backspace, since only plugins bind them so (Joel, 2026-11-05: "where
  in vi does that step into shit?").
- **Return** opens the cursor row (Return, below).
- **The lines:** / and ? start a fresh find, going down and up; n and N
  go to the next and previous match, wrapping as Vim's do with "search hit
  BOTTOM, continuing at TOP"; f and F and a letter go to the next or
  previous row starting with it, and ; and , again; i, a, I and A open
  the find line on the current find, the caret at its start, after the
  caret, at the start and at the end; : opens the command line.
- **Operators and visual:** d y c, dd yy cc, ., u Ctrl+R, v V and gv.
- **Marks,** where a place lasts: m and a letter sets one, ' and the letter
  goes back, and '' goes back to the last jump.
- **Only Return and - step a level,** on every surface (Joel, 2026-11-05:
  "enter and - should be the only level stepping keys in anything,
  right?"). Ctrl+O and Ctrl+I walk the jump list, which is history rather
  than a level; Ctrl+W moves between windows; Tab and Ctrl+] follow a row
  to its own page, as Ctrl+] follows a tag, and Ctrl+T comes back.
- **Escape** does what Vim's does: it cancels a count, a pending operator
  or a waiting key, and leaves insert, visual, the find line or the command
  line, closing which-key or the menu with them. At rest it does nothing,
  on every surface: it never closes or quits anything of ours, the
  launcher, notices, the drawer, the picker and the viewers included, and
  never goes up a level (Joel, 2026-11-05: "fuck escape quitting"), so no
  hint or key list names it. Closing is :q, ZZ or Space w alone. Escape
  still leaves a secret's field for its row, and takes mpv and swayimg out
  of full screen or a slideshow, since neither closes anything.
- **q does nothing.** There are no macros, since recording is a mode no one
  sees. The foot says "q does nothing · :q closes" until the next key, as
  every key with no meaning on a surface says "not here", never silent.

**The find line, `/`.** The launcher and the file picker open on it. It is
a list's one way to find (Joel, 2026-11-04: "it is weird that the text box
is a search, but i also have the / command"): the rows narrow as it's
typed, the letters each row matched in Neovim's Search wash, the selected
row's on rule, a shade past the selection, since raised sinks into it, and
none on the accent, since a find has no match the cursor is on (Wash.qml).
What's typed is
the mono at Figure after the place's Title, the accent's `/` at the head's
start, with the mono's bar caret at every scale.

- Letters, Backspace, Ctrl+W, Ctrl+U and Ctrl+H type and delete; ← →, Home
  and End move the caret, as on Vim's command line.
- ↓ ↑, Tab and Shift+Tab, and Ctrl+N and Ctrl+P choose the next row and the
  one before, as his completion menu does, and Ctrl+Y takes the chosen
  row's name into the line; Ctrl+R + puts the clipboard in.
- `:` as the first letter opens the command line.
- Return opens what's chosen. Escape or Ctrl+C gives normal with the rows
  as found, and Backspace on an empty line gives normal.
- Earlier finds are Space s h. A held key never crosses a mode: a held
  Backspace stops at empty.

**The command line, `:`.** From normal or visual, or as the find's first
letter, it takes the find line's place, which comes back on Escape; on the
notices it takes the acts' place, and in the reader the bottom line.

- **The menu shows as `:` is typed** (Joel, 2026-11-04: "Ex mode makes no
  sense, i don't know what I can do and there is no autocomplete"). In
  the launcher its lines are the list, in the rows' place, each drawn as
  a row, its command on the names' column under what's typed, never
  indented under the line (Joel, 2026-11-06: "they signal the wrong
  organizational concept"); the place's rows come back as it's let go,
  the cursor where it was. Over a viewer it holds ten lines at most, as
  his `pumheight`; on the notices it rises over their bottom. It lists the row's or
  the selection's acts first, Return's leading, then the surface's, then
  :q, :help, :set and :{n}. Each line reads `disc[onnect]   Disconnect It
  d`, the command in Vim's help notation, the act's name and its key, so
  the menu teaches all three. While a line is chosen the drawer names what
  it acts on: "on 3 notices: Slack, Slack, Mail".
- Typing narrows the menu; Tab, Shift+Tab, ↓ ↑, Ctrl+N and Ctrl+P choose a
  line and write it in, as his cmp does; Ctrl+Y takes it and Ctrl+E puts the
  menu away; a space after a name lists its arguments (`:sort `'s orders,
  `:e `'s places and paths, `:set `'s options).
- Return runs exactly what's typed, unless Tab or an arrow chose a line. A
  word that isn't a command says `E492: Not an editor command: wifi`,
  whatever the menu shows. Escape and Ctrl+C drop the line; :his lists
  earlier commands and @: runs the last again.
- **Names:** a Vim command keeps Vim's name and meaning (:q :x :w :e :h :d
  :y :u :red :noh :set :sort :g :v :sp :b :m :clo :sus :his); any other act
  is its row's verb in lowercase, Disconnect It's :disconnect. A name or
  short form Neovim defines with another meaning is refused, so Forget is
  :forg[et] (:fo is :fold), a call :dial, a meeting :meet, the lock
  :lockscreen, short locks (:lock is :lockmarks), and stopping an agent
  mid-turn :interrupt, Vim's word for Ctrl+C; a notice has no :read (Vim's
  reads a file in): reading a notice is d. One name an act, with no
  synonyms; a switch is an option only, so Bluetooth connects with :set
  bluetooth+=Earbuds, as Wi-Fi with :set wifi=Home-5G. Two acts on one row
  never share a name but by argument: :new and :new ., :res third, :res
  half and :res full. Short forms are
  written once beside each act, never computed, so :disc never changes
  meaning when a command is added.
- **Ranges** count the rows as listed, read off the gutter: none is the
  cursor row; visual gives '<,'>; 3: gives .,.+2; % is every row listed;
  3,5, .,+2 and 'a,'b; and :g/pat/cmd and :v/pat/cmd on every list
  (`:g/Slack/d`). A range holds the things in it, never their places, so a
  row arriving can't shift it. A command that takes no rows says `E481: No
  range allowed`.
- **Options are :set**, as Vim's are: :set wifi, :set nowifi, :set wifi!,
  :set wifi=Home-5G, :set volume=40, :set volume+=5, :set brightness=60,
  :set background=light; :set volume? shows one and :set all lists them.
- **:setl[ocal] sets the thing's own,** as Vim's sets the buffer's: the
  thing under the cursor, or the nearest that holds an act's row (Muted
  inside a program sets the program's): :setl mute, :setl volume+=5, :setl
  port=Speakers, :setl trust. Choosing a default stays global, :set
  output=Speakers. A thing without the option says "E518: Unknown option:
  port" and never falls back to the machine's, since muting all sound when
  one program was meant is the worse mistake.
- **!** is "don't ask" or "the other way": :forget!, :sort!, :w!, :q!.

**Insert** is only in a prompt: a reply, a new name (cc), the file picker's
save name. Vim's insert keys work, Ctrl+O runs one normal command, and
Return hands the words over from insert or from normal. Escape gives normal
over the words, with Vim's editing (w b e 0 $ x dw cw u), and :q drops the
prompt. **A secret,** a question's password, the lock, the greeter or a
Wi-Fi password, is `inputsecret()`: one line with no modes and no mode
word. Return answers, Ctrl+W Ctrl+U and Ctrl+H edit, and Escape and Ctrl+C
cancel it, or clear it where it can't be cancelled, at the lock and the
greeter.

**Visual** works wherever there are rows, cards, files, pictures or words
(Joel, 2026-11-04: "imaging visual mode a number of notfications and then
dd to mark them as read"). On a list a row has no letters to choose among,
so v is V, the mark says VIS and the mode word "3 chosen"; on a page v takes
characters. o goes to the other end, gv brings the last back, and : gives
:'<,'>. The same operator pressed again within 300 ms of a visual
operator is taken with it, so V j j d d acts on three. While a surface is
in visual, operator-pending or on the command line, its rows hold still,
and what arrives waits until the mode ends. The foot counts it as "2 new",
its last status fact before the mode word, which never gives way, so it
shows on a full list too; then the rows come in at the end.

**Operator-pending** follows d, y or c: a motion, a count, a text object
or the operator again. On a list a paragraph is a run of rows that ends at
a gap or where the kind or sender changes, and { } move by those runs. ip
is the run, and ap the same rows, since a list has no blank rows to add, as
ap in a file with no blank lines. The cursor row is tinted at once as
visual tints it, and the mode word's room says what it will hit. Operators,
., u and Ctrl+R act only on a fresh press, never on a held key's repeats.

**The operators** do one thing to each kind of row, named by the foot:

| Key | Launcher rows | File picker | Notices | Reader | Gallery |
| --- | --- | --- | --- | --- | --- |
| d, x in visual | the row's ending act: Close It, Disconnect It, Forget It | to the trash | done: read where the sender offers it, then forgotten | `E21: Cannot make changes` | to the trash |
| y | the row's copy: a path, an address, a name | the paths | what it said | the markdown, flashing | the picture |
| c | a new name, where the name is Joel's | rename | not here (:reply) | E21 | rename |
| . | the last change again | the same | the same | nothing | the same |
| u, Ctrl+R | every change with an inverse, while the surface is open | the same | the cards back, still read | nothing | from the trash |

Only what costs a lot and can't be undone asks (Joel, 2026-11-13: "we
should only require confirmation if it is really a dangerous action or an
action of significant consequence"), once, on the command line, as Vim's
`confirm()` does ("Forget Home-5G and its password?"), taking the whole
head while it stands, the path giving way whole and back once it's
answered. Where even the head can't hold it, what stays gives way from its
end at a whole word, behind an ellipsis, never what it does or to what.
Return answers it, as a second Return does an armed row, the foot saying
"↵ confirm", the key in text and the verb strong; any other key, y and n among them, lets it go
and reaches nothing, keys pressed in the first 300 ms are ignored, and !
skips the ask. What asks comes from the act's own data, never a list kept
in the shell: the language's `costly` on forgetting, sharing the screen,
cancelling a meeting, installing, flashing, logging out, rebooting and
powering off, or a `costly` the act's source serves, which wins; an act
that leaves something behind, as an agent's Close, asks unless its source
says it costs nothing. An act with an undo never asks, nor one the
language marks guarded, which keeps its own work: closing a window, whose
program asks before losing anything, as Vim's :close refuses a modified
buffer, and interrupting an agent, whose session :reopen brings back. A
range asks only where an act in it costs, and a prompt's Return, as
:reply's, is its own asking. Anything else acts at once, and the foot says
how to take it back: "3 done · u brings them back". `launcher do` in a
terminal, where agents type, still asks before anything it can't undo,
answered by y, and `--yes` says yes.

**Return** opens, from the find line and from normal alike, but for one
case (Joel, 2026-11-04: "it is quite dangerous how in insert mode i can
type in a name of a wifi network and then hitting enter disconnects from
it"):

| The cursor row | Return |
| --- | --- |
| a place, or a thing with acts, a network among them | goes in, onto a first row that never changes state |
| a program, window, file, page, link or notice | opens it, or goes where it came from |
| an act that changes nothing: Copy, Show, :sort, :rotate | does it |
| an act that changes state and ends nothing: Connect, Turn On, Start, Pause | from the find line, lands on it in normal, its side saying "↵ connect"; from normal, does it |
| an act that ends or takes away: Disconnect It, Forget It, Close It, Turn Off Wi-Fi, Stop, the session's acts | never runs: Return puts its command on the command line, the menu saying what it acts on, and a fresh Return there runs it; its side says "d disconnect" or ": disconnect" |

Return acts only on a fresh press, so a held Return can't run what the
first only reached. Stepping in from the find line keeps the find line,
empty, inside: "net", Return, "home", Return. No modified Return has an
act; Vim's :sp opens below.

**The arrows move, as in a Vim buffer** (Joel, 2026-11-05: "In normal
mode, in a buffer, arrows move the cursor"). In normal and visual, Down
and Up are j and k and Left and Right are h and l, counts and all, so on
a list Left and Right move nothing, as h and l move nothing there.
On a line or in a prompt Left and Right move the caret and Down and Up
choose. An arrow is its letter after a key that begins a sequence too,
as Vim's own Ctrl+W and an arrow go between windows. After the leader
alone an arrow is a key of its own: Space and an arrow goes to the
window that way, into the drawer and back, where Space and its letter
is no key (Joel, 2026-11-05: "leader stuff can overlay default
stuff"). Anywhere else no arrow does anything its letter doesn't. His
keyboard has h, j, k and l on no one row
(Joel, 2026-12-10: "hjkl really don't work for me", on Colemak Mod-DH),
so the launcher's key list names each arrow after its letter, j and k
and then ↓ and ↑, and a line with room for one way names the arrow's,
"Ctrl+W →".

**The leader** is Space, in normal and visual, as his Neovim's
(`keys.nix`, "What every layer shares"):

| Keys | Here |
| --- | --- |
| Space ?, F1, :help | this surface's keys and commands, by mode |
| Space w | close, as :q |
| Space Tab | the place, folder, page or picture used last |
| Space Space | a fresh find across everything |
| Space / | the reader's and the drawer's lines and headings |
| Space . | the launcher on its last place and find |
| Space → ← | into the drawer and back, over Ctrl+W l and h, or → and ← |
| Space Return | a terminal in this folder |
| Space f r, Space f Space | files opened lately, and finding a file |
| Space s h | earlier finds |
| Space u b, u l, u w | light or dark, the numbers, the reader's wrap |
| Space Q | close every surface of ours, as :qa |

His other groups have nothing to act on here, and none is faked.

**The launcher and notices are one family** (Joel, 2026-11-05: "we
need for notifications and the laucnher to feel more similar ... i like the
status line in notifications better"). The launcher is the card whole: a
head, a hairline, the rows, a hairline, the status line; the arrival
line's notice is the same card, on the same columns and inset.

- **The head** is the card's one line for typing, a 48 band like the rows.
  It draws nothing over the gutter in any mode. The place's mark stands in
  the rows' mark cell and its Title over their names, home's too ("⌂ Home",
  "Notices", "Time › Servers"). The mark is its path's first place's,
  however deep it goes, so "Now › Slack" wears Now's mark.
  The mode's mark takes the place's mark's cell while the mode lasts, centred by
  its ink: the accent's `/` on the find,
  `:` on the command line (Joel, 2026-11-06: "we have an extra space in
  front of the launcher heading when in command mode that we don't have in
  find"). So the Title and what's typed start on one x in every mode. What's
  typed follows the Title, and a find's count sits beside it, as Vim's
  search count sits beside the search. The head holds one size on one
  baseline, the Title told from Figure by the serif's weight and strong
  (Joel, 2026-11-06: "it is like a bumpy hill and a bit too chaotic"): the
  launcher's find has no bare ask, since the mark and the caret say to type,
  and a prompt keeps its particular one ("open which file?").
- **The rows** are the launcher's: the gutter, the mark, the name and its
  words, the side at the far end, each a band meeting the next, the cursor's
  ground filling its band. A row that holds more draws its mark muted, never
  in a rule's or the ground's colour, so it reads on the cursor, but for a
  warning's or an alert's, which it keeps, and but for a cell's row, whose
  Return is an act of its own, which keeps the hue served. What a row
  is, holds or does follows its name, in Words ("Shortcuts" then "Tabs,
  Tab Numbers"; "brightness ⟨percent⟩" then "Sets the screen's
  brightness"). A figure
  or a state, a count, a size, a time or a chord, sits at the far end in
  Note, ending on the inset, a count before its chord across a dot. The
  cursor row alone says what nothing else draws, a toggle's state, a
  piece's context ("full in 40 min") or where an answer came from: at the
  far end in Note, before its side across a dot, cut from its end and
  never narrowing the name, and whole in the drawer. Its note follows
  its name, after what it holds across a dot, in Words and muted, never
  at the right (Wi-Fi's "Lantern" then "a password", "connected" at
  its right). It has the room the rest leave and gives way first, by whole
  items from its end, so the right never gives way to it (VKCF3Z,
  2026-11-09).
- **A path** gives way from its middle: a middle step shortens to its last
  folder ("…/more"), then to "…", while the ask and the last step stay
  whole at every width. What's typed after it scrolls inside its own room
  past that point, a muted "…" at its start saying some went off.
- **The command line** takes the head, the find line's place, as Vim's
  `:` and `/` are one line (Joel, 2026-11-06: "it is basically / by
  default"): its `:` where the find's `/` stands, what's typed on the
  rows' names, over the line it completes. Its completions take the rows'
  place as rows, never indented.
- **One set of pieces** draws them, and the arrival line's notice: Card.qml
  is the frame, its edge, radius and fill and the inset on every side, and
  Columns.js finds the gutter, the mark column and the text column from
  what stands in them (Joel, 2026-11-06: "they need to share more code and
  UI/UX design to stop them from constantly drifting"). A mark in the mark
  column is followed by the mark rung (8), a picture, as music's 48 cover, by an
  apart (12). The arrival line's notice has no gutter, as Vim's
  `nonumber`, and is as wide as forty letters of Words beside its mark
  column. `every-card-is-the-one-card` fails on a surface that
  draws its own frame, reads the inset or sets its own x.
- **The status line** is one component both read (StatusLine.qml), below.

**The foot, the mode mark, the mode word and the key list.** The foot is
the status line, and it starts with the mode's mark, three capitals at Label, NOR, FND, CMD, INS
or VIS: muted in normal and in the accent otherwise, first where the eye
starts the line, as his status line starts with its mode, and every mark
the same width, so nothing beside it moves. Pending, a prompt's normal and
the key list are NOR. It then gives its surface's own facts, the glance
where the launcher has it, the mode word's room, then the cursor row's keys
in this mode by letter and lowercase verb, each key in text and its word
muted, joined by a muted dot a mark each side, "dd disconnect · Space ?
keys · ↵ go to", an operator's key written as it is pressed on one row,
doubled, and once in visual, which takes its rows on one press: Return
at the right end, as Joel chose, and Space ? just before it, so the way to
the keys is always on screen. Short of room, once the facts read their
least, the keys drawn furthest from Return give way first, never Return
nor Space ?, but on an entry of For You, where Space ? goes before its
dd and ss do: in visual the command line, then d, then y. A key that comes
and goes with the row is drawn furthest from Return, so nothing else moves
when it does, and which gives way follows need rather than place: on the
find the completion first, then next time, and never Tab in, which is
named wherever Tab goes in and nowhere it doesn't, Ctrl+] never; in
normal Tab in first, then d and y, which Space ? lists, so - up and :
outlast them, - being the one way back out of a step such as a filter
(VKCF3Z, 2026-11-08). The d by which a row leaves For You outlasts the
colon, giving way after it and still before - up: Clear It and an ask's
Save It for Later, each marked `lasts` in its words, since taking a row
out is what its rows stand there for beside opening them. At 1440 by
900 its foot read "- up · : commands ·
Space ? keys · ↵ open" and never named the d (2026-12-07), a day after
Joel called its rows "not removable". The ss that saves a row for later
outlasts the colon as well and gives way just before that d
(2026-12-18). On an entry of For You need sets the whole order, since
a thing is read only by a key whose foot said it would be: Tab in and
yy copy go first, then the colon, then - up, then Space ?, then ss, then
dd, and Return never, and where Return, dd and ss still lack room the
marks give way to them, as the glance says above. At 1.5 a look's foot
read "open · - up · dd clear · Space ? keys" and named no way to save
it, and at 2 it named neither dd nor ss; now it reads "open, seen · dd
clear · ss later" at both, Space ? beside them at 1.5. Return's word on
an entry is its verb and one word of what comes of it, "open, seen",
"open, read", "go to it, read", no more, each letter there being room
a mark would have had; the whole sentence is Space ?'s. On held
notices d stays too, and the position gives way whole before any of them.
Return's place holds the widest verb among the rows it may name: on the
find those the text typed now lists, measured again at each letter or
erasure and growing only while the cursor moves among them, so a passing
row leaves no gap; in normal and visual the place's own rows, ending lines
and all. Arrows, n and nothing pressed move no key; a letter may, since it
changes the rows.
It's the only room held: a hint keeps none for a key it no longer draws.
On the command line the foot names the line's own keys: "Tab choose" until
a line is chosen or typed, then what Return runs. Its hints come from the
table that handles the keys, filtered by mode and row, so none names a key
that does nothing, and a check presses every hint drawn. The mode word's
room is as wide as its widest
word in its own font, a count in as many figures as the place has rows,
set before the hints, which give way around it,
so it's never cut (Joel, 2026-11-04: "the mode text is truncated so I
only see ...rt instead of insert"). Room is held only for what this mode
draws, never for keys another mode would show. While an operator waits no hint applies, so the
mode word takes the hints' room too and names its target whole,
"d · close Notes for Tuesday", cut only at a whole word with an ellipsis
when even that won't hold it. A landing is normal, so its foot keeps
normal's hints, only its Return in the accent. Space ?, F1 and :help open
the key list, grouped by mode under its purpose ("Normal: moving and
acting", "The find: the /
line", "Commands: the : line", "Visual: choosing several", "Insert: writing
words"), each line its keys at Note in text and what they do at Note,
muted: a saying of about 17 letters at most and a chord of 14, so a line
fits whole on the laptop's plate.

**On each surface:**

- **The launcher** opens on the find line, the first row chosen, so the
  fast path is Super+Space, letters and Return, as before. :q, ZZ and
  Space w close it, and Escape at rest does nothing. Its commands are its
  rows' verbs, :e with
  places as paths (`:e Machine/Power`), :b for a window, :sp, :m to a
  workspace, :sort, :set and the session's (:lockscreen, :sus, :logout,
  :reboot,
  :poweroff), each of the session's asking once.
- **The file picker** opens on the find line. Return takes the cursor row
  or a V selection; :arga, or :'<,'>arga, gathers files across folders,
  the mode word saying "2 gathered" and :args listing them, and Return then
  answers with them. A save dialog's first line is the name, a prompt in
  insert with the caret before the extension; Return there saves, a taken
  name asks once, and :w, :w!, :x and ZZ save from anywhere. :sort name
  (A to Z), :sort changed (newest first) and :sort size (largest first),
  with :sort! the other way, are kept across asks; :e, :cd, :set hidden
  and :mkdir go with them, ]b [b to the folders beside, gx to a file's own
  program. :q cancels the dialog, and Escape never does.
- **The notices** are launcher rows, under Now's Desktop while unread
  and in its History once read, and Super+N opens them on the one the
  arrival line shows. Return goes to whoever sent it, as the quickfix
  list's Return goes to where a line came from, bringing its window
  forward where it didn't come by itself; its acts are commands on the :
  line, :reply asking for the words in the launcher's field; d is done
  with it, its read sent at once where the sender offers one, y copies
  what it said, and u brings back what d took until the launcher closes.
- **The reader** has a cursor, as a help buffer does: the cursor line marked
  by a thin accent rule in the left margin, as his `cursorlineopt=number`
  lights only the number, and a block once it stands on a character. h l,
  w b e, 0 $, f F and ; , put it on one, along the cursor's line, from
  its first word, never a list's number or bullet: those are the
  margin's, as Vim's number column is, and the selection's ground leaves
  them bare. That is so he can choose the character a selection starts
  on (Joel, 2026-11-21: "a cursor mode when visually selecting text
  before i start so that I can choose what character i start at"). v
  and V start from the character, or the line's first word, and ending
  a selection leaves the cursor on its cursor's character, or after y
  on its start, as Vim's does. j and k move the cursor by the line as
  shown, a table's row as one, a character keeping across as Vim's
  curswant does, to each line's end after $; the view follows at his
  `scrolloff=4`, and Ctrl+E and Ctrl+Y scroll the view alone. /, n N,
  ]] [[, { }, gO, marks, jumps and :{n} put the cursor where they land,
  its line alone or a search's match, so / and then yip copies the
  paragraph found. Escape at rest puts a character back to the line,
  and otherwise does nothing; q does nothing.
- **The drawer** is the preview window: Ctrl+W l or Ctrl+W → goes in
  and the reader's keys work there, and Ctrl+W h, Ctrl+W ← or :q comes
  back, Ctrl+W w
  either way, as
  Vim goes between windows, with his Neovim's Space and an arrow over
  them (Joel, 2026-11-05: "leader stuff can overlay default stuff");
  inside, the arrows move as j k h l do.
- **The viewers** close on :q and ZZ, swayimg and zathura on Space w too
  (mpv's Space pauses at once and leads nothing), never on Escape or q, and
  their arrows are their letters, each with one meaning. swayimg's and mpv's
  : opens the launcher's command line aimed at the picture or the video
  (`:d`, `:y`, `:rotate`, `:{n}`, `:q`); zathura keeps its own, which is
  Vim's already.

**His Neovim is held to the same bar:** q closes none of its windows, and :q
closes its floats. Its Escape stays as he set it, since his own editor
changes only through his config (Joel, 2026-11-05).

**The Departures.** Each key here that doesn't do what Vim's does, and why:

1. A list's / and ? narrow the rows as they're typed, where Vim's only
   move to a match; n and N then step through what's left and wrap, as
   Vim's do, never searching afresh.
2. f and F go by a row's first letter on a list, a row being one line;
   on a page they go by a letter in the line, as Vim's.
3. % means the rows listed, fewer than all while a find narrows them.
4. The launcher and the picker open on the find line, as Telescope opens on
   its prompt, which keeps the fast path.
5. Escape and Ctrl+C on the find line keep what was found, since on a list
   the find is what the list is.
6. `:` as a find's first letter opens the command line, since a find never
   starts with one.
7. i, a, I and A reopen the find line, since a list has no text of its own.
8. A row whose act ends something puts its command on the command line
   rather than doing it, since a list has rows that are acts where Vim's
   buffers have only text.
9. v is V on a list, since a row has no letters to choose among.
10. q records nothing: recording is a mode no one sees.
11. The same operator pressed again just after a visual operator is taken
    with it: Joel's "visual ... then dd".
12. A pending operator shows at once, though his showcmd is off, since an
    armed d is the riskiest state no one sees. Not in the portal, where a
    key that waits prints nothing, as his editor's doesn't: over a cell an
    operator changes nothing, and in its lists dd asks before it ends a
    cell.
13. Return from the find line opens what opens and goes into what holds
    more, where Vim's lands on the match, to keep the fast path; on an act
    that changes state it lands, as Vim's does.
14. A key with no meaning says so in the foot, where Vim beeps.
15. The picker's sort is kept across asks, a folder's order being a
    preference.
16. mpv's Space pauses at once and leads nothing, as a player's does.
17. :setl takes a range, :%setl mute setting each thing's own, where Vim's
    :setlocal takes none, since a list holds many things where a window
    shows one buffer.
18. Ctrl+] on the find goes into the chosen row's parts, as in normal,
    where Vim's command line would expand an abbreviation; there are none
    to expand.
19. Tab goes into a row that holds parts, in normal and on the find, and
    Ctrl+I alone goes forward through the jump list, where Vim's Tab is its
    Ctrl+I: going in is done often, and Ctrl+] asks both hands and two
    holds on the ErgoDox (Joel, 2026-11-07).

**Where Vim's keys live.** Each act is named once in
`modules/keys/language.toml`, with its keys in Neovim's notation, the
modes it's pressed in (normal, find, command, insert, visual), the kinds of
surface it belongs to (field, list, page, player, prompt, secret), its
command name and fixed short form, and whether it changes state, ends or
takes something away, can be undone and takes a range, beside how long a waiting key waits, the
which-key list's delay and the yank flash's, which Neovim reads from there
too. Each surface reads its keys from it by the acts' names, names its
kinds in `jitsusama.surfaces`, and is proved by a VM test pressing every
key it adds. `keys-speak-the-language` fails on a surface that leaves out
an act its kinds hold, gives a key of the language to another act or binds
an act by a key not its own, and on a change to Neovim's keys the language
doesn't agree with. As the language takes in the commands it fails too on a
short form that isn't unique or a name Neovim defines otherwise, on an act
that changes state reachable by Return from the find line, on one that
ends reachable by Return at all, on h, l or Backspace going in or out, and
on a hint
whose key isn't in its mode's table. Until a surface
reads from it, its keys sit in one table of key and act, never scattered
through its code.

## Customising

Every choice comes with deep room to change it, and changing it never slows
anything.

- **Options, not edits.** What a surface shows, the order, each piece's tier,
  its collapse rank, its threshold, its mark and its colour are
  `jitsusama.*` options with documented defaults. The prompt's pieces, the
  launcher's foot, the margin's pieces, the editors' status lines, the boot
  splash's lines and every chord are lists that can be reordered, extended or
  cut. A new piece is a small function in the same shape as the built-in ones.
- **One shape for every surface's pieces.** `modules/theme/pieces.nix` gives
  it: pieces by name, so a machine changes one in a line or adds its own
  beside the rest, each with its `order`, its `tier` (`always`, `when` it's
  true, on `request`, or null to leave it out), its `collapse` rank (lowest
  gives way first, null never), the theme mark it wears while it's true as
  its `mark`, its `source` (a built-in piece by name, or a file of the same
  shape) and settings of its own, such as a format or a threshold. The
  built-in settings are defaults, so a machine's own win without a fight. The
  launcher's foot and the margin's are the first,
  `jitsusama.quickshell.margin.pieces`.
- **The launcher's kinds of thing are named the same way.**
  `jitsusama.quickshell.launcher.providers` lists what it finds (windows,
  applications, actions, the session), each a file of its own with an
  `order`, a `weight` against the rest and a `source`, so a kind is turned
  off, reweighted or added in a line; `jitsusama.quickshell.launcher.learning`
  says whether and how fast it learns. `synonyms` gives a row more words
  that find it, by the key it's learned by; `home` says how many likely
  picks home shows, which lead them, and its shelf of collections; `kinds`
  says the word each kind of thing's row ends with.
- **Rendered at build.** Nix fills the options into each program's own files,
  which stay in that program's format beside the module. Nothing parses a
  setting or looks one up while running, so a customised surface is exactly as
  fast as the default.
- **Live while experimenting.** A surface can be tried from a working copy
  before a choice is committed, so tuning a detail takes seconds rather than a
  switch.
- **Documented.** Each option says what it changes, its default and why that
  default was chosen.

## Themes

A theme is one file, `modules/theme/<name>.toml`, beside the module that reads
it, in a format of our own. `jitsusama.theme.name` picks one. Nothing else
lives with it: everything a theme uses that isn't text is named, not copied.
Its typefaces and icons are packages, its wallpaper is a path in the
`wallpapers` input (Joel's own collection, where an image or a shader from
anywhere goes), and its console font is drawn from its monospace face at
build.

The format is built for how this design works rather than borrowed from
another project's. It's TOML, because Nix reads it without help and a person
reads it without a manual, and it's layered so a theme can be written quickly
and refined deeply:

```toml
name = "Osaka Jade"
appearance = "dark"   # or "light", which the desktop tells every program
icons = "Yaru-sage"  # one of Yaru's icon themes

# Eight pigments from the background to the brightest text.
shades = ["forest", "fern", "moss", "lichen", "seafoam", "parchment", "linen", "cream"]

# The pigments: every colour the theme uses, named once.
[palette]
jade = "#509475"
forest = "#111c18"

# What each colour means (see Colour). Each names a pigment.
[colours]
background = "forest"
accent = "jade"

# The terminal's sixteen colours and its own, by pigment.
[terminal]
background = "forest"
black = "forest"
bright_black = "sage"

# Code's colours (keyword, string, comment and the rest), by pigment and style.
[syntax]
string = "mint"
comment = { pigment = "sage", italic = true }

# The type scale's ratio and steps, the space scale's unit and steps, motion's
# spring, curve and durations, and any mark to change, as the theme module's
# options of the same names spell them.
[type]
ratio = "1.25"
[space]
unit = 4
[motion]
stiffness = 1600
[marks]
cursor = { glyph = "\u25b8", console = ">" }

# How cloudy a floating surface is, its scrim and selection, and its shadows.
[floating]
opacity = "0.9"

# How opaque a terminal's page is, over the picture behind the desktop.
[window]
opacity = "0.88"

# The pictures behind the desktop and the lock screen, by their path in the
# wallpapers input, the lightest and the darkest the desktop's gets, which
# a terminal's words are held over, and the shadows that lift text set on
# them.
[wallpaper]
desktop = "landscapes/moonlit-woods-green.png"
lightest = "#dcc58a"
darkest = "#090f0d"
lock = "landscapes/mountain-woods-green.png"

# Still to come: the console's font.
[console]
```

The shades, `palette`, `colours` and `terminal` are required. Every other table
falls back to the defaults the theme module carries, so a theme changes only
what it means to.

Code has nine colours, each falling back to one of the theme's: `comment`
(muted, in italics), `keyword` (strong), `punctuation` (muted), `operator`
(text), `string` (success), `constant` (machine), `function` (program),
`type` (voice) and `special` (person) for escapes, macros and attributes.
Structure goes by brightness and meaning by a few hues, so most of a file
reads as text, and the accent stays where the keys go. Neovim's colour scheme
is drawn from them, and the legibility check holds each to 4.5:1 on the
background and the sunken shade. A pigment may carry alpha (`#rrggbbaa`). A
colour always names a pigment, never a value, so changing one pigment
recolours everything that means it. A pigment's name says what it looks like (jade, parchment, night),
never what it's for, which is the colour's job.

**Bringing a theme in from elsewhere** is a translation into this format, done
once by an agent and committed, so evaluation only ever reads one format.
There's no importer to maintain: the `translate-a-theme` skill, in
`.agents/skills/`, guides an agent through it for whatever the source is
(Omarchy's `colors.toml`, a base16 or base24 scheme, a kitty or Ghostty theme,
an iTerm2 `.itermcolors`, a VS Code colour theme, a Neovim colour scheme, or a
screenshot). It says how to name the pigments, how to choose each colour and
where the usual formats keep each one, to mark every colour that was a
judgement call with a comment, to run the legibility check, and to screenshot
the result beside the source before calling it done.

- **End to end.** A switch changes everything on [the surfaces
  list][surfaces]: the boot splash and the disk unlock prompt, the console's
  colours and font, the greeter, the compositor, the desktop, the apps, the
  terminal, the editors and pi.
- **Nothing names its own.** No surface names a colour's value or a font; it
  names a colour or a face. A check holds that across every module, listing each
  remaining exception with the reason until it's gone.
- **Legibility is a check.** Each theme's text pairs are measured for WCAG
  contrast as the machine is evaluated: 4.5:1 for every pair a surface draws
  text in. The text colours are measured by APCA as well, which weighs how light
  the background is: on the background, sunken and deepest, text and strong
  need Lc 75, as body text does, and muted Lc 60. Each mark's hue needs Lc 45,
  as a fine mark does, on those grounds and on the selection as a floating
  surface draws it. A theme that fails doesn't build.
- **Proven whole.** Swapping themes rebuilds the initrd, so the proof goes the
  whole way: switch, reboot, the TPM still opens the disk, and the new theme is
  on the first frame after the firmware's.

## The Studio

For each layer, before it's built, two or three distinct directions for its
most-seen surfaces are built for real, in the theme's type and colour, and
judged side by side at full size on the panel they're for, against [The
Taste][taste]. The best is refined in rounds and built, and what was learned
goes under [Decisions][decisions] and into [the aesthetic skill][taste]. A
round is shown to
Joel only where the document can't decide it.

Each round compares a dense version beside a sparse one, the defaults beside a
customised configuration, and the panel beside a small monitor.

## Surfaces

Every interactive surface, from power on to the last app. Each row is filled
as its layer is built: its tiers, the facts it owns, how it collapses, its
palette and its keys, the keys first, since a surface that can't be driven
by them isn't done.

| Surface                                   | Module                   | Faces          | Tier 1 | Tier 2 | Behind it | Palette | Collapse |
| ----------------------------------------- | ------------------------ | -------------- | ------ | ------ | --------- | ------- | -------- |
| The boot menu                             | lanzaboote, systemd-boot | the firmware's |        |        |           |         |          |
| The boot splash and unlock prompts        | Plymouth                 | both           | the machine's name, what's happening (the disk is locked, starting, restarting, shutting down), the prompt and what it wants: PIN, passphrase or recovery key | a refused one, framed in the alert colour, saying try again; a message the boot sends | Escape, Plymouth's log of the boot | nothing | nothing gives way; drawn at one or two to one by the screen's height, so the type stays sharp |
| The console and emergency shell           | the console font         | console        |        |        |           |         |          |
| The consoles signed in on                 | kmscon                   | monospace      |        |        |           |         |          |
| The guide                                 | guide                    | monospace, the console's stand-ins on a console | the journey's name and how far along it is, muted at the right; the step's title; the one thing it asks now, in words, with its field: the padlock beside dots for a secret, the cursor for a word typed back, which stands strong above it, or a list of choices, the cursor in the accent beside the one the keys are on, in strong; the keys that work now, muted, at the foot | what the step before showed, muted, under the name; a refusal under the field, by the failure mark in alert; a step that can't run, by the caution mark, with what to do under it; what to do while a step works, such as touching a key | the raw log, by Tab once a step fails | nothing | what the step before showed, then how far along; words wrap between themselves, and a mark's text wraps under its ink |
| The greeter                               | Quickshell, greetd       | both           | the time, the date, who's signing in, the session it starts | a refused password, what PAM says | Tab to the next account | the lock screen's | the boot's timings; the time stays |
| The compositor                            | niri                     | none           |        |        |           |         |          |
| The wallpaper                             | Quickshell, niri         | none           |        |        |           |         |          |
| Dictation                                 | dictation, Quickshell    | monospace      | nothing | while it listens, at the bottom centre in a meter's frame: a person speaking in the voice colour, listening, a wave of what the microphone hears, and the time, counting down the last five of Whisper's thirty seconds with the mark in the warning colour; typing, once it lasts long enough to see; then for a moment heard nothing, still writing, or, with the muted microphone, the microphone is muted | nothing | Super+D starts and stops it | nothing; it's never in the margin, and never a notice while the shell watches |
| The launcher's glance and the margin      | Quickshell               | both           | the status line after its mark: the time, the date, the battery with its time and watts, the network, the volume, the day's AI spend, pi, each after its mark | the battery running low, offline, a network wanting a sign-in, muted | step 2's doors | step 2 | volume, network, battery, date; the time stays |
| The launcher and palette                  | Quickshell               | monospace      | what's typed; the selected row: its mark, its name, its kind or its chord; Return's verb at the foot's right | the foot's note: "sl is enough", the chord that opens a thing next time, where an answer came from | a thing's verbs, a collection's members and an answer's parts, a step in by Return | the accent frame, a command line over a list split by a hairline, centred on the screen | past eight rows the list scrolls, keeping the height it opened at; a note takes the glance's place in the foot |
| Notifications                             | Quickshell               | both           |        |        |           |         |          |
| Menus and overlays                        | Quickshell               | both           |        |        |           |         |          |
| The lock screen, polkit and PIN prompts   | Quickshell               | both           |        |        |           |         |          |
| GTK and Qt apps, file and print dialogs   | gtk, qt                  | proportional   |        |        |           |         |          |
| The browser                               | chrome                   | proportional   |        |        |           |         |          |
| Images and drawings                       | swayimg, gimp, inkscape, Quickshell | proportional | nothing | nothing | nothing | the launcher's rows, in Capture after what it captures: edit the newest screenshot in GIMP; look through the screenshots in swayimg's gallery; Programs › swayimg leading with that gallery while there are screenshots, else its Recent's newest folder's, then a gallery of each folder its Recent's pictures are in, newest first, each saying how many pictures and where and opening on Recent's newest there, each found from the top by its name, and its drawer saying when the newest screenshot was taken and how many there are; in swayimg, e edits, y copies, Delete trashes, ZZ closes; in Programs › Inkscape, New Drawing, New Drawing From the Copied Picture while an SVG or a picture is copied, and Recent, its drawings lately, each saying when and its drawer its size | swayimg's name and place go two seconds after each picture opens |
| Documents                                 | zathura                  | proportional   | nothing | nothing | nothing | zathura's own keys | its bar and command line show only while they're asked for |
| Music                                     | spotify, Quickshell      | both           | nothing | a note in the launcher's foot while any player plays; for a moment, the track as a notice | What's on: the track, artist, album and player; pause, next, previous, the player's window, and pausing a second player | Play or pause the music, Play the next track, Play the previous track, on the media keys | the mark carries no words; a title wraps to two lines, then gives way |
| Pairing                                   | tuple, Quickshell, niri  | both           | nothing | a microphone in the corner while in a call, and wanting Joel while one rings; for a moment, who joined or left, and that he's the only one left; a ring, and a missed call kept; a camera stop Tuple refused, kept, or a picker that didn't open | What's on: how long, and who with or who's sharing; leave, share the screen, mute him in Tuple, show or stop his camera, copy the room's link; while ringing, show the call | the launcher's rows: show a ringing call, first at home; open the room and copy its link; join a copied call's link, first at home once copied; leave, share, mute, show or stop his camera; Tuple's Recent in Programs › Tuple, the last nine calls ended or missed, newest first, each by who, how long or missed, and when, a missed one's mark in the alert, its drawer saying each thing once (who rang whom where tuple-call saw it, with for two or more, then their addresses), Return going in and Call Them Again first inside; a tuple: link from the browser joins its room | the mark carries no words; What's on says how long and who with |
| AI spend                                  | spend-watch, Quickshell  | both           | the launcher's foot: today's spend against usual ("$214 today · usual") | a letter beside the cat while a finding wants a look: a cap near, over or refused, an override ending, a cap lowered or lapsed, a credential nobody knew spending, a source signed out, or the watch stopped or on hold; a notice once for each, at most three a week beside a cap's, and one line each morning | What's on: how it stands, the day's likely end, the week, and how the figures were got; go to the session, ask for more, sign in, it's expected, read the week's report, show where it went | the launcher's rows: "spend", "cap" and a report by its words ("spend last week by quest"), Return copying it as markdown and Ctrl+] going into its rows; Super+U opens the collection: what wants a look first, then today, each cap longer than a day and earlier, a day's cap behind today and the next seven days behind the week's cap, each a figure of a few words with the rest in the footer and its parts a step in (a period's cuts and their rows, a cap's changes and its sign-in), then what was found | the row gives way before the network; the mark carries no words; while sharing, every amount gives way and the words stay; a source that can't be read says nothing for its first fifteen minutes, as a machine waking finds its network, and no more than a note unless only a sign-in fixes it; a history a newer watch keeps, as when an older system boots again, is left as it is, the watch on hold and saying so until that one runs; a cap's allowance that changes for one reading and comes back says nothing, a change being told once it has stood ten minutes unless the cap warns or refuses at it, and a fall stops asking once the cap is back |
| The home network                          | eero, Quickshell         | both           | nothing | a notice once for each change while the daemon watches: the internet out and back, a node offline and back online, critical while out; a device new to the home network; a firmware update waiting and the nodes updated; an event eero lists that nothing else says; the access point in the launcher's foot and a line in Now while something ails (the internet down since when, a node offline) | Network › Home Network, its row's drawer saying how the home network stands ("via eero · network", a lead such as "Connected to the internet, last tested at 370 Mb/s down, with 3 nodes online and 15 devices on now.", then the internet's state, provider, speeds, test day, outages and nodes); inside, the internet as its head (how it stands, its internet provider, the last speed test and when, its side "connected · tested 370 Mb/s down", conferencing and gaming, outages, the nodes by state, the devices eero counts), its drawer served ready by the eero daemon ("via eero · internet"; the last speed test, its round trip, the nodes, outages, the public address and the newest thing that happened), its step in listing the rest (firmware and the day's traffic, this machine's looks at it sparked over the hour, each outage of 30 days, every speed test, its addressing, its settings and what happened to it), each node after the one its backhaul hangs from, its drawer served ready by the eero daemon (when it was last heard from, its backhaul, radios and ports, how busy each radio was over the hour, the devices on it and off it now, who joined and left it), heading a group of its own a beat from the one above, with its devices a step in under it, strongest first, each called by its name, nickname or hostname, this machine by its own hostname where eero knows none, else by its maker ("Intel device"), never by the maker eero shows as a name, each drawer served ready by the eero daemon (how well it's heard and its rates, sparked over the hour, what it is, what had to be sent again, its addresses, where it moved over the day and what happened to it), then the profiles, each drawer served ready by the eero daemon (what it blocks and allows, its schedules, its day's traffic sparked by the hour, each device in it and the node it's on); each a thing whose plate holds a glance, at most six of the figures eero's contract places there, and whose step in lists every one as rows Return copies, sparked where a history is kept | Run a Speed Test (:speedtest, Return twice) and Optimize for Conferencing and Gaming (:set sqm), rows inside the internet the eero daemon serves and does itself, saying eero's refusal in the foot where it refuses; the speed test's row says "testing" from Return until eero has its figures, at most 5 minutes; every node, device and profile found by its name, a device by its hardware address, hostname or address too | a row's note gives way at a whole word from its end; a plate lays its facts beside their names while all fit, else each under its name; a figure eero didn't give is left out, never guessed |
| The work network                          | warp, Quickshell         | both           | nothing | the tunnel in the launcher's foot and a line in Now while it ails (down since when, degraded, connecting for over 30 s, WARP's service not answering, slow once 50 ms or more waits through it for a minute, until under 30 ms for half of one: "slow · 120 ms waiting"), gone within seconds of healing; a disconnect Joel chose says nothing | Network › Work Network, after the Home Network, its row saying "slow · 120 ms waiting" while slow, its drawer saying how work stands ("via WARP · tunnel", a lead such as "Connected to work for 3 h; a round trip takes 38 ms." or "Connected to work, slow for 4 min, with 120 ms waiting.", its figures, and warp-cli's own tunnel mode, organisation and reason in its nerdy bits, 2026-11-12); inside, how WARP's link stands, its health and round trips, Through: WARP last | Disconnect WARP and Connect WARP (:disconnect, :connect); found by work, warp, vpn and tunnel | a switch the organisation holds is left as it is, saying who holds it |
| VMs                                       | libvirt, Quickshell      | both           | nothing | nothing | Programs › VMs, listed only while a VM exists on the session's connection or the system's: each machine by name, "system" after one on the system's, its state at the right in the launcher's words, never libvirt's (running, waiting, paused, powering off, off, crashed, asleep, unknown), the program's row counting them by state; its mark a cube's outline, never a screen's monitor; its plate, its eyebrow where then what, "on this machine · VM" or "on the system · VM", every figure dominfo gives (processor time and memory in use while it runs, processors, most memory, whether it starts with the machine, is kept when off, a saved state only where it has one, its security model and label only where it has one, never its DOI, messages, then ID and UUID), each size in decimal units from its bytes ("4.29 GB"), each a row a step in that Return copies, and in its words each figure dominfo left out, named with why ("Known only while it runs: Processor Time, Memory in Use and ID.") | by its state, Open the Console (:open, in virt-manager), Start It (:boot), Resume It (:resume, u pausing it again), Power It Off (:off, Return twice) and Force It Off (:forceoff, d, asking once); one on the system's says it asks for his password and is done only by his own Return | a figure dominfo leaves out is named as left out, never guessed; a state reads … until the launcher's opening has read it |
| Chat, passwords, calls                    | their own settings       | proportional   |        |        |           |         |          |
| The terminal                              | kitty                    | monospace      |        |        |           |         |          |
| The prompt                                | prompt, kitty            | monospace      | where Joel is, told from the nearest root (the root in text, the folders between muted, the folder he's in strong); the mark where his keys go, in the accent, red after a failure, # in gold as root | another machine, @ and its name; a rebase, merge or pick under way, a rebase drawn as its steps, red while a conflict waits; a development shell and jobs as marks; a long command's time; the branch, muted, then git's notation: * not staged, + staged, ? untracked, together, then ↑N ahead and ↓N behind, together, and nothing when clean and in step; over ssh in kitty, the window a little towards the machine hue | git status, and a wider window | nothing | laid out per prompt, never per keystroke: a long run's time, the shell's marks, the branch's middle, the path's middle, the branch to its mark, the right side, then what's under way to its mark; what gives way goes without a trace; the left keeps to a third of the window; zsh clears the right side once typing reaches it |
| Terminal programs                         | terminal-kit, each command's module | monospace | the answer on stdout, in the form `--format` asks for, as [Commands][commands] sets it | on stderr: a wait's line and meter, what changed, an error's three parts | `--help`, examples first; `--format json` for every fact | the shared flags, and zsh's completion for a command with subcommands | into a terminal a row's words give way, then its side, then its name at a whole word; into a pipe nothing gives way |
| Neovim                                    | neovim                   | monospace      | the status line's one line at the bottom, on Neovim's own background: the file told from its root as the prompt tells a folder (the root in text, the folders between muted, the file strong), or a buffer's kind by name (help, terminal, quickfix, a plugin's window) | Vim's [+] while the buffer has edits not yet written, a padlock on a file that can't be changed; what git is in the middle of, drawn as the prompt draws it; the mode, in the accent, whenever it isn't Normal; what's selected, in lines or characters, or which match of a search; errors and warnings, each its mark and count; a language server at work; the agents' mark while an agent is paired; the branch, muted, with the prompt's git notation; a tab line only with two tabs or more | the problems list, the outline, git's status | nothing | the language server's words, the branch's middle, the path's middle, the branch to its mark, what's under way to its mark, the path to the file's name, the right side but for the problems, then the name's own middle; what gives way goes without a trace |
| pi                                        | its theme, its harness   | monospace      | the status line's one line at the bottom: where pi works, told from its root as the prompt tells a folder (the root in text, the folders between muted, the folder strong); the model, muted; context's mark and reading, and what the next turn costs | what git is in the middle of, drawn as the prompt draws it; how hard the model thinks, its mark in the level's colour and the word muted; each extension's mark while its state holds; the panel's height when it isn't the usual one; the session's total; the branch, muted, with the prompt's git notation | each mark's own command (`/guards`, `/jobs`), `/settings` | nothing | the total, the branch's middle, the path's middle, context to a share, the model to its short name, how hard it thinks, the branch to its mark, what's under way to its mark, the path to the folder's name, the model, then the name's own middle; the next turn's cost never; what gives way goes without a trace |
| The portal                                | portal                   | monospace      | the cell's own terminal, the full width and every row but the last two, drawn as the cell draws it; under it the portal's line and, under that, the row a command, a place asked for or a search is typed on, as his editor keeps its command line under its status line (Joel, 2026-12-11: "I also want the Ex line to be below the status line like normal neovim"), both rows the window's whatever the keys do, so the cell is never resized as one opens; the line is never a rule and never a bar: on the terminal's own ground whoever has the keys, with no shade of its own, its words from the window's first square to its last, which are where the cell's own line starts and ends, since a square in from there it read as out of line with the cell's status line (Joel, 2026-12-10: "it is indent from the pi status bar inwards and has no cleean visual distinction"), and a dark ground under it, tried first, covered what his terminal shows behind its text and set the line apart no better (Joel, 2026-12-10, of that bar: "it adds a black background that would ruin any terminal wallpaper and does nothing else"); what sets it apart is its ink alone, as his editor's status line is set apart: the mode in the accent where it names one, its hints muted; it opens with the mode, three capitals whoever has the keys, NOR, INS, VIS, V-L or CMD, as his editor's line opens with its mode (Joel, 2026-12-12: "the mode is no longer caps and 3 letter"; it had named Insert a whole word in small letters, "insert", after Joel, 2026-12-11: "i want things to look even more how my neovim setup is done", and no mode at all in Normal), and it names no cell (it opened with the cell's name, strong, by the design's ruling of 2026-12-11, since a line that named no mode in Normal said nothing of which session the window was on; Joel, 2026-12-12: "I have a title in a place I would never see in vi"), which cell is shown being said large over its screen as he comes to it, by the finder's list, by Ctrl+G on the row under the line, as his editor says its file there, and under a record by that record's own row; where the cell's own program says the line it would draw under itself and draws none (a `footer` in its presence whose `drawn` is false, each side at most a dozen parts of words, a rank and, where the part wants him, its tone, a warning or an alert; one that fails that shape is dropped whole), the portal's line says it too, so one line stands under the cell as one does in his editor (Joel, 2026-12-12: "i have a lot of details as part of pi and not part of the vi interface still"): that line's left after the mode and its right before all the portal says there, every part two squares from the next and muted, but one that says a tone whole in the theme's warning or alert ink, as that program's own line colours what wants him, each going whole as the window narrows, the greatest rank first, after "newer portal" and before anything else of the portal's own, and none of it under a record; a cell's join tells its session's host that this viewer draws that line itself (`MYCELIUM_VIEWER_FEATURES=status`, set for the join's own words alone and never for a record's, which views no session), so that program can stand its own down while every viewer of the session says so; no program says such a line or stands its own down yet, so pi's own still stands over the portal's until pi's does; while the keys are the cell's the mode is INS, the same line as any other mode's (Joel, 2026-12-11: "we need to have insert mode have the same mode line like other modes instead of saying Esc normal"), with nothing said of the chord that gives Normal where that is Escape as it leaves Insert in his editor, which it is where the terminal names itself in TERM as one that tells Shift+Escape from Escape (kitty, ghostty, foot or alacritty), and Vim's own two said after the mode, muted, anywhere else ("INS Ctrl+\\ Ctrl+N normal"); at the right what the bar says there once he takes the keys, how many cells need him and how many are stuck, and nothing after them, so that the part that says who needs him reads alike whoever has the keys (it named the chord that opens the next there, "Alt+n next", and Joel, 2026-12-11: "i don't like how the needs you part of the bar changes wheter i am in insert, normal or ex mode"); it counted the cell shown among those that need him there and said where it stood ("2 of 7 need you") with nothing of the stuck, another line than Normal's by who had the keys, and the order it stood in is the finder's list's to say (the design's ruling, 2026-12-11); nothing of the cell, whose own status line says how it stands; and since a line that named no cell let him type lines into the wrong one (Joel, 2026-12-08: "i have been typing into the wrong window"), a window that opens on a cell, comes to show another or has the desktop's focus come back to it says that cell's name over the middle of its screen for a second and a half, on the accent with its letters set apart where the window is wide enough, the cell's address small beneath, put out by no key, the keys he types then being the ones it is there for, and not drawn under the finder or the leader's verbs once they're named; and since what a cell asked of him may be an hour of its own output up its screen by the time he comes (Joel, 2026-12-11, typed into a session that had waited on him 55 minutes: "You needed me for somtehing?"), a window that opens on a cell that needs him, or comes to show one, says what it asks on the row under the line once the cell has drawn, in the cell's own words alone, said as a note is and cut at a whole word where the row is narrower, until his next key, and after the ask names the key that types to the cell ("i types to the cell"), the keys being the window's as every cell opens, the ask cut as the row is drawn, at the last whole word with room beside the key's name in the window of that frame, and marked as going on, after a first word too long for the row as after any, the word that had no room said shortened as a path is where whole words leave under sixteen squares of the ask and sixteen or more stand empty ("See" before a link said nothing beside a row mostly empty), the squares counted as the frame writes them, letter by letter, as every note's are, since letters a terminal may draw as one, people joined into a family, are written here one by one and a row that fit by the terminal's count was written past its room and lost the key's last letters, so that the key is named whatever the ask's length and whatever width the window comes to, the note keeping the ask's first 200 squares, of its first 480 letters, on one line and marked where any is left out, so that the journal and `:messages`, which hold the note and each keep more than that, name the key however long the ask (a note of the ask whole lost the key from `:messages` where the ask ran past 218 squares), and the ask said alone only in a window with room for under sixteen squares of it there, cut as a wider window cuts it, since twice in a quarter of an hour he came to a cell that asked him something and typed his answer to the window, its first letters lost to chords that are not here, both asks being longer than his row had room for beside the key, 56 squares and over 120 in a window of 74 (his portal's journal, 2026-12-14), while a key refused there still says what his editor says and nothing after it; nothing where the node holds no words for the ask, nothing under the finder, and nothing as the desktop's focus comes back | once he takes the keys, the same bar: at the right how many cells need Joel and how many are stuck, each its mark and a number and no words, as his editor's line counts what is wrong in a buffer (it said "6 more need you" and "2 stuck"; Joel, 2026-12-12: "the x more need you feels quite different from what my neovim config looks like"), two squares of nothing between one and the next and no mark there, as his editor's line parts what it says (a dot stood between them), every cell that stands so counted, the cell shown among them, so the number is the launcher's, and a standing unsaid while the cell shown is the only one in it; before them, at the line's start, the mode, NOR while the keys go to Normal and CMD while a command, a place or a search is typed, which is typed on the row under the line, after its colon, its prompt or its / or ?, the counts staying at the line's right as in any mode, since the commands that could finish what's typed stood in their place and are the menu's to list (Joel, 2026-12-11: "i don't like how we have the shortlist of commands whenever in Ex mode"); at the right, muted and before the counts as his editor's line has them, how much is selected while he selects ("3 lines"), or which match the block is on of all a search found ("2 of 17", and "1000+" for a total past 999), while they're lit and the block hasn't left it; last at the right and muted, after the counts, "newer portal: :restart" once the file that portal names in the first folder of his path that holds one, a folder named from wherever he stands passed over, is another than it was as the window opened, which is read again at most once a minute as the window hears anything, since a window runs the program it was opened with for as long as it stands and three updates of mends sat installed on 11 December 2026 while he worked in a window opened before the first, the first thing the line gives up where it is too narrow and unsaid while words stand in the counts' place, the journal saying once which file it found; at the left, after the mode, how many lines back the view is scrolled; a key of his that waits for the next, a count, a pair's first key, a register being named or an operator before what it works on, printed nowhere, as his editor, whose showcmd is off, draws a command half typed nowhere (each was said on the row under the line until its key; Joel, 2026-12-12: "in normal mode wheen it prints out command sequences ... look way different ... from what my neovim config looks like"); a key that means nothing here, or a verb's answer, said on the row under the line until the next key, from its first square, in his editor's inks, the alert's for the whole row where it opens with E and a number as an error of his editor's does ("E486: Pattern not found"), the warning's where it opens "search hit " and the text's own else, as his editor says a message under its status line and never on it, so that what the line says of who needs him gives way to no note (a note took the counts' place, and Joel, 2026-12-11: "i don't like how the needs you part of the bar changes wheter i am in insert, normal or ex mode"), all of it where the row has room and else its first part cut at a whole word, and none while a command or a search is typed on that row, where his editor says none either, nor while a place is, when only what the place is asked for is still said, at the line's right, as it says what work the place is for, and one that says how many need him only until that changes, which is then the news; the node not answering, by the caution mark; the finder, floating over the cell on the sunken shade with a step of it round its words, the cell showing on every side of it and a row of the cell between it and the line, never a line round it and nothing dimmed behind: its title strong, how many cells answer of how many, muted, the prompt's mark in the accent, a hairline under what's typed, each cell its standing's mark and its name with its address muted at the row's end, the chosen row on the selection's colour with its name strong, and beside the list, or under it in a narrow window, the chosen cell's name, how it stands, its address, what its session is for, on a row named `for`, where the node says a mission's purpose of it, and the three lines it keeps above its prompt, which follow its session as the node says it while the choice rests there, by one watch that ends when the choice moves or the finder goes, and say they aren't read until the node has said them; under the finder the line says the counts as Normal does and names no mode, since the prompt's mark says where the keys go, until Escape stops the typing there: then it still names none, as in Normal, and the caret is a block at the chosen row | It opens on the cell named, and with none named, as its row among the launcher's programs opens it, on the first cell that needs Joel in the finder's order, the keys the window's, in Normal, as a terminal's buffer opens in his editor and as every cell the window shows opens, by whatever key (Joel, 2026-12-10: "i want buffers to start in normal mode"), i, a or Return giving them to the cell; what he typed as the window started on a cell he didn't name, or before that cell's screen held anything to read, and on from it until half a second passes with no key, does nothing, so an i among it gives no cell what follows; what a join writes that shows nothing, a mode set or a question put to the terminal, draws nothing, and while the screen is empty the row under the line says so, that typing is dropped until the cell, by its name cut to fit, shows, and in a window of eighty squares or more that the same chord takes the keys, after which they are his to give the cell by i though it has drawn nothing; where none needs him it opens on the cell he was in last, the one a portal of this realm last opened on with no finder over it, showed by Return in a list, showed as the new work a :Sprout of his started or gave the keys to, which the portal keeps in a file of the realm's under its state folder as each cell is so shown or given them and as he comes back to a window whose cell has them, since the node doesn't say it, forgets once that cell's join ends by itself, so a join that fails is opened on no more, and keeps for no realm where its node was named by a socket outright: the keys are his once he could have read it, as they are over one that needs him, and no finder floats over it, since he left from there; where that cell is gone or can't be joined, or none was kept, it opens on the first cell listed, joined under the finder with the finder's choice on it, since nothing says which he came for; a cell whose record says it can't be joined, or whose session the node won't say, is passed over either way, and a node that stops answering ends the search there; a line that names no cell is refused, asked wrongly, where a command of a pi session ran it, which one of three names such a command's environment carries tells, since the cell it would choose is where Joel was last and a session's trial would land there with the keys: it says to name a cell, and is a fence for care, since a command that drops those names is his own to the portal. While its terminal has the desktop's focus the portal says which cell its window shows to the desktop's shell, so the shell's bell stays quiet for a cell he is looking at through a portal, on his own machine and a cloud one alike (Joel, 2026-12-10: "cloud machines and non cloud machines need to be treated the same"): one line, the cell's address and the portal's own process, in a file under the login's runtime folder, named for the terminal's process and, where he named a cell as the portal began, for that cell too, written whole before the first frame and again as another cell comes to be shown, and taken away as the focus leaves, as the window ends and as the join ends by itself, a file another portal wrote since left as it is; the node is asked and told nothing, and a terminal, which says nothing of the focus as the portal begins, is taken to have it then, while a focus it gains after being without it is his look only once it has stood two seconds, or at once at a key, a press of the pointer or a paste of his and never by the pointer crossing the window, since the focus passes over a window on its way to another and one such pass of 2026-12-14 was said as his look for 1.3 s (2026-12-14). A cell that asks its terminal to say the focus, as a session's harness does to know he is looking at it, is told where the focus is as it first asks and each change once after, as a terminal that shows several programs tells each, and one he leaves for another is told nothing more. :Looks, or :Lo, lists what cells point him at, newest first, read from the node as the cells are and never from a file of this machine, so the list is the same on the laptop and through ssh (Joel, 2026-12-11: "we really need to make the look list work cleanly across any node that triggers them"), each row a look's title and how long it has waited, the list laid beside its side only where half the float holds a sentence, at 200 squares, and under that given the whole float with the side under it: Return on one hands a page on the web, or a file of words or a picture on this machine, to the desktop's opener on a thread of its own, the list staying for the next; a file on another machine is first copied out of its quest's folder here by the launcher's own copier, ended after the launcher's twenty seconds, into a folder of the account's alone under the runtime folder, under the sum its look gave and held to that sum and to its ending, and the copy is what opens; a short file's look names no copy and carries every word of it instead, and where those words are the whole file they are written into that folder under their own sum and the file's ending and that file is what opens, a named copy still going first (two looks at his home on 2026-12-12 said their words beside the list and opened nothing); a session's own look of a short file names both, the copy on its record and every word on its want, and where no copy is made, the file written again since or not yet shared to his machine, its words open in the copy's place, as his launcher opens them, and the row says "opened from the words its look carried, not from its file" with why no copy was made under it, said under how telling its session he saw it went where it is being told (his press on a plan of 6,610 bytes opened nothing on 2026-12-12); a copy that can't be made, of a look with no such words, opens nothing and says why; where there's no desktop, as through ssh, or nothing here opens it, the line says what it points at; a look at something on its session's machine that nothing here is handed, its screen, a diff, a file whose look names no copy and carries less than the whole of it, and off a desk a file with a copy too, shows the cell of the session that points at it, as the launcher's Open leads to it, where the node holds that cell, and tells the session he saw it as that cell is shown where being seen is all it asks, by whichever key of his he came to the cell; and a look that asks only to be seen and opens elsewhere is told so once what it pointed at has opened and never by his coming to its cell, which says it on the row under the line with g x, the pair that opens it as Return on its row does, or with what clears it where nothing here opens it, since a page its session was told he saw as he came to the cell left his launcher unopened (2026-12-15), a page of this machine's own sites being a page that opens here whichever machine its session is on and whatever its look is called, as his launcher has it, its address held to that host and port with no account, no backslash and no step of its path left empty, since that page was one of them and was read as something on its cell's machine, so it leaves his list and the launcher's alike, one that wants his words alone being answered by nothing here, only in its cell; a cell that wants him only for a look that asks only to be seen is no stop of the key that goes to the next cell that needs him and is counted out of those cells on the line, since that key took him onto three cells that asked him nothing (2026-12-16), and where its look opens here and not in its cell the line counts the look in the cell's place, muted after the stuck count and after the mark of a look ("L 2"), a number with no mark counting nothing he could name, absent at nought and giving way with the stuck count on a narrow line, while a cell he is in is counted as any he is in and its look with it; dd on a look, a count before it, or d over looks selected clears as his launcher's Clear does: each look that asks only to be seen has its session told he saw it, by the answer Return sends once a page has opened, with nothing opened and nothing asked first, since it closes nothing, its row leaving as the node lists the looks again, where a look that wants a choice or his words stays and the line says so, as does one whose session the node holds no cell for, and over several rows the line says how many were told and how many are left listed; the node says only that it handed an answer on, so the line says the session is being told, and that it is told only once the node's record of that answer says the session took it, each answer going with a talk the portal names so the record can be followed, and a session that refuses the answer, as where its look was shown again since he read it or asks more of him than to be seen, is said with its own reason, since the look then stayed listed with nothing to say why (Joel, 2026-12-13: "often me engaging with them is not enough, but i have to whine at the cell to get it cleared"); where no record ever says, as on a node from before the name, the line stays at the telling; Return on a look that offers him answers opens nothing and goes a level in, as it does on a quest, to that look's own list, the float titled by the look, so what it asks is answered where he reads it and by no key he has to learn: the first row, "Open it", opens the look as Return does on one that offers none, so Return pressed twice on a look answers nothing, and under it each answer has a row in the look's own order, where Return tells the look's session he picked that one, by the value its session gave it, letter for letter, one past 256 bytes never sent cut and so not sent, the line saying whom it tells and what he picked and the list of looks back with the choice on that look's row, and - goes out again with nothing sent; a pick is of the look he read as he went in, so where that look has left the list by then the line says it is gone, and where its session says anything else of it by then, its title, what happened, an answer or what follows one, the line says that session asks something else now, nothing sent in either case, and where nothing here can name a look to its session the line says so; the side of the look chosen says it whole, so he need open none to know what it is (Joel, 2026-12-11, of :Looks, as his steward passed it on: "most of the text is cut off and it doesn't give me good deetail"): its title, its kind and how long it has stood, what its session says happened and why that matters to him, what Return does on the row he is on ("Return: pick an answer" on a look that offers some, what its session calls opening it on one that offers none, and a level in, on the first row what its session calls opening it, or "Return: open it" where it calls it nothing, and on an answer's row "Return: pick" and that answer's name), each answer it offers on a row of its own with what follows that answer under it, the session's name whole and then what it points at, each wrapped at its words and an address broken across rows at any letter, as is a word among others that is longer than a row, none shortened in its middle since no other row says the letters left out, on the float's rows beside the list and, under it, on the rows a short list leaves empty as well as a preview's six, the last row saying how many more lines there are where its words outrun its rows, and Shift+Down and Shift+Up page it on and back, from the finder's prompt and over its list, where a count pages that many: they are the keys fzf-lua's defaults page the preview of his editor's finder by, his config naming no others, so he has none to learn; a page on begins at the first line not yet shown, its first row then saying how many lines are above as its last says how many are under, and the last page ends with the look's last line on the side's last row; how far a side is paged is kept with its look and the window's size, so the node listing the looks again leaves what he reads where it is, while the look he moves the choice to, the one the list comes to by itself, a level in or out and a window of another size each begin at the top; on a row that is no look the two keys do nothing and say nothing, where they moved the choice as the bare arrows do before, and a cell's preview isn't paged yet. :Answer, or :An, answers what the cell shown asks him without his leaving his own keys for the ones its session's panel takes: it asks the node what that cell's session asks, and once the node has said, and never before, so the list is never empty or an old one, it floats the question's answers as a look's are a level in, the float titled by the question and its side saying the question whole, or, where its session's harness draws nothing and so says the panel it would have drawn whole in what it wants (`panel`), titled by that panel's title where it has one and its side saying the panel's body a line each as written, less what a terminal would act on, an empty line a gap between two parts, and last how many lines were left out, the session's own count with whatever is past the 2,000 lines read, so no answer is picked over a body he takes for whole, and the row that says what Return picks says that count after the pick: the first row, "Go to its cell", puts the list away over the cell he already stands on and sends nothing, so a Return pressed on from the command's own answers nothing, and under it each answer has a row in its session's order, the one its session recommends saying so ahead of what follows it, where Return tells the session he picked that one by the value its session gave it, as a look's answer is told, the line saying whom it tells and what he picked and the list put away, and - goes out to the cells that need him, the choice on the one that asks, with nothing sent. Only a question of one part that offers answers to pick from is answered so: one of several parts, a reply that ended on a question, an approval and a question that points at a look the list of looks takes float nothing, one worded as a look that list takes none of being a question still, since read by its wording alone it was listed nowhere (2026-12-14), the line saying the cell asks nothing to pick from here, and each is answered where it is today. Words of his own, where a question with answers takes them, are given here (2026-12-16): `:Answer` and the words after it, typed over its answers, tell its session those words less the space round them, as the steer's `other` where a pick is its `value`, held to the question he read as a pick is, so one gone, raised again or asking something else is told nothing and the line says which; a question that takes none is told none, words past 2,000 letters are never sent cut, and with no question up they go nowhere and the question floats for him to read first. Its side says how, «asks you to pick, or :Answer and your words», and the line says «telling … you said …» as it says a pick. One answer is one key where the row can name it (2026-12-18, after he read on that row that an act was held for his word, typed his yes into the cell twice, and neither was the pick): as the window says what a cell asks it asks the node what that cell's session asks, and once the node has said, the row names each answer after the ask by the key that gives it, Alt and the answer's number («Alt+1 Yes · Alt+2 No»), a figure alone being a count, and names the key that types after them only where the question takes words of his; that key, pressed over the cell with the keys the window's, gives the answer by the road a Return on its row in the float takes, and the line says «telling … you picked …» the same. A key answers only what the row named for the cell shown, held to the question as he read it: with none named it answers nothing, has the node asked and the row name them or say the cell asks nothing to pick from, so a key held picks once; where the cell asks something else by his key, or needs him no more, nothing is sent and the line says which, and a figure past the answers named sends nothing. More than nine answers, or more than the row has room for beside sixteen squares of the ask, are named by none and the row says «:Answer lists its N answers». They are named over the cell's own ask or over nothing, never over another note, a look's among them, nor while he types to the cell. Unfinished: the row reads what the node says the session asks, so an ask kept only by the agents daemon, its session out of reach, names nothing; a question's pick goes by the node and an approval's alone by that daemon; and a window made narrower after the row named them still takes the keys. A question that offers no answers floats nothing still, so its words are given in its cell, as are a look's; a node that gave no answer is said as that, which is not that the cell asks nothing. Nothing floats under what he does by the time the node says: typing to the cell, the line says what it asks came as he typed and that :Answer floats it; typing a command, in a list or on another cell, nothing comes up and nothing is said over it. A pick is of the question he read, as a look's is: where its session asks it again or asks another by then the line says that session asks something else now, and where it asks none that the question is gone, nothing sent in either case. Among the cells that need him the same answers are a level in from the cell that asks: that list asks the node what its sessions ask as he comes to it, Return on a cell whose session asks a question answered from here goes in to its answers, the first row still the way to its cell, a pick tells its session and brings him back out among those cells, and `-` comes out on the cell that asks; a cell that asks nothing to pick from, and one the node has not yet said the question of, is opened by Return as any cell is, so nothing waits on the node. A question he answered is his no more once its session is told, though the node list it a moment longer: Return on its cell opens the cell and `:Answer` says it asks nothing, until its session asks another, a minute has passed with the node listing it still, since an answer may reach no session and no record say so and the question was kept from him for the window's life (2026-12-14), or the node says the pick that answered it went nowhere or its session refused that pick, which gives back that session's question and no other's, where any tell that failed gave back every one; and Return goes in only by what the node has listed since he came to a list it is asked those lines for, never by what an earlier list was told. The panel its session draws in its cell stands beside the float until the answer is taken, and comes down by itself then. An ask of the node is given up on by one clock from its sending, five seconds past whatever time the ask itself gives the node, whatever the node says meanwhile but its answer, and the line says it gave none; a watch, which has no end to wait for, is bounded line by line. A portal that runs keeps a door, a socket named by its process under `portal/door` in the login's runtime folder, the folder and the socket the account's alone, beside the file that says which terminal that process runs in, by which his launcher, on his own Return there, has a window he already has open show a cell (Joel, 2026-12-14, of his launcher: "find agentic work i'm working on and bring it up in my ostiole interface to engage with"): `ostiole --to` that process and the cell's address says one line there, `show` and the address, and ends as it is answered, shown, refused with why (77), or with no portal answering there or its window not saying, too slow to or having let the ask go unheard as one that is ending does, which refuses nothing and leaves another window to be asked (69), the line's words telling no portal there from one that didn't say, a show asked of one still waiting for its cell answered as it is heard and none kept, one of the very address waited for told that cell is opening there however long the wait, as its record says of that address from before any caller is heard, which any portal begun on what reads as an address says, waiting or not, until the first thing its window hears, a name of one plain word said so too, since one who picks a window by the cell each says it shows or opens had nothing to pick the one that waits by (2026-12-15), and any other let go at once for its caller to ask elsewhere, each by the thread that takes the show and so whatever its node says or doesn't, since, answered by the wait's own thread between two asks of a node that took its connection and said nothing, a caller waited out its five seconds and opened a second window (2026-12-15), the wait lasting until its window runs and so through its node's saying how the cell that came is joined, since a show asked in that span was kept for a window not yet there and its caller gave up as the node was slow to say (read in the source, 2026-12-15), each show the wait answers said in the login's journal with the process that asked, the cell and what its caller heard, one a minute of those told the cell is opening and one a minute of those let go, a later one counting those like it unsaid before it and the wait's end those it never came to say, since a show answered in the wait left no line anywhere, so a second window his launcher opened, or an ask that went nowhere, read as one no program caused (2026-12-15), and is refused as asked wrongly where a pi session's command ran it, since which cell a window of his shows is his to choose, or where the address is past 64 letters, which no door takes; the window does what `:e` of that address does and no more, the keys the window's once it shows, a list left for it, the line saying "asked from outside" as it opens and "shown from outside" once it shows, after what it says of a session that ended where the cell comes as the window turns from one, since it read there as the buffer the window had turned to by itself (read in the source, 2026-12-15), what he was typing as it came reaching neither cell, the session of a look that cell points at told nothing, and the journal saying which process asked; a cell the node holds none of is refused with nothing moved, and an ask the window hears only once its caller was told it didn't answer moves nothing either, and is journalled as unanswered, as its caller was told, and not as refused, and one it has begun to open or was opening already is journalled as opening and not as shown, since the journal said shown of a cell its caller was told was still opening (read in the source, 2026-12-15); a cell it holds and can no longer ask its node for is refused and not said to be opening, one it is opening already is said to be and asked of its node no second time, the open staying whose it was, since an ask for a cell his own command was opening took the open over and the cell came as one no key of his had asked for, its line saying it was shown from outside and what he typed as it came kept from it (read in the source, 2026-12-15), one asked for that it shows already calls off a cell another such ask was opening in its place and no other, and none at all while the session shown has ended and an open is all that keeps the window, since calling off the window's own turn from a session that ended closed the window and its buffers, as did calling off an open that a first ask had taken that turn over with (both read in the source, 2026-12-15), the window turning on to its next buffer where the cell it opens then can't be joined, its node having nothing to join it by or its join not starting, each other buffer asked for whatever its node said of it before that session ended, the line saying which couldn't be, that Escape leaves it and last why it couldn't, in the words it was refused in, so a narrow line gives the why up first and the journal and :messages hold it as they hold every note drawn, and ending as its join did only with none left to turn to, since one ask for a cell with nothing to join closed a window and its buffers so (read in the source, 2026-12-15), Escape pressed as it turns leaving the turn as it leaves any open, the window staying on the session that ended with the keys his, as his editor keeps a terminal's buffer whose job ended, and the line saying which ended as it would have over the buffer turned to, since Escape there closed the window and its buffers where it closes nothing else of his (read in the source, 2026-12-15), a window so left being handed to no newer portal and its cell being where he was no more, since a portal begun on a session that ended joins nothing and closes, and the join's cut told the shell no more, as after a turn that completes, a window so left asking its node for that session again, once, at a key that names its buffer, at Return on its row or at an ask from outside, which is told that it is opening, the node's words joining it where it is with the buffer shown before it staying that, and what the node refuses, a join that ends before it has lasted or a minute with no word being said at once with the window staying where it is, since he asked and nothing turns for an answer, and what he types, puts or pastes to it while no join runs under it, over its screen or over its own record, being sent nowhere, no clipboard read for it and a picture one held for it carried to no machine, the line saying so and how it is asked for again, and so of a picture the clipboard held for what he puts or pastes while a session's end or a join lost is waited out unasked, the line then saying that nothing was sent and after it what it says of that wait, where what he types to it in that wait is kept with it, and so are the words he puts or pastes there, read from the clipboard as over a session that runs and kept as the paste its screen last asked for, behind what he typed before they came, 1024 bytes at most and the rest said to go nowhere, as is all he types after a piece past that and the whole of a paste that would pass it, so what is sent is whole up to there, the line saying that it is kept to send before what it says of the wait, and is sent in his order once a join made again shows something, a join that shows nothing being typed to no more than none is, the turn at the end of a wait with no such join saying that nothing kept was sent, after which session ended, a wait he left for another buffer being over with none of it sent, and the journal told how many bytes were sent or weren't and never which, since a session that takes up newer tools is gone for seconds and what he typed in them went nowhere (2026-12-15), one he asked for keeping nothing, a buffer its node didn't answer for being no buffer refused, so the turn is held on it, the line saying first that the node isn't answering, and it is asked for again a second apart and one ask at a time until the node says something of it, where the node's own word that a buffer's machine is out of reach is an answer about that buffer and turns the window on, since a node silent as a window turned had each buffer struck in turn and the window closed with them all (read in the source, 2026-12-15), and a cell his own key asked for is his, and its record says how it stands by then before the caller is answered; nothing proves the caller is his launcher, so any program of his account that reaches that folder can move which cell a window shows, which is all it can do there but for a cell so shown whose join began and then fails, which is no case of the turn above and closes the window as any such join does. Asked from outside to say a line, the window says it on the row under its line as a note like any other, after the words "said from outside" so that no line a program chose reads as the window's own and a narrow row gives the words up first, and after the line of a cell that opens where one does, since that line names the one key the window hears until the cell is up and a line so said took its place (read in the source, 2026-12-15), though it goes with that line once the cell is up and a row too narrow for both gives it up whole, the keys, the cell shown and its buffers left as they were, one it hears only once its caller was told it didn't answer said nowhere, and the journal saying which process asked and what came of it and never the words, which it holds as the note they stood in; the daemon that lists his ostioles passes such a line to the window it names, no row of his launcher asking one yet, and the ask is made since a press at his launcher raised his window for a session whose program quit within seconds and nothing told him (read in his desktop's journal, 2026-12-15). An ostiole that still waits for its cell has no row, and says such a line where it says what it waits for, after the same words and a middle dot, then goes on waiting, its journal's entry of the ask holding what it said since no note does; a line asked while its node isn't answering yet is said all the same, between the asks the wait makes of its node, but for one asked while a node that took the connection says nothing, which may be heard too late and is then said nowhere. Asked to wait, as its row asks, a portal whose node isn't answering yet, or holds no cell to open, says so and opens once there is one, a cell named being waited for by its address alone, or the one its session was first present as, and by no name that holds it, since a name is cut from a title the cell's own program wrote and one that held the address of a cell not there yet was opened in its place, and one that never comes being waited for until he closes it. Asked to hold, as its row asks, an end he didn't ask for stays on the screen until Return, or Ctrl+C or Ctrl+D, a failure or a join that ended by itself, so why is read, and nothing typed in the half second after it's said closes it, nor what's typed on from that without a pause as long; an end he asked for isn't held, closing the window or a signal sent to the portal. What its line tells him can be read after he has: the portal says to the login's journal, under its own name so that journalctl -t portal reads it, that a window opened and on which cell, the size it opened at with what came of asking its terminal for the band under its last row, which is what its kitty answered and no measure of what was drawn, said once, so a later change of size is unsaid, each cell it comes to show, each note its line shows him, word for word, each list that comes to float over a cell, by its title and how many rows it had then, since which list he opened was written nowhere and what the window read from disk as one opened could be tied to no list, each wait for a session shown to begin again and what it came to, with its seconds, that the node stopped answering and, as it answers again, after how many seconds, said once each, since a node started again under his window on 2026-12-13 left no line of the portal's to say the window had heard it go or come back, each change of what it tells the desktop's shell, that he looks at a cell or at none, with whether the keys are the terminal's then, so a bell rung for a cell he was looking at can be judged afterwards, each time what he types passes between the cell shown and the window, with what took it there (a key, the pointer, a paste, what a cell said, what the node said or nothing he pressed) and never which key, one that went to a cell being his words there, said as his typing only where his own hand took it there (a key, the pointer or a paste) and as whose the keys are for anything else, a portal begun again in another's place saying only that the keys stay as that one left them, and each line bearing a field that says whether his hand made it so, since a reader of his journal counted such a start as a key of his on 2026-12-18, the lines themselves since eleven keys said not to be here on 2026-12-11 had no line saying how the keys had left the cell, and how the window ended, an end by itself other than well at warning and a break or a lost terminal at error, since a note was read once and gone and the journal held no line of the portal's (Joel, 2026-12-10: "we need to mmmmake sure we have proper logs, telemetry &etc. for the portal, it needs to be a first class citizen"); each entry is sent without waiting, so a journal that is gone or full is left unsaid and holds no key of his, every word a cell gave is cut to a length with whatever draws nothing or ends a line written out, PORTAL_JOURNAL names another socket to send to, and a portal that fails before its window opens says nothing there yet. The program that writes a session's record says there what comes of it, by the session's id and each thing the once, with a word to filter by and how long after the record was asked for: that it is asked for, that its first page is written and of what, that a node gave its newest entries first, that it is read whole, why a node gave none, that the node follows it or does no longer, and that it is read ahead of its log, since the window's entries say nothing of a record under a cell, and how long `:Record` took to show him a page, or whether a session on another machine came newest first, could be read from his screen alone and by nobody after him. Escape takes the keys from the cell, as it leaves Insert in his editor (Joel, 2026-12-10: "escape to be what puts you in normal mode, and shift+esc be what cancels a pi operation"), and Shift+Escape is the Escape the cell is sent, pressed, held and let go as it was, from the cell and from Normal, where pressed it ends a key half given and takes the line's words as Escape does and the keys stay the window's; where the terminal can't tell the two apart Escape stays the cell's and a Shift+Escape that does arrive takes the keys; Ctrl+\\ then Ctrl+N takes the keys from the cell in either, and Alt+n takes them and opens the next cell that needs Joel in the one press, doing what the leader's n does and leaving the keys the window's as that does, so pressed again it goes on, however soon after the last opened where the terminal says the key was let go, and nothing typed reaches a cell he hasn't read; pressed while a cell opens it asks for no other, nor does it held on past the answer, and that cell is shown with the keys the window's, and pressed again after a cell that couldn't be opened, with no other key of his between, it goes on to the next and round to none it was just refused, saying that no other can be opened once each has been asked for and one of them needs him still; the cell has every other key but two: Ctrl+V over a cell on another machine is the window's, such a cell being one whose own record names a machine other than the one the node marks its own in its list of machines, asked for as the window starts and again until it is said (the window first looked for that in a record of the session, which it never holds, so no cell was taken for a far one), since pi pastes by reading the clipboard of the machine it runs on, which there is one he never copied to (Joel, 2026-12-12: "i cannot paste in screenshots, ctrl-v does nothing. we need this to work regardless of where the cell is"), so the window reads the clipboard of the desktop it runs on, on a thread of its own, and hands the cell what pi would have put there, words as a paste and a picture as the path of a file, which the window first puts on that machine in a folder of the session's own that his account alone reads, sent as text in short runs the node carries, a piece of 73,728 bytes to each since the far machine holds a run's whole command to 126,976, its path typed only where the SHA-256 that machine says of the file is that of what was sent and the file removed there where it isn't, the row saying "sending the picture to" and that machine's name meanwhile, since a cell's name doesn't say which machine takes a picture of his, and all of it given 10 seconds and one more for each three pieces, half the speed his home's link carried one at on 2026-12-12 (4,999,717 bytes in 14.18 seconds), so a picture of his whole screen has 33 seconds and the most a clipboard is read to has 86, and whatever it can't hand over is said on the row under the line, after "nothing pasted" or, of a clipboard that holds nothing, as his editor says an empty register ("E353: Nothing in register +"), a read that comes back once another cell or this one's record is shown being pasted nowhere, while over a cell on this machine the key stays the cell's, as it does until the node has said which machine is its own, but a window that reads no clipboard, through ssh or with no Wayland display, still takes the key where pi's own paste would read a machine he isn't at, through ssh over any cell and with no Wayland display over a cell on another machine, and says that nothing was pasted and why, through ssh that it can't read the clipboard he copied to and that his terminal's own paste puts words in while the cell has the keys (left the cell's there, the key did nothing unsaid; read in the source, 2026-12-16), a picture put there from Normal said meanwhile to go nowhere and that Ctrl+V sends it again, and for good where a node refuses to list its machines, as one from before it kept them does, the row then saying that nothing he does here mends it; and Ctrl+Z reaches no cell, pressed, held on or let go, the row under the line saying "Ctrl+Z not sent" and that it would stop the session with nothing here to wake one, since a program stops itself at that key and waits for the shell it runs under, and a session in a cell runs under none: one was found stopped so on 2026-12-12, a blank screen no key woke; i, a or Return gives them back, and so does every other key his editor begins typing with on a line, I, A and the pairs g i and g I, and o and O, which open a line to type on, a cell having one place to type (his portal's journal of 2026-12-11 holds I twice and g i once said not to be here as he went to type, and that of 2026-12-14 o said to change nothing a second before he typed), though o and O are his editor's keys that change nothing over a terminal's buffer, and with a selection standing o goes to its other end and so does O, his editor's own where no block is selected, as the window selects none; Normal stands a block that holds still on the cell's screen, where the cell's own cursor is until a key of his moves it, as his editor's Normal over a terminal does, the screen being text where a row's ground would say no square; Vim's keys move it over the screen and all that scrolled off it, the view following: h, j, k and l, each also by the arrow that is its motion in his editor (Left, Down, Up and Right, alone, after a count, while he selects and after y, and held with Shift or Ctrl as his editor takes each: Left and Right are b and w with Shift and B and W with Ctrl, and Down and Up with Ctrl are j and k still, where each was said not to be here, and one held with two keys is none; Joel, 2026-12-10, who types Colemak Mod-DH: "hjkl really don't work for me"), and so by the keys beside the arrows, Backspace as h, Home as 0 and End as $ those same four ways, Ctrl+Home as g g and Ctrl+End as G and then $, each with its count, the keys held to twenty runs of them fed to Neovim 0.12.6 (his portal's journal of 2026-12-11 holds Backspace and Ctrl+End twice each said not to be here), Insert giving the cell the keys as i does, after a count too, and Delete after a count taking the count's last figure back, as his editor's do by eight runs more, though Backspace stops at a line's first square where his editor's goes on to the line before and neither Ctrl+Home nor Ctrl+End is taken after y, w, b and e by Vim's words, a run of letters, figures and underscores being one and a run of any other marks another, W, B and E by its bigger ones, each whatever stands between two blanks, g e and g E back to the end of the word before by either, 0 and $ to the ends of a line over every row it wraps across and ^ to its first letter, each but those three as many times as a count typed before it, a count before $ being of lines, the end gone to that of the last of them (`3$` two lines down, a line the screen wrapped and a closed fold one each, and where no line is under the cursor it stays), and j and k keeping to each line's end after it, + and - going to the first letter of the line under the cursor's or over it, as many lines as a count before either says, and _ to the first letter of the line one fewer than its count under, the cursor's own when it's alone, each by whole lines as a counted $ goes, opening no fold and doing nothing where no line is that way, and after y each taking whole lines, + as j does, - as k does with the cursor then on the first letter of the first of them, and _ as y y does but none on the screen's last line when a count asks for more than it, and the bar key going to the square of the line a count before it names, the first when it's alone, counted over every row the line wraps across and its last letter where it holds fewer, j and k keeping to that column after it, no closed fold opened by it, and after y taking what's between the cursor and that square from either side, and y before a counted % copying whole lines to the line that percent of the way down, where the cursor's own counted % goes, and none past a hundred; Normal scrolls by Vim's window keys (Ctrl+E and Ctrl+Y, a count before either being that many lines, Ctrl+D and Ctrl+U, a count before either being the lines half a screen is from then on, as Vim's `scroll` is, until the cell has other rows, Ctrl+F and Ctrl+B, a count before either being that many screens, Page Down and Page Up and Shift+Down and Shift+Up paging likewise as his editor's do, gg and G), the block going with half a screen and either end and left his editor's margin from the edge reading goes on from by a whole one, which is two rows short of one, as his Neovim's is; the wheel scrolls what he looks at, which the window asks its terminal for the mouse to hear: over a cell's own lines three of them a turn, as his editor's `mousescroll` comes, the keys taken to Normal first since scrolled lines are read by them, over a cell that asked its own terminal for the mouse, as pi does on its other screen, sent to that cell where it turned whoever has the keys, so pi scrolls its own talk, over another screen that asked for none one arrow a turn as kitty makes them, so a pager scrolls, and in a finder moving the choice a row, a button being the cell's only while the keys are and only where it asked, the left one pressed over a cell while the keys are the window's putting Normal's block on the square under it as a click puts his editor's cursor, on the line's last letter where the line ends before that square and on a closed fold at its first line, a selection, a count and a key waiting for its second ending there, whatever the cell asked of its terminal, and kitty's own drag to select wanting Shift held while the portal has the mouse, as it does under pi in a window of its own; that margin, the four lines its scrolloff keeps over and under a cursor, is kept through every key that moves the block or the view, the view going after the block as his editor's window goes after its cursor and the block keeping its column, and a screen too short for both margins keeps the block in its middle row; once a key has moved the block, what's shown stays on its lines while the cell goes on, the line saying how many lines back that leaves it, but for the lines the cell adds under a block nearer the view's end than its margin: the view goes on by as many of those as put the margin under the block again, as his editor's window does when lines are added under its cursor, the block staying on its text, since held still the view left the block inside its margin and his next key took the view all those lines on at once (Joel, 2026-12-10: "wheeen new output is going on the screen when i am in normal mode and cursoring, my cursor gets all messed up"); unless the block is on the last line of the cell's newest, which is followed from there as his editor follows a terminal from its last line, G going there, and a selection holds its lines wherever it is, the view going on to the margin under its end all the same, as far into a long session as it goes: the screen counts each line that scrolls off for a view it holds, though it keeps no more than ten thousand of them, and a view of its newest is one it holds while nothing looks; a view that's back stays on its lines through a cell that clears what scrolled off and draws it all again, as a session does when a line above what it shows has changed: the screen is left at its newest by that, and the view and the block are put back as many lines down the cell's talk as they were once that many are drawn again, the block on his own line as soon as the cell has drawn it, a key pressed meanwhile moving over what's drawn so far without losing him his place, the block put, once the count has placed it, on the rows that read as his own and the two round it did when his last key left him, looked for where the count put it and then outward a row at a time to a hundred, the nearest being his, and looked for so too where the talk is drawn again so much shorter that the count would have him past its end, and as many lines up from the talk's end as he was where it is drawn again with more above him than either finds his rows through, at that look and at each after it until the three seconds are out, found or not, the nearest that line being his once the talk is whole and rows found while it is half drawn perhaps an earlier saying of them, since a record writes its older talk in above what he reads (Joel, 2026-12-12: "newer records should go to the top offscreen where you can scroll up to, like a normal terminal window"), and once more where the cell clears again before that wait is out or draws its talk longer with no key of his between, the rows kept in memory alone and never written, none kept of three that read alike or of a blank row under one of few letters, and the block left where the count put it where no rows read so any more, or left at the newest where three seconds bring fewer; where more had scrolled off than the screen keeps no count finds his line, so there his rows are found by what they read alone: looked for at each look while the talk is drawn, from the line he was on counted from the talk's end and outward to a hundred, and once found they're where he stands, on the row of the window they were on, what's drawn after them added under lines he reads; a key pressed meanwhile ends the looking, the key not taken back, and where his rows are never found the three seconds are waited out near the newest, and his next key holds him; a session drawing over its other screen as it writes, as pi does, clears nothing, so there the rows kept at his last key are looked for the same way at each look, and where none read so a line still being written is told by its letters: the row over his as it read, his and the one under opening as they read before their last word, a row of under eight letters or a blank one by a row over it that has eight, and one nothing finds left where it is till his next key; a window made narrower or wider breaks every row anew, so there no count finds his line and no row reads as it did, but what the talk reads end to end, blanks out, is the same however it's broken: the letters his row opened with are kept, a row of few told by one near it that has enough, with how many times the talk reads them above him, and for three seconds each look puts him on the row that reads them as many times down, on the row of the window he was on; a key pressed where he's kept ends the looking and one pressed before his line is drawn again doesn't, a window made another width again meanwhile is looked for by the first letters still, and a line the session draws otherwise at the new width, a table laid out again or a line cut short, is found nowhere and after those three seconds leaves him at the newest; following the newest, on a program's own screen, under a search being typed or at another height alone nothing is kept; the first key of a pair, g, Z or z, waits for its second as long as he likes, as Vim's own pairs do, and a key that isn't its second is spent with it, any count too, and said not to be here; / and ? search the screen and all that scrolled off it, on from the block and back, as his editor searches a buffer: what's typed shows on the line, every match of it lit as each letter comes and the block on the nearest, Escape gives it up with the block and the view back on the lines they were on, and Return keeps it, each letter and both of those going from the line it began on whatever the cell has written since, found from where the view is held and so only as nearly as that holds, and what's shown held from the / or ? on, from the last line too; n goes to the next match the way it was sought and N the other way, a count before either that many, round an end of what the cell said to the other, which the line says in Vim's own words, as it does a pattern nothing matches; capitals count only once one is typed, as his editor has it; `*` and `#` seek the word the block is on, or the first after it on its line, whole and whatever its case, on and back, a count before either that many matches, and after g the same word wherever it is, inside longer words too, each kept as the pattern for n and N and as the newest he sought, written as his editor writes it, `\<word\>` or after g the word bare, so Up on / or ? recalls it and the line seeks a pattern between those two marks whole; while he selects the two seek what's selected and no word, letter for letter wherever it is and whatever its case until it holds a capital, no more than one line of it, and it is kept the same way, written after `\V` as his editor writes it, which the line reads as letter for letter too; what's found stays lit, in his editor's colours for a match and for the one under the cursor, until :noh puts it out, and the pattern goes with him to the next cell he opens, as his editor's last search is every buffer's; v selects from the block by letters and V by whole lines, as his visual mode does: every key that moves the block, a search among them, then moves the selection's end, each row lit as far as its line goes on the theme's selection ground under the cell's own ink, and the line names the kind at its start as his editor does, VIS or V-L, and says how much is held in his editor's words, 3 lines or within one line 5 characters, where it says a match's place; the key that began it ends it, the other makes it the other kind, and Escape ends it; while one is being made the block may stand a square past a line's last letter, on the line's break, where his editor's stands after $, one by letters that ends there copying the line's end with it, and the block is back on the last letter once it ends; an object asked with an end of the selection there takes what his editor's takes, a word going on from the break to the next line and a selection begun on the break keeping the line's end, and the inside of a block whose closing bracket has only its line's indent before it ends on the break of the line before, so a copy of it takes that line's end; g v selects again the one that last ended, the kind it was, from where it began to where the cursor stood, found by what its rows read wherever the cell's talk has since taken them, and over one being made the two change places, as his editor's do, the line saying so where none has ended here yet or the cell has drawn over it; y or Ctrl+C copies it to his clipboard through the window's terminal, a line the screen wrapped as one line, leaves the block at its start and what was copied lit for the key language's moment, as his editor does, and says how many lines were yanked only past two, as his editor does, and Y copies the lines it's on, whole, whatever its kind; with nothing selected y copies as his editor's operator does, y y the cursor's line or as many from it as a count says, y and an object (`yiw`, `yip`, `ya(`) what the object holds, and y and a key that moves the cursor (`yw`, `y$`, `yfx`, `yj`) what the key would cross, Y being `y$` as his editor maps it, `y^` what stands between the cursor and the line's first letter, and `yG` and `ygg` the cursor's line and every line to the last and to the first, or after a count (`y3G`, `2y4gg`) every line to the one it names, the line his `3G` goes to there, each lit the same moment with the cursor at its start, and where the screen holds none of it nothing is copied, which is said; a register named before a copy, `"+`, `"*` or `""`, names his clipboard, the one place a copy goes here, so `"+y` over a selection and `"+yy` with none copy what y and y y do, a count before the mark and one after the name multiplied, while any other register isn't here and says so, and after a register's name only y or Y is taken, any other key spent with those waiting and said not to be here; a key that would change the text does nothing and says what his editor says of it in a terminal's buffer, "E21: Cannot make changes, 'modifiable' is off", and nothing after it (each said it wasn't here and named two keys to press in its place; Joel, 2026-12-12: "various edge cases of invalid inputs ... look way different ... from what my neovim config looks like"): one that changes by itself says it at once, r once its letter is typed, and d, c, <, > and = once what they would work on is, by the keys y waits for, so `dw` moves no cursor and `cc` gives the cell no keys, over a selection at once with the selection ended, and Escape lets one that waits go unsaid, Delete saying it as x does, alone, held with Ctrl and over a selection, the words and the keys held to sixty-four runs of keys fed to a terminal's buffer of Neovim 0.12.6, while . still says it isn't here; p and P put what is copied on his desk into the cell shown, on this machine or another, as his editor's put types its register into what runs in a terminal's buffer, a count before either putting that often as one paste and Normal never left, the keys held to three runs of that Neovim: over a session's record they say that E21 and read nothing, where the portal reads no clipboard they say nothing was pasted and why, what a count makes longer than 16 MiB is refused and said, over a selection they say E21, put nothing and end it, where his editor puts all the same and goes on selecting, after a register's name they aren't taken yet, and a picture isn't put into a cell on this machine, which is said with the Ctrl+V that sends it; g a says the letter under the cursor in his editor's words, letter for letter: the letter between angle brackets, its number as counted, in hex and in octal, and the two keys his editor types it by where it has them, held to thirty-three letters said by Neovim 0.12.6 (his portal's journal of 2026-12-11 holds g a twice said not to be here); a key the portal takes nowhere says its name and that it isn't here, as "Ctrl+Backspace not here", and a command line it has no command for says what his editor says of one, "E492: Not an editor command: " and the line as typed, each with nothing after it, where each went on to name keys or commands of the portal's to use in its place; the places the cursor jumped from are kept as his editor keeps its jump list, a search that found something, G, g g, a counted line or percent, H, M, L, a paragraph, a bracket's other end, a part of the screen and a row of the outline each leaving the place gone from, so Ctrl+O and Ctrl+I, which Tab is, go back through them and on, a count that many, and `''` or two backticks go to the line or the square the last jump was made from, itself a jump, while a key that went nowhere leaves none and neither does the view's going to the cell's newest as the keys go back to it; a place is its line's count and what the line read, found again where the cell's talk took it, a closed fold it's in opens, with no such place the line says why where his editor only rings, and m and a small letter names the cursor's place as a mark of his own, which a quote or a backtick and the letter goes to as a jump, by its line or its square, and y before either, or before the key twice, copies up to that place as his editor's does (`y'a`), whole lines by a quote and what stands before the later of the two squares by a backtick, itself a jump from where he stood, while a mark by a capital isn't here; one the cell draws over or a new size of window takes is ended, which the line says, and until his terminal has taken a frame drawn since and half a second more has passed, whatever other keys he presses meanwhile, a key that does one thing over a selection and with none types to the cell or puts into it was pressed for the selection and does neither, the line naming it beside why: o, O, i, a, Return and Insert, g i and g I, p, P and Ctrl+V, a count before one spent with it, none waiting for a second key but that a put pressed straight after a spent i or a is spent however late it comes, as the p of an object typed across the half second, and the key held down nobody's while it is held, Ctrl+V so as a repeat of itself or heard as soon after it was spent as a held key repeats, a plain v after it his, though a terminal that names no repeat says a held key's first later than that and there the chord held past the half second puts, while I and A type as they do over a selection, v or V ends the wait as it begins one, g v only where the last selection is made again, and another cell shown ends it, the half second chosen and not measured; i, a and Return are refused while one stands, so the i of `viw` hands the cell no w, and g i and g I type nothing there as his editor's don't, while I and A end it and give the cell the keys, as his editor's end a selection and type; :q or ZZ closes, leaving the cell running. The command line takes the cells he has opened as his editor's takes its buffers, apart from the list of every cell, which is where a cell is opened from as a file is from :Explore (Joel, 2026-12-09: "i really want to be able to have proper buffers of cells i am actively engaged with. whereas opening should be an :Ex sort of view"), each command by Vim's name and by anything from Vim's short form to the whole of it. A cell is a buffer once it is opened, by whichever key, the one the window starts on being the first, under a number given once and never given again. :ls, :buffers and :files give the keys to the list of buffers alone, each under its number and what Vim says beside one, %a on the one shown, # on the one shown before it and h on the rest, with the choice on the one shown, where Return, the key that gets him past his editor's list, puts the list away and gives the cell no key, as it does on that cell's row whenever the keys are the list's; :Explore, :Ex and :e . give them to the list of every cell the node holds, as the leader's f does, where going from row to row makes no cell a buffer and Return on one opens it; :e opens the cell at the address after it, a buffer or not, or else the one called so, or else the one cell whose name starts with it, or else the one whose name holds it, saying so where none or more than one does, and :e# the cell shown before; :Sprout, :Sp and the whole word :sprout take everything after them as new work, a link alone or words, and have the node's own sprout command asked from his home folder, whichever cell is shown, so a cell is started without leaving the window (Joel, 2026-12-10: "i also don't like how the portal does not provide a nice way for me to sprut a cell") and the same words begin the same way over any cell and on any machine, in the repository of a link said alone, else in the place he named, else with no repository, where asked from the shown cell's folder the same line began in one repository over one cell and was refused for want of any over the next, a zone said first, two slashes and its path, being where the work begins with the words left whole, and a folder of his home said first, a ~ and a slash and what lies below, the same, read by its spelling alone so that one that isn't there is the node's to refuse, while his home alone, another's home and a word that opens with one slash name none, the last being a word the work may open with (Joel, 2026-12-11: "i didn't type in=, i would never be able to remember that"), ++in= and a folder or a place before the work naming where any other begins as the command's --in does, which no line of the portal tells him to type, the one that says what the command takes and the one for work refused for want of a repository both naming a zone or a folder of his home said first, Tab on that line finishing the place its caret ends, which is the first word after the command where that opens with / or ~, or the word after ++in=, from the places the prompt for one lists and in its order (Joel, 2026-12-11, as his steward passed it on: "I also need tab completions"), a zone and a folder of his home written bare, since either said first is where the work begins and the line's own reading of a place said first decides which are, and any other place, his home alone and a folder from the root among them, after ++in=, the menu listing the places alone where he typed ++in= himself, a place whose name holds a space never offered, since the line would read its second word as the work, and that none fits or why none could be read said on the line with nothing written, the places that fit being listed over that word as he types it too, before any Tab, each as Tab would write it and none written, those of a letter ago staying until this letter's come, and nothing listed or said where none fit, which Tab says, and where none is named and the work has no repository to begin in it is asked for again with none, the line saying that it sprouts with no repository, and he is asked nothing, since the line asked him for a place there until 11 December 2026 and each of three starts he typed that day failed over the place he answered (Joel, 2026-12-11, as his steward passed it on: "it is too complicated"), so a place is his to say and never his to be asked, :Sprout! with no place named having the command line open again before the node is asked, with the work kept and a prompt of its own for the folder or place (Joel, 2026-12-10: "if in is required it should prompt me after for it if not provided and not lose what i typed in"), Return starting the work there and Return on nothing, Escape, Ctrl+C or Backspace on nothing starting none, Tab finishing what's typed of a place from those the node lists and, after one and a /, from the folders of its trunk (Joel, 2026-12-10: "it should support completion against repos i have and against their main branch paths"), a place that is what's typed, by its name or its last step, offered before those that begin with it and those before the ones that only hold it, the answer none asking for work with no repository, offered first once he types toward it and last where nothing is typed so that Tab on an empty line never writes it, a zone typed that matches no place listing the zones that end as it ends, one with its last two steps first, then one with its last step, then one whose last step begins with it, and where none ends or begins so the zones whose whole last step, of four letters or more, its own last step holds, one under its own step before first, five at most and whatever their case, since a zone goes to the node by its whole name and one reached for by a path it doesn't have matched nothing, a folder's path never read so, since one that matches no place may be a folder all the same, and a zone sent that names no place, where one zone alone shares the most of its last steps and those are two or more, asked for as that zone by its own name, the line saying first which he named and which it was asked in, whether the work started or was refused, since work that begins where he didn't type is his to know of, while one shared step, a tie or places the node didn't list leave it as typed for the node to refuse, a start in the wrong place costing more than a refusal that names the right one, a refusal that the zone or folder he named names none said in the window's words and never the node's, which end on a command to run in a terminal and are no answer on a line of his window: that no place here has that name, the three at most the node found nearest where it found any, and that Up has it as typed, while a repository named by a host the node doesn't know, refused by the same code, keeps the node's words, which say how one is named, asked only while the keys are the window's at rest in Normal, the work started anywhere else as the plain command starts it, the work asked to need a cloud machine (--need=cloud) since the window has no word for a machine and a start that names neither a machine nor a need is placed with no weight on how new a room's image is, work the node says by its code no cloud machine takes (no_machine) asked once more with no such need, by the road that was refused, or by the command where its place is named by a word, which the agents daemon takes only for work that starts elsewhere than here, the journal told why, so a machine with no cloud machine and no provider starts it all the same, the work asked of the agents daemon first, on its socket under the login's runtime folder, since the daemon tells the node which of his surfaces asked where the node's command tells it of none and its session then reads as his only by what he types to it, and asked of the command only where the daemon isn't there to ask (no socket there, no such ask, an asker it doesn't take for a surface of his, no node or another realm's, a daemon that keeps the ask for the launcher, a window started with a node's socket, a place spelled as neither a whole path nor one plain word) or where the window was started with `PORTAL_SPROUTS_SCREEN=none`, which has all the work it starts asked of the command by `--screen=none` for a session pi draws nothing of, opened as its record, the daemon's ask having no word for one and a window he starts being started without it while such a session has been read working on no machine of his, the line then saying «by the command, not through agents» last, where a narrow row sheds it first, and the journal why, and work the daemon took never asked again by the command though the daemon say its node was silent, hang up or say nothing in 500 s, since it may have started and a second ask could start it twice (2026-12-14), the row under the line saying work the node has yet to answer for, while no note stands there, with how long it has been on its way, counted on each second, and how many more wait behind it, since the note that it was asked went at his next key and a start that took minutes then said nothing until it ended (Joel, 2026-12-11: "it also took forever to get feedback"), the line saying it started and on which machine, the window opening its cell once the node holds it where he is still in Normal on the cell he asked from and saying its address where he has moved on, that cell being the one at the address the node gave as it started or, where it gave none or the cells move with none at it, the one that holds the session it started, a cell started and not here said on the row under the line as work asked is, counted on each second from its start, the line saying once at three minutes that none came and what opens it once one does, and one that comes after that said by its address and never opened, since the note that it started went at his next key and a cell that never came was awaited with no word and no end (2026-12-16), and saying the node's refusal in the node's words where nothing started, the journal told once how each start ended, with the seconds from his ask: refused and why, that its cell hadn't come at three minutes, or the cell it stands as and whether the window asked for it where he was, the line said its address or he had opened it himself, since the journal hears a note of the line only as a frame is drawn with it and a count of his starts could not say how four of thirty had ended (2026-12-16); :Record and :Rec show, in the place of the cell shown, the record of its session from the talk's first word (Joel, 2026-12-10: "a scrollable pi buffer so I can use solid vi motions in it and history"), each thing he typed a box of its own on the sunken ground as pi draws it and what was said in his place one row on a fainter ground of its own, the muted ink mixed six parts in a hundred into the page's, so his own words are the one thing on the sunken ground (Joel, 2026-12-10: "can't remember what I said"), a look of the portal's own where pi boxes both alike, kept a ground and not left plain since the window folds a screen by the ground of its rows, and the sunken ground itself where a theme's inks can't be mixed, over each thing he typed a muted row of the plain ground that says its day and its time, as the zone of the machine the portal runs on reads the moment pi's log kept with it, with no row between it and his box and none at all where the log kept no moment, a row of nothing between it and whatever stands over it, a note of the page's own too, which is muted on the plain ground as it is and read as one with it, so a talk of days says when each thing was said and, the window parting a page at rows of the plain ground, the fold under it is named by his own first words and not by what was heard over them, what the model wrote under them, the markdown of both drawn as pi draws it with links and tables left as written, each tool it called one row on the ground pi tints a call's box with and its name in bold, a failed call on the alert's tint, a call said as its tool, then the file it was called on, then what else it was given, as pi says one, a call and a thing said in his place cut to their row, a peer's message among them said as when it was said, who said it, as what and its first words, a row for each message one delivery holds, and a job's report as its number, what it was said once and how it ended, since the harness's own sentence over each filled its row at his width before the row said anything, and either said whole as before where the harness words it another way, a job the harness says failed drawn as a failed call is, that being its word on how the command itself ended and not on the work in it, and the line the harness says to the model once a summary took the talk's place being no row, since the page's note of the summary stands over it and says as much and a long talk held a row of it under every such note, a word too long for what is left of the row shortened in its middle so a path keeps its file's name, a long word that other words follow given a third of the row and more only as far as they leave it, so a call run in a tree's folder still says what it ran where the folder's path filled the row before, and a row no word is shortened in ending as the kit cuts a name, at a whole word and never after a small one, and every other line broken at its words from one left edge for the window's width, written on as the session goes on, on a screen of the window's own that the program beside the portal's writes as a cell's program writes its own, so every key that moves over a cell's screen, searches it, selects and copies from it does so over the record and it has no key of its own, the parts g O lists of it and `]]` and `[[` go between being the things he typed, where a cell's are told by the grounds of its rows, each from the row of its day and time down to the next and said by that row and his first words, what stands over the first being one part, since a long talk's page parted by its grounds listed hundreds of parts and each thing he typed among them by its time alone (Joel, 2026-12-10: "can't remember what I said"), which the window tells by the ground of his box and so can't where a theme gives his words the ground of another kind of row, the page parted by its grounds then, the row under the bar saying whose record is shown, by its session's name cut at a word past sixty squares, and that :q goes back, which with ZZ, Ctrl+^ and the keys given back shows the cell again as it is by then, having been heard and answered under the record all the while, and a session whose log is on another machine being asked of the window's own node, which says its entries where it can read them, and where it can't the record is a page that says it can't be read and why in the node's whole words, which stands until he leaves it as he leaves any record, since one that went back to its cell at once took its reason off his screen (Joel, 2026-12-11: "My screen flashed and other than that nothing changed"), the node asked again under that page after a second and then each time twice as long, up to a minute, and the record taking the page's place once the node says it, since a link that was down as he opened it is up seconds later and a page that stayed refused would have him close and open it to learn so, a row that says the node is asked standing in the page's place until the record's first page is written, since a screen that waited on the node with nothing on it would read as a window that did nothing, the node's first line waited on for forty seconds, since it holds an ask for another machine thirty before it refuses in words of its own, and each line after it for thirty, both counted by a clock read as the wait begins, so that no resize and no byte that ends no line begins a wait again; a far record is asked for from its newest and without what a page never shows, its last three hundred entries first, which are the page once they have come, since a log of tens of megabytes said whole from its first entry had him wait on all of it before he read where the session is (Joel, 2026-12-11: "more recent first is what I would want, and I would want to be able to engage with it right away"), the talk before them asked for once behind the page, the log from its first entry without what a page never shows and on after each piece the node cuts, since asked for two thousand entries at a time a node started its reader anew at each ask, and an eleven-day session's page was eighteen asks and some seventeen seconds in coming where the one ask brought it in five (one cloud machine through its own node, 2026-12-16), under a first line that says it is still being read, and the page written again whole the once, when the record's first entry is read, so that what he reads moves under him once, that once sent as one update of the screen's from its clearing to its last row, so the window doesn't look at a talk half drawn again, which it holds for 150 ms or 2 MiB of it and no longer, what the record gains being asked for once the talk before is read and while a talk before the node gave none of waits to be asked for again, a talk before the node gives none of being asked for again, from the log's first entry, by the talk's own read and by nothing that draws it, after a second and then after twice as long each time up to a minute, until one comes, so that a page and a session's buffer wait alike, that first line saying from the third miss running that the talk before couldn't be read and is asked for again, and the page written from then with what it gains, and a log reader from before those words, which says its whole log from its first entry, being read to that log's end, asked on after each piece the node cuts, and written the once as the whole page, the row that says the node is asked standing until then, since one of his sessions was still behind such a reader on 2026-12-14 and a refusal would have taken from him a record he could read; a far record read whole, or one whose talk before waits to be asked for again, is followed, the node asked once on a connection that is kept to say each entry as the log gains it, since asked every other second what the record had gained it ran a reader on the machine that holds the log at each ask and the page stood up to two seconds behind its session, a follow the node cuts, as it cuts each made over a link at five minutes, being asked again at once where it brought an entry or stood a quarter of a minute, and a node that follows nothing, as one from before the word, one that follows eight already or one that says no line for thirty seconds, being asked every other second as it was and to follow again after a minute; a node that follows a record may say too the message its session writes now, before the log holds it, and the page gains each line of that message as it is ended, never the line being written, since a row written can't be written otherwise without the page whole, so a long reply is read as it comes where the page stood still until the log held all of it, those lines only ever gaining and the message's entry taking them as its own when it comes, no row written again, though an entry that begins otherwise, or another that came between, has the page written whole the once, and a node or a reader from before the word says none and the page is as it was; a record on this machine is read from its end too where a terminal shows it, the last four mebibytes of its log first, which are the page under that same first line, since a long log read whole before a row of it was written had him wait on all of it and then watch it come down the screen from its first row (Joel, 2026-12-13: "Things still scroll from the top of the screen and scroll down when I go into :Record"), the whole log read behind that page and written in its place the once, a log that end is the whole of, and one whose end holds no entry whole, written the once as they always were, and a page that is the first thing its terminal is written sent as one update of the screen's, so the window draws it the once, at its end; while a record is shown the window draws no frame of it until its screen has said nothing new for twenty-five milliseconds, and wakes itself then, since that screen holds one update no longer than 150 milliseconds and no larger than two mebibytes, and a page past either was drawn at each read of what came after, row by row; it waits no longer than a second from a page's first read, so a record following a session that never pauses is still drawn, part come; a read the record's screen has taken and the window is yet to hear of puts a frame off as one heard would, under that same second, since a frame begun between the two showed him other talk for one frame while a long record was written again where he had scrolled up; a record keeps a hundred thousand rows where a cell keeps ten thousand, so a long talk opens at its first word, and one longer still opens under a first row that says how many rows came before it and aren't kept, the memory a record took being handed back to the machine two seconds after it is let go, which the portal would otherwise hold for as long as it ran; a window made taller or shorter writes nothing of the record again, so the place he scrolled to is kept through a drag, and one made wider or narrower writes the page again at its new width; a cell under its record rings the terminal's bell as it comes to need him, as it would shown, and Shift+Escape over its record is sent to it as over the cell itself, since the record is where he reads that pi should stop; a cell under a record is counted on the bar among those that need him or are stuck though it is the only one, where shown and the only one no count is said of it, since a record says how no cell stands and nothing else on the screen would; :Record! is refused as a command that takes no !; a cell whose session says its host bound it with no screen of pi's, and which runs, is opened as that record in the cell's own place, written by the same program and following the session as it goes on, since such a session has nothing to join: its cell was an empty hold on its own machine and a refusal from any other; the row under the line says «no screen of pi's: its record» and «i opens your line to it», the keys that begin typing (i, a and Return) open the line that says his words to that session, and anything else sent to it goes nowhere, which the line says with why; and since a look silences a bell only for what is in front of him and a record's page writes nothing its session asks him, the desktop's shell is told he looks at no cell while such a cell is shown, so what its session comes to ask rings as it does from a cell he can't see; :Pi, a command he types to its end and never a key that sends by itself, asks the node to have such a cell's session take pi's own screen, as a move of his that names no words, the line saying that it is asked and then that the node handed it on or why it didn't, and from then what that session's own record says of the move as it says each, with no clock read: what holds it, that it was called off and why, and that the session runs on pi's screen, which the window then joins where the record was with no key of his, the cell before it and whose the keys are left as they were, or only says where a page is over the record, another cell is being opened or another is shown; and over a cell that is pi's screen already, another session's record or the window's own page it asks nothing and says why; :Record and a buffer's number show the record of that buffer's session over the cell shown, a buffer whose cell is gone among them, since a buffer keeps its session and the record outlives it (Joel, 2026-12-10: "can't remember what I said"), the bar naming no session there, as it names none over a cell, and the record's own row under it saying whose it is for as long as it stands, the cell he is back in named over its screen as that record is left, where leaving a cell's own record names none since he went to no other, and the note at its end naming it, a number no buffer has said as :b says it and a buffer that kept no session said to have none to read, and what is sent over the record of another session going nowhere and said as nothing cancelled or nothing sent, the record being another session's, since the cell under it isn't the one he reads and an Escape meant for the words before him would cancel a session he can't see; :messages and :mes show, in the place of the cell shown, each note the row under the bar has said since the window opened, oldest first, with the time it was said and the cell it was said over (Joel, 2026-12-11: "we will want to add messages support or some such to portal to keep memory of feedback messages"), as a page every Normal key scrolls, searches and yanks from where Neovim lists them over its command line until a key, since a list a key takes away can't be searched, the newest 500 kept in the window alone and handed to the page's program in a file his account alone reads, in his login's runtime folder or where none is named the folder for temporary files, which that program removes once it has read it and the window where no program did, since as the program's words they were read by every account on the machine for as long as the page stood, a note said while the page stands shown at the next :messages, and what the row says of a page itself kept by none, since it is no news; :q, ZZ, Ctrl+^ and i go back from it to the cell with no naming of it, nothing typed over it is sent to the cell under it, said as nothing cancelled or nothing sent, these being the portal's messages, :messages clear forgets them, and any other word after it is refused as an invalid argument and :messages! as a command that takes no !, as Neovim refuses each; :restart, or :rest at its shortest as Neovim 0.12 names its own, ends the window as :q ends it, its terminal given back and its join let go, and has the portal installed on his path take this one's place in the same terminal, every link of that name followed, or this program's own file where the path holds none, with the options this one's line gave and on the cell the window showed last, so a newer portal is taken without closing the window, opening another and finding the cell again, the journal saying he started it again; a program that is no file isn't asked to run, and the portal then ends saying it couldn't be started again, why, and the words that open the cell by hand; nothing of the window is carried across yet, its notes, registers, marks and finder and where he read going as they do when a window closes; and since each mend then reached him only at a command he had to know to type, a window whose terminal has been without the desktop's focus for five minutes, a newer portal installed, does the same of itself, where nothing he would see is lost by it: no key of his waiting for the next, the cell at its newest, no record over it, nothing he asked for still on its way and the cell's name no longer standing over its screen, the keys the window's or the cell's, what he typed to a cell being the cell's and no part of the window; the one in its place is told so by a word in its environment, which his own :restart takes out, has the keys where they were, is without the focus until a key of his or the terminal says otherwise, so its cell isn't told he is looking, and says on the row under the line until his next key that the portal began again on a newer build, which build, and that marks, registers and jumps are new, the journal saying it started again by itself; :b takes a buffer alone the same way, or the one of the number after it, a figure being a buffer's number and never a part of a name, and :b# the one shown before; :bn opens the buffer of the next number up from the one shown and :bp or :bN the next down, round either end, :bf or :br the first and :bl the last, a buffer whose cell the node has let go being passed over, and said by what it was called and why it has no cell where its number is asked for, or what it was called, or a part of that no other buffer has, which names it to :b, to Tab after :b and to :bd as it names one whose cell is held, that name being all he has of it, a buffer whose own address the node lets go while it holds that buffer's session under another being at that address from then, under its number, and the window with it where it is the cell shown or the one before, joined to nothing again, since a cell goes by its session's letters until its quest names it and is one cell to him throughout (Joel, 2026-12-11: "the portal needs to be able to cope with name changes"), the one left behind taken off where both were buffers, and :bn or :bp run again with no other key of his between goes on past a buffer that couldn't be opened, these and the leader's n each going on from its own refusals alone; :bd takes the buffer shown off the list, or over the list of buffers the one on the chosen row, as a command named over a list is the list's, or the one of the number or the name after it, and asks the node nothing, since its cell runs on as a file stays on the disk, the window going to the buffer shown before the one unlisted, or else the first of the others, and staying on the cell where no other is left; a buffer whose session ends by itself, ended or let go, takes no window with it while another buffer opens, as his editor keeps its window when a terminal's job ends (he lost a window of four buffers to one session's end, 2026-12-11): the window turns to the buffer shown before it, or else the first of the others, never one whose join ended so under this window, in Normal, the line saying which ended and that :bd unlists it, the one that ended a buffer still so its row says what it was, and the window ending as its join did only where no other buffer opens or the join failed, which says why on a screen that would be gone; a session that takes up newer tools ends and is begun again in its place, its join ending as a session's end does, so where the join shown ends so, with another buffer listed or after it had run ten seconds, and he hadn't said to close that cell from this window in the minute before, the window stays on the cell for a minute, half as long again as the slowest of the sessions timed beginning again, which was near forty seconds, and is a fail safe (2026-12-13: a machine's node says a session ended while it begins again; once every installed node holds the mend of that and none is read saying so for a day, the wait goes back to what making a join again needs), the line saying that it ended and how long it is waited for, and asks the node a second apart how the cell is joined: a join made again that lasts two seconds is shown where the one before it was, the keys whose they were, and the line says the session began again, though only of a join that shows something, one that shows nothing having joined nothing yet and ending a session's wait at its minute as no join does, since a node that still held the cell of a session that had quit gave words for one, the join they made hung on a machine with nothing left to join, and he was told the session began again for as long as he stayed on it (read in his portal's journal, 2026-12-15), and only once that while has passed with none does the window turn as it did at once before, since his window was turned to another session and told the one he was in had ended while it was coming back (2026-12-13); a session that falls at each start is waited for three times in five minutes and no more, the window then turning as it did before to another buffer with the line saying «waited for 3 times in 5 min, no more», the three and the five chosen and not measured; a join that had run ten seconds and ends by itself in any other way, with a code no session's end gives or by a signal, is a join lost, as a node that restarts or a way to another machine that falls ends one, and is waited on where it is too, since his window is to outlast a node's restart (2026-12-14), the line saying «the join to Gate on a Room ended» and «joining it again», the node asked a second apart as for a session that begins again, and a join made again shown where the one before it was, the keys whose they were, the line saying «joined Gate on a Room again» only once it has run the ten seconds a join lost has, one that ends sooner having joined nothing and its wait going on, since said at two seconds it left a join that ended inside ten to end the window (2026-12-14), and neither a join made again nor another buffer turned to is told to the shell afterwards as a join cut; the wait asks the node nothing and ends no window while a cell he asked for is yet to open, the node answering the newest ask alone and a window ended under his ask being one he was turning from (2026-12-14); no wait runs out while the node is silent or back under five minutes, when it may only not hold the cell yet, the line's sixty seconds then untrue; a join lost whose cell a node that answers holds no more is waited on no longer, and the window ends as that join did, the shell told that end and not a later try's, as it does once a minute has passed with no join that lasted; a node's word that a cell has nothing to join ends no wait, since it says so of a record half written and of a session yet to be held as of one that ended; and a lone window whose join ends as a session's end does after ten seconds waits the minute for it as one among buffers does, the line saying the same, and ends as that join did only then, since ended at once on the node's word it lost him the window of a session that only took up newer tools, which the node says ended as it says of one he quit, so that a session he quits under a lone buffer holds his window a minute on «waiting 60 s for it to begin again» until a going is said as a fact (2026-12-14), the line there saying besides «:q closes», since that minute is the window with nothing else to show and he may not want it, and with the keys the cell's, as they are once he has quit its session by typing to it, naming first the chord that takes them, «Esc, then :q closes», since `:q` typed to a join that is gone closes nothing (2026-12-14), the join made again under a lone window held to run ten seconds before its session is said begun again, since one that fell again inside them ended a join that had run no while with no other buffer to wait for it by, and closed the window under a session that was beginning again, and no window that waits for its session handed to a newer portal installed, however long he has been away, since an update installs one and has sessions take up newer tools together and the portal begun in its place joined a session not yet there (2026-12-14); and a join that ends inside its first ten seconds joined nothing and ends the window at once with its failure said, the ten chosen and not measured; over the list of buffers dd, and d over the rows V selected, unlist as :bd does with nothing asked, where over every other list they close cells after asking; the list of buffers is written at each change to a file of the realm's under the state folder, each buffer with what its cell last said of itself while the node held it, its name, its quest, its session, its machine, when a window last saw it held, when one watched the node let it go and what the node last said became of its session, which is written too as it changes while the file is still this window's list, and the realm's next window opens with each of them, whether the node holds a cell for it or not, numbered anew from one in the order kept as his editor numbers anew the buffers it kept, then the cell it opens on, the window that changed its list last being the one read; a buffer leaves the list by :bd or dd alone, so one the node holds no cell for, as none of his is just after a reboot, is listed under what its cell was last called, since a bare address asked him to remember what it stood for (Joel, 2026-12-10: "have no clue what the session was because its title is gone"), with no mark of a buffer loaded and its row's end saying why it has no cell as far as the window knows, where a cell's says how long ago its turn was: "node silent" while the node isn't answering, "waits to start", "starting again", "not brought back" or "let go" where the node of the session's own machine says what it does about one a restart ended, a restart ending every session of a machine so that one about to be begun again read as one that ended by itself: that it waits to be begun, by that node or by a hand where the node begins none, that beginning it was asked, that it failed, or that the node keeps it no more, each said in place of its end, kept in no file, said by no node of another machine's session, and as nothing said where a node says it in a shape this portal doesn't know, "ended 12 min" where the node says its session has ended and "not reached 3 min" where it says the session's machine can't be reached, which aren't one thing and so aren't one word (Joel, 2026-12-10: "i don't know if it just actually ended or not"), each counted from when the node says so, an end's time being when the session's record last changed and not who ended it or why, which the node doesn't list, and the line, not the row, naming after them the machine not reached ("not reached 3 min on kestrel"), "node back 1 min" for five minutes after it answers again, while its links to other machines are still forming and it may only be yet to hear of the cell, "gone 12 min" from when a window watched the node let it go, or "last seen 3 h" from when one last saw it held where none was watching, its session's end said once on the row under the line once it has stood a minute from the node's word of it, and not while the node says it brings the session back, a machine that starts again ending every session it ran so that each update of his would say every buffer ended minutes before it came back, whichever buffer he is on and never over a note that stands there, by its name and the number that says what it was ("lanes Are Woven ended", ":b 2 says what it was") or by how many where several end together ("2 buffers ended", ":ls lists them"), not again for one the window turned from as its join ended, and told the journal by number, address and name, as is each buffer taken off the list, and as is one said to have ended that the node holds again, which the row says the same way ("Rooms Link began again", "2 buffers began again") where no note stands or the one there is of an end, a session ending and beginning again each time its harness is loaded anew so that the word of its end stood over a session that ran (read in his portal's journal, 2026-12-15), and the row said each in turn, four seconds apart (read there, 2026-12-16), so an end is held from the row until it has stood, the while the session shown is waited for, and one whose session begins again by then is said there not at all, the journal told of both as they come, though an end of another buffer said in the same note as one taken back goes with it, the line's count keeping it from the end itself, since he was told of an end only where he was looking at that very buffer, and of thirteen cells he had looked at that live no more nothing after he left them said they ended or which buffers came and went (his portal's journal, 2026-12-11 to 14; Joel, 2026-12-14: "i had a number of cells that left ostiole … and i have no clue why"), and counted on the line from then, last and muted after the cells that need him and the stuck ones and after the mark of a session stopped ("# 2"), a number with no mark counting nothing he could name, for as long as he hasn't looked at it, a look being a key of his that asks for that buffer and is answered with what it was, whatever the node says became of it, one it let go or wouldn't bring back as one that ended by itself, or his taking it off the list, and listing the buffers being none, as is a key answered that the buffer is waited for, and what the window says of it once that wait is given up, at no key of his; one he was on as it ended is never counted, the window having said so as its join ended, whether the node's word of the end comes before the window turns from it or after, though an end the node puts more than thirty seconds past the end of the join the window turned from is another, its session begun again after the window gave it up and ended behind him, and is said and counted as any, as is one the node says while a join lost is made again, the row there having said that the join ended and nothing of the session; one that begins again is counted no more until it ends anew, the count is absent at nought and gives way with the stuck count on a narrow line, and what he has looked at is kept beside the realm's buffers so that the window he starts next counts none twice, since the row's word of an end is gone at his next key and unseen while he types to a cell; it has no session watched, opens nothing on Return or by its address or number, which the line says by its name and the same words ("no cell: Gate on a Room"), with the node's own why after what it says of one it won't bring back ("not brought back: its start was refused, and it isn't asked again until this machine restarts"), but for one asked for while the node is silent or back under five minutes, or while it says the session waits or is starting again, which is waited for ("Gate on a Room isn't up yet", "opens when it is", or in that place the node's why for one it says is to come; Joel, 2026-12-10, after a restart: "from the portal I could not load the buffers with them at all, i got an error") and opened once the node holds it only while he is on the cell he asked from with the keys the window's, as a cell he started is, and else said up with the number that opens it ("Gate on a Room is up", ":b 3 opens it"), as one is that comes up only after those five minutes, ]b and [b waiting for the next where no other buffer is up, Escape pressed with the keys the window's calling the wait off, one still not up once the node has been back five minutes waited for no more and said by the words above, but for one the node says waits or is starting again, which is waited for as long as it says so, and one waited for at a time, the last asked for, kept in no file and by no window opened after the node came back, which the node doesn't tell when it started, is said to run on by nothing that deletes it, is asked after by a list of the node's sessions cut to how each stands, which outlive their cells, on a thread of its own as the list of buffers changes, once every ten minutes, as :ls is floated a minute or more after the last and each minute while the node says one of them waits or is starting again, and never while every buffer has its cell or the node is silent, a session the node lists no more keeping what was last said of it since an end is for good, and is listed as its cell again at the number it had once the node holds it, while one no window has seen held since such things were kept is called gone under its address; a buffer is its session's, whatever address the node holds that under, so one whose address the node lets go while it holds that buffer's session under another is at that address from then, with its number and its place, rather than read as gone beside a session that lives (Joel, 2026-12-11: "the portal needs to be able to cope with name changes"), the window staying on it where it's the cell shown and joining nothing again, and where that address is a buffer already the two are one and the one left behind is taken off; each that opens a cell leaves the keys the window's and takes away the finder's list it was said over, where one that opens none leaves that list up and says why, as his editor's list stays under an error, and one that names the buffer already shown leaves the list for it; ]b and [b in normal are :bn and :bp, as his editor's are, and pressed again go on past a buffer that couldn't be opened as those do, and Ctrl+^, which some terminals say as Ctrl+6, is the cell shown before, or after a count the buffer of that number, over the finder's list as in normal. Tab on the command line writes the next thing that could finish the word its caret stands after and Shift+Tab the one before, round either end, as his editor's menu does, what follows the caret staying as it was and the rows standing over that word wherever in the line it is (his Neovim 0.12.6, asked on 2026-12-11, does each), Ctrl+N and Ctrl+P being the same two once something is typed or written, since on an empty line, and from one of them on until any other key, they go back and on through every line he ran, as in his editor, where Up and Down go through those that begin as the line did up to its caret when the first was pressed, past the newest of which is that much of the line, on the search line too, each line Return was pressed on kept, one that was refused too and one he left with Escape or Ctrl+C, as his editor keeps what he typed and thought better of, a line kept again kept once as the newest and a hundred at most (Joel, 2026-12-10: "we should have an Ex history like vi has"), each written as it's kept to a file of the realm's under the state folder which he alone can read and the realm's next window opens with (Joel, 2026-12-10: "so I can use solid vi motions in it and history"), read once as a window opens so that what another runs meanwhile is in the next, and kept only while the window lives where there's no realm or state folder, a line begun with a space kept out of the file, as his shell keeps one out of its own, and his to go back to while the window lives, as is the line a sprout so typed goes on to, and what he sought on / and ? kept the same way in a file of its own beside that one, with no rule for a space, and gone back through by the same keys there, which seek what they write as typing does: a command's whole name while the name is typed, and after :e a cell, or after :b or :bd a buffer, those whose address starts with what's typed, then those whose name starts with it, then those whose name holds it, each lot as the list of every cell has it at the first Tab, or for buffers by number, so Tab's first is the cell Return alone would open wherever that's one cell, each written by its address, which names one cell for certain, with its name and which of them it is at the line's right, which of them going first where the window is narrow and then the name's end; Ctrl+Y keeps what's written, or writes the first where nothing is yet, Ctrl+E puts the line back as typed, and any other key takes what's written as typed. What could finish the line is listed over it as he types, before any Tab, as his editor lists its suggestions (Joel, 2026-12-11: "i also want Ex mode completions and junk to mimic neovim more"; his Neovim's command line lists as he types too, by nvim-cmp): a float over the portal's line, which it leaves whole, on the floats' shade with a step of it round its words, its words over the word they finish, a row each, the word a key of the menu's writes and after it, muted, what a command does or what a cell is called, as many rows as the window has over the line and ten at most, following the chosen one past those, none chosen until Tab or another key of the menu's writes one, whose row is then on the selection's colour; in each row the letters he typed that found it are lit, in the strong ink and on the chosen row bold in the selection's own, at the start of the row's word or else where they first read in what's said of it, whatever their case, as his editor's menu draws what matched (Joel, 2026-12-11: "i want things to look even more how my neovim setup is done"), a row found another way lighting nothing; it lists the commands a name being typed could be, and after :e, :b or :bd the cells or buffers that fit what's typed, asked of the window at each letter and shown only while the line still reads as it did when they were asked for; nothing on a bare colon, for a place (Joel, 2026-12-11: "there was no completion help of any sort, i was flying blinkd") those the node lists that fit what's typed at the line's end, asked of the node off the keys' thread, the line saying where none is listed that no place matches what's typed or why the node's places couldn't be read, which stays under the next letter until its own answer comes, and a read that failed told again to each letter of the next ten seconds with the node not asked, though Tab asks it anew, and nothing where the window has no row over the line for one. A paste onto the command line is typed there as far as its first line, as one into the finder is. A command or a search longer than the row is followed to its end, the caret on the row's last square and an ellipsis where its start is off the row, since one cut at the row's width hid the words he was typing (Joel, 2026-12-10: "the Ex line didn't scroll as I was typing so there was no way to see it all"); his editor wraps such a line onto a row more, which the window's one line doesn't yet, and nothing moves the caret back along what's typed. What follows a command that takes nothing is said in Vim's words and nothing is run. The terminal's title opens with the theme's mark for the portal and a space, then what the cell's program titles itself, which until it says so is the title the node holds for the cell, pi's letter and its folder with it, or the cell's name where the node holds none, from the moment the window opens, and the terminal's own title is back when it closes; a terminal slow to take a frame, as one over a thin link is, holds no key of his behind it, the next frame not drawn until that one is taken and showing all he did meanwhile, and the window closes on what's left of a frame rather than after it, what he copied last written all the same; by that mark at the title's start the launcher knows a terminal the portal runs in, and Shortcuts leads with the portal's keys there, which are one file the key map and the portal both read, and dictation reads the title from past the mark and its space, so what's said over a portal is typed as the program in its cell takes it. Space is the leader in Normal and waits for its verb; once it has waited a fifth of a second, as his editor's list of keys does, a float in the window's middle names each key in the accent with its verb and what the verb does, on the floats' shade with the cell on every side as the finder is, giving up what each does in a narrow window, and in a window with no room for it the row under the line says each key and its verb, whole or not at all: f floats the finder, n opens the next cell that needs Joel, the one that has waited on him next longest after this one, those whose sessions say no time last and by name, an order that holds still whatever turns are taken, and round again, from a cell that needs him no more the one that has waited longest, or where none says a time the next after its place by name, going on past one that couldn't be opened where it's pressed again with nothing done between, b opens the cell shown before this one, so it goes between two as an editor's alternate buffer does, w closes, and ? floats the finder on Keys with the keys the list's, as F1 does in Normal and :help or :h on the command line, where what follows the command's name is typed over the list, and i waits for one key more, as the group of keys for his editor's own insides does there (his journal of 11 and 12 December 2026 held "Space i not here" five times): n shows what the line said before, the page :messages shows, and k every key as ? does, its float naming the two once it has waited as long as the leader's, and any other key is said not to be here with the two named; the leader's n and b leave the keys with the window, as an editor keeps its mode from one buffer to the next, so either pressed again goes on and nothing typed reaches a cell before i, a or Return gives it the keys; a verb with no cell to open says so and asks the node nothing, and next says there is no word on who needs him where the node isn't answering. In the finder, typing narrows the cells to those whose name or address holds every word, what needs Joel listed first, the cell that has waited on him longest at their head, two that began to wait together by name and one whose session says no time after, each such row saying how long before its address ("2 h", in the launcher's units, or "not read yet" until the node says), so the first row is the cell a bare portal opens on where any needs him, Tab's first offer and where next goes from a cell that needs him no more; then every other cell by the turn it took last, the newest first however each stands, each such row saying how long ago that turn was where a wait would stand ("12 min", "3 h", as of now, though the row keeps its place), so the order explains itself (Joel's steward, 2026-12-09: "each row says how long ago its cell's turn was"), a cell whose machine the node can't reach saying "out of reach" there instead, turn or none, and wearing the mark of one stopped, muted, since the age of a turn says nothing of a cell that nothing said to it reaches, and a quest standing so over a cell that says nothing or sleeps and under any that is reached, one that has said no turn after those and a dormant one after all, since a stuck cell untouched for hours listed over one he was just in read as no order (Joel, 2026-12-09: "the ordering of things doesn't make a lot of sense"), in the order they had when the list floated or was last typed into, so cells taking turns move nothing under his eye; Down, Ctrl+N or Ctrl+J and Up, Ctrl+P or Ctrl+K move the choice; Return opens the chosen cell in the window's place, the cell left running on and the terminal's title following the cell, and until the node has said how it's joined every key is taken for nothing but Escape, under Shift too, which leaves it unopened and is said beside the cell being opened; it opens with the keys the window's, as every cell does, so what's typed or pasted ahead reaches neither the cell being left nor one not yet read, and neither does what's typed on from it once the node has answered, until half a second passes with no key; the key that asked, still held as the cell appears, types nothing into it and gives it no keys, and Return, a paste or Escape read in the half second after it has is taken for nothing, with what's typed on from that Escape, while the keys that take the keys from a cell do so whenever they're read; a paste is typed as far as its first line; Escape stops the typing, as Ctrl+C does, and the list is then moved through as his editor moves a cursor: j and k after a count where one is typed, g g and G to its ends or to the row a count names, Ctrl+D, Ctrl+U, Ctrl+F and Ctrl+B by half pages and pages, a count before the first two being that many rows and before the last two that many pages, and n and N from one cell to the next round its ends, said as a search going round is; i, a, I and A take the typing up where it stopped, / and ? find afresh, and Return opens; its rows are copied as his editor copies whole lines, y y the chosen row or as many from it as a count before it says, Y the same since a row has no letters for it to stop short of, and V, or v since a row has no letters to choose among, selecting from the chosen row as the choice moves until y, Y or Ctrl+C copies what's selected, either key again or Escape ending it, each row going to his clipboard as it reads, its name and what its end says, and lit a moment as what he yanks in his editor is, the line saying how many lines are selected and, past two, how many were yanked, and g v selecting again the rows last selected in that list, from the row the selection began on to the one it ended on, with nothing the list holds changed; its cells are closed as his editor deletes whole lines, d d the chosen row's or those of as many rows from it as a count before it says, and d those of the rows selected, and neither key closes anything: the line asks once, naming the cell or how many, what stays (its worktree and branch, or its folder) and that a turn under way is cut short or the cell still needs him, and only the next key answers, Return closing the cells the node named on those rows when it was asked, by the steer his launcher's Close sends, Escape keeping them and any other key keeping them too and doing what it always does; the line then says the cell is closing, and once the node says it has ended its row goes and the line says it closed; an ask about several names none, so it is let go, nothing closed, once the list lays other cells on the rows it was asked over; a node that refuses is said in its words and one that didn't answer as may not have closed; a row that is no cell has nothing to close; a dot asks again as the last close asked, as his editor's does its last change again, from the chosen row and over as many rows as that close took or as the count before it says, closing nothing until Return, and is no key over rows selected; u takes the last close back whole, as his editor's u takes back one change, u again the close before it, and a count before u as many closes at once as it says or every one kept where that is fewer, none handed over while a cell of any of them hasn't ended, of the twenty this window keeps through every list and every finder floated in it: once every cell of it has ended, the desktop's shell is handed each one's session and the folder it worked in, read from the node just before it was closed, by the door the harness hands the sessions it restores over by, each with the word that it opens no window of its own, so each comes back where it left off, held, and its row returns once it runs, which the line says in those words, then that it is back; before they have ended the line says so and u waits; one that ran under a fence is handed over with that fence as what it starts with again, so it never comes back looser than it ran, and one whose record names no fence, not even that it ran under none, isn't handed over and is said so; a cell that ran on another machine isn't reopened and is said with why, a shell that refuses or doesn't answer is said in its words and u asks it again, but for a cell the node holds again by then, a cell that came back another way is dropped from what u brings back; - there goes out a level, as it goes up a folder in his file buffer, to a list titled Portal that names each thing the finder lists with how many rows it holds, the choice on the one he left and over it what he typed there before he went in, where - again says nothing is further out and changes nothing, typing narrows by title and Return goes in with nothing typed, the keys staying the prompt's where he pressed it there and the list's otherwise: to every cell, to Quests, to Receptors, to Said, to Outline, to Search, to Needs you, to Changed, or to Keys; Changed is the cells a window of the realm's has shown that have taken a turn since, in the order the first list has them, the cell shown now never among them nor one no window has shown, by the turn each had last taken while it was last before him, which the portal keeps in a file of the realm's under the state folder since the node says nothing of what he has seen, and a cell among them he asks for, from any list, that has nothing to join is seen at that, for its record stands a day past its end and no window can show it; Quests has a row for each quest a cell says it works on, called what most of its cells are called and, where as many go by each of several names, what the first of them listed is, found by its name, its id or the name or address of a cell of its, marked as the worst of them stands and ending in how many it has, in the order the first of each quest's cells take in the first list, its preview saying its id and its first cells, and Return on one goes in again, to that quest's cells under its name, cut where it's long to leave the count its squares, where a word typed is looked for across what those cells say as Search looks across every cell's, the lines that hold it under the cell that says them beside the cells that go by it, a cell found by what it goes by unfolding nothing it says, no line listed until one is typed, a word that finds nothing before the node lists them said to have been looked for in what the cells go by alone, and the title then counts every row a word could find there, from where - comes out onto its row with what he typed over the quests; Receptors has a row for each receptor the node keeps among its cells, named by its source and its machine and found by that name or by how it stands, marked as a cell that stands so is, one that fails as a stuck cell and one that is off as a dormant one, those that fail first and then those that are off, ending in what it brought in today and how much of that is to him, its preview saying how it stands, its machine, those counts and this hour's and how many units cells want of it, in the node's own words and never what it read, and Return on one says it has nothing to open and changes nothing; Said is what he said to cells from outside their windows, as the node on this machine keeps it, the newest first, each row marked by what became of it and ending in how long ago he said it and the cell it went to, its preview saying that cell, what became of it and his words whole as far as three lines hold, and Return on one opens the cell it went to; Search is what every cell says of itself, as one answer under the cells that say it: a row for each cell that says or was told something, in the order the first list has them, and under it the lines its session keeps above its prompt, what it asks him and what its session says it did, its commits, pushes and changes proposed and merged, the newest first and the latest three alone until a word is typed, read from the node's list of its sessions cut to those lines and what each did as he goes in and again as its cells change under it, with no word of the node's added, and last what he said to it from outside its window as the list of what he said holds it, the last thing alone until a word is typed, and then what it murmured in its quest's web over the last day, a row called by the node's word for it, read from the node's list of that kind beside its sessions, ordered by when each says it was said, and none where the node holds no such kind, the last alone too until a word is typed, and until the node has listed them no cell is a row and it says no lines have come, whatever is typed; what's typed keeps the lines that hold every word of it, in themselves as their rows read, what a line is called with what it says, or in the name, the address or the quest's name of their cell, so a quest's name with a word looks that word up across the cells of that quest, and Return on a cell's row or on a line opens that cell; a word typed is looked up too in what he typed to each cell and what its model wrote back, read from the log pi keeps of the cell's session on this machine and from those a rollover's record in it says it carries on from, a fork read alone, each line of theirs a row under its cell after what the cell says, called `you typed` or `wrote`, the newest first and at most twenty a cell, with one row more that counts the older ones that hold the word; a line of theirs answers where it holds a word typed and every other is in it or in what its cell goes by, so a cell's name alone lists nothing it wrote, and nothing typed lists none; only their words are read, never what a tool printed or was called with, what the model thought or what the harness, the machine or a peer agent said in his place, a skill's page read as the line he typed for it, each held to one printable line cut at four hundred squares, the newest half megabyte of a session kept in the window alone and written nowhere; the logs are read on a thread of their own as the search or a quest's cells are gone in to and as the node's cells change, what is read by then found meanwhile, a log found by its session's id in its file's name in pi's sessions folder or a folder of it and never by a path the node or a log names, opened only as a plain file with no link followed and no pipe waited on, a session that two cells name read for neither, and a cell that runs on another machine has none here: what it wrote is asked of the node once a word is typed over the search or a quest's cells and has stood a fifth of a second, a `recall` of the words typed, eight at most and none over 64 characters, and of 64 sessions an ask, which the node answers only his own login and hands to a reader on the machine that holds the log, whose answer is the newest twenty lines of each session that hold the words and how many older ones do; each is held as a line read here is and found again here by the same rule, so no line shows that doesn't hold what is typed now, the row that counts the older ones stands in the oldest line's place while what was asked is still what is typed, and what a log here holds stands before what the node says of the same session; a node from before the word is asked once and no more while the window is open, and one that refuses, doesn't answer or says a session unread leaves that cell with no row of what it wrote; a line chosen is said whole beside the list under its cell's name and standing, where its row had room for its start alone, its words run on under their own start down the preview's three rows and cut at the third's end; a line at the head of a page ends in its cell's address, and a choice whose line goes falls to its cell's row and to no other cell's; Outline is the parts the screen of the cell shown falls into, with all that scrolled off it, which g O floats the finder on from Normal with the keys the list's, as his editor lists a page's headings: what the cell wrote on its plain ground a row each by its first line, and the boxes between, which a session draws what it was told and what its tools did in, one row together said as his editor says a closed fold but for its count, which is as wide as it is, the choice on the part he stands in however he came to the list, what's typed finding the parts that hold it in any line, the preview a part's own lines from the first that does, and Return putting the list away and going to that line where it is by then, the view going after it as his editor's goes after a jump (not at all where the line is shown, and by the middle where it's far off), or listing the parts anew and saying the screen changed where that part is there no more, and in the cell's own view `]]` and `[[` go to the first line of the next part and of the one he's in and then the one before, as many parts on as a count says and the view after as it goes for Return, selecting while he selects, with the screen's last line past the last part and its first past the first, and `zt`, `zz` and `zb` put the cursor's line first, in the middle and last in view but for that margin, or after a count the line of that number, the cursor taken to it and to the last line where the count is past it, as near that row as the screen's oldest line lets it be, and past its newest as his editor's window goes past a buffer's end: `zt` and `zz` on a line near the end, a line on at Ctrl+E and a screen on at Ctrl+F leave rows of nothing under the cell's last line, as far as that line on the first row, which G leaves there and which is the last the cell wrote on whatever rows of the screen are under it, the lines the cell adds fill before they take the view on or back, a cell that clears its lines, turns to its other screen or is made another size is shown with none, and `zb`, Ctrl+Y, Ctrl+B and a cursor gone up into the margin fill again, each held to what his Neovim's window answered; `zc`, `zo` and `za` close, open and turn about the fold the cursor is in, which is a box of a run of more than one and from that box's closed row the run, as his editor's do to one fold nested in another, a run opened onto its boxes each as it was and a line landed on opening its run and its box and no other, and `zM` and `zR` every one and those yet to come: closed, a run is one row where it stood, said as his editor says a closed fold in the theme's muted ink with the rows under it drawn up, or those over it drawn down where the view is on the cell's newest so that it's followed still, the view put, paged and kept to his margin by the rows it shows and held on them while the cell writes unless he's on its last line, `j` and `k` go over it as one line, a selection that starts or ends in it holds it whole, lit from edge to edge and copied whole as his editor's is, a key that goes along its line and a search that lands in it open it, the keys off a fold say `No fold found`, and a cell that has the keys is shown its screen as it drew it; Needs you is the cells that need him in the order they head the first list in, each name cut to twenty-four squares and followed, every row's from one column, by what its cell asks him as the node says it in a line, cut at a word where the row is narrow and given up for the name alone under eight squares, the address standing after it only where the whole of it is said, and an empty list saying no cell needs you; Keys is every key the portal takes, read from the one file the key map reads too, so the list can say nothing the keys don't do: a row for each place keys work in, in that file's words and ending in how many it lists, and set in under it a row for each key, its chord and then what it does, every row's from one column, cut at the row's end and said whole in the preview under its chord and where it works, a key at the head of a page ending in its place, the choice on the first place however he came, what's typed finding keys by chord, by what they do or by where they work, each under its place still, and Return opening nothing and pressing no key, which the line says with where that key is pressed; Escape there cancels a waiting key or a count and closes nothing, as it closes nothing of his, and the finder is closed by Z Z or by :q on a command line that stands over the list, which leaves the window on its cell. Nothing is behind it yet. Unfinished: a cell opened as its record pours down the window as it opens, where `:Record`'s page is written the once, has no part for `]]` and `[[` to go by, and where its node never saw his own login ask for pi's screen its session takes no move and says nothing of one, so the line says no more than that it was asked; and no command of a window started without `PORTAL_SPROUTS_SCREEN=none` starts a session with no screen of pi's; a look's note, said as he comes to its cell, stands over what the cell asks and the key that types; a window left by Escape on a session that ended says that it ended on its line alone, which his next key clears, and a session asked for again from there is asked of its node once and no more where the node says only that nothing joins it yet; a turn held for a node that isn't answering has no end but the node's word or his Escape and hears no other key of his meanwhile, asks once each second with no pause that lengthens, every window held on that node asking so with no spread and so all within the second it is back, leaves the journal no line of how long it was held or how it ended, and has its buffer struck as refused where a node just back says it holds no session yet; a selection is by letters or by lines and never by block, and is selected again by g v only until the window changes size, and reaches his clipboard only where the window's terminal grants a program its clipboard; an end he watched is counted where he left its buffer by a key of his, or started the portal again, before the node's word of that end came, or where the node's clock runs over thirty seconds ahead of this machine's; the finder lists cells, those that need him and the quests they work on the receptors and what he said from outside a cell, not what he typed inside one, lists under no quest a cell that says none, names a quest by its cells since it asks the node for no quest's own title, says of no quest which orchestrator it sits under, cuts in its middle a word, a path or a link longer than the preview is wide where it says a line whole, marks no letter it matched, and on a terminal with no theme has no shade of its own, where the line under the cell has none either and is bare words a square in; its list takes no leader, so Space w closes nothing there and neither Space ? nor F1 lists the keys, which :help does, a key's row runs nothing, and the list is searched by nothing but what was typed; a join that fails once a cell has been opened in the window's place closes the window, and so does the join of a cell opened with none named, which is then picked again the next time; asked to hold, the portal's own breaking on the thread that holds the window isn't held, so the launcher's window goes with what it said; a finder a window had no room for as it opened isn't floated once the window grows; the leader's other verbs, back keeping the join it left rather than joining anew, the half second counted from the cell's first frame rather than the node's answer, a run opened or closed with every box in it at once as `zO` and `zC` do, folds kept from one join of a cell to the next, the cell's own view narrowed to what changed or what waits on him, the search across what cells on other machines wrote and what their peers said to them, a line a cell wrote said by when or gone to inside its cell, a murmur said by when or by the quest it was in, and the rest of a list edited as a buffer, a closed cell brought back on another machine it ran on, and a command's range over rows selected; a search's pattern is a regular expression as Rust writes one and not as Vim does, so a word, a path or a figure finds what it would there and Vim's own marks for a word's ends don't; a count before / or ? is let go, his own key that puts a search out (Space s c) isn't taken, since the leader here takes one letter, the command line takes no count, its Tab finishes nothing but a command's name, the cell after :e, :b or :bd and the place a sprout asks for or names, and ge and gE aren't taken; a count before a fold's key (zc, zo or za) is let go, where Vim's goes that many folds deep, and gg and G take the block to a line's first letter where his editor keeps its column, and on a screen of six rows Ctrl+B from its first screenful leaves the cursor a line from where his editor's would, and a search typed from a window past the end that finds its word over what's shown fills the window, and leaves it filled when it's given up where Vim puts the window back, and g before j, k, 0 or $ is said not to be here where Vim moves by a wrapped row; a picture a cell draws by kitty's graphics, a link's address and the mouse don't pass; the cell's lane waits on the node saying it; Shortcuts lists the portal's keys in place of those of the program in its cell, though that program has every key but those that take them; Alt+n is a shell's search of its history, which a shell in a cell gives up; on a terminal without kitty's keyboard protocol Alt+n and Escape followed at once by n are the same two bytes, so there the chord can be read where Escape then n was typed into a cell, and can reach the cell as those two keys where it arrives in two reads; whether Option+n on the Mac reaches the portal as Alt+n hasn't been tried; a portal's row in Windows opens its name with the mark its glyph already says; dealing with a notice that names a session's window by its title doesn't find a portal showing that session; a portal open while the theme's mark for it changes keeps the mark it opened with, and is read as a terminal of no portal until it's opened again | nothing | while the keys are the cell's, the chord to Normal, leaving the mode and the counts; once he has them, how far back; then, whoever has them, the stuck count, then the count that needs Joel; which match or how much is selected outlasts the counts and then goes whole, no count said in its place; a note with no room beside it is said in its fewest words without it, whichever key wrote the note; the mode never goes; words in the counts' place, a note or a node gone silent, go to their fewest and then whole, never drawn over the mode, and a note with no room even so is cut at a whole word, since what he typed may make one longer than any line, down to a dozen squares, short of which the line reads as it does with none; under two rows the cell has the window whole; the finder gives up its preview, then rows of its list, and in a window with no room for one row of list isn't floated, which the line says; what gives way goes without a trace |

Where a surface can't take the design (web pages in a browser, a chat app's
messages), the row says so, and what's themed is what can be reached. The
firmware's setup screens and its own boot and update menus are the firmware's,
and stay outside.

## Adding a Program

Whatever is added later goes through the same questions before it's
considered done:

- Does it take the theme, or at least follow the dark preference?
- Do its notifications go through the desktop, so do not disturb covers them?
- Are its keys in the map without a clash, and is its palette in the map too?
- Does it repeat a fact another surface owns, and can that be turned off?
- Can it show a secret, and if so, is it blocked out of screen shares?
- Does it start, draw and idle within the budgets?

A program that fails and can't be fixed is replaced, or written into its row
as an exception with the reason.

## Decisions

What each studio round settled, newest first, with the reason.

- **For You holds four kinds, and no row there holds rows but a
  menu** (2026-12-18, Joel: "the sub-resource types were not
  thought through and are often confusing to me"; O3RDTN's design,
  ruled by VV0WMB). Every entry in For You is one of four kinds and
  wears its kind's mark in place of its source's: an ask, a to-do,
  a look or a notice. It leads with what it asks and names whose it
  is in its note. An ask is named by what is asked, as the agents
  daemon words it, and its note is its session's title; where the
  daemon serves nothing of it, it is named by its session's title
  and the note doesn't say the title again. A to-do keeps its note's
  words and order, its session's title after its leading phrase. A
  look's note is its session's title and what it points at,
  "Session's Title · pull request". A notice's note is the session
  that raised it, and else its program. A look with choices is an
  ask, Sound's offer to choose by ear a to-do, and an answer that
  reached nobody a notice. Agents, To Look At, To Try, To Read,
  Desktop and Slack inside For You, and the cells' heading lines,
  are gone. Needs You is one run: each critical notice unread
  first, the newest first, each an entry of its own; then his own
  by their weight and each session's entries as one block, which
  stands before the first of his own that weighs less than its
  heaviest, what the session asks leading it, and two blocks never
  interleave. Might Interest You is one run, the heaviest first and
  those alike the oldest first, its kinds mixed. No entry changed
  menu. For You's row on Now counts by menu, "3 need you · 2
  important · 14 of interest", a menu holding none left out and
  Later and History never counted; its first figure is Needs You's
  entries and nothing else, the one number the bar, the tray and
  the portal say. With nothing needing him home's Now row says the
  same run less that figure, and short of room of interest gives
  way first, then important. Each figure is its menu's entries, so
  an answer that reached nobody counts among those of interest, a
  figure that differed from the menu he steps into being the
  confusion his line names; the word of 17 December that it counts
  nowhere is narrowed to what needs him: it lifts nothing, rings
  nothing and is none of the first figure, the tray, the bar, the
  portal or the letters. `:filter` offers the four kinds and no
  other, "Asks", "To-Dos", "Looks" and "Notices". A critical
  notice read anywhere leaves Needs You at once, the launcher open
  or not, since it needs him no more; dd clears one, read as
  cleared by him, and ss saves it for later; Now's own Desktop and
  Slack rows stay where they are whatever they hold, and Super+N
  leads to Desktop there. What he took out before crosses the
  change with him: what an older dd on Agents, To Look At, To Try
  or To Read took out is in Later as saved, where he sees each and
  can bring it back, a look he had read staying off his list; and
  each critical notice an older dd on Desktop's or Slack's row hid
  is cleared from For You, none marked read. Known, and wrong: the
  source word `needs-you` names where to-dos come from and not the
  menu Needs You; History's entries wear no kind's mark; a notice's
  note names its program and no channel within it; a critical
  notice stands as a plain row until the notices daemon serves its
  row; a name an older record kept before names said what their
  things say is carried as it is and matches nothing in Later; a
  session's changed title is not read again while For You is held
  open; and past two hundred looks read and still served, the
  oldest is back on his list.
- **dd clears a session's ask, and its session is told**
  (2026-12-18, Joel: "some just hovering over them marks them as
  read"). dd on what a session ends a reply asking him, a question
  or a run stopped for him that offers no answers, and on a look a
  session raised only to show him something, clears it as it clears
  any entry: out of Needs You and every count at once, in History
  with "cleared by you" and when, and back where it stood on u. A
  clear grants nothing and declines nothing, and its session is told
  so by the machine, never as a line he typed: "The person cleared
  this without answering: it is no yes and no no. Go on by a road
  that does not need it. The same thing asked again in other words
  is not new: ask anew only if what you ask changes." It is told
  only as the launcher closes, so u before then tells nothing, and
  the foot says which: "cleared · its session is told as this
  closes · u brings it back" where its session is awake and in
  reach at the press, and "cleared · its session is told once it's
  back · u brings it back" where it isn't. A parked session is not
  woken to be told, and one gone or out of reach is owed the
  telling until it is back. The clear is kept at his side, where
  his saves are, and never let go for room while its ask is served;
  the agents daemon is asked to hold the ask by its hour, again
  while the clear stands, and never to save it. So a cleared ask
  rings for nothing, counts in nothing and is not in Later. It
  comes back by itself only once what it asks is new, by the
  daemon's sum of it, and says "changed since you cleared it" with
  its title at its side. A clear outlasts its session asking other
  things, so the same asked again after stays out. dd on an ask in
  Later clears it from
  there. Three asks are not cleared from here yet, and each says so
  on the foot with the keys that do act, the entry standing: one a
  panel in its session's window holds, a call or a secret asked
  for, or a question asked in the run its session is still on,
  which its ask tool holds there, "only its window answers this";
  one that offers answers, "a
  clear can't close its question from here yet"; and one whose
  session this machine only hears of, "a clear can't reach its
  machine from here yet", each ending on ↵ with the word the
  entry's own Return goes by, or on no ↵ where the entry has none,
  and "ss saves it for later". In Later each says instead "it's
  already kept for later · ss brings it back". In History a cleared
  ask is kept as every entry there is: dd and ss take nothing of
  it. Being at
  a session reads nothing: an ask he saved was back in Needs You
  once his keys had stayed in its session's window, or twelve hours
  on, neither a thing he did to it, and it now stays in Later until
  its session asks something new or he brings it back. One kept
  with nothing it was weighed by, neither a mark nor a sum, is held
  to its name alone until that name is served with the daemon's sum,
  which it takes, so what it asks changing brings it back. dd on
  Agents' own row is refused as on any menu, "dd clears an entry,
  not a menu · ↵ in", and the asks that row held as taken out by dd
  are carried into Later as saved as the shell starts, no session
  told: that press meant out for now, and in Later he sees each and
  can bring it back. Known, and wrong: a session is told by its
  address, so one that takes up its hypha under another address is
  told nothing, and the same thing it asks there is held to be no
  ask he cleared and stands in Needs You as new. The cure is the
  clear and its telling owed to the ask's hypha where its record
  names one, as a kept answer is. Known, and left: the telling
  gives its session a turn, and one that ends that turn asking the
  same in other words is summed as new by the daemon and is back,
  ringing. Known, and left: an ask the agents daemon has not named
  yet gives dd nothing to end, and one cleared is in History only
  once the shell has heard its record.

- **dd clears every entry of For You that is no session's ask**
  (2026-12-18, Joel: "not all things react to a dd"). A to-do, a look,
  a landing to try, a session's notice under its cell, an answer that
  reached nobody, Find Out Why It Isn't Answering, what another source
  gives and Sessions to Reopen each go on dd by Clear It: out of its
  menu and every count at once, kept in History with "cleared by you"
  and when at its side, and back where it stood on u, the foot saying
  "cleared · u brings it back". A clear grants nothing and declines
  nothing. An ending a row brought of its own, as the safe word's
  Resume, Sound's No Thanks and Not Now on Sessions to Reopen, stays an
  act inside the row, where Return still asks before it runs, and the
  foot says what the clear didn't do where his fingers knew dd by it:
  "cleared · nothing resumed", "cleared · not declined". A to-do's
  clear is the to-do daemon's to keep, which tells its owner it was
  cleared and never done; the shell shows the press at once and says
  on the foot when the daemon didn't keep it. Everything else is
  cleared at his side alone, by its name, the newest 500 kept: a look
  with a file is settled as cleared only as the launcher closes, so u
  before then writes nothing, and an answer that reached nobody is
  never asked of the agents daemon, whose record stays. Its Return
  goes to its session. A row whose source's own ending is a clear
  already, as a start that failed, keeps that clear and is in History
  no longer, its source keeping nothing of it. A session's ask is
  cleared as the entry above says.

- **What he saves for later stands in a menu of its own, Later**
  (2026-12-18, Joel: "things like Later are grouped under with no
  indication of something for later"). For You opens on five menus,
  Needs You, Important, Might Interest You, Later and History, and
  ss saves the entry under the cursor for later as dd clears it. An
  entry in Later is muted and says "later" at its side with who
  keeps it there: "later · by you", or what a to-do its owner keeps
  waits for. Its Return is what it was, so an ask is still answered
  from there. A session's ask he saves rings for nothing and counts
  in nothing but Later; its session is told once, by the machine and
  only as the launcher closes, so u before then tells nothing. ss
  on it in Later brings it back to Needs You without a sound, since
  the act was his, and it comes back by itself, sounding as an ask
  does, once its session asks something new. The agents daemon's
  record of what is saved is the truth through a start of the shell:
  where the shell's and the daemon's differ, the ask shows in Later
  and stays silent. The daemon holds 64 at most and the launcher
  says so in its own words, nothing leaving Needs You. Save It for
  Later is what Put It Off became. A to-do he saves is kept by
  the to-do daemon and comes back when its owner says something new,
  or when he brings it back, by u or by ss in Later: his put-off
  leaves what the shell keeps at that press and the daemon is asked
  to drop its own, so the to-do rings for nothing. An entry with
  no record of its own is saved by its name, the newest 500 kept. A
  menu, History's entry and an act inside an entry save nothing, and
  each says why on the foot. The foot names the keys as his fingers
  press them at rest, "dd clear" and "ss later", and singly while a
  count or a selection is pending.

- **A thing is read only by a key whose foot said it would be**
  (2026-12-18, Joel: "interactions with different types are very
  different ... some just hovering over them marks them as read. it is
  all still quite chaotic"). On an entry of For You the foot keeps
  Return with its verb and one word of what comes of it, then dd
  clear, then ss later, whatever the scale: a look reads "open, seen",
  a notice "open, read" or "go to it, read" as its Return does, a cell
  he started and left "go to it, read", and in Later ss reads "back".
  A notice with nothing to open or go to says "open" alone: Return
  steps in among its acts, as on a to-do, and reads nothing.
  Where Return only goes somewhere and ends nothing, it says only
  where: an ask "open", an answer that reached nobody "go to it". Two
  markings made with no key of his are gone. A step into Desktop's or
  Slack's list marks no notice seen: one there is read by Return on
  it, by dd on it or where it lives. The margin's Show Them, and
  Super+N where the machine is set to the list, is a key of his named
  for what it does, so it ends their waiting itself, "show, seen" on
  its foot, and reads none: the margin's count falls and the list's
  doesn't, and one that comes after waits anew. An answer shown under
  a Talk's field is heard by Return on it, picked there, under
  "heard"; shown and left alone, however long, it stays unheard on its
  session's row. Known, and left: opening the Notifications place
  still counts every waiting notice as seen, no foot saying so, since
  with the step cut it is one of the few roads that end their
  waiting; and an answer shown under Disk's talk can't be picked
  there, so it is heard from its session's row.

- **Two of Slack's own titles are known for what they are**
  (2026-12-18). No sound changes by it. Of 675 Slack notices kept
  over three days, 5 came with no
  workspace in their title, so in no shape the daemon knew, and each
  knocked by the rule that a shape not known still sounds. Their
  titles alone were read, a person's name passed on as no more than
  that it was one: three were "Reminder due", and two "<person>
  mentioned you – #<channel>", and the five on his laptop match
  those bytes whole. Both are Slack's fixed words, its format, and
  are read as such; no name of his, of a person or of a channel is
  kept anywhere. A reminder that came due is to him, and two are
  unrelated, so each knocks. A mention Slack says itself is to him,
  and each knocks too: holding it to a conversation's one knock was
  weighed and dropped, since the shell tells a notice read in Slack
  only by a title that names its workspace, so the letter of a
  mention so titled would lie unread after he'd answered it there
  and the same person's next would make no sound, a new ask gone
  silent. The rule for a shape not known stays for what is truly
  unforeseen, and each such notice of a chat program is now said in
  the journal by its id as it comes, heard or held, so the next
  kind Slack sends is counted there and nobody reads a title to
  find it: this one took two alarms worded too wide before it was
  read. The journal says as well what the shell's word of each
  knock marked, by the id it named: that conversation on the notice
  named, on the one that took its place, or nothing, as it's of no
  conversation or none of it lies open and unread. A mark goes as
  its notice is read and often lies on another than the one named,
  so the notices kept couldn't show afterwards whether the shell's
  word had come, and a rule made to catch its loss was taken out
  for that. Known wrong: that a reminder due is one he set, or one
  set for him by name, and no workflow's post is read from Slack's
  title alone and unproven beyond it; a second reminder that comes
  while the first's card lies open takes that card, as any two
  under one title do, so both knock, the card says two and shows
  the newer, and the first lies in History as read; a mention's
  title is matched with Slack's en dash, a `#` and no space after
  it, so one worded otherwise is a shape not known, which knocks
  the same and is said; one of a shape not known that is said
  again in place, or that happens to begin as a direct message's
  or a channel's title does, is not said; the three journal lines
  are printed by no case; and no machine has run it.
- **A bot Slack's daemon knew stays known while it learns them
  again** (2026-12-17). With no bot typed, a boot left every bot's
  direct message knocking: Slack's daemon keeps the bots it learned
  in the runtime folder, which a boot clears, and names them again a
  few conversations a round. The notices daemon already keeps what
  it was last told, so Slack's daemon now says with its bots whether
  its rounds are still naming the conversations he's read
  (`learning`), and while it is, each bot the notices daemon held
  stands beside those said now: a list still filling isn't one a bot
  left. Once every conversation is named the bots are those it
  says, so one it let go is a person again. A bot a person goes by
  the name of is said too (`notBots`) and stands through no
  learning: a person silenced costs more than a bot that knocks. A
  conversation Slack won't name however often it's asked, as one
  since deleted, is asked once a run and no more, so it holds up
  neither those behind it nor the learning's end; and the notices
  daemon asks again within a minute while the learning lasts. Known
  wrong: a
  bot that stands is let go only once some run of Slack's daemon
  says it's done, so while Slack is too busy or out of reach for a
  conversation's name, or pi is signed out, one that left Slack
  stays one of the many, through a restart of either daemon too; a
  bot whose direct message he never read, or Slack won't name, is
  learned by no round after a boot, so it's let go as the learning
  ends and knocks once, at its next message, before a round names
  it; a person named after the bot whose name they took is held as
  it until a round names them; the learning is said done at the
  first round with none left to name and for the rest of the run,
  so a listing Slack answered short would end it early, and each
  bot not yet named would knock until a round named it; and a bot
  he first hears from after a boot knocks until a round names it,
  as before.
- **Nothing about Joel's Slack is typed** (2026-12-17). A machine
  could still give his names, the bots that write to him and the
  channels he set to every message, held together with what Slack's
  daemon reads that he set there. He had asked why any were typed
  (2026-12-15). The read held on his laptop over a day: eleven
  starts of the notices daemon, each told what he set within five
  seconds, none refused, and no notice of Slack's came inside those
  seconds. It held both names typed and all three bots typed. Of
  the seven channels typed, none was among the four Slack holds at
  every message and unmuted, and Slack holds no other word for a
  channel than every message, mentions, nothing or none at all, so
  each of the seven is one Slack tells him no plain post of: the
  list was typed from a guess. It moved one notice of 78 in the
  day, a post naming nobody that Slack still told him of, from one
  that knocks to one counted. So the three options are gone, and
  `addressed` says only whether a program's notices are judged by
  who he is in it, which a home must name a daemon to ask for
  (`posted`): one judged so with nobody to ask would knock at its
  every notice for good, so it's refused as it builds. With no
  typed names under it, a start that knew nothing would have every
  thread's reply and bot's message knock, for the seconds until the
  daemon answered and for as long as it couldn't, as while pi is
  signed out of Slack. So the notices daemon keeps what Slack's
  daemon last said in its state folder, beside the history that
  already holds each notice's words, and judges by it from its
  start. Known wrong: before the first reading on a machine, or
  where what was kept doesn't read, nothing is known of him, so a
  thread's reply and a bot's message knock as a mention and a
  person's do, and a channel's plain notice that knocks so spends
  the channel's one knock, leaving a mention there within the half
  hour silent while it lies unread. After a boot Slack's daemon has
  forgotten its bots, which it keeps in the runtime folder, and a
  bot's message knocked until a round named it again (cured in the
  entry above); three bots were typed before. A mention
  by a group's handle inside a reply the daemon doesn't find, or
  with no other word, can no longer be cured by typing the handle.
  The read is of the one workspace pi is signed in to, and no
  machine can say what he goes by in another; his laptop's notices
  are of one. A post naming nobody that Slack tells him of in a
  channel he didn't set to every message now knocks once its daemon
  says it was a post, as any other channel's does; and why Slack
  tells him of such a post is still unread, which its daemon's line
  for each will say.
- **A notice that says the machine is about to stop knocks**
  (2026-12-17). Joel was told another program sounds only when the
  machine is about to stop, its battery running out or its disk
  full. As built such a notice was his kind needs and lay as a
  letter with no sound, so a battery ran out in silence. A critical
  notice from a sender the machine lists as saying so (`stopping`
  in senders.json) now chimes where its card would show, and the
  shell makes its soft knock for it as for a message to him: no new
  sound and no new word. The battery says it's low and then, in
  place, that it's critical, and the disk guard says its one notice
  again in place too, so one that turns critical in place is judged
  to chime as well, and the daemon raises it at that turn, since
  the shell knocks for one said in place only as it's raised and
  the disk guard raises nothing. Such a sender's turn begins as it
  first says so and ends only as the sender says less or takes its
  notice back, the disk having room again or the battery charging.
  His putting the card away ends none: he knows, and the disk is as
  full as it was (nothing rings again unless what it asks changed).
  A turn knocks once, as it begins. Said again while it holds, a
  percent counted down or the disk guard's next pass, it knocks for
  nothing, and so does the card he put away when the guard says it
  anew a minute on. A turn begun inside ten minutes of its sender's
  last knock only wavered, as a battery does at its threshold, and
  is silent; one begun while its sender's level held it from the
  screen stays silent once that lifts. The battery's notice is the
  shell's, which takes it back only while its card is open, so a
  turn also ends once its sender has said nothing for an hour: the
  machine waking at a critical charge would else be silent, inside
  a turn nobody ended. The journal says each one silent for coming
  inside a turn or for wavering, by its notice's number. It stands
  outside a conversation's one knock, as every critical one does.
  It is held as a message is, at his word ("under any of those we should be silent", 2026-12-11):
  under Do Not Disturb, his away mark, his locked screen or an hour
  of still keys it makes no sound then or after, its card standing
  and the journal saying the knock was held and why, and in a call
  it knocks once as the call ends. Known wrong: the battery's turn
  is raised by the daemon and then by the shell a moment later,
  which only the shell's two seconds between knocks make one
  sound; a machine about to stop while he's away from it tells him
  nothing he can hear; a turn the shell wasn't running to hear is
  knocked for by nothing after; one that eases and truly turns
  again inside the ten minutes is silent for its length; a sender
  an hour silent inside its turn knocks again at its next telling;
  the daemon starting again forgets every turn, so the next said
  anew knocks; the disk guard's freezing what fills a disk is said
  over its notice still critical, so it is no turn and silent, as
  it was; any program that signs itself as one of these senders
  can knock once in ten minutes; and no battery ran down nor disk
  filled on a machine to show it.
- **A notices history set aside gives none of its ids again**
  (2026-12-17). A history that doesn't read is set aside and the
  daemon starts with none, and it began its ids at one again. The
  shell lives on through that, and where it still held a notice
  open under an id from before and came back on the socket after
  the new one was laid, it took the new notice for the one it held:
  no knock, no letter, nothing said to have come, which a test of
  the desktop met as a notice the shell never reported. The ids now
  begin at the seconds since 2026 began as the history was set
  aside, which is past any it gave, and the journal's line of the
  setting aside says the number. The second rather than a count
  kept in a file of its own, since that file is one more thing to
  tear, and rather than what can be read out of the torn one, since
  an empty file says nothing. Counted from 2026, before which the
  daemon gave no id, and no further than a signed number holds,
  since the shell's arrival line keeps an id as one and a sender's
  library may. A history torn into bytes that are no text is set
  aside as any other, where the daemon refused to start over it.
  The shell is to be mended too, so that a notice whose arrival
  time differs under an id it holds is one that came; that is not
  in the tree yet. Known wrong: a history that gave more than a
  notice a second since 2026 began, or one set aside while the
  clock stands before then, can still give an id twice; so can a
  daemon killed between setting a history aside and writing the
  one begun again, a moment at its start, and a history taken away
  by a hand, each counting from one as it did; from 2094 a setting
  aside counts from one again; and the ids after are eight digits
  long in the journal.
- **An answer of his outlasts a start of the agents daemon**
  (2026-12-16). An answer he gave a session that couldn't be reached
  was held in the daemon's memory alone, since the file of the asks
  kept is one a program he runs may write. The daemon started six
  times that day, and each start put every such ask back on his list
  saying he had answered before, for him to answer twice. The daemon
  now hands those answers at each change to its service manager as a
  sealed memory file, which the manager takes from the daemon's main
  process alone and hands back to the daemon it starts next. An
  answer is given back only to the ask it was given, by its
  session's address, its want, the sum of what it said and the count
  of its raising; one that matches none is dropped and said in the
  journal, never shown. So a start inside his login shows nothing
  again: no row, no line, no bell. A file was turned down because
  anything he runs could write an answer in his name. The manager's
  store ends with his login, so past a log-out or a reboot the ask
  still comes back saying when he answered; keeping it across those
  needs a keeper outside his login and is not built.
- **What came in a call knocks once as the call ends** (2026-12-16,
  at Joel's word the day before, "silence the bell in calls for
  sure"). A message that came while he was in a call made no sound
  and none after: the shell played a knock through the calls
  program, which swallowed it where a call was on, and a knock held
  is never made later, so he left a call to letters nothing had told
  him of. The shell now holds the knock itself while a call is heard
  on this machine, by the file the arrival line holds a card by
  (`CallHeard.qml`), and asks the calls program nothing: the journal
  says each such knock was held since a call is on, and the notices
  daemon is told of none. What the call held waits, once each, what
  chimed and what came of his kind needs beside it, and as the call
  ends one knock is made for those of them the shell still holds
  unread, so one he read in the call, or that left, makes none. That
  knock is made as any is: his locked screen, his away mark, still
  keys and another knock's two seconds hold it, and one held then is
  never made later; the daemon is told which notices it sounded for.
  His safe word's knock sounds in a call as anywhere and waits for
  nothing. Asking the calls program was what told the daemon of a
  knock nobody heard, in the two seconds before a call is heard here
  and in a call on another machine, and left the shell not knowing
  which knock was made, so it could make none at the end. Known
  wrong: a call on another of his machines holds no knock here,
  where the calls program asked them too; a keeper that dies in a
  call is read as the call's end ten seconds on, and knocks once
  then; what came of his kind needs and chimed for nothing, as a
  line behind a conversation's one knock, is knocked for at the
  call's end though it would have been silent with no call; and the
  notices' own taking, which hands the knock what came, is still
  read and not run.
- **A conversation knocks once while its letter lies unread**
  (2026-12-16). Two people writing direct messages in runs made ten
  knocks in eighteen minutes on Joel's laptop that afternoon, twelve
  from one of them in ninety minutes. He had said the sound is the
  only way he notices, and also that his computer dings at him
  instead of bringing him to what he needs to interact with, and that
  multiples of one thing stall him. A conversation already had one
  card and one letter however many messages came; it now has one
  knock as well. The notices daemon keeps when a knock last sounded
  for a conversation (`knockedAt`), and a notice that takes the
  place of one still unread carries the mark, a post that isn't to
  him too. One judged to knock within half an hour of that knock
  makes no sound: it's to him all the same, its kind and its card
  unchanged, and it lies for him from its own coming, so his letter
  is laid as it was before. Only the shell's word marks a
  conversation, an ask of the daemon naming the notices a knock
  sounded for (`knocked`), never the daemon's own judging: the
  shell holds a knock while his screen is locked, he's marked away,
  his keys have been still an hour, inside another knock's two
  seconds or while a call is on, and one held is never knocked
  later, so a conversation marked as it was judged would have stayed
  silent after a knock nobody heard. Until the shell sends that ask
  nothing is marked and every message knocks as before. Once he
  reads the conversation's notice, here or in its program, or puts
  its card away, the mark goes and the next message knocks anew. The
  mark lapses after half an hour, so the first message past it
  knocks again: a read the daemon is never told of, as of a thread's
  reply or a group's message read in the program, would else leave a
  conversation silent for days, and a run left unread that long is
  worth a knock. The first of a conversation always knocks, as does
  one after notices were held for none of the run before it, and a
  thread he follows that only lay knocks at the first message to
  him. A critical notice always knocks; his safe word's stop is no
  chat program's, sounds by a mark of its own in the shell, and is
  untouched. An answer from the program's daemon that makes one to
  him after the fact goes by the same rule, and one that already
  knocks, or that the rule kept quiet, isn't raised again by an
  answer saying it's to him, its own or that of one whose place it
  took. The journal says each notice kept quiet so, by its number
  and the minutes since its conversation knocked, and each let
  knock because the half hour had passed, so a day's shows how long
  letters lay while messages came in silence and how many knocks
  the lapse cost. A mark of its own, rather than reading it off
  whether the open notice chimes or stands for another: a reply that
  lay with no sound stands for itself too, and by that reading the
  first mention after it would have been silent. Only a chat
  program's notice in a shape the daemon knows, a direct message's
  or a channel's, is of a conversation: a meeting's start is held to
  one knock by the minutes since, as before, since yesterday's
  notice of a meeting lies unread under today's of the same name,
  and two notices of a shape not known under one title may be
  unrelated. Known wrong: a conversation is its program and its
  notice's title, so in a channel, or a group's direct message, a
  second person is silent while the first's lies unread, and so are
  two people who go by one name; read is what the daemon is told,
  so one he read on his phone knocks again only once the program's
  daemon says so, a round later, or the half hour is up; sounded is
  that the shell started its player, not that a speaker played. A
  knock a call holds is no longer said as sounded: the shell holds
  it itself and knocks once as the call ends (the decision above).
- **The knock's line says what it's for, and what knocks is held by
  a check** (2026-12-16, mending what the reviews of the meeting's
  knock and of the ask for quiet channels left for the shell). The
  journal said every knock was "for a message to Joel", a meeting's
  too, so a knock at a meeting's start read as a message that never
  came. It now names each notice the knock was for by its number,
  "notice 812, which needs Joel", and no word of the notice, so a
  knock is counted by what it was for against the notice's own
  record.
  What a notice just heard asks of the knock, one that came while
  the shell was hearing, or one raised since it was last heard where
  it chimes, moved out of the notices' taking (`Notices.qml`) into
  `Knock.js`, where the arrival line's check holds it by rows. And
  the notices daemon's case for a quiet channel's post now holds
  both other orders of an answer and held notices: one that came
  held and is answered held is raised with no sound, off the
  screen, and one let through before its answer knocks, its card
  up. Known wrong: one heard inside another's burst is named by no
  line, as its knock makes no sound; his safe word's line names no
  notice, nor one that chimes heard with it; how the taking
  works out that one came, which numbers it gathers and that it
  hands them to the knock are still read, not run, since no check
  loads the notices' own taking; and one held at both ends is told to the shell as
  raised though nothing shows or sounds for it.
- **Slack's daemon says how Slack has a channel set** (2026-12-16,
  before the lists a machine typed can leave). A day of what the
  daemon read of his settings on his laptop, set against the
  channels his machine had typed as telling him every message,
  shared none: seven typed, four read. One typed channel sent
  fifteen notices in that day and one of them was a post that names
  nobody, which Slack tells him of only where the channel tells him
  every message, so the reading points to a setting the reader
  misses, and nothing at hand could say which: a word for `desktop`
  it doesn't know, a channel muted and set to everything, or a
  setting kept elsewhere. So the daemon says it. At each read of
  what he set its journal says what his settings are kept under,
  how many conversations that aren't one person's are set to each
  word, how many of those are muted, and how one he set nothing for
  is set, once and again only as that changes. And where a notice
  it's asked of was a channel's post that names nobody, neither him
  nor any group, it says how Slack has that channel set, by the
  channel's id, once for a channel and again only as its own
  settings change. A setting is said by Slack's name for it, sixteen
  to a line with the rest counted, and what it's set to only for the
  seven the daemon names as how loud a conversation is on a desktop
  or a phone or whether it's muted, since any other may hold words
  he wrote, as his keywords are. What he set is kept in memory for
  this from the moment it's read, whatever else of that read fails,
  where before it went with the answer; it's written nowhere. It
  changes no judgement. Known wrong: a post Slack told him of for
  one of his keywords is said the same way, as the daemon can't tell
  it from one in a channel that tells him all; one that mentions a
  group is never said, his group or not; nothing is said of a
  channel until what he set was read once since the daemon started;
  and the lines are for this one question, to go once it's answered.
- **Slack's bots are learned from Slack, and a thread's reply that
  names him knocks** (2026-12-16, Joel having asked why channel
  names were typed into a list at all, under the same word of his
  as the entries below: "let's build it and iterate as we go
  along"). The entry below on what he set in Slack left two things:
  the bots whose direct messages are only counted were still a list
  a machine typed, and a reply in a thread that names him by a
  group's handle lay with no sound. A notice names a direct
  message's sender by name alone, so which names are bots' must be
  known before one comes. Slack's daemon already asks Slack who
  each direct message is with, to name it, a few each round, and
  Slack marks a bot there (`is_bot`). So
  the daemon keeps each such name as it learns it, by workspace,
  for no ask more of Slack, and says them with what he set
  (`addressed`'s `bots`); the notices daemon counts a direct
  message from one of them, or from one the machine gives, as it
  does a channel he reads every message of. They're kept in a file
  in the runtime folder, beside the messages done and for its
  owner alone as that is: the rounds name
  ten conversations each and the notices daemon reads what he set
  every ten minutes, so without the file every bot would knock for
  a quarter of an hour after each update restarted the daemon. At
  home that day 14 of his 85 direct messages were bots', each with
  a whole name and no shown one, so the whole name is what's kept,
  and each of the three the machine typed was one of them by that
  name; the other eleven knocked until now and are counted from
  here, as the page he read says of a bot's direct message. Slack's
  own bot isn't marked one and stays a person: it's who reminds him
  of what he asked it to. Anybody who may add a program to the
  workspace names it, so a bot that goes by the whole name of a
  person he has a direct message with is said as no bot, since a
  person silenced costs more than a bot that knocks. Asking Slack's
  daemon who sent a direct message as its
  notice comes was turned down, since a person's knock would then
  wait on, or be lost with, a daemon that's down; so was reading
  every direct message's person at each `addressed`, 170 asks of
  Slack. A reply the notices daemon asks of, any with words by the
  entries below, that was none of the channel's posts is now looked
  for: among the channel's newest where it was sent there too, and
  else in the threads of the channel's newest hundred messages last
  replied to since two minutes before it came, three at most, the
  last replied to first, each read from then. Found, it's said
  `named` where it holds his id or the id of a group he's in, as a
  post is, and the notices daemon has it to him: it knocks and is
  what needs him, in a channel he reads every message of too. Short
  replies repeat each other, so of several alike the reply is the
  one its notice trailed, the newest that came no later than it,
  and one "thanks" that names him doesn't make the next knock. The
  journal says such a reply by its notice's id, apart from a post,
  and each direct message from a bot by its id, so a day's journal
  shows how many were counted with no sound.
  That's two to five asks of Slack for a reply's notice where one
  was, for some 55 replies a day, so they rest on a wait of their
  own: Slack asking them to stop costs no post its answer. None is
  begun later than a second and a half into the search, since the
  notices daemon waits three for the whole answer, and what Slack
  refuses is said in the journal once for each reason, by the
  channel's id. Known wrong: a bot's message
  knocks until the round that names it and the next read of what he
  set, up to ten minutes on; a bot renamed is learned by its new
  name only once the daemon starts again, and none is ever
  forgotten; the file goes at a reboot, so each is learned again;
  a person is told from a bot of their name by their profile's
  whole name alone, and only once a round has named their direct
  message, so one whose notices name them otherwise is counted as
  the bot that took their name;
  and the bots a machine typed still hold until the lists go. A
  reply isn't found, and lies with no sound as before, where its
  thread began further back than the channel's newest hundred
  messages, where more than three threads were replied to in those
  two minutes, or more than thirty replies came in its own; where
  the answer takes longer than the three seconds the notices daemon
  waits, which that daemon's journal then says as Slack's daemon
  not answering; in a group's direct message, which isn't asked of;
  where it holds no word but the mention; and where it's answered
  in its own words before its notice comes, when it's taken for
  that answer. That a thread's first
  post says when it was last replied to, and comes first among its
  replies, was read at home in one channel where every message
  begins a thread, 8 threads and 18 replies, none mentioning a
  group; no reply that names him by a group has yet been seen
  found on his machine.
- **A meeting he's in with others knocks as it starts** (2026-12-16,
  under the same word of Joel's as the entries below: "let's build
  it and iterate as we go along"; the page he'd read says the
  calendar rings "when a meeting with others is starting, which is
  new"). A meeting made no sound, so one he'd said yes to began
  with people waiting and nothing but a card to say so. The notices
  daemon now marks the calendar's notice `chimes` where it's what
  needs him by the entry below, one he's in with others that has
  begun, and its card would show: the mark a message to him
  carries, so the shell builds nothing and sounds it where it
  sounds every knock (`Knocks.qml`), the same soft knock, held by
  what holds any, Do Not Disturb, his being away, the lock, and
  never while a call is on, once for a burst. A sound of its own
  would be a new option and a kind of knock; none was asked for. A
  reminder knocks for nothing, nor does an invitation he hasn't
  answered or a block he holds alone. The shell knocks as a card
  first shows and as one is raised, and a reminder still open is
  said again in place and raised at the meeting's start, so there
  the mark is judged again from the new words, for the calendar's
  notice alone: every other sender's said again in place knocks as
  it was first judged, as before. A start knocks once, which the
  daemon holds: the shell says a begun meeting again, anew or in
  place and raised, whenever its piece stops being told and comes
  back inside the five minutes from its start, as when he closes
  its call or the calendar's daemon restarts, and nobody began
  waiting on him then. So the daemon keeps the meeting each such
  sender last knocked for, by its notice's summary, and marks none
  for the same one within ten minutes. Known wrong: every wrong the
  entry below says of which meeting is told is a wrong of the knock
  too, so one he said yes to that starts with an unanswered
  invitation, or up to five minutes after another, may not knock,
  which anybody who can invite him can cause, and one Calendar's
  own page in the browser told him of first never does; his answer
  is read as Google gives it, and whether an organiser can send an
  invitation already answered for him, and so choose a knock, isn't
  checked; a yes he gives once it has begun turns the notice to
  what needs him and doesn't knock, since nothing raises it; a
  start held by Do Not Disturb knocks late if it's said again once
  that lifts, and one whose call he was in before its start knocks
  when he leaves it inside those five minutes; two of one name
  starting within ten minutes knock once; the daemon forgets what
  it knocked for when it restarts; any call heard on this machine
  holds it, not only the meeting's own; the journal's line for the knock still says
  it was for a message to him; and that the shell knocks for a
  raise is read, not run by a check, as it was for Slack's, though
  here a reminder still open makes that the usual way; the first
  until the entry on the knock's line of the same day, which holds
  the second's choice by a check and leaves its hand-off read.
- **A meeting's notice says which of his four kinds it is**
  (2026-12-16, under the same word of Joel's as the entries below:
  "let's build it and iterate as we go along"). The entry below on
  his four kinds left the calendar's notice without one, since the
  notices daemon couldn't tell whether others are in the meeting or
  whether it had begun. The shell's piece knows both
  (`Starting.qml`), and now says them on its notice as two hints, a
  yes or a no each: `x-meeting-others`, that he said he'd come or
  might, or holds it with somebody else asked, and `x-meeting-begun`,
  from its start. The daemon judges the calendar's notice by them,
  and no other sender's (`senders.json`'s `meetings`), so nothing
  else becomes what needs him by saying the same: one he's in with
  others that has begun is `needs`, since the people in it are
  waiting on him; any other told of is `important`, a reminder
  before its start, an invitation he hasn't answered and one he
  holds alone,
  since nobody is stuck, but he asked to be reminded, and his own
  block must not sink under channels. It's said again as it starts,
  so a reminder that was important turns to what needs him then. A
  piece says such things as `says` (`Piece.qml`), each riding on its
  notice as a hint (`Arrivals.qml`) and counted among its words, so
  one that changes while its card is open is said again in place.
  The notice's words now come after `--`, so a meeting named with a
  dash first is read as its name and can't say a hint over the
  piece's own. A calendar notice that says neither hint as a yes or
  a no, and a call's, still say no kind. No sound moved with this:
  the entry above gives the start its knock. Known wrong: the notice tells of the
  first meeting to start, so one he said yes to that starts with an
  invitation left unanswered, or up to five minutes after it, is
  told as that invitation and is important, or not told at all once
  he put its card away, though the puppy comes for it; anybody who
  can invite him can cause that; where another notice told him of
  the meeting first, as Calendar's own page in the browser does, the
  shell's is withheld and the browser's, which says nothing of how
  it stands, is none; an answer he gives once its card is put away
  changes nothing until it's next said; no check loads the meeting's
  piece, so that it hands the two hints on is read, not run; and
  nothing sends a notice for an invitation as it comes or for a
  changed meeting, so neither has a row.
- **What Joel set in Slack is read from Slack, so nobody types his
  names or his channels** (2026-12-15, Joel asking why channel names
  were typed into a list at all, under the same word of his as the
  entries below: "let's build it and iterate as we go along"). Those
  entries judge Slack's notices by lists a machine typed: his names,
  and the channels he set to tell him every message. A typed list is
  wrong the day he changes a setting in Slack, and since a post in a
  channel off the list knocks, a channel he reads every message of
  that the list lacked knocked at its every post. Slack's daemon now
  says what he set, `addressed` on its socket: the names of his
  profile, the one he shows, his handle and his whole name, and by
  name each channel whose own setting is every message and that isn't
  muted, read from Slack's preferences at each ask; where his setting
  for all channels is every message, every channel but those he set
  to less. The notices daemon asks as it starts and every ten minutes
  after, and judges by what was read together with what the machine
  gives, so a setting changed in Slack holds within ten minutes with
  nothing typed. Both are held to for now: the typed lists go once
  the read has held a day where he works. Slack's module turns the
  judging on by default, so a machine that gives nothing has Slack's
  notices judged by who he is in it, and one that says null keeps
  them judged by its level alone. A read that fails changes
  nothing: what was last read stands, it's tried again in a minute,
  and the journal says so once as it fails and once as it's back, by
  how many it read and never a name, Slack's daemon saying each
  reason once. A profile with no name is no reading. A channel that
  can't be named now fails the whole read, said with its id, since a
  list short of a channel he reads every message of would knock at
  its every post; one Slack refuses to name to this sign-in, as one
  since deleted, is left out, since asking again won't name it and
  it would fail every read; and so is a group's direct message,
  which is to him whatever he set for it and for all channels. What
  is kept between asks, each channel's name and his groups, is
  dropped when the sign-in is another person's or workspace's. A
  post that names him in Slack's own markup is to him wherever it
  came: asked of a channel's notice, Slack's daemon says `named`
  beside `post` where a post the notice may be holds his id, or the
  id of a group he's in, and the notices daemon then has the notice
  to him, in a channel he reads every message of too, where a post
  was one of the many. A group's handle, which the notice shows as a
  word no list holds and Slack hands this sign-in for no group, is so
  told by the group's id. His groups are read with his settings and
  when a post that mentions any group is asked of, an hour apart; a
  failure that may pass is tried again in a minute, and a refusal to
  list them stands the hour. Two things ride with it that the
  entries below left: a notice of fewer than 40 letters is a post
  only where it's the whole of one, unless it ends as one cut short
  does, so a reply that opens as a nearby post does no longer
  knocks; and Slack's daemon keeps a wait Slack asks of a notice's
  ask through the next notice's, said once, where each went on
  through it, and a wait asked of reading his settings apart, so
  neither costs the other its answer. Known wrong: a bot's direct
  message was still told by the machine's list, and a group's handle
  in a thread's reply wasn't told, since only a channel's posts were
  read for it, both until the entry at the top; until the first read
  after a start only the machine's
  lists hold, and with none every channel's notice is to him, which
  on a machine nobody signs in to Slack on lasts; where Slack won't
  list the groups, a post names him by his own id alone; two posts
  alike but for whom they mention can't be told apart, so either's
  notice is to him where one names him; and a channel renamed is
  known by its old name until the daemon starts again.

- **Each notice says which of his four kinds it is** (2026-12-15, so
  For You can open on four menus, Needs You, Important, Might
  Interest You and History, under the same word of Joel's as the two
  entries below: "let's build it and iterate as we go along"). The
  notices daemon writes `noticeKind` on each notice it serves:
  `needs`, `important`, `interest` or `none`. It says what a thing
  is, not what was shown or sounded, so Quiet and a sender's level
  change none of it, and no sound moves with it. Slack's are the
  three the entries below made: one to him needs him, a reply in a
  thread he follows is important, and a channel he reads every
  message of, or a bot, might interest him. Any other program's needs
  him only where it's critical and says the machine is about to stop,
  as the battery's and the disk guard's do (`senders.json`'s
  `stopping`), or is the safe word's stop, the one sound Quiet lets
  through; any other critical one, and one that says it failed, is
  important, since a program that said critical must never lie in
  History; the rest is none. A conversation's one
  notice is the heaviest kind of those it took the place of unread,
  and a notice said again in place is the kind its new words say, so
  a battery running low that turns critical needs him and one
  charging again no longer does. An answer from Slack's daemon
  changes a notice's kind though notices are held or its card has
  gone, since what a thing is doesn't wait on its card, and never to
  a lighter one than it took from an unread one whose place it took.
  Four sorts say no kind, and the shell goes on
  placing them as it did: its own that For You lists as what they
  ask, a session's question and a want; a call's (`senders.json`'s
  `unsaid`), and the calendar's where it doesn't say how its meeting
  stands, as the entry above has it say, since `none` would file a
  meeting he is due in, or a call ringing for him, under History; any
  notice
  kept from before; and one kept with a kind this build doesn't
  know, as a later build may write, which reads as none said where
  failing on it would set the whole history aside. The glossary's
  "notice kind" is another thing, what a notice is about as its
  program files it; these are "his four kinds" there. Known wrong: a
  call's notice says neither that it rings nor that it was missed,
  so neither has a kind yet; a notice of ordinary urgency that asks
  something of him, as the one to sign in to a network does, is
  `none`; a notice said again in place forgets a heavier kind it
  took from one whose place it took, which none of the senders that
  say one again do; nothing sends a notice for an invitation or a
  changed meeting; and mail's own notice comes
  signed by the browser, so here it is one of the rest, and mail's
  kind is the Google daemon's to say of its own rows, whose query
  holds the important mark.

- **A post Slack told him of in a channel he doesn't read every
  message of knocks: Slack's daemon is asked which a notice was**
  (2026-12-15, the next step under the same word of Joel's as the
  entry below: "let's build it and iterate as we go along"). That
  entry made every channel's notice that holds none of his names a
  reply in a thread he follows, silent, and wrote down two mentions it
  so loses: one by a group's handle the machine doesn't name, and one
  past where Slack cut a long notice's words short. Slack sends a
  notice from a channel he didn't set to every message for three
  things only: a reply in a thread he follows, a mention, and a word he
  asked to hear of. So a notice there that is one of the channel's own
  posts, and no reply, was sent because it names him or holds his
  word, whatever its words show. Slack's daemon, which already said
  post or reply for the channels he reads every message of, is now
  asked of these too. A habit changes, so plainly what moved: a post
  in such a channel that holds none of his names knocks, where since
  the entry below it lay silent; it knocked before that entry, so this
  gives back the knock a group's handle or a cut mention lost. It lies
  as a letter the moment it comes and knocks once the daemon answers,
  within 3 seconds. A reply there stays a letter with no sound, and so
  does any notice the daemon doesn't answer for. A channel the daemon
  hasn't named yet is asked of once more, a round of its naming later,
  so that post's knock comes half a minute late and not never; one
  still unnamed then lies silent. The answer now decides a sound, so
  the daemon's reading is tighter: a few words are a post only where
  they are the whole of it, and a notice with no words, which only
  its time could match, isn't asked of. An answer that comes once
  notices are held takes nothing from the letter the notice had. It's
  better by this document's own terms because the one test is whether
  someone is stuck until he answers, and a post that named him is
  that. With it, what a conversation's next
  notice does for one it takes the place of is mended: it stands for
  an unread mention as well as an unread reply, from when that one
  came and not from its own coming, so a busy channel's later posts
  lay no letter anew once he's been in Slack's window; it does so
  through being judged again while notices are held; and a notice
  whose place was taken before the daemon answered for it is stood
  for, or knocked for, by the one that took it. The journal says when
  the daemon stops answering or can't say, and when it says again,
  each once; each such knock is a line by the notice's number, never
  the channel's name, which the history holds. A group's direct
  message that he set to every message, asked of a daemon that knows
  it by other names, came up as a reply each time; it stays counted,
  as that setting says. Known wrong: a mention by a group's
  handle, or past the cut, inside a thread's reply still goes quiet,
  as does either in a channel he reads every message of; a channel he
  set to every message in Slack that the machine doesn't list knocks
  at each post, as it did before the entry below, until the machine
  lists it; a group's direct message under a title is still read
  as a private channel's, since Slack's daemon knows a group by its
  people; a post whose notice words a mention otherwise than the post
  holds it, as by a name of two words, may read as a reply; and a
  channel of the same name in another workspace may answer for one,
  since the ask names the channel alone.

- **Of Slack, only what's to him knocks: a thread's reply lies as a
  letter and makes no sound** (2026-12-15, about 20:33Z, at Joel's word
  on the page that set out what each notice should do, "Only What Waits
  on You Rings.": "i don't mean the page, i've read it, let's build it
  and iterate as we go along"). Its one test is whether someone is stuck
  until he answers or acts, and it sorts what comes into four kinds:
  what needs him, which sounds; what's important, which makes no sound
  and lies as a letter until it's read; what might interest him, kept in
  For You with no letter and no sound; and what gets no reaction. This
  is Slack's row of it, the first built. Slack's app words a mention and
  a reply in a thread he follows alike, as a notice "in" a channel, so
  both were read as to him and both knocked: in the week before, 381 of
  Slack's 505 knocks were channel notices, and at most 5 of them named
  him. A habit changes, so plainly what moved. A reply in a thread he
  follows no longer knocks: it is kept, counted and listed as it was,
  and Slack's letter lies for it as it did, until it's read or he's been
  in Slack's window. A reply in a channel he set to every message, told
  from a post by asking Slack's daemon, knocked too, as did one the
  daemon didn't answer for in 3 seconds; each is now such a reply, a
  letter and no sound, the journal saying once when the daemon stops
  answering. The channel's next post takes the reply's place as one
  notice for the conversation, so while the reply is unread that post
  goes on lying for it. What still knocks: a person's direct message,
  and a group's where its notice names the group by its people; a
  channel's notice whose words hold one of his names in any case,
  @here, @channel or @everyone, the last of which wasn't read as a
  mention before, a name that ends a sentence being his too; and
  a notice in a shape the daemon doesn't know, since staying silent on
  one he'd want costs more than hearing one he wouldn't. What stays
  silent and only counted: a post in a channel he set to every message,
  and a bot's direct message. It's better by this document's own terms
  because a sound that nearly always means nobody is waiting teaches
  him to hear past the one that means somebody is (his words,
  2026-11-12: "my computer constantly dinging instead of being brought
  to what i need to interact with"), and the reply he feared missing
  ("I get major FOMO if I don't know") still lies beside the cat until
  he reads it. Known wrong, each reading as a thread's reply and going
  quiet: a mention by a group's handle that isn't among the names the
  machine gives for him, until the machine names that handle too; a
  mention past where Slack cut a long notice's words short, which only
  Slack's daemon could tell; and a direct message in a group that has
  a title, which its notice words as a private channel's. A reply that
  comes while notices are held lays no letter, then or after, as a
  message to him then makes no knock. A machine that gives no names
  can't tell a mention from a reply, so there every channel's notice
  that isn't an every-message channel's post knocks, as before. For
  the minutes between a switch and the shell taking its new files, a
  reply makes no knock and lays no letter; it lies once the shell has
  them. Not changed: the calendar's sounds, mail's and any
  other program's, the want bell and his safe word's knock. Those are
  the page's other rows, and the next changes.

- **The puppy brings the letters in a mailbag, and follows the cat**
  (2026-12-15, at Joel's word on his own screen: "i want more attention on
  the dog. i hate how he just appears when the kitty picks a spot, and he
  just starees at me. i also think he should have like a mailbag and
  follow after the kitty when I move windows"; and the day before, of the
  page that showed it: "I want them to be brought in", "new ones getting
  pushed by the puppy below other ones", "the letter should remain the same
  size"). For a day everything on the ledge rose from behind the windows'
  edge, so that no puppy walked; that was the pop he hated, so the rise is
  gone and the puppy walks after all, in the trot drawn at her size since.
  The letters lie in one fanned pile, a sliver of five pixels of each
  under the top one, so four are told apart and a new one has an edge to
  be pushed under. The bag lies where a full pile ends, however many lie,
  so nothing on the ledge shifts as a letter comes, and each new letter
  is set down as far out as lies clear of its mouth, so the nudge has
  ground to cover. A count come all at once would be half a minute of
  ceremony before he could read it, so all but the last slide out of the
  bag together and only the last is carried and nudged: once the puppy
  is in, a laying stays under seven seconds. Super+N opens what needs him
  next by itself in the launcher, the things the letters lie for among
  them (The Next Letter, above). The letter held out is the
  pile's outermost, the one nearest the puppy, so it never reaches over
  the pile; it's drawn whole, before the bag where the two meet, since
  it's the one thing on the ledge that asks for him; and while it
  holds one the pile closes up only once its jaws are free. It never
  puts that letter down to bring another, since somebody waiting is the
  one thing that must never be long off the ledge: a letter that comes
  meanwhile slides out of the bag's mouth and under the pile by itself,
  the one time a letter moves with no nose on it. Following her, it
  waits with the bag on until she's off its top, since a puppy
  that passed her would lead and not follow, goes by the end on the side
  she left by and comes by the end she came from, so its way reads as
  hers; where that end is over five seconds off it takes the nearer one.
  The pile lies on the side whose end is nearer for the same reason.
  Beside the pile it keeps to two pixels a drawing, the bar the page set,
  and on its way within 240 pixels of it to two pixels a frame, its
  trot's drawing turning every three or four frames; far along a wide
  top that pace would be half a minute, so past 240 pixels it goes at
  her chase's pace and past 480 at ten pixels a frame, which
  brings a window across his monitor to six seconds. At those paces it
  gallops, in the four drawings the theme has of it with its bag on,
  where its trot's drawings skated until 2026-12-16. There is
  one puppy, so its visit at play waits while a letter lies and until it
  has trotted out after the last. Where the corner's things cut her top
  short their clear line is no end of it, so the pile lies on her other
  side and the puppy never comes from behind that line; and on a top too
  short for the puppy the letter somebody waits on stays on the pile,
  since held out past the top's end he wouldn't see it. Known wrong: a
  change of window takes what's for him off the ledge for about ten
  seconds, the letter held out included, while the puppy packs, goes out,
  comes in and lays out again; next, where her seat only moves along the
  same top it walks along it with its bag on, and with somebody waiting
  it comes in with that letter in its jaws already. Its idles are a wag
  and pricked ears for now; more are drawn and not played yet.

- **The puppy walks along her top, and comes in holding what's waited
  on** (2026-12-16, of the same words of Joel's, 2026-12-15: "follow
  after the kitty when I move windows", and 2026-12-14: "i need to have
  some indication that something needs me"). The round as it first
  merged took what's for him off the ledge for some ten seconds at every
  change of her seat, the letter somebody waits on included, and that
  letter is the one thing on the ledge that must not be long gone. Two
  things cut it. Where her seat only moves along the top the puppy stands
  on, a window resized or moved under her, it goes nowhere: going out
  behind an end to come straight back in by it read as a puppy that had
  lost her. It waits with its bag on until she sits, as it does before
  it follows her anywhere, and walks to her along the top; the ledge is
  drawn at her new seat in the same turn the puppy is counted from it,
  so nothing is seen to move but the puppy. The pile lies next on the
  side it already stands on, where that has room, so it doesn't walk
  round behind her to keep a side nothing lies on. Its walk sets off as
  its way out does and stops as its way in does, the two met in the
  middle with its strides counted back from the stop, so no drawing is
  skipped and none is shown for a single frame. And with somebody
  waiting it comes in with that letter in its jaws, its bag on, in
  strides drawn for that, and shrugs the bag off its shoulder in two
  drawings with its jaws never letting go, so the letter is in sight
  from the moment the puppy is and held out inside two seconds of its
  getting there; the rest of the pile comes out of the bag by itself
  behind it, as one more letter already did while it held one out. Not
  done: to another window the pile still goes for the time it packs,
  goes and comes.

- **The letter somebody waits on never leaves the puppy's jaws**
  (2026-12-16, of Joel's words, 2026-12-14: "i need to have some
  indication that something needs me"). As she left her seat it put
  that letter back in the bag with the rest, so the one thing on the
  ledge that says somebody waits was out of sight for the whole pack, go
  and come, some ten seconds at every change of window. Now it keeps it:
  it gets up and goes to the bag with the letter, and as it stands over
  the bag the pile goes in by itself, the mirror of the letters that
  come out of the bag while it holds one, and the one more time a letter
  moves with no nose on it or on the flap. The pile moves only once the
  puppy has come for it, never as it sits still, so it reads as the
  puppy's gathering up; it shrugs the bag on over its shoulder as it shrugs it off, its
  jaws never letting go; and it goes out, comes in and walks along her
  top with both, in strides and a gallop drawn for that. Where its way
  wants it turned about, it turns as it does with a letter alone, square
  on to him with the letter laid over it, its bag at its hip. So that
  letter is out of his sight only while the puppy is, between her old
  top's end and her new one's. Answered while it stands with it, the
  letter is gone from its jaws at once, as any letter dealt with goes.
  Where it has no way in to be seen on, her top ending short of the
  bag's place, the letter is the first thing out of the bag instead.

- **The puppy has things of its own to do, and gallops its far way**
  (2026-12-16, of Joel's words, 2026-12-15 19:39Z: "i want more attention
  on the dog", "he just starees at me"). Sat at ease it wagged or pricked
  its ears every four to eight seconds, square on to him, which is still
  a stare. Now three in five of those are turned from him: a look up at
  her, a scratch behind its ear with its eyes shut, or lying down with
  its chin on its paws, up again at its next. Each begins and ends in
  its sit, so whatever comes next finds it as it always did, and lying
  it gets up through its crouch before it does anything else. Her top
  may end where its sit does, so its scratch, a hind paw a pixel further
  out, and its lying, a square across, are played only where the top
  goes on under them, and there it looks up at her instead. Holding a
  letter out it only wags, since that letter is what he's to see. They
  rest while she sleeps or is kept still, as its wags did. On its far
  way its trot's drawings went four to ten pixels a frame and skated;
  it gallops there now, off in the first of its four drawings and down
  to its trot from the last, and on a walk along her top it trots a
  drawing or three longer so its gallop comes out whole, or trots
  through where there's no ground for all four.

- **The puppy's bag is bigger than a letter, and its round flows**
  (2026-12-16, of Joel's words that day at 06:17Z, with the first round
  on his laptop: "the mailbag is smaller than the letters. the puppy
  needs more attention on the quality of its animations and natural flow
  of what it does"). The bag was a pouch 14 by 8 beside letters 18 by
  11. It's a satchel 22 by 16 now, worn on its back where it hides none
  of the puppy, so it comes down the puppy's far side and lies behind
  it: the puppy stands over the bag's place to put it on and take it
  off, and no layer changes as it goes by. That costs sight of the bag
  while it packs and unpacks, and a longer way between its seat and its
  bag, the bag being 8 wider: holding out the letter somebody waits on
  takes it 4.8 seconds where it took 3.9. The round was rebuilt for how
  it moves. It sits side on, turned to her, where it sat square on to
  him, and is square on for the one drawing of a turn. A letter goes
  home in two or three shoves of unequal length its nose glides through,
  a breath between, where it had up to seven equal taps. The letters it
  brings come out from under the bag's lip under its lowered head, one
  behind another, no further than clear of the lip, and none is lifted
  only to be set down where it lies; it sinks back off them into its
  crouch, with no trot run backwards, and its nose takes them home
  together. Letters that move with no nose on them, as it holds another in
  its jaws, do it all together inside a third of a second of a movement
  of its own, where they slid one after another for over a second
  while it stood. Each stop on its feet has a drawing of follow-through,
  and once sat it wags and looks up at her. Nine drawings between, its
  haunches half down, half risen with a letter, three quarters round and
  its tail swung over at a stop, are the theme's own since the same day.

- **The puppy comes from off the screen, never out of bare desktop**
  (2026-12-16, at Joel's word of 2026-12-15: "i hate how he just appears
  when the kitty picks a spot"). It trotted in from behind the end of her
  window's top, which on his laptop is 32 pixels short of the screen's
  edge, so it came out of nothing at her window's corner. Where her top
  reaches the screen's edge it trots from behind that, as before. Where
  her top ends within a width and a half of the puppy's from the edge it
  starts past the screen's edge and bounds over the gap in its gallop's
  stretched-out drawing, lifted a quarter of its height at the middle, and
  comes down through the gallop's landing and gather, so no drawing is
  skipped. Anywhere else it drops in from over the screen's top, as her
  yarn does, gathering speed, never over 0.6 seconds however far, lands
  in a squash, settles with one wag and trots to her; it lands no further
  than two of its widths from where its bag goes, so a drop makes no
  coming a long one. It goes the same ways, by a gather and a spring,
  never a fade. Only the puppy and the letter in its jaws are drawn past
  her top, and only then. A drop was chosen over a longer walk from the
  far edge because the walk across bare desktop is the thing he saw. It
  comes along her top when that's quick and from above when it isn't:
  from the far end of a wide top its trot made a coming 9.2 seconds, so
  wherever the way along would take over 2.9 it drops in, and no coming
  is over 8.5. Its bound goes three pixels a frame, since at the two
  nothing passes beside the pile it hung in one drawing for 0.4 seconds;
  a body in the air isn't beside the pile.

- **Nothing at the top of the screen waits for his keys** (2026-12-14,
  about 19:53Z, at Joel's word once the letters were on his laptop: "I
  really don't want my typing stopping anything"). For an afternoon the
  margin held back, while he typed, every letter, the puppy and every
  thing in the corner that came true by itself, until his keys had rested
  two seconds (`margin.rest`), and let through only what needs him now.
  That hold is gone, and its option with it: a letter lies, the puppy
  comes up and a thing stands as soon as it's true, and none waits for
  his keys to go, whether he's typing or not. A habit changes, so plainly
  what moved: a session's ask and its puppy, a meeting's start, a
  notice's calm letter and a battery running low waited for his pause,
  and now come up beside his keys the moment they're true. It's better by
  this document's own terms because a wait he can't see reads as the
  thing not having come, and the hold was the one place the top of his
  screen acted on his typing without his asking; what kept a letter from
  being the popup he turned down was never the wait, but that it's small,
  lies beside the cat and draws nothing over his windows. What needs him
  now is still told apart where it has to be: where no letter can lie,
  because the cat is on no screen, it alone stands in the corner as one
  letter, once she's been gone two seconds, which waits on her and not on
  his keys, so a change of workspace blinks nothing. Not changed: how
  the cat plays while he types, which is hers, what sounds, and the
  launcher.

- **The row of marks goes: things stand in the corner, post lies beside
  the cat, and the rest is the launcher's** (2026-12-14, at Joel's word:
  "I am not a fan of the icons on the top of my screen"; "i want a simple
  screen"; "i like minimalism, i don't like squinting to make thiyngs
  out. i need to have some indication that something needs me and the
  importance of that something"; "perhaps more needs to just be in the
  launcher and i just need better indication when somethiyng needs my
  attention"; "i really don't like large popups with notices taking up my
  screen so much, they are really distracting, especially ones that
  linger for a long time, or others that blink and go away"). The row at
  the top centre could hold a mark for each of some two dozen facts,
  each twelve pixels of line drawing, and every one asked him to recall
  what it stood for. Of the pages put to him that night, words in the
  gap went first ("i
  don't like the words they feel off, it does not spark joy at all"; "i
  prefer iconography way more, and having it not feel cheap and shitty";
  "It HAS to at least look more refined than what I have"), and so did
  anything that walked the puppy in ("the puppy while walking looks like
  shit") or stilled the animals ("i don't want to disable the animals
  playing"). What he took, "i actually like that quite a bit more than
  what i have now", is his own idea of the animals carrying it ("I love
  the idea of integrating the kitty into this, maybe even introducing the
  puppy more for certain things"): the state he's in stands in the corner
  as the thing itself, a camera, a microphone, a screen, a moon, a
  battery; what's for him lies as a letter beside the cat, one for each;
  and the puppy stands with its paws on the first while an ask is waiting
  on him, until he answers or sends it off. One rule sorts every fact
  (`Marks.stands`): a thing where its picture is the whole message, a
  letter where it wants him and needs words, and otherwise the
  launcher's, whose foot wears its mark. So Keep Awake, caps lock, the
  microphone muted, a locked layer, music, a power profile, a password
  copied, a timer running and lag leave the top of the screen, and the
  accent that pointed at a mark from Now goes with the row. Nothing came
  while he typed but what needed him now, until he said otherwise that
  evening (the entry above). The things are
  the animals' size, 24 device pixels at
  both scales, so the laptop's are about the old marks' height: if they
  are still a squint, everything on the ledge grows together, the cat
  included. Not settled here, and so not drawn: what each kind of thing
  sounds like, whether some asks go ahead without him, what sending one off
  means and where he answers are settled with what reaches him; and Now
  as Super+O opens it is as it was ("I'm not yet convinced about
  super+o… I think super+o needs a lot more thinking and refinement").

- **No card is drawn as a notice comes** (2026-12-14, at the same words
  of Joel's: "i really don't like large popups with notices taking up my
  screen so much, they are really distracting, especially ones that
  linger for a long time, or others that blink and go away"). The
  arrival line drew each notice as a card over his windows, a critical
  one until he answered it and the rest for five or ten seconds, and
  what's playing for a moment at each track and media key. A home with
  the margin's cat now draws none (`notices.reach`, which her module
  sets to a count; `card` or `urgent` brings them back as far as that,
  and a home without her keeps them, having no ledge for a letter): a
  notice is kept, counted and listed as it was, a letter says what
  wants him, and Super+N opens what needs him next, a letter at a time
  (The Next Letter), or Desktop on those unread where the machine is set
  to the list (`notices.opens`). A notice that
  isn't critical had only its card to say it had come, so those Desktop
  lists lie as one calm letter, however many, which comes at once;
  under Do Not Disturb the moon stands and none lies. One its sender
  marked low lays none, nor does one of a sender kept to `history`,
  which For You counts for nothing however urgent it says it is, a
  to-do's own, which is For You's letter already, or Slack's while
  Slack says its own. Every letter lies at once, through his typing
  ("Nothing at the top of the screen waits for his keys", above; for an
  afternoon only what needs him now did, and the rest waited for his
  keys to rest). With no card to carry what can't
  wait, what needs him now is still told apart, since it alone stands
  in the corner where no letter can lie: a piece that says `now` (a
  battery about to go, which stands as itself, a disk about to fill or
  a writer frozen, a timer rung, tokens run out) and each critical
  notice For You counts. A session's ask is not among
  them, and a meeting isn't either, since
  a critical start would draw its card through Do Not Disturb: its
  letter lies from a reminder come within the hour before, where it lay
  from ten minutes before, and from its start the puppy comes up at
  once, as for an ask, though not for an invitation he hasn't
  answered, where nobody waits on him and anybody could send one,
  since its notice sounds nothing, as it never did, and its letter
  lies already. So that every letter leads
  to a row, a critical notice of pi's that had no card, from a session
  neither here nor to reopen, is listed in Desktop and counted once,
  and one naming no session, as a host gone down, even before the node
  has answered, which is waited on a minute and no longer. What sounds
  is as it was and not ruled on here: a notice knocks or alarms as if
  its card had shown, silent wherever it
  was. A notice its sender asked not to be kept is kept after all where
  it's critical or sounds, and stays kept when said again, on disk and
  in History as any other, since nothing else would say it; any other, as niri's of a screenshot or
  who joined a call, is never seen, as under Do Not Disturb before, and
  the capture is in the launcher's Capture. What failed at his own word
  waits to be seen: a window's recording, a photo or a video that
  failed says so as an error, and counts as missed though its sender is one he answers
  elsewhere. A track's name is the launcher's to say. Where no letter can lie,
  because the cat is on no screen (over a fullscreen window, in the
  overview, while his screen is shared), what needs him now stands in
  the corner as one letter, however many, once she's been gone two
  seconds, so changing workspace blinks nothing; most of it
  makes no sound, so without this it reached nobody there. No more
  than 30 notices stay open off the screen, the oldest closed for a new
  one, never a critical one unread or a piece's own. Notices open from
  before the setting changed are held to it as the daemon starts.
  Known, and left: a calm letter whose thing turns urgent, as tokens
  warned of that then run out, draws nothing new, the ledge showing a
  count and not which, where it had a card; a fifth thing lays no fifth letter; a notice of
  pi's that isn't critical, from a session gone, is in no list and
  found only by a search, as a critical one is once read; a critical
  one from a session he put off, or whose machine is out of reach,
  lies nowhere until that ends; with the cat on one screen and a
  fullscreen window on another, what needs him now lies beside her
  and stands in no corner;
  one that only answers what he just did, as a recording saved, lays
  nothing and is a row of Desktop's; and while the cat is on no screen
  a calm letter, a session's ask and a meeting's start lie nowhere
  until she's back, the ask's bell ringing as it did. The card's own drawing stays behind the
  setting until he has lived without it.

- **The margin's cat goes after the keys sooner, and plays more and further**
  (2026-12-14, at Joel's word: "i want her to also be more active.
  generally at list licking herself, scratching, hopping around, chasing
  string, dashing around or what not. i want her generally on my focused
  window, and definitely chasing after whichever window is active when
  switching, but also not so confined and static"). It waited two seconds
  on a window before following and then walked at 80 cells a second at
  the most, twelve seconds for half his screen, which read as staying
  behind. Now it waits a third of a second, still long enough that keys
  tapped along the columns leave it sitting. For an afternoon it also ran
  any level way of five of its lengths or more in a gallop; shown that,
  he took it back ("i don't want her running at an insane pace unless
  she is chasing somethiyng, and even then i want it to look nicer"), so
  it walks there, a trot of 60 cells a second at the most, and gallops
  only in its dash and after its butterfly. The rule that nothing of the
  cat's goes fast at the edge of his eye so holds for all it does
  unasked: the dash and the butterfly rest minutes between, and while he
  types it still only glances or grooms where it sits, which his word
  that "she should feel free to move around even while i am typing" now
  asks more of. It kept to its own window's top: a
  play that crossed to a neighbour would have the shut shell hearing
  every window's resizing, so "not so confined" was met by the length of
  its own top, a dash of fifteen lengths and a wander of 128 cells where
  it had 40. He then asked for the crossing itself ("she needs to jump
  over window bridges"), so a wander, and a stroll as he types, may go
  over the gap onto the top next door and back. The shell hears every
  window's resizing only while she's away on such a trip, as it does
  while she travels, and never at rest; a hop, a dash and the butterfly
  still keep to her own top.

- **Letters lie whole beside the cat, and the puppy comes up where it
  stands** (2026-12-14, at Joel's word on the page he picked from: "i
  actually like that quite a bit more than what i have now", and before
  it: "the puppy while walking looks like shit", "i don't want to disable
  the animals playing"). The letters were first drawn overlapped, which
  two readers of the page took for one envelope and slivers, so each lies
  whole, 19 of her pixels from the last, the first 14 past her middle. The
  page stood the letter after the puppy 30 pixels past the first, where
  the puppy's tail touches its outline; it lies 32 past, with the pixel of
  air the letters keep between themselves. Bowing with its forepaws where
  they lean hid the letter's flap and seal under its head, so the letter
  read as a blank card: on all fours it stands ten pixels further back,
  its nose at the letter's edge. It stepped up onto the letter to lean
  until Joel saw it there ("it looks weird"): now it sits where it
  bows, a pixel of air from that letter and two from the next. Everything
  on the ledge comes up from behind the windows' edge and goes back down
  behind it, the one motion the corner's things have, rather than sliding
  along to make room or fading: a row that slid would be motion at the
  edge of his eye each time something came, and the puppy would walk. The
  carrying is played once for each time somebody waits, not each time the
  row comes up beside a new seat, since he changes windows all day. The
  row lies at her seat, not where she's drawn, so her plays leave it
  lying, and her room for play ends short of it. Up to four letters are
  drawn whatever the count: past four a row isn't counted at a glance, and
  more is the launcher's to say.

- **The margin's cat is pixel art 32 pixels square, in shades of the
  voice** (2026-12-14, at Joel's word: "i want to have my kitty cat in
  higher fidelity pixel art, and preferly in a few shades", and: "i am
  looking for pixel art here, no ascii art"). It was 8 square in one
  flat hue, each cell two device pixels or more, which left no room
  for a face. A first drawing at 24, a pixel to a pixel of the screen,
  was shown him at its real size the same day: the right direction, but
  not cute enough, its legs lines on a slant, and small in the gap ("I
  want the kitty to look cuter, and details to be better, diagonal lined
  legs does not look nice"). So it's 32, two of his laptop's pixels to
  each of its own and one on the desk's screen at 1.5: sixteen times the
  pixels it had, a head with room for lit eyes set low, legs two and
  three pixels thick, and a drawing's letters name eight shades the
  shell mixes from the voice and the look's darkest and lightest roles,
  so the theme still holds no colour of the cat's own. His "more
  fidelity" of 28 November was read as more frames at the same pixel
  size; his words now ask for finer, so that reading is replaced. Its
  ways, paces and plays are counted in cells of two of its pixels, 16 to
  its length where there were 12, and its paces were set again for them.
  The puppy, the yarn and what she chases are drawn again at its size, a
  pixel of theirs a pixel of its own: the puppy sitting, waiting,
  standing, bowing to play and trotting in eight drawings, the ball of
  yarn a third bigger than it was. Only the two
  drawings the ledge's puppy bowed and carried in kept their 24 square,
  standing in the middle of a square of 32, until the ledge took up
  the carry drawn at its size (2026-12-15), when they went. The
  launcher's empty places show the same cat: sitting by an empty list,
  reading by a find that found nothing and asleep in a tray where nothing
  waits for him, in her 32 square drawings and shades and at her size in
  the gap, a pixel of hers two of the screen's at 2 and one at 1.5
  (`PixelMark`). Two cats on one desktop, one of 8 pixels and flat beside
  one of 32 in shades, read as two hands; the sentence beside her starts
  clear of her as of a picture, since she's wider than a mark's column.

- **She smiles, leaps whole, her yarn unwinds and she chases a
  butterfly** (2026-12-14, from Joel's first evening with the finer cat
  on his laptop: "the cat looks like it is frowning", "the yarn rolling
  to her is weird, having a trailing string that stsays the same length
  makes no sense", "there was also something that looked like a snake or
  something? not a fan of that", "the cat's jump looks very low and also
  seems like the cat's geometry is off, like it is getting squished
  down"). Her brow's stripes met between her eyes and her mouth was two
  lines falling from her nose, a scowl over a frown at her size; the
  stripes now stand apart high between her ears and her mouth is a w
  under her nose, its corners up, in every drawing that shows her face.
  Her leap's drawings were long and flat, and at his laptop's scale,
  where she's as tall as her gap, the screen's top held her square down,
  so a jump was a change of drawing and no rise: they keep her whole
  trunk now, tipped nose up, level and nose down, stand low in their
  square, and her square goes over the screen's top as far as her
  drawing is clear in it, so a hop is five cells high wherever she is:
  all the gap's height she doesn't fill, her leap's drawings each
  twenty-one rows of her thirty-two.
  The yarn's loose end was a few pixels drawn on the ball; it's the
  shell's to lay now, from the edge the ball came out from to the ball,
  and the ball turns as a wheel does. The string he'd asked for by name
  couldn't be drawn to read as one at her size, so what she chases is a
  butterfly, flying in, resting by her paws and off again from under her
  nose: named for what it is, rather than a string that reads as
  something else. A review that night found things he'd have seen,
  and they're mended: only a leap wholly on the screen goes
  over its top, so one from a top over the screen's no longer snaps up
  and back; a key mid-hop brings her down onto her window to land,
  rather than a fall she shakes off; a play that brings its own thing
  where her yarn lies shows it from its first frame as the yarn fades,
  where it used to wait behind the fade and appear; the butterfly is up
  as it crosses the edge either way, its wings beating by the clock;
  and the ball's turn is a belt of strands turning, so each drawing is
  plainly another.

- **The gap between windows is thirty-two pixels** (2026-12-14, at
  Joel's word, of the margin's cat: "i think i want slight more padding
  around windows to give her more room", and an hour on: "i am convinced
  that i will want larger margins and in-between window padding to give
  my kitty some more room to be expressive and for things to feel not so
  tight"). It was twelve since 24 October, when sixteen read better in
  the margin's mock but cost every window four pixels he wouldn't give;
  he gives them now. Sixteen is the scale's next step and was "slight";
  his second word asked for more than that, so for a morning it was
  `space.xl`, 24. The cat he then asked for, a good portion of the gap
  at two of the screen's pixels to each of its own, sits 28 tall, so
  it's `space.xxl`, 32, round the screen and between windows alike,
  since niri has one gap. The letters beside her and the corner's things
  stand in her square at her pixel, so they grow with it: two of the
  screen's pixels to each of theirs on his laptop, one on his monitor,
  where the marks that stood in the margin before them were half the gap
  tall. A machine that
  wants another sets `jitsusama.theme.shape.gap`.

- **The margin's cat stays on her window while his fingers hold its
  view** (2026-12-14, at Joel's word: "when i use my touchpad to move my
  window over and haven't committed to it yet, the cat stays fixed on the
  screen instead of staying in the window position it was in"). niri's
  IPC says where tiles rest, and a view under a gesture rests nowhere, so
  nothing could follow it until he let go. Guessing it from the touchpad
  in the shell would have drawn a second opinion of where niri's view is;
  niri says it instead, in an event of its own that carries no layout,
  each time the gesture moves the view and once as it's let go, with the
  speed its spring sets off at. The windows daemon keeps the last word
  for each workspace, and tells it only to who asks for it by kind, so a
  swipe wakes nothing that draws no tile. The cat is drawn that far aside
  of her place and comes to rest on niri's spring; her place, which her
  walks and plays reckon from, is still where her window rests.
  Workspaces held between two under his fingers are said the same way
  (Joel, 2026-12-16: "the cat still stays fixed on the screen when moving
  workspaces instead of staying fixed on the window it is perched on,
  same with the dog & mail &etc"): she, the puppy, her toys and the mail
  are drawn as far down as the workspace in front is from its rest, and
  let go onto the next she rides on from there into her move to it.

- **A shutdown says what it waits on plainly, in the serif, and names the
  generation running** (2026-11-07, from Joel's photographs of a restart).
  The restart's screen read "waiting on User Manager for UID 1000" in a
  sans, under a foot naming the generation booted days before rather than
  the one running, which the restart boots. A slow job is now said by its
  kind in our words: "waiting on your session to close" for a person's
  session, "waiting on something to stop" for anything else, and to start
  at a boot; the unit's name goes to the journal, for whoever looks. A
  shutdown's splash starts from the system, whose fonts lacked the serif's
  cut, so the cut joins them. The foot at a shutdown names the newest
  generation that is the running system; a boot keeps the entry it chose.

- **kitty draws every letter at its own size** (2026-11-04, from the m
  of "limit" drawn visibly smaller in the terminal at 1.5). Texture
  healing gives a wide letter beside narrow ones, such as that m between
  two i's, a glyph reaching into its neighbours' room. kitty draws each
  glyph inside its own cell and shrinks one that's wider to fit, so the
  healed m came out small (githubnext/monaspace#222). kitty alone draws
  the face without its contextual alternates, which are texture healing,
  in all four styles; the ligature sets stay, as does texture healing
  everywhere else monospace is drawn. A kitty that drew a healed glyph
  whole, over its narrow neighbours, would bring it back.

- **A notice reads in three groups, at the launcher's size** (2026-11-03,
  look 3, from Joel's "the differing font sizes, and too much information
  on lines really felt gross and unrefined" of 24 October and "i'm also
  seeing some whitespace issues with the notifications, feeling quite
  cluttered" of 3 November). Who or what it's about, strong in monospace;
  a unit below, what it says, in the serif upright; a step below, the signature,
  muted in monospace: the name Joel knows it by (AI Spend, never a
  process's name) and, on the right, when. The mark of what sent it stands
  in the card's mark column beside who, centred on its capitals, as a
  launcher row's mark does (2026-11-06, so the two can't drift apart). All
  three are at the large step, as the launcher is. The
  frame stands an inset and a step from the ink on every side, to the
  capital's top, the first letter, the last and the signature's baseline,
  as the launcher's card does. The card is as wide as what it says needs to
  hold about 40 of the serif's letters on a line at that size, beside its
  mark and inside its room, worked out from the card's columns. The
  line of offers and the held card's key hints went, as the clutter he
  named: a click does what the card is about, and the keys reach every
  act. Held, the card shows its acts under a rule at once, each by its
  command name, so it shows what : offers without a hint. The track
  playing, beside it in the same column, reads the same way.

- **Actions read apart from figures, and a figure draws its range in
  braille** (2026-10-24, at Joel's word: "it is hard to tell actions from
  stats"). Every row wore a mark in its kind's hue, so the battery's
  health and Turn on do not disturb led the same way. Now the mark says
  the sort of row: an act its own in its hue, a row holding more its mark
  in the edge colour, and a figure none. In the approved spike graphs were
  drawn in braille, ten characters over a dim track of every dot, after
  block characters read as "too blocky"; the track shows a graph's ends
  whatever it holds, and one width keeps every graph in one column.

- **The margin's marks sit at the top centre, lit rather than grown**
  (2026-10-24, at Joel's word on the drawn marks: "i don't like the line
  under the teacup"; "they also seem to be shadowing on top of a window
  which i don't like. they seem to still be breaking my aeshetic
  somehow"). The marks wore the lock screen's text shadows, one set off
  down and right, which is lopsided at six pixels, and one sixteen pixels
  soft, which reached past the twelve pixel gap onto the window. Grown to
  twice the gap in Now, they crossed the windows' borders wherever
  they sat, as anything past the gap must. So each mark has a shade of
  its own, a pixel round it, and nothing grows: the accent alone points,
  since Joel is already looking once he's asked. Research on placement
  found the top centre about half as far from where he looks as a corner,
  less crowded and symmetric, and the iPhone's island grows from there;
  against it, status sits at the right on every desktop, and a centred
  row shifts when one comes, so it slides. The cup lost its saucer, whose
  line read as a mark of its own.

- **The margin's marks are drawn, each in a square, and grow in What's
  on** (2026-10-24, at Joel's word on the built marks: "the icons are super
  small and feel very tight"; "everythng has to be symmetrical for my
  OCD"; "i want them to be inset from the right edge to where a maximal
  windows right edge should be and slightly inlayed from that"; "when i
  open what's on, they enlarge and overlay"). Measured on the laptop, the
  gap above the windows and the one beside them were both twelve pixels;
  the marks looked tight because they filled the strip, two pixels off
  each side, eight apart, and ended twenty pixels in, lining up with
  nothing. A taller gap would take room from every window, which he
  wouldn't give, so each mark got a square cell with the same room all
  round, the row ending on the windows' edge. Font glyphs went to mush at
  six pixels in the mock, so the theme draws its own, and the struck bell
  and microphone cut a gap along one side of the slash, since one filled
  over the mark read as neither.

- **The margin is marks alone, and the drawer goes** (2026-10-24, at
  Joel's word: "having a little square in my top right doesn't really let
  me know what is happening"; "having different width lines of a few
  colours does not tell me anything"; "every pixel of my screen is
  precious"). The research behind it (calm and peripheral displays, the
  aircraft's dark cockpit) found a colour or a length can't say which
  thing is which out at the edge of the eye, and an unlearned sign is
  slower than a picture of its thing. Three rounds were mocked at full
  size in the theme. Pulls, badges and coloured wants read "too busy", and
  the drawer "really feels out of place with the rest of the launcher and
  lock screen", since no other surface was shaped like it. Glyphs at
  their font's own heights set off "my autism infused OCD", so each now
  stands the same height, inside the gap the windows already leave, since
  a taller gap would move every window. The third round, "it seems nice i
  think", is what's built: marks alone, level, coloured only by how much
  each asks, with their words in the launcher's Now, a surface Joel
  already knows. A sixteen-pixel gap read better in the mock but cost
  every window four pixels, so twelve stays.

- **A row says its kind, and a thing is one row** (2026-10-23, at Joel's
  word: "seeing multiples of the same thing gives me executive
  dysfunction"; "i have an impossible time knowing what i'm looking at").
  Four ways of saying a row's kind were drawn at full size in the theme's
  own type: the kind at the right edge on every row, its chord moved to
  the foot; the kind in a narrow column after the mark; no kind, as
  before; and the kind at the right only on a thing's row. A column of
  kinds pushed every name right and read as a table, and no kind left
  "Slack" the program and "Slack" the window looking alike. A sentence
  ("Lock the screen") already says what it is, so only a thing says its
  kind, muted, and an act keeps its chord where it was. Typing "tuple" had listed
  the program, its window, its room and people by scattered letters; the
  program and its windows are one row now, found by words, and a window
  only by its own title.

- **The launcher has one foot, and a held notice speaks its keys**
  (2026-10-22, at Joel's word: "i don't like losing the context hints in
  the status bar, the look of the status bar breaks my aesthetics hard.
  some of the new interactions feel slightly out of place with the other
  ones that i have been liking."). A second line under a hairline, in
  small type, with a word before every value and dots between, was a
  second foot and a busy line, and took the hints' place. The foot is one
  line again: the keys on the right, the selection's note on the left, and
  when it has none, the glance, each fact its mark and the least that
  tells something, at the hints' size and step and all muted, the two
  crossfading; at Joel's word ("it needs to feel fucking polished ... and
  also not steal visual focus"; "feel free to reduce what it shows
  depending on context"), it's whole only at home, and mid-task only the
  time and what wants him. The held
  notice chose its offers with the side arrows, which in the launcher step
  in and out, and said its keys in a second footer; now the right arrow
  steps into its verbs as rows, the history's own, and the one footer
  says the keys where it said when. Since 3 November it says none: held,
  its acts show at once, each with its key. Since 5 November those keys
  are commands, since no Vim key steps into a line (Joel: "where in vi
  does that step into shit?").

- **The splash says what it waits on** (2026-10-21, judged against the
  taste without a round). A boot or shutdown that stalled said starting or
  shutting down and nothing more, and a restart's screen froze when its last
  stage began. Once a job has run three seconds, the line under those words
  names it, in the body face and in the description systemd gives it:
  waiting on Docker Application Container Engine (since 7 November, in our
  words rather than systemd's, above). One is named at a time,
  the longest running, until it ends, so the line never flits; a job that
  ends in time is never named, so a calm boot shows nothing new. A
  shutdown's last stage says what it's doing in the theme's words, sent as
  keywords. The line sits in the prompt's place, a step under the words it
  adds to, and goes while something is asked. Live words are lifted as the
  pictures' are, the wide shadow drawn once as a halo stretched to their
  width, since Plymouth can't blur, so the boot's own messages now share the
  body face and the lift. systemd's status lines are kept off the console,
  which they woke over the firmware's logo before the splash could draw.

- **A failed boot says what stopped it** (2026-10-18, judged against the
  taste without a round). A boot that drops to the emergency shell, the
  initrd's or the system's, showed systemd's status lines and sulogin's
  words, and with root locked sulogin opens nothing, so nothing said which
  unit failed. Before the shell asks, each failed unit is listed: the
  failure mark in alert, the unit strong with its description beside it,
  and the last its own programs said muted under it, wrapped between words
  rather than cut. A line of air parts the units, and the way out comes
  last with its keys strong: Ctrl+Alt+Delete restarts, and Space held as it
  starts gives an older generation. A shell asked for with nothing failed
  adds nothing.
- **A generation that won't boot is passed over, and said** (2026-10-17,
  judged against the taste without a round). The boot menu stays hidden:
  systemd-boot never shows it for a generation out of tries, and a menu
  is a question asked at the worst moment. A new generation gets three
  boots to bring the machine's services up; after that the last good one
  boots by itself, and once the session can show notices it says which
  generation failed, as a critical notice that waits to be read.
- **The console wears the theme's face** (2026-10-17, judged against the
  taste without a round). The console drew in the kernel's Terminus, square
  and technical beside everything else. It now draws in the theme's
  monospace face at Medium, drawn at build into the kernel's own 16 by 32
  cell: at one bit a pixel, the regular weight's stems fall on one pixel in
  some letters and two in others, where Medium's stay at two. Box drawing is
  the face's, carried to the cell's edges so lines join; the blocks are
  drawn exact. It's loaded in the initrd, so the disk's prompt wears it too.
- **The consoles signed in on are kmscon's** (2026-10-21, at Joel's word:
  "the glyphs aren't working on console, so the prompt looks like shit,
  also, the font looks very dissimilar and ideally would be slightly
  larger. also there is no padding on the edges of the screen"). The
  kernel's console can't hold the prompt's marks, draws a bitmap that only
  approaches the face, and runs its text to the screen's edge. kmscon draws
  the face with Pango at the terminal's size, padded as the terminal is and
  in its colours, so a console reads as the terminal does. The kernel's
  console keeps the boot, the disk's prompt and the emergency shell, where
  kmscon can't run. Above the login prompt, either console greets the
  account as the greeter does and gives the keys back to the desktop, drawn
  as the failed boot's are, in place of NixOS's banner, whose console name
  kmscon gives as its pseudo-terminal.
- **niri's own screens never show** (2026-10-17, judged against the taste
  without a round). niri draws its screenshot screen, its key list, its
  question before quitting and its banner for a configuration it can't
  read in near-black boxes with white words and red or green borders, and
  no theme reaches them. Rather than patch four screens to wear the theme,
  none opens: the launcher shows every layer's keys, Picker.qml picks a
  region by the keys, Log Out quits without niri's question, and the
  build refuses a configuration niri can't read. A check holds the keys
  and Log Out to it.
- **The panic screen wears the theme** (2026-10-17). The log a panic draws
  for ten seconds before the reboot is in the theme's text on its
  background, like the console and the boot, not white on black. The
  kernel takes colours only as it's built, so another theme rebuilds it.
- **The rest of Neovim's screen goes quiet** (2026-10-16, judged against
  the taste without a round). The line's own number sat a column left of
  the counts around it, in muted; it now stands in their column, in
  strong. Tildes past a buffer's end, a fold's "+--" and row of dots, and
  the dashes in a diff's gaps are gone: a closed fold shows its first line
  coloured as code on the fold's shade. A line cut at a window's edge or
  foot ends in the more mark, not the prompt's mark or @@@. A terminal is
  named by its program, not its term:// address, and a file fugitive
  opens at a version is told from its root with the version after it,
  beside its branch. Every file's mark takes the text's colour, as the
  finder's already did, and trouble lists problems flat under each file,
  named from where Neovim is, without the whole path or tree lines.
- **pi's panels keep the accent for keys** (2026-10-16, judged against the
  taste without a round). A gate's edges, title and scrollbar were all in
  the accent, beside the one key that was, while the footer's keys were as
  muted as their words. Now the edges are hairlines in the rule colour, the
  title is bold in strong, the scrollbar takes the theme's scrollbar
  shades, and every key the footer names is drawn as a chord: the key in
  the accent, its word muted after it. Tab and Ctrl+# gained the words
  they lacked, and the view on screen is marked by its word in text. The
  review gates' rows moved one column right, onto the margin every other
  row keeps. A gate docked above pi's editor leaves its closing rule to
  the editor's border rather than lay a second hairline on it. Three
  accents stay because they're keys or a state: a code to type, a
  pipeline's current stage and the active tab's number.
- **kitty's cursor rests** (2026-10-16, judged against the taste without a
  round). The block in strong, fading on WezTerm's 800 ms, stays: it's
  legible and quiet while typing. It used to blink for as long as a window
  had focus, motion on a screen nobody's touching and an animation kitty
  draws all the while; it now rests, solid, 15 seconds after the last key.
- **The launcher's caret rests while typing** (2026-11-17, judged against
  the taste without a round). It faded from the moment a key landed, so
  the shell drew every frame while Joel typed and each key waited for its
  turn to be drawn. It now holds lit for one fade after each key, as GTK's
  and macOS's fields do, and blinks as kitty's cursor does once he pauses.
- **octo's keys speak the language** (2026-10-16, judged against the taste
  without a round). octo's buffers held 117 keys of its own in words like
  "Buffer close (close issue)" and emoji, with its defaults still bound
  beside them, and none in the key map. Every octo action is now in
  keys.nix in plain words, and octo binds nothing else. Where the
  language has a word, octo's keys use it: Return adds and w takes away or
  closes, Ctrl+L reads again, and [ and ] step with the thing's letter,
  [ C a comment or thread and [ v a changed file, so octo no longer gives
  the quickfix list's and the symbols' steps other meanings. The
  notifications' keys, which never worked behind Space, are the finder's
  Ctrl+R, Ctrl+X and Alt+X.
- **Space finds in every one of Neovim's groups** (2026-10-16, judged
  against the taste without a round). The language says a group then Space
  finds among what it holds, but eighteen groups, git, search, tests and
  looks among them, had no Space. Where a group holds things, Space finds
  one; where it holds things to do, Space finds one of its keys by what it
  does and runs it as if pressed, listing only the keys that work in this
  buffer. Found by typing, so nothing has to be remembered past the group's
  letter. neovim-finds-in-every-group holds that every group has one.
- **Neovim pairs with one agent, pi** (2026-10-16, judged against the
  taste without a round). Neovim carried three: Claude Code's plugin on
  Space a, which started a server in every Neovim for a Claude Code that
  never came, opencode's, which nothing ever loaded, and neovim-pi. pi is
  the agent in use, so neovim-pi stays and the other two go, and Space a
  with them until neovim-pi has keys worth giving it. fzf-lua was already
  the one picker; Snacks' picker is never turned on.
- **pi's status line speaks the prompt's language** (2026-10-16, judged
  against the taste without a round). It drew the folder from home in a
  colour of its own, the branch beside it with no marks, fields between bars,
  the panel's usual height as a square, and how hard the model thinks as an
  emoji and a small number. It now tells the folder from its root, by the
  prompt's own markers, and keeps the branch at the right end, muted, with
  the prompt's marks from the prompt's git-engine, asked when something may
  have changed it, so nothing polls. Fields are two spaces apart. How hard
  the model thinks sits beside the model, a mark in the level's colour and
  the level's word muted; the panel's height shows only when it isn't the
  usual one. pi-tells-where-as-the-prompt-does holds that the two agree.
- **Neovim's finder is a float like the rest** (2026-10-16, judged against
  the taste without a round). fzf-lua draws on the floats' shade with a step
  of it round the list and the preview, dims nothing behind it, and takes
  the theme's colours: the prompt's mark in the accent, a hairline under
  what's typed, the chosen row in the selection's colour. Its title starts
  at the list's edge, over the prompt. A file reads as its name in strong
  and then its folder in text, since muted words can't be read on the
  selection. The folder isn't in the prompt, nor the file over the preview:
  the status line names the folder, and goes on naming the file under a
  float rather than the float itself. neovim-floats-by-shade holds it.
- **Neovim's floats stand apart by their shade** (2026-10-16, judged against
  the taste without a round). A problem in full, a language server's note, a
  notice, the suggestions, the outline and a change's preview are each drawn
  on the floats' shade with a step of it round their words, never a line
  round them, and nothing behind shows through. A notice is its mark and then
  its words, the mark in its level's colour. A suggestion is its word and the
  mark of its kind; the kind's name and its source said the same on every
  row, so they went. neovim-floats-by-shade holds it.
- **Neovim starts with only what draws its first screen** (2026-10-16, on
  Joel's word that it be as fast as the rest). Six plugins load as it
  starts; the rest wait for a module, a command, an action or an event,
  and the background ones load once the screen is drawn. Nothing it does
  as it starts waits on another program. The Lua language server reads
  Neovim's own runtime and roots at the prompt's markers, so it answers in
  seconds rather than a minute. neovim-starts-with-only-what-it-draws
  holds it.
- **Neovim's status line speaks the prompt's language** (2026-10-16,
  judged against the taste without a round). lualine drew powerline arrows,
  a mode block on a shade, a tab line repeating the root and branch, and
  breadcrumbs, and couldn't draw the prompt's path or marks. The status line
  is now Neovim's own: the file told from its root as the prompt tells a
  folder, the mode as a word in the accent after it (where the prompt puts
  its mark, so nothing to its left moves), and on the right the branch,
  muted, with the prompt's marks. Fields on the right are two spaces apart,
  a mark and its count one, so each count reads with its own mark. Git's
  state comes from git-engine, asked when something may have changed it,
  so nothing polls. Hints and notes stay in the sign column and the problems
  list, since they change nothing Joel would do. Where the cursor is goes
  unsaid: the number column gives the line, and Ctrl+G tells the rest when
  asked.
- **Eight of Monaspace's ten ligature sets** (2026-10-16). The sets are off
  until asked for, so kitty drew texture healing alone. Now fontconfig gives
  the face equals, comparisons, arrows, tags, Markdown's marks, the centred
  colon, double arrows and the other tags, each still reading as the operator
  it stands for. The F# shapes stay off, since they draw |> and <| as
  triangles, which are characters of their own; so does the centred period,
  which draws a range such as 1..=10 in middle dots. kitty still shows the
  plain characters under the cursor.
- **Told only what costs access or money nobody chose** (2026-10-15,
  from a replay of every detector over 26 weeks after the burn). A new
  model sent a notice ten times, each a model chosen on purpose, and a
  day leaning on one model was listed 32 times, every one the week after
  a switch to a newer one. A new model or tool is now listed, a day's
  mix of models is the report by model's, and what's told is a cap, a
  refusal, what the provider says, a sign-in only Joel can give,
  a day on course for twice the costliest of eight weeks, pi spending
  from sessions no log here knows, and a credential nobody knew
  spending, which may be a leaked key.

- **A burn is a working hour's pace, and only a note** (2026-10-15, from
  Joel reading the findings). Agents left working overnight raised the
  loudest alert, since the burn judged 4 a.m. against the $3 that hour
  usually costs, though they spent what a busy afternoon does. Now an
  hour runs hot only past twice a working hour, whatever the time, and a
  burn is listed in the collection, never told: running into a cap is
  what costs access, and the caps already say when that's likely.

- **The AI spend collection, in three rows** (2026-10-15, from three
  directions drawn side by side: the facts as a list, the cap first, and
  the fewest rows). The first screen said the week twice, this week since
  Monday beside the cap's last seven days, and held a premium day at 0%
  and a forecast nobody had asked about. Now it's today, each cap longer
  than a day, then the periods before: a day's cap is behind today and the
  next seven days behind the week's cap, whose days are the week that can
  stop work. The periods once sat behind an Earlier row, which put a
  period's cuts four steps deep, so they're in AI spend itself. What's near a
  cap leads as a finding, so the rows can stay plain. The margin's header
  stays how today stands, since a cap's share there would run past it.

- **The AI spend collection, laid out as the others** (2026-10-14, after
  its first boot). The first collection drew whole sentences beside its
  rows, which ran over the names, said the week three ways, and listed
  every report and every source's error at the top, so it read as a mess
  and a boot without network sent three notices. Now each row is a name
  and a figure of a few words, its detail in the footer and its parts a
  step in, each fact once: a cap's dollars in its footer, the basis only
  when it's weaker than a bill. A finding that wants a look leads, since
  the cursor starts there. The mark says the kind of row: the dollar for
  how things stand, a trend line for what was found, a tick for what's
  expected, the chart for a report and the door for a sign-in. A source
  down a moment is nothing, since boots and wakes outpace the network.

- **What AI use costs** (2026-10-14, chosen without a round, to be seen).
  The question is asked at a glance and answered when something's wrong,
  so today's spend is in the launcher's foot, against what a usual day
  had spent by this hour, and reaches the margin only when a finding wants
  a look: a cap close or reached, a raise about to end, a burn. The daemon
  works out every string, the desktop draws them, and while the screen is
  shared it draws a second set with no amounts. The mark is a dollar sign
  (md-currency-usd), plain where a console draws it. The chord is Super+U,
  for usage, since $ is a layer away on the ErgoDox. No sparkline:
  a row's words say whether today is usual, and the collection holds the
  days for whoever wants them.

- **A quick look at a picture or a document** (2026-10-12). Opening a
  picture or a document is most often a glance, so each opens in a viewer
  that's quick and shows nothing but it: swayimg for pictures and drawings,
  zathura for documents, since no one program does both well. A picture
  floats in the middle of the screen at four fifths of its size, a look
  rather than a place to work, with its name and place in the folder for
  two seconds and the accent only on the gallery's selected picture, and
  e takes it to GIMP, or a drawing to Inkscape, and closes the look. A
  document tiles, since reading sits beside work, with its pages recoloured
  into the theme, hue kept, and Ctrl+R to see them as printed. SVG opens
  in swayimg rather than Inkscape for the same reason a PNG doesn't open in
  GIMP. Both programs go on past a setting they can't take, saying so only
  as they start, so each has a check that runs it.

- **A screenshot to mark up** (2026-10-12). A screenshot is most often
  taken to point at something in it, so the launcher offers the newest to
  edit in GIMP, at home just below the window in front for two minutes
  after it's taken, and found by typing after that. Every screenshot lands
  in one folder, niri's own and the region ones the desktop takes with grim,
  and niri tells the desktop only of its own, so the folder is what's
  watched; it's made at login, since niri makes it only with its first
  screenshot. niri and the desktop already say a screenshot was taken, so
  GIMP's row adds no notice of its own. GIMP's and Inkscape's dialogs float
  by niri's own rule for windows with a parent.

- **An editor gets the screen's width** (2026-10-12). At half a column,
  GIMP's docks cover the picture and Inkscape's leave a sliver of the
  drawing, so their main windows open as a full-width column, gaps kept,
  and Inkscape no longer covers the screen edge to edge as it asks to.
  Super+R still narrows them. Each main window is matched by the title it
  opens with, so its splash and dialogs keep floating.

- **A drawing begun from the launcher** (2026-11-09). Inkscape's page in
  Programs holds New Drawing, a fresh copy of the account's template opened
  in Inkscape, and New Drawing From the Copied Picture while the clipboard
  holds an SVG, or a picture whose size its history keeps, which it's made
  the size of. Each is a file in ~/Pictures/Drawings, beside the camera's
  photos and the screenshots, rather than in the runtime folder as GIMP's
  copied picture is: a drawing is saved where it was opened, and one in the
  runtime folder would go at the next boot. Its Recent is the drawings
  Inkscape opened lately, from the list GTK keeps for it, each saying when
  and its drawer its size as its SVG says it, in its own units.

- **Who's in a call, and a call that rings** (2026-10-12). Tuple on Linux
  leaves unfinished the notices its Mac app gives: someone joining,
  everyone else gone, a ring. Its daemon still writes each to its log, so
  the desktop says them. Who joined and who left are notices that matter only
  as they happen, since the panel names who's there; the last one leaving
  offers to leave as well; a ring wants Joel in the margin and offers to
  bring forward Tuple's window, where it's answered, since the command
  can't; and a ring nobody answered is kept, as a missed call. Names come
  from Tuple's contacts, asked once for anyone not yet known. Muting is now
  Tuple's own, which the others see, rather than the microphone's, which
  has its own mark, and Tuple's answer says how Joel stands even when the
  desktop had it wrong. Tuple's windows reach niri under one name with no
  title, and most are small, so all of them float at the size Tuple asks
  for. Its cursor over a share is a layer no rule reaches, and nothing of
  Tuple's is kept out of a screencast, which would draw the share black. A
  call link opened in the browser comes back as tuple://join, which
  Tuple's Linux command doesn't take, so its desktop entry does. What
  fills each message's blank was read from the program, not yet seen with
  a second person in the call, so a blank that isn't a number shows as
  "Someone".

- **A call, while it lasts** (2026-10-11). Tuple on Linux is a command and
  a daemon with no window to look at, so the desktop is where a call shows:
  a phone in the margin while Joel's in one, as recording and sharing are
  marked, and a panel that says how long and offers what a call needs. A
  call's link arrives pasted in a chat, so a copied one puts a row to join
  it first on the launcher's home, and Joel's own room is opened from there
  with its link copied to hand on. Sharing starts from the panel only while
  nothing's shared, since the sharing mark is where a share stops; muting
  is the microphone's, since Tuple says nothing of its own mute. Who's in
  the call, a ring, and Tuple's transcripts wait for Tuple to say them on
  Linux.

- **What's playing, for a moment and while it plays** (2026-10-11). Joel
  plays music from Spotify, spotify-player and his phone, and wanted the
  track only when it changes or a media key is pressed, then gone. Of three
  directions on the panel, a meter at the bottom, a notice in the corner
  with the cover, and words lifted by the halo with no box, he chose the
  notice: it's where he looks for what just happened, and the cover is
  recognised before the words are read. Then he asked for something to say
  music is playing at all, from any player, so the margin carries a note
  while one plays and none while paused. Both come from MPRIS, so a
  browser's tab or mpv counts as Spotify does, and the media keys go
  through the desktop, so they act on the player it shows. Seen in every
  state with two players, the card had to follow the player a key acted
  on, since pausing one hands the music to the other; play resumes the
  last player paused, not the last started; two of one name are told apart
  by what they play; and a player is offered to be shown only when it has
  a window, since opening its program would start a second one.

- **A launcher that finds what's meant** (2026-10-11). Research into
  Raycast, the launchers before it and the work on learning keys found two
  complaints above the rest: modes entered before typing, and lists too long
  to read. The launcher matched as fzf does, a word's first letter starting
  a word and a match more scattered than the best dropped, which is what
  Alfred and LaunchBar knew. On 2026-10-23 Joel asked to turn even that off:
  scattered matches, and the same thing listed twice, left him reading rows
  to rule them out. Each word typed now starts a word of what it finds,
  unbroken, ranked by fzf's bonuses, and a collection found whole stands
  alone for what it holds. It learns from picks as LaunchBar and
  Firefox's address bar do, keyed by what was typed. A check holds both its
  rankings and its speed, run in Qt's own engine.

- **A wallpaper that stands still** (2026-10-10). Of eight wallpapers shown
  on the panel, from none to tiled damask, Joel kept Omarchy's two Osaka
  Jade landscapes: the glowing city behind the desktop, being darker and
  calm behind windows, and the green woods and mountains on the lock
  screen, a threshold where a brighter picture belongs. The picture stands
  still while the workspaces move over it, as niri's guide describes, since
  a picture sliding with each workspace is motion that means nothing.
  Dimming the picture, or fading it into the night behind text, hid the
  wallpaper Joel picked it for; text set on it is lifted by offset shadows
  instead, and the picture shows whole. The overview's status moved above
  the overview so the workspaces no longer cover it, and the lock screen's
  time and field sit low, under its sky.

- **Woods behind the desktop** (2026-12-14). Joel asked for "a wallpaper a
  bit more foresty" than the glowing city. Omarchy's third Osaka Jade
  picture is a street, a photograph of a forest is grey beside the theme's
  greens, and the green woods and mountains are the lock screen's, so the
  desktop's is drawn for it: hillsides of spruce stepping back into mist
  under a low moon, one cabin window lit in gold, in the theme's own
  pigments and flat as the lock screen's picture is. A script in the
  `wallpapers` input draws it, so it can be drawn again at another size or
  in another theme's pigments. It's darker than the city, a mean luminance
  of 0.033 against 0.049, and holds nothing bright but the moon, which
  matters now that a terminal lets it through. It has no stars, since a
  scatter of points behind text is noise. The city stays in the input, one
  line of the theme away.

- **The woods drawn nearer, the page a shade clearer** (2026-12-14). Both
  of the day's changes reached Joel's laptop unseen by anyone, and a
  screenshot of his screen showed what the mock-ups hadn't: he keeps one
  full-width window to a workspace, so the picture shows bare only in the
  margins and otherwise through his terminal's page, and behind most of
  his words lay empty sky and far trees, the page 8 levels of 255 from
  end to end. Shown that screen beside a drawing of it, he picked the
  drawing: tall spruce across the frame, wooded hills to a higher
  horizon, the cabin larger in a glade, and the page clear by 12%. The
  cabin's window has four panes, since one lit oblong read through the
  page as a cell of the terminal's, and the sky is drawn down to night at
  the top, where the corner's pictures stand. 12% is the clearest that
  keeps his words at Lc 75 over the lightest the woods get, 75.6; over
  white it would be 73.8, so the theme now says how light and how dark
  its picture gets, a check reads the picture to see it, and the words
  are held over that rather than over anything a screen can show. A
  theme that doesn't say is held over white and black as before. A page
  already open keeps the opacity it started with, which is kitty's: the
  change shows in the next terminal opened.

- **Another picture clears 8%, and another machine keeps the theme**
  (2026-12-15). A second review read the fix below. A machine that named
  its own picture was held over white while its page still cleared by the
  12% Osaka Jade says of its woods, so it stopped building: it now clears
  8%, which holds over white, unless it says otherwise or its theme keeps
  its page more whole than that. kitty's ssh
  kitten gives every colour its scheme leaves out kitty's own, so a
  window on another machine drew its selection, its cursor and a
  program's sixteen colours as kitty ships them, not as the theme has
  them: the scheme now says them all, and a check has kitty read it back.
  On that lighter page a program's yellow, blue and bright black, 4.5:1
  to 4.8:1 on the terminal's own, read 4.17:1, 4.34:1 and 4.05:1, left so
  within the bound a clear page already gives them.
  The picture's reader is watched in each of red, green and blue at both
  ends, reads a picture kept in greys, and refuses a level bash can't
  count. What the margin's cat draws under a page's edge is left unheld,
  with its figure (Colour, a terminal's page).

- **The woods' ends are the woods' alone, and a floated page isn't held**
  (2026-12-14). A review found two places the hold over a picture's ends
  said more than it held. A machine that named its own picture kept the
  woods' ends, and so was held over a picture it didn't show: it's now
  held over white and black until it says its picture's own. And a
  terminal lifted to float lies over a window, not the picture, where a
  page clear by 12% keeps Lc 73.8 over white. That one stays, said with
  its figure: Joel picked 12% over his woods, his terminals stand in
  columns, and holding a floated page would put the page back at 8%. The
  check that reads the picture is now watched to refuse: a picture a
  level past either end, and a measurement short of six levels.

- **Another machine's page holds its words** (2026-12-14). A terminal on
  another machine is told by its page, tinted 7% towards the machine's
  hue, which lightens it; through a page clear by 12% its words fell to Lc
  73.2 over the lightest the woods get. Less tint didn't mend it, 74.5 at
  3%, and would have said "elsewhere" more quietly, so the words there go
  15% towards the strong text instead, the least that holds, 75.1, and the
  theme refuses a page of either kind whose words don't. Muted text and a
  program's blue, yellow and bright black stay as they are, bounded by
  that hold and said with their figures (Colour, a terminal's page).

- **A terminal's page hints at the picture** (2026-12-14). Joel asked for
  his terminal windows "to have the slightest amount of transparency, to
  just vaguely hint at my wallpaper". The page is clear by 8%, and only the
  page: kitty draws its text and cursor whole, where niri's own opacity
  would have thinned the letters with it. Mocked over the woods from 0.86
  to 0.96, the hint is all but gone at 0.96, a hillside 2 to 4 levels of
  255 from the sky, and at 0.90 text over a white picture falls under Lc
  75; at 0.92 a hillside stands 4 to 7 levels from the sky, enough to
  notice, and text holds 76.0 over anything (the page went to 12% the same
  day, once he had seen it: the record above). Blurred, as a
  floating surface is, the same picture read as a smudge, and the hint Joel
  asked for is of the wallpaper, so nothing blurs it. niri no longer draws
  a window's border as a slab behind it, which would have tinted the page
  jade where the keys are. Every other window stays opaque: a browser's
  page or a reader's is its content's ground, not ours to thin.

- **The overview's status wears a halo** (2026-10-11). A card behind the
  status, mostly opaque, read well over the workspaces but was "the large
  block overlapping", and Joel asked for shadowing instead, letting text
  and marks overlap with no opaque box. Of a card, the plain wallpaper
  shadows and a halo, he chose the halo: twelve shadows centred on the
  letters, from 1 px to 40 px, each the deepest colour at 0.95.

- **One language for every surface** (2026-10-10). The launcher took a
  dozen rounds. Boxes inside boxes, mixed sizes and spacing, and Mona Sans
  names beside a monospaced command line all read as clutter. Joel chose
  the launcher set wholly in Monaspace at one size, a command line that
  completes in place over a list, a hairline between them, the accent frame,
  and a cloudy surface that only hints at what's beneath. From it came the
  language above: one meaning per property, a kind for each sort of
  surface, colour on marks only, chords drawn as marks, and marks leading
  only the lines to act on. A mark hanging over indented text, a badge
  beside the block, a mark at the end of its first line, a drop cap and a
  sender written into the border were all tried for notices and prompts,
  and each read as slightly off. What stayed: the padlock beside the dots,
  and a notice signed in its footer. Look 3's first gap (2026-11-03) gave
  a row's words back to Mona Sans, at the name's size and on its baseline
  beside the mono name, so the name is found first without a second size.
  On 4 November those words went to the serif upright, as every sans of
  ours did, when Joel said a sans felt out of place in the launcher.

- **Windows are framed by a hairline, rounded a little** (2026-10-10). Of
  seven directions shown on the panel, from square 2 px borders to a ring
  outside the window, Joel chose the one between: a 1 px border in the
  accent on the focused window and in the edge colour on the rest, corners
  rounded to `space.s`, gaps of `space.m`, on the deepest background. Every
  window keeps an outline, so the grid reads, and only the focused one
  carries the accent.

- **The monospace face stays Nerd Fonts' MonaspiceXe** (2026-10-10). Nerd
  Fonts' patched Monaspace and Monaspace's own NF builds keep exactly the same
  OpenType features: texture healing's eleven contextual lookups, the ten
  ligature sets and every character variant. Monaspace's own build adds the
  wide and semi-wide widths, but lacks 1,579 characters the patched one has,
  among them every Braille pattern, which btop draws its graphs with, and
  those would fall back to another face. The variable font has neither the
  symbol glyphs nor anything the static faces lack but its width axis.
- **Muted text is sage, not Osaka Jade's own muted** (2026-10-10). Omarchy's
  muted measures 2.90:1 on the background, too faint to read, so muted text
  is its hue made just light enough to pass (4.52:1), and the original
  stays for rules and marks that aren't read. Still to be judged by eye.
- **Text is linen and muted is reed** (2026-10-31). Measured by APCA on the
  background, parchment, Omarchy's foreground, is Lc 67.6, under the 75 body
  text needs, and sage Lc 34.3, under the 60 any text needs; and sage's hue
  sat 46° from parchment's, so rank read as a change of hue. Text is now
  linen (Lc 78.9), Omarchy's light foreground, and muted is reed (Lc 60.8),
  linen's own hue and chroma made darker, so rank is lightness alone. Sage
  stays for the terminal's bright black. Judged by screenshot in Osaka Jade.
  Flexoki Light passes as it was, its faintest muted pewter on flax at Lc 63.1,
  so nothing in it changed.

[surfaces]: #surfaces
[commands]: commands.md
[decisions]: #decisions
[taste]: ../modules/theme/SKILL.md
[pixel]: #every-pixel-accounted-for
[themes]: #themes
[space]: #space
[budgets]: #latency-budgets
[colour]: #colour
[vi]: #vis-keys
[keyboard]: #the-keyboard
