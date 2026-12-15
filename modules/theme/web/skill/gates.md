# The Gates

What a page must pass before anyone sees it. Load this at verification,
after the design is drawn and judged beside its model, never as the way a
page gets designed. A page shaped by these gates alone is fit to show and
still not his: on 15 November 2026 five pages passed them and he called
every one engineer-designed. `checks.md` runs them, with the probes beside
this file.

## What Must Pass

Five things are gates, not polish. A page that fails any of them isn't
published, however good it looks, and none is traded for another or for a
deadline. They are checked last, once the page is designed, and
`checks.md` runs them before every publish. A gate that a
design fails changes the design's detail, never its world: fix the
contrast of the tint, not the tint into the kit's default.

1. **What it says, read cold.** Strangers read the first screen, the
   headings and the whole page once, and a judge who never sees the page
   holds what they took to the message its builder wrote before designing
   it (`cold-read.md`). It's the one gate no look can pass, and a page
   that fails it isn't shown to him at all, as a draft either: it's
   rewritten from the message down. The voice is held beside it: plain
   words for a reader who wasn't there, Title Case or whole sentences for
   headings, Canadian spelling and no emdash (`writing.md`).
2. **Accessibility, with WCAG 2.2 AA as the floor and AAA wherever text
   allows, measured, and every site worked by keyboard alone.** A page some
   readers can't use is broken for them, whatever it looks like to the rest:
   "accessibility cannot be a third class person" (2026-10-22). "I don't want
   to have to click. i want to support clicking, but all sites need to be
   able to be intuitively navigated by keyboard and meet insane levels of
   WCAG AA+ accessibility" (2026-11-14). It's proven by the browser's checks
   and by a cold walk with the keyboard alone, never by eye.
3. **The parts.** The mark, the favicon, a figure for each part that
   explains, the head's names and the twin
   ([Every Page Has Its Parts](#every-page-has-its-parts)).
4. **The ways to move, and the room they take.** A keyboard reaching
   everything, the keys answering unannounced, and one quiet "?" that
   opens a Keys list holding the keys and the three-way switch, which
   Escape closes; nothing moving that the reader didn't move. None of it
   takes the page's room: no row of stops on a page read in one scroll, no
   line of key help, no switch drawn on the page, and the first thing that
   explains inside the first screen. A page built to the older rule, which
   asked for a key line and the switch in every head, was turned down for
   them on 11 December 2026 (`rulings.md`, The First Screen).
5. **The style.** The theme's colours and a space ladder, never a value retyped,
   and the layout's measure and edges. The faces and the tint are the
   site's own choice within `language.md`.

A page already live passes them twice, before its new copy goes out and
on the live page after, held to what it drew before the deploy: a look
lost that nobody meant fails the publish however well the new copy passes
alone, and the copy from before goes back at once. On 18 November 2026 a
tracker's guide lost its masthead, art and stylesheets to a deploy that
changed only its words, and Joel found it himself (`checks.md`, Before
and After).

The gates make a page fit to show. Only the design makes it his, and that
was judged before this file was opened (SKILL.md, The Process).

## Every Page Has Its Parts

A page built from this skill by a model that drafts plainly kept its type and
its keys and dropped everything drawn: no figure, no favicon, no mark in its
head. Set beside the page it followed, "all imagery is gone, no icon, a lot
missing" (2026-11-09). Words are what a model writes first, and pictures are
what it leaves out, so the parts are listed here, whoever builds the page,
and `gate.js` finds each one missing before it's published (`checks.md`).

- **The site's mark, drawn once and shown twice.** A small drawing in the
  site's own metaphor (a bottle, a crest, a spring), inline in the masthead
  above the title, and again as `favicon.svg`, so the tab says which site it
  is. The favicon is the mark's simplest form on a 32 grid at 2 px strokes,
  since a hairline vanishes at 16 px, in the tint of each look (`craft.md`).
- **A head that names it wherever it's shared**: a `<title>` that is the
  pithy title, the lede as `description`, `og:title`, `og:description` and
  `og:type`, and a `theme-color` per look, so a link in a chat or a tab
  strip reads as the page does.
- **A figure for every part that explains.** Each part under a heading holds
  a drawing or a table that carries its point ([Figures carry the
  explanation](rulings.md#a-page-to-read)). A part with nothing to picture, a
  changelog or a list of links, says so on its section in `data-figure`,
  as a suppression says why, and every page to read draws at least one.
  A dated record kept as written says why once, on its `main` or its
  `article`, rather than gaining a drawing only to have one.
- **Ornament at the joins**: a fleuron or rule drawn between parts, a drop
  cap or a crest at the threshold, in the story's own metaphor. The probe
  can't judge these; holding the page beside its model can ([Judging
  Without Him](#judging-without-him)).
- **The twin for agents**: `index.md` linked as the page's Markdown
  alternate, and `llms.txt` at the root.
- **The Keys list, with the switch in it, and one quiet "?" that opens
  it** (`help.js`), as `craft.md` draws them, with
  a skip link the first thing focus reaches and one `<h1>`,
  the title. The skip link is the kit's, `<a class="skip" href="#main">`
  from `base.css`, a whole target tall; a site never draws its own. An
  interface is held to the same, the live sites among them (`sites.md`).
- **A first screen that reaches the point.** The drawing or the first of
  the page's own words starts inside it at a desk's window and a phone's,
  and what only helps a reader move is one run of links there at most,
  of two lines at most, with no key help and no switch (`first.js`).
- **One column.** Every block of a page to read runs between the
  column's two edges or across the whole window, and things side by side
  fill their rows; a frame, a card in a row and a part that scrolls each
  hold a column of their own the same way, words set straight in a box
  among its blocks (`column.js`).
- **No wall of words.** On every page of it, the first and the ones
  behind, no more than 400 words of sentences run between one thing drawn
  and the next, and no more than 900 with rows and tables counted
  (`walls.js`).

An interface keeps every part but the figures, which its rows and charts
replace, and is held as it stands at rest besides (`rest.js`;
`interface.md`, What Every Interface Holds).

## Judging Without Him

- **Gates aren't taste.** A page that passed AAA, a keyboard walk and every
  width still "looks like shit" (2026-09-10), and so did the Code page,
  every part of it passed and never the whole (2026-11-15). The first-sight
  walk asks of the whole what no probe does (`checks.md`). Pass the checks, then look at it
  whole, at every width, every fold open, against this skill and the
  aesthetic skill's questions.
- **Turn each complaint into a measurement** before saying it's fixed, and
  keep the measurement as a check, so the fault can't come back: the short-line
  count, the overlap probe, the still-water sweep, the first screen's
  measure (`checks.md`).
- **A gate that asks for a thing can be the fault.** The page of 11
  December carried its key line and switch because this file failed a page
  without them, and nothing measured the room they took. When a verdict of
  his falls on something a gate required, change the gate with the rule,
  and its examples with both.
- **Fix the concept before the pixels.** When two rounds of polish don't
  register, the fault is structural: the focal point, the pacing, the type's
  roles. "having a hard time recognizing any improvements" (2026-10-21).
- **Judge the whole page after every fix.** One site swung from crowded to
  cramped in an afternoon because each fix was checked on its own and nobody
  judged the whole page. Every update starts with a cold read of the whole,
  and a part that doesn't come across is redesigned, not patched
  ([Layout That Holds](rulings.md#layout-that-holds)).
- **Hold it beside its model.** Open the page beside the one it's built like
  (the loved site in `examples/` it followed, or its own last good version),
  part by part, and list what that one has that this one lacks: a figure, an
  ornament, a mark, a fold. Add each, or say why it's gone. A probe finds
  a part missing; only this finds one done thinly.
- **Strangers before Joel.** The cold read's readers have never seen the
  page, its message or the session, and its judge never sees the page
  (`cold-read.md`). A reader the builder briefs, or hands one part, finds
  what the builder meant. They find words; they don't find space or
  craft, so they never replace looking.
- **A model reads harder than he does.** Given the whole of the 15
  December proposal, a model reader took its point; given its first screen
  or its headings alone, none did, and he hadn't either. So the first
  screen and the headings carry the verdict, a guess counts as a miss, and
  every word a reader lists as unknown is answered.
- **No probe asks whether it's the right kind of page.** Three pages sent
  back on 13 December 2026 passed every one, and one of them three rounds
  of readers asked what each part meant. What was wrong was the form: a
  plan built as a diagnosis, a decision built as an essay, a sketch built
  as a menu (`examples/what-went-wrong.md`). The form is settled before
  the design, from the situation (SKILL.md, The Situation First), and
  tested by the whole page's reader answering the situation's question
  (`cold-read.md`).
- **Don't polish for an empty room.** Ship small and often while the concept
  holds; stop and rethink when it doesn't.
