# The Disk's Page's Tests

The tests of how the disk's page reads the disk-account daemon's records
and draws them: its logic run by Node's own test runner when the local
sites build the page, and the built page read live in a browser.

## The Record They Read

The disk-account daemon is a module of its own (`modules/disk-account`),
answering the kind `disk-account` with a record keyed
`disk-account:<mount>` for each disk. Its own suite has it serve the
record of an account that says every field, for the root's disk read at
a fixed moment (`served_of_the_root`, in
`modules/disk-account/src/serve/tests/tells.rs`), and that record is kept
here as `daemons-record.json`, as served: the `key`, `kind` and `read_at`
the daemon adds are in it, under the names the daemon gives them. It is
the one file both suites read: a case there fails, saying which field,
once the daemon serves otherwise, and `daemon.test.ts` here reads it as
it is, adding nothing, and draws it. The day the other
tests read (`disk-account.json`) is made by hand, for figures a disk
might hold, and is held to that record's fields: each one, in its shape,
and no other. The shape is `disk-guard account --json` with `key`, `kind`
and `read_at`, which the daemon adds as it serves a record, less its
`schema` word, since a record is known by its kind, and less what would
say where anything is:

- no `path`, and no `path` of a swap file, whose sizes stay;
- no `roots` of a class, and no `name` of a class's folder, whose sizes
  stay, the largest first;
- no `name` of a root in the store's `other_roots` nor of an owner in
  its `owners`, and no `store`, the store's own path;
- no `item` of a budget, the folder it is on;
- `count_notes` as how many notes the count had, and `budgets_unread`,
  `quests_unread_long` and the store's `quests_unread` and
  `trees_unread` as true or false,
  where the command's answer holds sentences that name a config, a
  folder, a quest's README or a tree's record.

It keeps each class's name with who makes it and what it's for, each
kind of root's name, and the kernel's name for each drive in `written`.
A word among those that holds a slash it tells as nothing, lest a path
stand under a word's name, so a class its machine named with one comes
with its sizes and no name, and the budget on it with no class. The
key's mount is the one place a record tells: the feed always passes a
key, and the page draws the mount where it says which disk it shows.

`disk.nix` declares the fields the feed passes, each whole, from a list
written by hand (`modules/local-sites/disk-fields.nix`): the fields the
page reads off a record's top, and no other. Beside it there is the list
of fields the daemon tells there that the feed holds back, each with its
reason: the swap files' sizes, when the guard last measured what holds
the disks and since when it has owed such a measure
(`holders_owed_since`), which the page draws nothing from, whether a
quest has been unread, or a folder of quests unlisted, for more than a
day (`quests_unread_long`), which the page doesn't draw yet, and the
record's kind. Two checks
that need no browser hold the pair:
`disk-feed-decides-each-field-the-daemon-tells`, that every field the
daemon's record has at its top is in exactly one of the lists and
neither names another, and
`disk-feed-passes-what-its-page-reads-and-no-more`, that the fields
passed are those `model.ts` and `kept.ts` read off `record`. So a field
the daemon comes to tell at a record's top reaches no reader of the feed
until it is decided there, and a `path`, should a daemon come to tell
one, is held back with the rest. Both decide a record's top and nothing
nested, as the server trims: inside a field the feed passes, the
daemon's own table (`modules/disk-account/src/serve/told.rs`, held to
the guard's list) is still the only gate, and the daemon tells no path
and no folder's name there. What the tests here hold of places is
therefore the page's half: it reads no field that
would hold one, so a record that does carry a path, a class's roots or a
folder's name, as an older daemon's might, reads into no account and is
drawn nowhere. That the daemon tells none is its own suite's to hold.

## The Tests

- `model.test.ts` tries a record read as a disk's account: its rows the
  largest first; the rows summing to what the disk has in use straight
  after a count and once more is written by day, and what has gone since
  the count reckoned once more is cleared; a class told with no name as
  a row all the same, its bytes in the sums, judged against no line and
  never said as unread, with each budget told with no class counted, and
  only a class that says no size unread; each class against what it may
  hold, and at its line within what a tenth of a GiB can say or a
  twentieth of the line, whichever is less, as a folder is; a folder
  past its line counted and never named; a path or a folder's name an
  older daemon tells read into no account; a disk off Btrfs, which waits
  for no count, and one not yet counted; budgets that went unread, and a
  yes to that left stale; the count's notes as how many; a record it
  can't read said, one whose mount opens on no slash, or is empty, read
  into no account however whole it is, one whose mount ends on a slash
  read into an account whose own address names another mount, one
  whose mount the address refuses, for a tab, a joiner of no width, a
  line separator or its length, read into an account whose own address
  names none, and a
  disk whose record read into no account told
  from one no record names; two disks with `/` first; and each drive
  kept under its name.
- `daemon.test.ts` tries the record the daemon's own suite has it
  serve: read
  whole, with nothing unread, each class a row, the rows summing to the
  disk's use and each figure where the record says it; each part of the
  page it feeds drawn from it, the sentence, the lede, a class's row and
  the filesystem's own, the sum, the disk's lines, the count's notes,
  the log, the stores, the hold and the stamps; the same account read
  from it once trimmed to the fields the feed passes, which the build
  hands in as `DISK_KINDS`, so a field the page reads however its code
  spells the read is one the feed passes; that again of the record with
  its use, what is divided and what none has counted other than the
  page reckons where none is said, and of it with the budgets unread,
  since as served it says what the page falls back to; each field the
  feed passes as one whose loss alone changes what the page reads of
  one of those three, so none can be dropped unseen; and the day in its
  shape, naming each field it has, in the shape it has it, and no other.
- `words.test.ts` tries the words: sizes as the guard's own command
  writes them, with no comma and a tie to the even digit; a moment by
  the clock or with its day; the sentence and each of its turns; the
  lede against Joel's line, and at it; the lede counting classes alone
  as classes, with a row beside them past its line said by its own name,
  alone and after them; a disk off Btrfs promised no count; a count that
  missed a night; the two stamps; a row's state as a word with by how
  much, or at its line, in MiB where its line is far under a GiB, and
  as told no line where its class is told no name; names listed as a
  sentence lists them; and what is said of a daemon never heard, by the
  server's reason: that none runs
  on this machine, only where that reason is the server's own line for a
  socket that isn't there, or that one isn't answering, as for a
  daemon's refusal that merely holds those words; and that page's standing line,
  which says why without the socket's path and never how anything stood,
  and nothing twice where the kit gives the reason for a watch that
  gave none.
- `address.test.ts` tries what the page's address names: a disk by its
  mount from the root, and no disk by other words, by a name longer
  than a path can be or by one holding a control, a mark of format or a
  line break; words from the root that a link chose naming one all the
  same, since the rule bounds an address and refuses it nothing; a
  name ending on a variation selector or on a space named as written;
  a name's trailing slashes dropped and the root's own kept; the
  disk asked for once the address changes, a name of no disk the page
  holds an account of going where the address holds no fragment and
  staying through the skip link's, a disk whose account it holds
  staying through both; and a
  mount the address names said back whole to 64 characters and cut past
  them, never inside one.
- `hold.test.ts` tries the hold: each crate's area its share of the disk,
  the cargo standing to where the disk's use is and never over the water
  once more has gone than the count knows, the filesystem's own across
  the keel, the drawing wide and narrow, a name drawn as a crate's words
  where it fits, never as markup and never closing the attribute its key
  is kept in, the cursor's crate marked, and each figure where it stands
  clear: the line's over the line or under it, the guard's budget giving
  way to the water's, no word over the hull's rail however full the disk
  or high the line, with what's in the hold said under the swell and the
  line's figure under the line or the swell where they would stand
  there, what's open only where there's room, and what has
  gone since the count under the line, over it, over what's open or
  nowhere, as the water, the line and a narrow hold's own words leave
  room.
- `draw.test.ts` tries the markup under the hold: a row's words, mark and
  gauge, what it opens on, the sum and what has gone since the count,
  the disk's own lines by their share of their sum, a line the disk is
  at, what stands over the rows of a disk not judged or not counted, or
  with classes told no name, said once with the budgets told no class, a
  disk off Btrfs promised no count, and the count's notes as how many.
- `log.test.ts` tries the log and the stores: the log for one drive, for
  two by name and for a drive there on only some days, its wear from one
  day, swap-out said once and of the machine, a day after today left
  unsaid, and each kind of root by what it's for or by its name.
- `strays.test.ts` tries what may never reach the page, over everything
  it draws of an account with every fold open: a record's words as
  markup, a double quote of theirs closing an attribute among it,
  something that is no size reckoned with as one, a record that divides
  nothing while its classes are counted, which stows no crate and draws
  nothing at no number, and a path or a folder's name an older daemon
  tells.
- `drawn.ts` is no test: it gives those three what they share, a row by
  its name, the day's log of its drives and markup read as words.
- `day.ts` is no test: it gives those tests the day in
  `disk-account.json`, read as the daemon tells it or as an account, and
  moves it on to a day more was written or cleared on since the count.
- `daemons-record.json` is the record the daemon's own suite has it
  serve, a few bytes to a field. Nothing here shapes it or adds to it:
  the daemon's case fails until it says what the daemon serves.
- `disk-account.json` is a day's account in the shape above: a laptop's
  1 TB disk on 10 December 2026 at 69.2% full with four classes past
  what they may hold, under made-up names for the classes and kinds its
  machine declared. It is the disk straight after a count, its classes
  summing to what it stores; the ordinary daytime, when they don't, is
  `day.ts`'s `since`.

Each of those needs no browser and no daemon.

- `disk-reads-live-test.py` proves the built page reads live through the
  sites' server in Chromium, beside a stand-in daemon holding that day:
  the disk's use and a class's count moving while the reader's row keeps
  its place, and its fold and the keys where the reading draws that row
  afresh, what is written since the count and what is cleared since it,
  the moments said again as the clock moves with nothing told and
  nothing shifting, a window narrowed with the hold drawn again for the
  room left and the page no wider than it, a disk whose record goes, the
  daemon and the server
  going, a daemon never reached, said as none running on this machine
  where its socket isn't there, with no reading promised, and as not
  answering, with why and no path, where its socket refuses, each at
  both widths and held to the skill's shift probe as it arrives, then
  live and as it opens once a daemon answers there with no disk to tell
  yet, with the account drawn once it tells one and as it opens again
  once that disk goes, the page of a machine that runs none
  keeping what it said while the sites' server is away and back, never
  as how it stood, the server back while the daemon is gone said over
  the account with why and no socket's path, with nothing under the
  standing line moved as it went stale and then broken, nor at 320
  and 344 px as it went stale in three lines, and the glyph level with
  its words' first line, a record
  it can't read
  with the disk
  shown named beside it, a disk named where it stands in place of the
  root's, a line of the feed the page couldn't take said until the
  records come whole again, a path or a folder's name an older daemon
  tells drawn nowhere, with each field the feed declares sent and none
  it holds back or leaves undeclared, a record's words kept as words
  wherever the page writes them, a record keyed by those words on no
  slash, or by no mount, said unread and offered as no place, the keys,
  from
  either end where no row is stepped to, and a tap on j, k, a, g or G in
  the list of keys, with no digit offered to one, a second disk told
  after the page is drawn moving nothing, its row lying wholly under the
  head's standing line and over the hold's first ink at both widths in
  both looks, held there to the skill's probes and page checks with a
  press on the eyebrow's link arriving, nine disks staying on that one
  line, which scrolls within itself and brings the place of the disk
  shown into it, a middle disk's to the row's middle, the first's to
  its start and that of one that went and is told again in once more,
  while a reading of the disk shown leaves the row where the reader
  panned it, the row asking for no scrollbar and none taking room in
  it, Tab from the eighth place bringing the ninth, panned half into
  the row and held to be so, wholly into it
  with its ring inside its box, a press at a point in the part that
  shows of a place the row cuts showing its disk with the row unmoved
  as the click lands, at both widths under the same probes, a
  place wider than a
  phone's row brought to its start with its digit in view, where its
  disk is shown and where Shift+Tab reaches it from the place after it
  with the row at its end, the row's
  foot
  still over the hold's first ink at a desk's width, with four disks and
  with nine, once the disk shown is 95% and then 99.5% full with its
  line at 97%, and where each of the drawing's two figures stands
  highest and is still written over, the water's at 88.79% full and
  the line's with the line there, a second disk
  kept through an address that names none, an address whose words open
  on no slash naming no disk and drawn nowhere, as the page opens and
  once it is open on a second disk, where a name holding an override of
  direction, a line break or a space of no width names none either, nor
  one longer than a path can be, a name from the root that no disk has
  said back all the same, isolated and cut at 64 characters, with the
  account off the page until the link to a disk that is told is
  followed, which is the decision left and held as one, such a name
  forgotten, with the first disk shown, once Back or an empty fragment
  leaves the address none, and kept through the skip link's, a second
  disk shown by its digit still the one shown and marked after Back to
  the plain address, and said by name with no account once it goes
  under that address, a disk
  asked for whose record can't be read said as unread and never as
  untold, and forgotten with the first disk shown once Back leaves
  the address no fragment, a disk asked for and no longer told, said
  as how it
  stood while the daemon and then the sites' server are away, its
  budget, and the web-design skill's page checks
  (`disk-site-reads-live`). The sites' server hands the page
  no line it can't read, so for that one case the test stands between
  the two in the browser and sends the page a line of its own.

No test here runs the page against the daemon itself: that record is
what ties the two.
