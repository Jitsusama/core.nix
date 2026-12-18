# The Live Sites' Kit

What every live local site shares, in TypeScript for the browser, built
and tested by [`site.nix`][site] and served at `/local-sites/kit/`, where
a site's compiled imports land.

| File          | What it holds                                                 |
| ------------- | ------------------------------------------------------------- |
| `act.ts`      | what a page may ask done of a feed, one act asked of it, and one on the house |
| `acting.ts`   | where a page may act: the acting name, a browser proven as his |
| `ask.ts`      | a look read for its ask row, and the answers it may send      |
| `borrowed.ts` | the closed alphabet a choice is trusted in, and its widths    |
| `cell.ts`     | a cell's link to the launcher, and the cell a link names      |
| `document.ts` | a document's parts, its keys and its switch, wired on load    |
| `feed.ts`     | a watch of a daemon's feed: connecting, live, stale or broken |
| `fold.ts`     | a long list folded to seven rows, how many more, what's unlisted |
| `home.ts`     | the home's cursor over the sites, its keys and its switch     |
| `keyed.ts`    | a list drawn by record key, so an update touches only its rows |
| `known.ts`    | how a keyed list knows a focused control again in its new drawing |
| `keys.ts`     | the keys a page answers, and its list of them shown on `?`    |
| `keylist.ts`  | what every list of keys ends with and how its groups stand    |
| `placed.ts`   | a placed document's own list of keys, given the kit's card    |
| `outline.ts`  | an outline's rows: each found, the cursor's marked, one opening in place |
| `pressed.ts`  | a press and the pointer on a row heard, and the reader's own act |
| `records.ts`  | a daemon's records, held as its watch tells them              |
| `status.ts`   | the line saying how live a page is and since when             |
| `steps.ts`    | stepping a cursor, gg's two presses and an older line's keys pressed by tap |
| `theme.ts`    | the theme switch, on real radios, and the look it keeps       |
| `walk.ts`     | an outline's walk: its cursor, what is open, its steps, keys and drawing |
| `switch.css`  | the switch's styles, for a document placed with its own       |
| `keylist.css` | the card every page's list of keys is drawn as                |
| `head.css`    | the first head a page opens with                              |
| `quiet-head.css` | a redrawn page's head and its foot                         |
| `panel.css`   | what both heads end with: an empty place's words              |
| `sprig.svg`   | the sprig the redrawn head masks a way home and a cursor with |
| `ask.css`     | the ask row's styles                                          |
| `tests/`      | each of them tried against a stand-in socket and clock        |

The `tests/` folder holds a test for each script but `theme.ts` and
`home.ts`, which have none yet; `known.ts`, which keyed's focus cases
(`keyed-focus.test.ts`, and `keyed-form.test.ts` for forms) try through the
list, drawn by `focused.ts` in `rows.ts`'s list; `pressed.ts`, which the
network and home pages' browser cases try with a real pointer; and the
stand-ins they share,
`stand-in.ts` for a feed's socket and `hands.ts` for a clock moved by hand.
`outline.test.ts` and the walk's two, `walk.test.ts` for the steps a reader
takes and `walk-drawing.test.ts` for what a drawing does, share `outlined.ts`,
an outline's rows and a window standing in for a page's, each row answering
a selector as a browser's does; the walk's two walk `walked.ts`, a page
drawing those rows as the walk says they stand. Node runs them as the kit
builds.

## The List of Keys

Every page writes its keys and nothing else, one
`<div class="keylist" id="keys" popover>` holding a `<div class="groups">`
of `<section>`s, each a `<dl>` of rows under an `<h3>` or none, and the
kit draws the rest once for all of them: `keylist.css` the card, low in
the window and centred, cloudy over the page it belongs to and as wide as
its words; `keylist.ts` the look as its last line, its name for a reader
of the screen, and how its groups stand. The card is one size on every
page, the reader's own size of type, whatever size the page reads at. A
page that pins something to the window's foot, as the map does its one
line, says how tall it stands in `--keys-clear`, and the card stands
clear above it.

- **The browser shows it**, as a popover: the head's control says
  `popovertarget="keys"`, so it shows and goes with no script, and `?` and
  F1 toggle it (`keys.ts`), once for each press however long a key is
  held. Nothing is dimmed or laid out again, and nothing takes focus or
  wears a ring nobody chose. A browser from before popovers shows no
  list; the page's own keys answer there as they do everywhere, and so
  does a look's switch a document wrote outside its list.
- **The page's keys carry on under it.** A key the page answers, pressed
  with the list up, puts the list away and acts: it is the key looked up.
  A key the page doesn't answer leaves the list up. Escape puts the list
  away and does nothing else, so a page whose own Escape lets go of
  something never hears that one. A press beside the card puts it away.
- **The look is two keys from anywhere.** Tab with the list up goes to
  the look worn, where the arrows wear another; Tab or Shift+Tab from
  there puts the list away, and focus is back where it was.
- **Its shape follows its words.** The groups stand in as many columns
  as fit with every meaning on one line (`keylist.ts`): side by side
  where they all fit; in fewer columns where they don't, going down them
  in the page's order and split where the card is shortest, as the map's
  longest group stands beside its other two in half a window; and under
  one another where no two fit, then sharing one column of keys in a card
  as wide as its widest row. It is never wider than the window less an em
  either side, nor taller than the window less an em and a half above and
  below: its rows then scroll inside it, the look still in sight.
- **It says no key every list answers.** No row is spent on `?` or F1,
  nor on Escape putting the list away (a page whose Escape does something
  of its own says that), and the card has no name drawn and no way out
  to press. A key
  pressed twice is one keycap, `gg`; two keys on a row are two things, in
  the order their meaning says them.
- **A reader of the screen** finds a region named Keys, is told once,
  politely, that a key showed it (a press on the control says so itself,
  as any button that shows something does), and hears nothing as it goes.
  The line that tells stands only while a list a key showed is up, so a
  page at rest keeps the one line that speaks which it wrote.
- **A reader who asks for less** is given the ground whole, with no blur,
  for less transparency; the card's edge under forced colours; and no
  rise or fade for less motion. Under a finger each look is a whole
  target that reaches no neighbour's word.
- **A look worn moves nothing.** The root keeps a scrollbar's room, and a
  root first restyled reads the window's width anew, so `theme.ts` reads a
  layout and restyles the root once as the page starts, and the first look
  worn finds the page already where it rests.
- **With no script** the control still shows the keys. The look is drawn
  by the script that makes it act, so none is shown that would do nothing.

A document placed before the card was drawn wrote its list by hand, a
`<dialog id="keys">` with a sheet of its own, and is never built again:
`placed.ts`, which only `document.ts` asks for, gives its rows to a card
in the dialog's place as the document loads, and `kit.sh` ends
`switch.css`, the one sheet of the kit's such a document links, with the
card's. `heads-are-the-kits` reads every redrawn page's markup for the
card and for nothing the kit draws, and the machines' page's two live
tests measure it and use it (`modules/system/site/tests/`).

## A Page Drawn as an Outline

A page drawn as one outline, as Code is, takes its rows from `outline.ts` and
its cursor, what is open and every walking key from `walk.ts`. This is the
port between the two, whole: what the page hands, who draws in which order,
what markup the kit reads, what it sets, and what the page's sheet owes each
mark.

### What the Page Hands

It makes one `Walk` of its outline's element and a `Walking`, and keeps no
cursor and no way down of its own: it reads `walk.cursor` and `walk.path`.

- `draw` writes the outline's markup from `walk.path` and the page's own
  state, whole, before it returns, and does nothing else. It says `false`
  where the page has nothing to draw from yet, which leaves the outline, the
  way and the cursor as they were.
- `hides`, where the page has it, says whether rows still there may be drawn
  no more, as while a name is found. Unsaid, a row on the way down that isn't
  drawn is gone.
- `unfold`, where the page has it, is what a press on a row marked `fold`
  does: the page changes what it keeps, calls `walk.redraw` and follows its
  own address. Unsaid, a fold opens in place as any row does.
- `follows`, where the page has it, follows the way down as an address does.
  It is called once a press or a row's going has changed `walk.path`, and
  draws nothing.
- `part`, where the page has it, gives the part of a row whose strength the
  sheet changes as rows step back. Unsaid, it is the row's line.
- `letGo`, where the page has it, is what stepping out does with nothing
  open, as letting go of a name being found. It answers whether there was
  anything to let go of, which is how minus knows not to go up yet.

Minus is the way up. It steps a layer out at a press, as Escape and the left
arrow do, and with nothing open and nothing for `letGo` to let go of it
follows the way home the page's head draws, up to the sites' home, where the
cursor is put on the site left (`home.ts`): minus in an editor's view of a
folder goes up to the folder holding it, and so does this. Going up takes a
press of its own: a minus held down steps out of every layer and stops
there, since `listen` tells each action whether its key is repeating. Escape
and the left arrow never leave a page. The walk says the key on the way home
(`aria-keyshortcuts`), which `quiet-head.css` draws after its words, in room
it holds from the first paint so the link never moves. A page with a step
out of its own, as the map's out of a cell, makes its minus from the walk's
`minus`, handing it each layer in the order they come off.

### The Order of a Drawing Is the Walk's

A page never calls its own `draw`. Whatever moved, a record, an address
landed on, a fold, a name being found, it calls `walk.redraw(marking)`, which
does, in this order and before it returns:

1. `draw`; where that says `false`, nothing more.
2. Unless the page `hides`: the way down is cut short of its first row drawn
   no more, `draw` again, then `follows`.
3. Each block still folding away, the row shut last and every row shut
   inside it before the outline was next drawn, is stood back whole where
   its row is open again, and left to fold, with nothing done at its end,
   where it isn't. One left so is the walk's no more, and stays folded to
   nothing for as long as its element lives, so `draw` leaves no block
   under a row it draws shut.
4. `has-open` is set on the outline while anything is open.
5. The cursor stays on its row, or goes to the innermost open row still
   drawn, or the first, when its row is drawn no more or no hand has put it
   anywhere; then it is marked as `marking` says.

So `draw` is synchronous, marks nothing, scrolls nothing, follows nothing,
asks the walk only for `path` and `cursor`, and may run twice in one
drawing. A press goes the other way round: `toggle` changes the way, calls
`follows`, then draws, a shutting only once its block has folded away over
the theme's `--arrive`, so `follows` can't count on the rows being drawn as
the way says. A page sets what is open without a press through
`walk.path = ...` and the cursor through `walk.putOn`, then calls `redraw`;
it marks the cursor without drawing through `walk.mark`.

### What the Page Draws

This is all the kit reads of a page's markup:

- The outline is one element that takes focus and keeps it while its rows
  are walked, a `tree` to a screen reader. The window is what scrolls: an
  outline in a scrolling box of its own is not brought to an opened row.
- A row is a `[role=treeitem]` named by a `data-id` no other row has.
- A row's first element is its own line: what is scrolled into the window,
  and the part that steps back unless `part` says another.
- A row says `aria-expanded`, and the right arrow opens only one saying
  `"false"`.
- An open row's block is a `[role=group]`, a child of the row, grown and
  folded away by its block-size, so a box and not `display: contents`. The
  rows a row holds are drawn inside it, which is how the kit knows a row's
  holders.
- A row's ways out are a `.ways`, a child of its block: the last thing an
  opening scrolls to show where they are the last thing in the block, and
  where a page sets more after them the opening scrolls to the block's
  end. Each way is an `a[data-way]` wearing its key.
- `deepest` marks the row open deepest, whose ways out the keys follow.
- `fold` marks a row handed to `unfold`, where the page gives one.
- `--arrive` and `--ease` on the root say how long a block and a strength
  take, and on what curve.

### What the Kit Sets, and the Sheet's Part

The markup never writes these:

- `id="row-N"` on each row, by its place among the rows, naming the cursor's
  row to a screen reader. The ids share the document's one space, so a page
  draws one outline: a second would repeat them.
- `aria-selected` on each row, and `aria-activedescendant` on the outline.
- `here` on the cursor's row. The sheet shows the cursor there: focus stays
  on the outline, so no row has a ring of its own.
- `still` beside `here`, where the cursor's mark is not to come in: a
  drawing put the cursor there, not a key or the pointer. The sheet lets the
  mark arrive only on `.here:not(.still)`, and not at all with less motion
  asked for.
- `has-open` on the outline while a row is open. The sheet steps back the
  rows off the way. A strength it changes by opacity on the `part` is eased
  by the kit; anything else, or anything elsewhere in the row, changes at
  once. Code hands no `part`, and its sheet fades a drawing inside the line
  and quiets the words' colour, so its rows step back at once, drawn by its
  sheet alone.

These names are the kit's on every page. One that already means something
else in a page's sheet is scoped or renamed there before the page takes the
walk. The map's sheet has three, each tied to a class of the map's own, so
none bites until an outline's row wears that class too: `.row.still`, an
ended cell's row with no pointer, which the cursor's row would become were
it a `.row`; `.fold`, its disclosure, whose rules reach a `summary` and a
`.turn` inside one; and `.t-mark.here`, where the keys rest on a machine.

The kit is typechecked with `noPropertyAccessFromIndexSignature`, so a field
a record may lack is read as `record["field"]` and only a declared one as
`record.field`. A site extending its `tsconfig.json` takes the flag too.

[site]: ../site.nix
