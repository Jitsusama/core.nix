# The Disk's Page's Tests

The tests of how the disk's page reads the disk-account daemon's records
and draws them: its logic run by Node's own test runner when the local
sites build the page, and the built page read live in a browser.

## The Record They Read

The daemon is not in this tree: it lands apart from the page, in a
module of its own, answering the kind `disk-account` with a record keyed
`disk-account:<mount>` for each disk. So every test here reads a
record made by hand to the shape that daemon tells, and no test here
holds the daemon to it; that is the daemon's own to prove. The shape is
`disk-guard account --json` with `key`, `kind` and `read_at`, less its
`schema` word, since a record is known by its kind, and less what would
say where anything is:

- no `path`, and no `path` of a swap file, whose sizes stay;
- no `roots` of a class, and no `name` of a class's folder, whose sizes
  stay, the largest first;
- no `name` of a root in the store's `other_roots`;
- `count_notes` as how many notes the count had, and `budgets_unread` as
  true or false, where the command's answer holds sentences that open on
  a path.

It keeps each class's name with who makes it and what it's for, each
kind of root's name, and the kernel's name for each drive in `written`.
Two fields the command also fills with a place are left out of the day
here too, on the reading that the daemon tells no path and no folder's
name anywhere: the store's own path, and the folder a budget is on. The
page reads neither.

`disk.nix` declares the fields the feed passes, each whole, so the feed
itself holds back only `swap_files`, which the page draws nothing from,
and a `path` should a daemon tell one. What the tests hold of places is
therefore the page's half: it reads no field that would hold one, so a
record that does carry a path, a class's roots or a folder's name, as an
older daemon's might, reads into no account and is drawn nowhere.

## The Tests

- `model.test.ts` tries a record read as a disk's account: its rows the
  largest first; the rows summing to what the disk has in use straight
  after a count and once more is written by day, and what has gone since
  the count reckoned once more is cleared; each class against what it
  may hold, and at its line within what a tenth of a GiB can say; a
  folder past its line counted and never named; the day in the shape the
  daemon tells, and a path or a folder's name an older daemon tells read
  into no account; a disk off Btrfs, which waits for no count, and one
  not yet counted; budgets that went unread, and a yes to that left
  stale; the count's notes as how many; a record it can't read said; two
  disks with `/` first; and each drive kept under its name.
- `words.test.ts` tries the words: sizes as the guard's own command
  writes them, with no comma and a tie to the even digit; a moment by
  the clock or with its day; the sentence and each of its turns; the
  lede against Joel's line, and at it; a disk off Btrfs promised no
  count; a count that missed a night; the two stamps; and a row's state
  as a word with by how much, or at its line.
- `hold.test.ts` tries the hold: each crate's area its share of the disk,
  the cargo standing to where the disk's use is and never over the water
  once more has gone than the count knows, the filesystem's own across
  the keel, the drawing wide and narrow, a name drawn only where it fits
  and always as words, the cursor's crate marked, and each figure where
  it stands clear: the line's over the line or under it, the guard's
  budget giving way to the water's, what's open only where there's room.
- `draw.test.ts` tries the markup under the hold: a row's words, mark and
  gauge, what it opens on, the sum and what has gone since the count,
  the disk's own lines by their share of their sum, a line the disk is
  at, what stands over the rows of a disk not judged or not counted, a
  disk off Btrfs promised no count, and the count's notes as how many.
- `log.test.ts` tries the log and the stores: the log for one drive, for
  two by name and for a drive there on only some days, its wear from one
  day, swap-out said once and of the machine, a day after today left
  unsaid, and each kind of root by what it's for or by its name.
- `strays.test.ts` tries what may never reach the page, over everything
  it draws of an account with every fold open: a record's words as
  markup, something that is no size reckoned with as one, and a path or
  a folder's name an older daemon tells.
- `drawn.ts` is no test: it gives those three what they share, a row by
  its name, the day's log of its drives and markup read as words.
- `day.ts` is no test: it gives those tests the day in
  `disk-account.json`, read as the daemon tells it or as an account, and
  moves it on to a day more was written or cleared on since the count.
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
  its place, what is written since the count and what is cleared since
  it, the moments said again as the clock moves with nothing told and
  nothing shifting, a disk whose record goes, the daemon and the server
  going, a daemon never reached, a record it can't read, a path or a
  folder's name an older daemon tells drawn nowhere and an undeclared
  field never sent, a record's words kept as words wherever the page
  writes them, the keys and a tap on those the head shows, a second disk
  kept through an address that names none, a disk asked for and no
  longer told, its budget, and the web-design skill's page checks
  (`disk-site-reads-live`).

A VM test that the page finds its daemon comes with the daemon.
