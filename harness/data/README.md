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
  to settle. The table began as one sorted array in `clocks.json`,
  where two changes that each added a row met at one line and one
  went back to its writer. That file is gone and nothing reads it:
  where a change begun before it went brings it back, the rule fails
  until each row it holds is a file under `clocks/` and it is out
  again.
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
  checks.
- `shutdowns/`: what each `session_shutdown` handler in the package
  does where a room's node freezes a parked session in place of its
  quit (`extensions/park-workflow/README.md`, Frozen in Place of the
  Quit), a row a file. A frozen program may be ended at any instant
  without hearing it, so no handler runs then, and each says here
  what becomes of its work: `at` is `before-freeze` (done before its
  node is asked, `by` the file that does it where that is another),
  `at-thaw` (done as it runs again, `by` that file) or `harmless`
  (skipped, and nothing a start needs is lost), and `why` says so in
  a sentence. `where` is the file that hears the shutdown, and the
  row's file is named for it, the path with `+` for each `/`, as
  `clocks/` names its rows, so two changes that each add a handler
  add two files.
  `tests/package/runtime/every-shutdown-says-its-freeze.test.ts`
  fails where a file that hears a shutdown has no row, where a row's
  file hears none or is gone, and where a row is out of shape. A
  row's `why` is prose nothing checks: that a handler said harmless
  is harmless is a reviewer's to weigh.
- `roles.json`: the roles table the package ships, read by
  `lib/roles/settled.ts`: for each kind of work a session is started
  for, the models it runs on, first to last, each a provider, a model
  id and an effort. One table serves every machine, since a machine
  takes the first of a row that it has credentials for, and its
  default model where it has none; a machine lays rows of its own over
  it in the `roles` section of the package's config.
  `tests/lib/roles/settled.test.ts` fails where the reader refuses the
  file, where it leaves a role out or a candidate without its effort,
  where a role's first choice changes unsaid, where a machine
  with Anthropic's models alone can't resolve a role, and where one
  with OpenAI's alone can't start finding on the row's first.
  `find` names GPT-6.3 Astra at high ahead of Opus 5.5 at high: it
  was marked higher at finding out, and a session started on it is
  moved up to what building runs on once its work turns to building,
  as one started on Opus is
  (`extensions/model-roles-workflow`, Roles as Models). `watch` names
  Opus 5.5 at high and no second: it is the cheapest setting a
  measure found to rest without a message its watch owed no more
  often than the bar it was held to allowed, so a machine that can't
  ask it watches on its default model.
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
