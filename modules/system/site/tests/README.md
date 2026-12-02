# The System Page's Tests

The tests of how the system page reads the system daemon's records and
draws them.

- `model.test.ts` tries what the page makes of the records, the summary, a
  record per part and one per thing, without a browser: the order it draws
  them in, what it says of what isn't told or read, and that a record's
  words reach the page only as text. It also tries what is drawn: the
  legend's marks and words, each machine's section and its ties, the rows
  the keys step through, what a screen reader hears, and that the page's
  own files wear no weather words.
- `sides.test.ts` tries what the page reads of a machine's looks list and
  its side: each readable, absent, unreadable or torn from the other, the
  side said from the looks where it can't be read, and what the page says
  it couldn't read.
- `look-health.test.ts` tries what health the page gives each of a machine's
  looks: the daemon's own word where it says good, watch, bad or not read,
  none for any other word, and the look then listed as its machine is.
- `looks.test.ts` tries what the page lists first as worth a look: worst
  first across the machines and the parts, whose each is and where it
  leads, a part not read, eight at most and the rest counted, nothing
  said until every part has told, and every word escaped.
- `machine.test.ts` tries the words a machine is said in: the headline
  over the machines, its kind, each of its ties, and when it was
  updated, today, yesterday or on a date.
- `builders.test.ts` tries the builders the machines send builds to: read
  from a watch of their own as things of their own kind after the machines,
  never counted among them, said in the aside while none is worth a look,
  none drawn where the node names none, and a look at one led to it on the
  map, kept apart from a machine's of the same name.
- `called.test.ts` tries that a machine shown by its name made plain is
  led to the map by the node's own: its look past those drawn, its name
  and its cells where it is drawn whole, and its row out of reach.
- `apart.test.ts` tries that machines shown alike, by one plain name or
  unnamed, are each a section, a row, a look and a landing of their own, and
  only the one the node named as this machine is said to be it, its code a
  failed read where it has none, as the daemon keys each record by the
  node's own name or its place.
- `nameless.test.ts` tries that a machine or builder the node gave no name,
  shown unnamed, never leads to the map, where `#machine=unnamed` opens the
  one the node named so: its name drawn unlinked, whole or out of reach, no
  look led there, and the builders' card landing on a builder with a name.
- `bridge.test.ts` tries the bridge drawing: a pier for each machine, wide
  and narrow, its name and health over it, a dot for each cell and one
  for several past what a pier holds, on one scale, what lies past its
  piers, and every name escaped.
- `address.test.ts` tries the page's address for a machine: the name it
  asks for, and where the cursor lands for one drawn, one past those
  drawn, and one the page doesn't have, and when the records that may
  name it are still coming, overdue or all in.
- `away.test.ts` tries how the page reads with many machines out of
  reach at once: counted apart in the headline, no pier or section of
  their own, named together after those in reach with when each was
  last heard, one look between them, a place to go to them, and where
  an address for one lands.
- `stopped.test.ts` tries how the page reads machines the node says were
  stopped on purpose: counted apart in the headline, good unless
  something on one is worth a look, named in one quiet line that an
  address for one lands on, never a section, pier or place, never out of
  reach, while one lost beside them still is.
- `page.test.ts` tries that the page preloads every module of its own
  that it reaches only through another, so its first draw comes whole.
- `told.ts` is no test: it gives the machines' tests the summary and the
  machines' part around their own machines, as the daemon tells them or as
  the page has made them, so each names only what it is about.
- Node's own test runner runs every `*.test.ts` here as the local sites
  build the page, so `system-site-holds` fails when one does.
- `reads-live-test.py` reads the page Nix builds in a headless browser, beside
  a stand-in daemon holding `system.json`: the page as the records change,
  stop and come back, the cursor landing on a machine's address, even
  one whose record comes after the page has redrawn, and the
  web-design skill's page checks, its links to
  each thing's home among them. It is `system-site-reads-live`.
- `system.json` is that stand-in's records, under test names.

That the page and the daemon find each other on a real account is the VM
test `vm-the-system-page-reads-its-daemon`'s, in `tests/vm/sites/`.
