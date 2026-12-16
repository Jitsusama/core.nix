# Data

What the package keeps as data, for its own code and for programs
outside it to read from the install, so the two can't drift.

- `clocks/`: the package's clocks, paces and bounds, a row a file:
  how long something waits, how often it looks, how many it lets
  through. Each number is a constant in the code that uses it, and the
  row says the constant's `name`, `where` it is declared, its `number`,
  its `unit` and `why`. A constant named `_MS` says its row's number in
  `ms`, `s`, `min`, `h` or `d`; any other says the constant's own
  number, its unit in words. A row's file is named for its code file
  and its constant, the path with `+` for each `/`, a `+` and the
  name: `lib/mesh/need-start.ts` and `SEED_MOST_BYTES` make
  `clocks/lib+mesh+need-start.ts+SEED_MOST_BYTES.json`. So two changes
  that each add a clock add two files, and git joins them with nothing
  to settle.
- `clocks.json`: the rows of that table written before a row was a
  file, one sorted array, by `where`, then `name`. The rule reads them
  with the files, and a clock said in both fails. Add no row here: two
  changes that do meet at one line, and one goes back to its writer.
  A row moves to a file of its own in any change that touches it.
  What follows is so of a row wherever it is kept.
  `tests/package/runtime/every-clock-has-its-row.test.ts` fails where
  a row and its constant say different numbers, where a row's constant
  is gone, and where a constant named `_MS`, `_AN_HOUR` or `_A_DAY`
  has neither a row nor a line in `clocks-waiting.txt` beside the rule.
  So a number changes here in the change that changes it in code, and
  a new clock comes with its row. A bound held to another borrows it
  by name in code, by import where it lives in another file, and the
  rule reads the borrowed number for its row. A script's constant,
  `NAME=digits` at the left margin of a `.sh` or `.bash` file, takes a
  row the same way, its unit in the row's words. `pnpm check` reaches the
  rule only through the rule's own files, so after changing a clock
  run it by name; every gate runs it. The table is not yet whole, and
  three things are kept by review alone. The list holds the
  clock-named constants that stood before it, and is meant only to
  fall: a line whose constant has its row or is gone fails, and a line
  added beside a new constant does not. A bound named another way has
  a row only where somebody wrote one, and that row can leave with its
  number changed and nothing said. A row's `why` is prose nothing
  checks. `clocks.json`'s `version` changes only when a field changes
  meaning, and the rule reads version 1 alone.
- `hypha-said.json`: the word the hypha tool says for each word a
  quest's record keeps, by `kind`, `priority`, `status` and a
  document's `stage`, read by `lib/core/quest/said.ts`. The record's
  word is the key and the said word its value. Mycelium keeps the same
  pairs in a copy of its own, since neither builds from the other's
  folder. `tests/core/quest/said.test.ts` fails where the file names a
  kind or a priority the record's types don't, or leaves one out.
- `fence-hidden.json`: what the agent fence keeps from every command,
  read by `lib/internal/fence/fence-hidden.ts`. Core's secret asks read it
  through the install's current link, to hide the same paths from a
  released command. It names only what every machine may hold: a
  place one machine hides of its own is named in that machine's config
  (`lib/internal/workplace/hidden.ts`), which the fence reads after
  this list each time it is laid and core's secret asks never see:
  a place to keep from a released command too is named to them as
  well, by their own option, and nothing holds the two together.
  `version` changes only when a field changes meaning:
  - `home`: paths from the home folder emptied inside, a trailing `/`
    for a folder emptied whole;
  - `sshKept`: regular expressions naming the files in `~/.ssh` a
    command may read; every other file there is emptied;
  - `npmrc`: npm's settings, from the home folder, read inside only
    as a copy without its tokens.
