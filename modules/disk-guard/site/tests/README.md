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
  `quests_unread_long`, the store's `quests_unread` and
  `trees_unread` and the `unread` of `chunks_short` as true or false,
  where the command's answer holds sentences that name a config, a
  folder, a quest's README, a tree's record or a night's file.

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
day (`quests_unread_long`), which the page doesn't draw yet, the word
of a night's balance that left the disk short of room in no chunk
(`chunks_short`), which it doesn't draw yet either, what the disk
keeps that no file reads (`kept_unread_bytes`), which it doesn't draw
yet either, and the record's kind. Two checks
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
  a row all the same, judged against no line and never said as unread,
  and only a class that says no size unread; each class against what it
  may hold, and at its line within what a tenth of a GiB can say or a
  twentieth of the line, whichever is less, as a folder is; a folder
  past its line counted and never named; a path or a folder's name an
  older daemon tells read into no account; a disk off Btrfs, which waits
  for no count, and one not yet counted; budgets that went unread, and a
  yes to that left stale; the count's notes as how many; a record it
  can't read said, one whose mount opens on no slash read into no
  account, one whose mount ends on a slash or that the address refuses
  read into an account whose own address names another mount or none;
  two disks with `/` first; and each drive kept under its name.
- `daemon.test.ts` tries the record the daemon's own suite has it
  serve: read whole, with nothing unread, each class a row, the rows
  summing to the disk's use and each figure where the record says it;
  each part of the page it feeds drawn from it, the hold's row, a
  class's row opened, the filesystem's own, the hold opened, the drive,
  the store and the hull; the same account read from it once trimmed to
  the fields the feed passes, which the build hands in as `DISK_KINDS`;
  each field the feed passes as one whose loss alone changes what the
  page reads, so none can be dropped unseen; and the day in its shape,
  naming each field it has, in the shape it has it, and no other.
- `words.test.ts` tries the words: sizes as the guard's own command
  writes them, with no comma and a tie to the even digit; a moment as a
  value, by the clock or with its day; a count with how many nights old
  it is; a row's state as a word with by how much, or at its line, in
  MiB where its line is far under a GiB, and as told no line where its
  class is told no name; since when a line has been passed; names listed
  as a sentence lists them; and what is said of a daemon never heard, by
  the server's reason, with no socket's path.
- `address.test.ts` tries what the page's address names: a disk by its
  mount from the root, and no disk by other words, by a name longer
  than a path can be or by one holding a control, a mark of format or a
  line break; a name's trailing slashes dropped and the root's own kept;
  the disk asked for once the address changes; and a mount the address
  names said back whole to 64 characters and cut past them.
- `outline.test.ts` tries what the outline lists: the rows past a line
  with the furthest first and one with only a folder past its line after
  them, held to a line itself or to none; the rows inside their lines
  behind one fold, the largest first, nine listed and the rest behind a
  second, a row on the open path never folded away; rows with no class
  among them standing behind no fold; with no class held to a line,
  every class behind a fold of those held to none and no row within one;
  a class held to no line never a row of those within theirs, standing
  as a row where there are few and behind that fold where there are
  more; a fold naming the largest class behind it; what the hold says of
  a disk under, at and past your line, or held to none; what the drive
  says, of one drive, of several and of one whose only day is still
  being written; and what keeps the Nix store as a row of its own only
  where no class is the store's.
- `marks.test.ts` tries the marks: a crate's size by what its class
  holds, its tick at its line, gold over the tick and cream under it,
  and no gold within its line; the hull as full as the disk is, its ring
  at your line; the small crate filled as far as its line, and with no
  box where its row is held to none; the drive's slots; and a load, a
  share and bars to one scale.
- `hold.test.ts` tries the hold drawn large: each crate's area its share
  of the disk, the largest along the keel, the cargo standing where the
  disk's use is and never over the water once more has gone than the
  count knows, a crate named only where its name fits the room the hull
  has, a name drawn as words and never as markup, your line dashed where
  it was set, and no word over the hull's rail however full the disk or
  high the line.
- `inside.test.ts` tries what each row opens on: the hold on what is
  open, your line and how Btrfs counts it, with its facts and its way
  out; a class on its meter, its folders as bars and a size with no
  name, no more than thirty of them drawn and the rest said by count and
  size, who makes it and its facts; the Nix store on each kind of root,
  by fewer words where the page has them, with what no root keeps first
  and every meter to one scale, and past its line on how far past
  before those; each kind the page has fewer words for as one the day
  tells, by the sentence its machine declares; the swap files on their
  fullest days; the rows that are no class on what they are; and the
  drive on its days as bars, its rated life and what was swapped, said
  once for two drives, with a lone day still being written drawn hollow
  and said as no day's writes.
- `budget.test.ts` tries the days a line has been passed, as the hold
  says them: the guard's budget's by its name after the hold's facts,
  your line's by its own and before the budget's where the disk is past
  both, the two as one sentence naming both where the record tells the
  same days of each and as two where the disk was last within each on
  another day, a budget last kept by that day and the days since, and
  nothing, with no empty sentence, of a line the disk is within or at,
  which is left out of the one sentence whatever its days, or one whose
  days the record doesn't tell.
- `days.test.ts` tries that every day the page names says whose clock it
  is by: the day's account drawn with each row opened and read for a day
  with no clock, the pattern that reads it shown to find one, and a span
  of kept days saying UTC once, at its end.
- `drive.test.ts` tries the drives' days reckoned: one drive's mean a
  day and its fullest day, its wear from one day, two drives by name and
  one there on only some days, one whose only day is the newest kept,
  what the machine swapped out said once, and a day after today left
  unsaid.
- `draw.test.ts` tries the outline as markup: its rows in order, a row's
  drawing, name, phrase and figure, what is past a line gold after its
  diamond, each row pressed whole with nothing of the cursor in it, the
  fold opened to rows at its own level, the classes held to no line
  behind a fold that says so or as rows over the fold of those within
  theirs, one row open under itself, and what stands under the outline
  of a disk with no day of writes kept, not judged, not counted, or with
  classes told no name.
- `strays.test.ts` tries what may never reach the page, over everything
  it draws of an account with every fold unfolded and each row opened in
  turn: a record's words as markup, a double quote of theirs closing an
  attribute among it, a word every object answers to read as one of the
  page's own, something that is no size reckoned with as one, a record
  that divides nothing while its classes are counted, and a path or a
  folder's name an older daemon tells.
- `drawn.ts` is no test: it gives those what they share, a row by its
  name, the day's log of its drives and markup read as words.
- `day.ts` is no test: it gives those tests the day in
  `disk-account.json`, read as the daemon tells it or as an account, and
  moves it on to a day more was written or cleared on since the count.
- `daemons-record.json` is the record the daemon's own suite has it
  serve, a few bytes to a field. Nothing here shapes it or adds to it:
  the daemon's case fails until it says what the daemon serves.
- `disk-account.json` is a day's account in the shape above: a laptop's
  1 TB disk on 10 December 2026 at 69.2% full with four classes past
  what they may hold, under made-up names for the classes and kinds its
  machine declared. Two things in it are core's own words, since the
  page reads them: the class named Nix store, and what each kind of root
  is for, as `modules/disk-guard/nixos.nix` declares it, which
  `disk-day-says-what-the-machine-declares` holds. It is the disk
  straight after a count, its classes summing to what it stores; the
  ordinary daytime, when they don't, is `day.ts`'s `since`.

Each of those needs no browser and no daemon.

- `disk-reads-live-test.py` proves the built page reads live through the
  sites' server in Chromium, beside a stand-in daemon holding that day:
  the outline in its order with nothing in the head but what the page is
  for; each of the drawing's six states at a desk's width, a phone's and
  320 px, a mark on the first line of its words and every figure at one
  edge; what each row opens on, the Nix store past its line and a class
  of three hundred folders among them; the fold and the second fold; the
  fold shut taking an open row inside it and leaving open the store's
  own row, which stands outside it; the keys, the list of keys and a tap
  in it; the pointer; every row but the open one stepping back with its
  words still read; a shutting row still open while its travel is held
  halfway, and nothing travelling where less motion is asked for; the
  disk's use and a class's count moving while the reader's row stays
  open under the cursor; classes held to no line never said as within
  one, with budgets unread and with two classes set none; what is
  written since the count and what is cleared since it; the moments said
  again as the clock moves with nothing told and nothing shifting; a
  window narrowed with the crates named again for the room left, and a
  name the face cut shown again once the room is back; a reading keeping
  focus on the hold's way out; a disk whose record goes, with the
  outline's keys walking nothing while none is drawn; a page whose only
  disk came in a record it couldn't read; the daemon and the server
  going, and the server back
  while the daemon is gone said with why and no socket's path; a daemon
  never heard, said as its socket not being there where it isn't
  and as not answering where its socket refuses or takes the
  connection and says nothing, each at
  both widths under the skill's probes, then live once a daemon answers
  there; a page open where the socket isn't there following it as it
  comes to refuse and goes again; a record it can't read with the disk shown named beside it; a
  line of the feed the page couldn't take; a path or a folder's name an
  older daemon tells drawn nowhere, with each field the feed declares
  sent and none it holds back; a record's words kept as words, each
  mount said back isolated; a second disk as a place to go, its outline
  opening with nothing open that was open on the first, one told later
  moving nothing, its row between the head and the outline covering no
  word and no ink, a press on a place's foot showing its disk and one
  just under it opening the first row; nine disks on that one line, which
  scrolls within itself; a place wider than a phone's row; the hull's
  rail clear of words however full the disk or high your line; every
  case of the address, held as it was before the page was one outline;
  its budget; and the web-design skill's probes and page checks, fed,
  unfed and with a disk unread (`disk-site-reads-live`). The sites'
  server hands the page no line it can't read, so for that one case the
  test stands between the two in the browser and sends the page a line
  of its own.

No test here runs the page against the daemon itself: that record is
what ties the two.
