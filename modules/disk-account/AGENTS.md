# disk-account

Each disk's account held ready on a socket, as `disk-guard account --json`
says it, so a page watches where a disk's bytes are rather than running
the command. It's a daemon of the shell's interface
([`docs/daemons.md`][daemons]) and nothing else: it counts nothing, walks
nothing and clears nothing.

## What It Serves

- **Where:** `$XDG_RUNTIME_DIR/daemons/disk-account.sock`, held by systemd
  ([`home.nix`][home]) and removed once its unit stops, so a machine
  that came to run none leaves no node that refuses whoever asks. A
  socket unit that failed has none either: the account's failed units
  then say a daemon is meant here, and no node does. Its
  path under the runtime folder is written
  once, in [`socket.nix`][socket], which the unit and the disk's page's
  feed (`modules/local-sites/disk.nix`) both read, so change it there.
  Nothing wants the service at login: the first ask
  at the socket starts it. Where cadence is imported that ask is
  cadence's, which asks every socket in the daemons folder how it is, so
  the daemon runs from then on and sleeps: health reads no disk.
  `serve` must be told its socket (`--socket`), as the unit tells it:
  it takes none as meant. One named by hand is bound in the place of
  whatever is at that name, the unit's own socket where that is the one
  named, and the unit's next stop removes the node at its name whoever
  bound it, so name another.
- **What:** domain and kind `disk-account`, one record a disk, keyed
  `disk-account:<mount>`, so the laptop's is `disk-account:/`. A record is
  what `disk-guard.account/2` says less what names a place (below), with
  `key`, `kind` and `read_at`: the wall's seconds at the whole read that
  first found the disk saying what the record says. It's known by its
  kind and says no `schema`, since two of its fields are of another type
  than the command's. A whole read that finds it
  saying the same to the byte keeps the record and its time, so a watch
  is told a record only when it moved; health's `read_at` dates the last
  whole read.
- **By whose code:** the guard's own
  (`disk_guard::cli::account_answer_beside`,
  [`../disk-guard/src/cli/accounting.rs`][accounting]), which says a
  disk by the function the command's answer is made by, so the two
  never say one differently.
- **No path and no folder's name:** the command is run by an account that
  could list its folders itself; a record is read by whoever may open
  the socket and by any page a feed hands it to, and a folder beneath a
  home is named after the work in it. So a record is built field by
  field, by name ([`src/serve/told.rs`][told]), and leaves out the
  disk's `path` (the key says the mount), a class's `roots`, each
  item's `name` (its sizes stay, largest first, with what it keeps
  that nothing reads where the count read it), a swap file's `path`,
  the store's `store`, the `name` of each of its `other_roots` and of
  each of its `owners`, and the `item` of a budget. `count_notes` is
  how many notes the count left, and `budgets_unread`,
  `quests_unread_long`, the store's `quests_unread` and
  `trees_unread` and the `unread` of `chunks_short` are true or
  false, where the command says sentences that name a config, a
  folder, a hypha's README, a tree's record or a night's file.
  Class names, `made_by`, `for`, the store's kinds and the drives' names
  stay: they're the machine's declared words and the kernel's. A word
  that holds a `/` is told as nothing, as is text under a size's name
  and a day not written as `2026-12-09`: the account's guard keeps its
  days as keys of files any of its programs may write.
  The guard's check of its config refuses a declared word that holds
  one as a machine is built, by the one function the table here reads
  (`disk_guard::accounting::names_no_place`), so the two can't part.
  The rule here is the backstop for a count kept by a guard from
  before that check and for a word the kernel says.
  A field added to the command's answer is in no record until `told.rs`
  names how it's told, and one added at any depth fails a case until
  then: the guard's suite holds its answer to one list of fields
  (`modules/disk-guard/tests/guard/account_fields.txt`), and this
  suite holds the table to that list. The list marks how each field
  is told, so the table's kind for a field is held to the mark, and
  the guard's own answer to what a field so marked may say. A case
  names the answer's schema: a move of it fails here until the table
  is read against what each field means under the new one.
- **Which disks:** each mount named after the socket, or `/` alone. A
  mount is `/` or one the kernel lists (`/proc/self/mountinfo`), and
  the key is the kernel's spelling of it. A folder within a mount is
  refused as usage: a path in a home is never a key. So is a mount
  whose path holds a `:`, where whoever reads keys ends a key's place,
  and the mounts named with it go unserved too: mount it at a path
  with none, or leave it unnamed.
  A mount's own path
  is its key and is said in health, so name none after the socket whose
  path says more than a page may read; the unit names none.
  A mount named by hand that the kernel no longer lists has no record
  from the next whole read on, and health says it `is no mount now`:
  its folder is then of the disk beneath, which a read there would say
  under this one's key. Mounted again, it's read at the next look.
  Where the list itself won't read, each such disk has no record
  either, and health says its `mount couldn't be checked`, with the
  kernel's number; as it starts, such a list fails the start of a
  daemon that names a mount, and one that names none asks for no
  list. A disk is held to a line of the list at its path by the
  kernel's number for the mount ([`src/serve/mounts.rs`][mounts]),
  which the line says and the path's own `statx` says too: one still
  listed and hidden by a mount over a folder above it has no record,
  whether its path then reaches a folder of that mount or nothing, and
  neither has one that went while it was read. One that went and was
  mounted again meanwhile is given its old number in the list, and is
  told by the number the kernel gives no mount twice, where it says
  one (from Linux 6.8). Health says each
  `isn't the mount at its path now`. What this holds is the two ends
  of a read, the mount the path reaches just before the disk is read
  and just after: the read between them goes by the path, so a mount
  put over a folder above the disk and taken off again within the one
  read isn't seen. A mount put on the disk's own path is the disk
  served from then on, since a disk is served by where it's mounted. A
  disk the kernel mounts when it's first asked for may have no record
  of the read that mounts it, and has one from the next. The list is
  read as bytes, so a mount whose name is no text is never taken for
  one named in text.
- **Health:** daemon-serve's own fields, `sources` keyed by each disk's
  path (`answering`, or `not answering` with the kind of failure and
  the kernel's number for it; a disk that won't read has no record that
  round), with `read_at`, `reading_since`, `reading_for`, `looked_at`,
  `watched` and `disks`. `reading_since` is when the read of its disks
  under way began, a look's glance at them or a whole read, and null
  while none is: asks wait on a read, so one stuck on a disk that went
  shows here as a read minutes old. `reading_for` is for how many
  seconds, by a clock that only runs on, so whoever reads health needs
  no clock that agrees with the daemon's, and a wall that says no time,
  which says `reading_since` as null throughout, still says it. That
  clock stops while the machine sleeps, so it counts the seconds the
  read had to run in, and the two part across a sleep.
  Nothing reads either yet, so only an ask of health by hand sees such
  a read. `watched`
  is of the disks it serves: a watch of another disk's key is none. The
  guard's own words for a failure may name a file or a folder, so they
  go to the daemon's log and never to health: once when a disk first
  gives nothing, again when why it does moves, and once when it
  answers again, however often it's read meanwhile. A look sees which
  kind of nothing a disk gives, so under a watch alone another kind is
  read whole, and said, at that look; the guard's words moving within
  one kind are said at the next whole read. A kept file that won't
  load is outside what health says: the guard reads it as none kept,
  the record says what the command says, and no source stops answering.
- **Its log:** `disk-account: ready in N ms` once it accepts asks on
  its socket, which systemd hands it or it binds by hand. That is all
  a start takes, since it reads no disk until asked; the first get,
  list or watch of a disk it serves still waits on a whole read, which no line
  times. The machine's health times each restart to that line; a
  daemon that says none is timed only to its start.

## What It Costs

It reads as much as it's asked ([`src/serve.rs`][serve]):

- Before a get, a list or a watch that names a disk it serves is
  answered it reads each disk whole, as the command does, though at
  most once a second however many ask. An ask that names none of its
  disks, by key or by place, reads nothing. What the guards kept that
  says the same of every disk (swap's most, the writes, what keeps the
  store, the last measure and the measure owed, and whether the
  store's owners ended, which reads the account's config and the
  README of each hypha it names a folder of) is read once a whole
  read, by the first disk that is a mount and reads. The classes as
  counted, the machine's config and each day's least use are read
  with each disk, being judged by the disk.
- While a watch of a disk it serves is open it looks once a minute: one
  `statvfs` a disk, the kernel's list of mounts where it serves a disk
  that isn't `/` (once a look, and once more for each such disk a
  whole read) with one ask of which mount each such disk's path
  reaches (and two more a whole read), its list of
  swap files, and the time, size
  and identity of the nine files the answer reads (what the guards
  kept, the account's own guard's config, and the machine's declared
  classes, a link into a store where every file is dated the same),
  and of the file a night's balance keeps its word in where the
  machine's config names one, which a look reads that config to ask,
  and since when the guard's memory says
  a measure is owed. It reads whole again only where a file or that
  figure moved, what a disk or swap holds moved a tenth of a GiB from
  the last whole read, or a disk that answers the look gave that read
  nothing.
- A look reads no Btrfs chunk, so a record's chunk lines are as fresh as
  the last whole read, which health's `read_at` dates: chunks cut or
  given back while under a tenth of a GiB moved show at the next one.
- A look reads no hypha's README, a file a hypha, and no record of
  who holds a tree, a file a tree, so whether an owner of the store's
  roots has `ended`, and `quests_unread`, `quests_unread_long` and
  `trees_unread` with it,
  is as old as the last whole read, both ways: a hypha opened again, a
  going hypha that came to list a tree, or a tree a session came to
  hold, goes on reading `yes` in a watcher's record until then, and a
  README caught between its fences by that read goes on as unread
  though it was whole a moment later.
  A get or a list reads whole.
- With nobody watching it sleeps and reads nothing.

So what a guard keeps is seen within a minute while watched, not as it's
written; those files move a few times a day, and no inotify watch is
held for them. The guard's memory is not one of them, though the answer
reads it: the guard saves it every five minutes whatever changed, and at
every step that passed, so its file moving would bring a whole read of
every disk each time. A look reads the one figure from it.

## Working on It

- Neither guard serves the account, on purpose: root answers no page, and
  a guard busy clearing holds up none. Keep it so.
- It builds for Linux alone, as its package says: it asks which mount a
  path reaches of the guard's Linux code (`disk_guard::linux`), which a
  Mac's guard isn't built with, so `cargo` here stops on a Mac.
- The daemon links the guard as a crate, with a lock of its own. When
  the guard's lock moves a crate, move it here with
  `cargo update -p <crate>@<its version> --precise <the guard's>`: a
  plain update moves every crate to its newest. A check fails while
  a crate the guard's code links here isn't in the guard's lock at
  the same version, by checksum, or needs a crate here that it
  doesn't there ([`locks.nix`][locks], which the check holds to
  small locks of its own first, since the tree's two agree). It
  holds one way: what the guard's lock has more, for its scenarios,
  parts nothing. A lock names no feature, so the check reads
  manifests too, each crate of the tree found by `path` from this
  one's. Turn on none of `serde_json`'s here, on a line or by a
  feature of the crate's own, nor in a crate of this tree that the
  daemon links and the guard's code doesn't, or the guard's code
  would write a number another way in the daemon alone. A crate both
  link may ask one on its line, which both then build, and may not
  turn one on by a feature of its own. A feature a fetched crate
  asks of it is held only where it brings a crate more.
- What the account says belongs to the guard: change a field there, with
  the command's schema. A field added there is named in the guard's
  list of them and in `told.rs` too, told or left out, or it's in no
  record: the guard's suite fails until the first and this one until
  the second.
- The record the daemon serves of an account that says every field,
  for the root read at a fixed moment (`served_of_the_root`, in
  `src/serve/tests/tells.rs`), is kept as a file too,
  `modules/disk-guard/site/tests/daemons-record.json`, which the
  disk's page's tests read as it is and draw. It is the record as
  served, made by the daemon's own whole read, so the key, the kind
  and the `read_at` that `record` adds in `src/serve.rs` are in it
  under the names given there. A case fails, saying which field,
  until the two agree, so change them together. That account has a
  budget for each thing the guard holds to one, said by the guard's
  own type and in the guard's order, which a case holds by name.
  Three of its figures are other than the guard would work out from
  the rest: what is in use, what is divided and what no chunk holds.
  The others follow as the guard has them. A field the file says
  only as nothing counts as one it doesn't say, since a page's test
  draws no value of it. The page's feed
  decides each field at that record's top by hand, as passed or as
  held back (`modules/local-sites/disk-fields.nix`), and a check
  fails until a field told at the top is in one of the two lists:
  it reaches no reader of the feed until someone passes it there.
  The feed decides nothing deeper. A field told inside one it passes
  reaches every reader of the feed, any page and any process on the
  machine, the moment `told.rs` tells it: there the table is the
  only gate, so tell no path and no folder's name in one.
- The cases ([`src/serve/tests.rs`][tests]) ask over a real socket, each
  with a folder of its own for a disk, and set what the daemon reads:
  the time, what a disk holds at a glance and, where a case is of when
  a disk is read, the account itself. None waits on the wall but the one
  proving the loop looks by itself. One
  (`src/serve/tests/real.rs`) has the guard's own code read the disk
  its folder is on, which every case of the suite writes to. A field
  at the account's top that follows the disk's use is named in that
  case's list, held to the command's by shape alone, and its sizes
  held to each other within the one record; any other field is held
  to what the command answers. That answer is of seven files the
  guards keep, four as the guard's suite lays them down
  (`modules/disk-guard/tests/guard/account_kept.rs`, which both suites
  read) and a count of one class that holds nothing, and the case
  fails where the table tells as nothing a field the answer says:
  what each mark allows is held to the guard's own answer, not to a
  copy of the rule. The record is held to say no place, no owner's
  name and no counted folder's name that the answer says. What a
  class holds is held only by the account the cases write by hand.
  The case
  writes to its disk and reads
  again, and a field at the top that moved and isn't in the list
  fails. That reaches only what the case's account says as something,
  which is its sizes, its lines, two budgets, a day of writing, a
  class and what keeps the store, and proves nothing on
  Btrfs, where a write may show only once a transaction commits: add
  a field that follows the disk's use to the list by hand. One more
  ([`tests/starts.rs`][starts]) starts the program itself, since no
  case inside the crate reaches `serve::run`, and holds that it says
  its ready line on its error stream.
- The guard's own suite holds that each of the nine files, and the
  night's word a config names, moves a field of the account
  (`modules/disk-guard/tests/guard/account_kept_files.rs`): add a file
  the account reads to `cli::account_kept_files`, and to that case. A
  step there is held to what its file says and the disk's use can't
  move, since the file's own write moves what the disk holds.

[accounting]: ../disk-guard/src/cli/accounting.rs
[daemons]: ../../docs/daemons.md
[home]: home.nix
[locks]: locks.nix
[serve]: src/serve.rs
[socket]: socket.nix
[told]: src/serve/told.rs
[mounts]: src/serve/mounts.rs
[starts]: tests/starts.rs
[tests]: src/serve/tests.rs
