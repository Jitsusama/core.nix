# The Machines' Page's Tests

The tests of how the machines' page reads the system daemon's records and
draws them as one outline.

- `model.test.ts` tries what the page makes of the records, the summary, a
  record per part and one per thing, without a browser: the parts in the
  summary's order, what it says of what isn't told or read, the word that
  says a machine is lent, none where its entry can't say and its cost
  where no such word is told, the most cells it declares it holds, the
  launcher's link held to the name its row is drawn with, in the shape
  and to the length the daemon links, a machine
  counted once whatever its record leaves out, no builder counted among
  the machines, and when the page may first draw.
- `sides.test.ts` tries what the page reads of a machine's looks list and
  its side: each readable, absent, unreadable or torn from the other, the
  side said from the looks where it can't be read, and what the page says
  it couldn't read.
- `outline.test.ts` tries which row a machine falls in, at hand, at work,
  idle, out of reach or stopped, by the word its node passes, its cells
  and whether it is reached; the eight at hand drawn whole and the rest
  folded, every one not told from the cloud's among them; each row
  standing by its name through a reading, at hand and in each part of the
  cloud, whatever its cells or its trouble, and the row the reader has
  open or is on left where they have
  it, whole, folded or in its part, but one stopped; the rows in order
  and none for one with nothing in it; a heap's squares; and which of the
  idle and of those out of reach are named, any the reader holds among
  them.
- `readings.test.ts` tries what the outline reads of one machine: its
  readings on one scale and the one a look names, each look's own tone,
  the last six digits a cloud machine goes by and the part their names
  share, and when those out of reach were heard, by day, across days of
  23 and 25 hours.
- `marks.test.ts` tries the drawings: a heap's squares on a flat ground,
  one standing for several past what a heap holds, the ground just under
  the heap and filled as far as its cells, a machine's screen with the
  bar nearest full the brightest and each saying itself, in words made
  safe for markup, a meter, dots and bars, and a reading not read drawn
  hollow.
- `machine.test.ts` tries the words one machine is said in: its phrase,
  the room it has left or what asks in its tone, how far one on battery
  is charged, each reading with what is free as its figure, its cells
  against the most it holds, its signal, a machine not read or out of
  reach and what it still carries, its pairs, and a time by its day,
  across days of 23 and 25 hours.
- `room.test.ts` tries the room a machine has left as it is drawn and
  said together: a row at rest, a part of the cloud on its ground, the
  ground counted over its machines in reach and none drawn where their
  cells weren't read, a machine's processor in cores, its fullest
  reading said in words inside its part only where it is filling, a
  radio's signal as a meter, a cloud machine given no network line
  where the network wasn't read, and a laptop and a cloud machine
  opening to the same lines and drawn row for row alike.
- `rows.test.ts` tries the words of the rows for many machines: what asks
  among a part of the cloud's machines or those at hand folded past
  eight, each machine said once though it asks twice, one whose look has
  no tone that asks, the sentence naming those stopped and what they
  carry, what a row's machines share, the most cells they could hold,
  the days they were heard over, and cells that weren't read said only
  so.
- `across.test.ts` tries the words of the parts across the machines: what
  each says and its one figure, a part not read, not told yet or read
  from a kept answer, which of them the last row names, and what the tab
  counts.
- `draw.test.ts` tries the outline's markup: a hundred machines as five
  rows until one opens, what each row opens to, the ways out on the row
  open deepest, a machine the reader holds kept in its part, which says
  how many it keeps where it lists no other and says what asks in it,
  what stands where no
  machine can be drawn, where a
  landing's note stands, and that nothing is said of what wasn't read
  but that it wasn't.
- `worth.test.ts` tries that what is worth a look is said where it is
  counted: what a machine out of reach or stopped still carries, on its
  row and inside it, at hand and in the cloud, so the tab counts no look
  the page doesn't say.
- `fold.test.ts` tries the machines at hand folded into one row: a fleet
  of more than eight as eight rows and one fold, those not told from the
  cloud's folded and said so however few, what the fold opens to, what it
  says of cells that weren't read, a machine the reader holds there
  named though it is out of reach, and a machine opened inside it.
- `text.test.ts` tries that every word of a record reaches the page as
  text, markup in each string of every record, a key and an update's
  step among them, and each state drawn, and
  that a machine or a builder shown by a plain name is led to the map
  and its own address by its node's.
- `address.test.ts` tries the page's address for a machine: the name it
  asks for, the rows it opens and where the cursor lands for one at hand,
  one folded past the eight, one in each part of the cloud, one only
  counted, one stopped, one the reader holds in the part or the fold
  that keeps it and one the page doesn't have, as the records that may
  name it stand,
  by the node's own name.
- `page.test.ts` tries that the page preloads every module of its own
  that it reaches only through another, so its first draw comes whole.
- `told.ts` is no test: it gives the tests a machine's record as the
  daemon tells one, the summary and parts around it, and the scale the
  page was drawn at, 107 machines.
- Node's own test runner runs every `*.test.ts` here as the local sites
  build the page, so `system-site-holds` fails when one does.
- `reads-live-test.py` reads the page Nix builds in a headless browser,
  beside a stand-in daemon holding `system.json` or that scale: the
  outline as the records change, stop and come back, the rows and the
  one open left where the reader has them, at hand and in the cloud, a
  reading set in place under a selection and a press, a row, a note or
  a way out that goes taking only itself, a reorder moving the fewest
  rows, the outline reading as its last drawing written fresh, a
  drawing that fails part-way made whole by the next, a machine's
  address opening it, where its note stands, when it goes and when it
  stays, focus and the pointer on it, the room a machine has left at
  rest, a ground's words seen where no pointer can rest, the page at
  rest in each
  state it was drawn in at a phone's width and a desk's, and the
  web-design skill's page checks. It is
  `system-site-reads-live`.
- `keys-live-test.py` reads the same page's list of keys in a headless
  browser, which the kit draws once for every page, so this page's
  stands for them all: a card low in the window and centred, cloudy on
  the theme's deepest ground under one hairline, the page behind neither
  dimmed nor made to wait; a small share of the window at each size it
  is read in; nothing behind it moving as it comes, in a browser whose
  scrollbars take room; focus left where it was and nothing ringed,
  however it is shown; each key and its meaning on one line in the
  reader's own size of type; its groups side by side while every meaning
  keeps one line and under one another once they wouldn't; the look its
  last line, three words, a whole target each under a finger; its rows
  scrolling inside it in a short window; each ink read on its ground by
  both measures of contrast; what it does for a reader who asks for less
  transparency, forced colours or less motion; its keys shown with no
  script; and what a reader of the screen is told.
  `system-site-reads-live` runs it too.
- `keys-in-use-live-test.py` reads that list in use, in the same
  browser: a key of the page's pressed with the list up putting it away
  and acting, one the page doesn't answer leaving it up, "?" held down
  showing it once, Escape putting it away and doing nothing else, a
  press beside it putting it away and one on it not, and Tab reaching
  the look worn, where an arrow wears another, then putting the list
  away with focus back. `system-site-reads-live` runs it too. Both
  read the list by `modules/local-sites/tests/keys_sheet.py`.
- `system.json` is that stand-in's records, under test names.

That the page and the daemon find each other on a real account is the VM
test `vm-the-system-page-reads-its-daemon`'s, in `tests/vm/sites/`.
