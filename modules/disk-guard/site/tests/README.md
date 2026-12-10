# The Disk's Page's Tests

The tests of how the disk's page reads the disk-account daemon's records
and draws them: its logic run by Node's own test runner when the local
sites build the page, and the built page read live in a browser.

- `model.test.ts` tries a record read as a disk's account: its rows the
  largest first and summing to what the disk has in use, each class
  against what it may hold, a folder past its line counted and never
  named, no path and no name of a folder, a root or a kind of root read,
  a disk off Btrfs, one not yet counted, budgets that went unread, a
  record it can't read said, and two disks with `/` first.
- `words.test.ts` tries the words: sizes as the guard's own command says
  them, a moment by the clock or with its day, the sentence and each of
  its turns, the lede against Joel's line, a count that missed a night,
  the two stamps, and a row's state as a word with by how much.
- `hold.test.ts` tries the hold: each crate's area its share of the disk,
  the cargo standing to where the disk's use is, the filesystem's own
  across the keel, the drawing wide and narrow, a name drawn only where
  it fits and always as words, and the cursor's crate marked.
- `draw.test.ts` tries the markup under the hold: a row's words, mark and
  gauge, what it opens on, the sum, the disk's own lines, the log for one
  drive and two, the stores, and every word of a record drawn as words.
- `day.ts` is no test: it gives those tests the day in
  `disk-account.json`, read as the daemon tells it or as an account.
- `disk-account.json` is a real day's account, a laptop's 1 TB disk on 10
  December 2026 at 69.2% full with four classes past what they may hold,
  under made-up names for the classes its machine declared.

Each of those needs no browser and no daemon.

- `disk-reads-live-test.py` proves the built page reads live through the
  sites' server in Chromium, beside a stand-in daemon holding that day:
  the disk's use and a class's count moving while the reader's row keeps
  its place, a disk whose record goes, the daemon and the server going, a
  daemon never reached, what the feed leaves out never reaching the page,
  words kept as words, the keys and a tap on those the head shows, a
  second disk, its budget, and the web-design skill's page checks
  (`disk-site-reads-live`).
