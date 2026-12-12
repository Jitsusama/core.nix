# The Machines' Page's Tests

The tests of how the machines' page reads the system daemon's records and
draws them as one outline.

- `model.test.ts` tries what the page makes of the records, the summary, a
  record per part and one per thing, without a browser: the parts in the
  summary's order, what it says of what isn't told or read, the word that
  says a machine costs money, and when the page may first draw.
- `sides.test.ts` tries what the page reads of a machine's looks list and
  its side: each readable, absent, unreadable or torn from the other, the
  side said from the looks where it can't be read, and what the page says
  it couldn't read.
- `outline.test.ts` tries which row a machine falls in, at hand, at work,
  idle, out of reach or stopped, by the word its node passes, its cells
  and whether it is reached; the rows in order and none for one with
  nothing in it; a heap's squares; and which of the idle are named.
- `readings.test.ts` tries what the outline reads of one machine: its
  three readings on one scale and the one a look names, each look's own
  tone, the last six digits a cloud machine goes by and the part their
  names share, and when those out of reach were heard, by day.
- `marks.test.ts` tries the drawings: a heap's squares on a flat ground,
  one standing for several past what a heap holds, a machine's screen, a
  meter, dots and bars, and a reading not read drawn hollow.
- `machine.test.ts` tries the words one machine is said in: its phrase,
  what asks in its tone, each reading with its figure, a machine not read
  or out of reach, its pairs, and a time by its day.
- `rows.test.ts` tries the words of the rows for many machines: what asks
  among a part of the cloud's machines, the sentence naming those stopped,
  what a row's machines share, and the days they were heard over.
- `across.test.ts` tries the words of the parts across the machines: what
  each says and its one figure, a part not read or read from a kept
  answer, which of them the last row names, and what the tab counts.
- `draw.test.ts` tries the outline's markup: a hundred machines as five
  rows until one opens, what each row opens to, the ways out on the row
  open deepest, what stands where no machine can be drawn, and that a
  record's words reach the page only as text.
- `address.test.ts` tries the page's address for a machine: the name it
  asks for, the rows it opens and where the cursor lands for one at hand,
  one in each part of the cloud, one only counted, one stopped and one the
  page doesn't have, as the records that may name it stand.
- `page.test.ts` tries that the page preloads every module of its own
  that it reaches only through another, so its first draw comes whole.
- `told.ts` is no test: it gives the tests a machine's record as the
  daemon tells one, the summary and parts around it, and the scale the
  page was drawn at, 107 machines.
- Node's own test runner runs every `*.test.ts` here as the local sites
  build the page, so `system-site-holds` fails when one does.
- `reads-live-test.py` reads the page Nix builds in a headless browser,
  beside a stand-in daemon holding `system.json` or that scale: the
  outline as the records change, stop and come back, a machine's address
  opening it, the page at rest in each state it was drawn in at a phone's
  width and a desk's, and the web-design skill's page checks. It is
  `system-site-reads-live`.
- `system.json` is that stand-in's records, under test names.

That the page and the daemon find each other on a real account is the VM
test `vm-the-system-page-reads-its-daemon`'s, in `tests/vm/sites/`.
