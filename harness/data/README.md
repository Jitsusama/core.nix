# Data

What the package keeps as data, for its own code and for programs
outside it to read from the install, so the two can't drift.

- `clocks.json`: the package's clocks, paces and bounds, a row each:
  how long something waits, how often it looks, how many it lets
  through. Each number is a constant in the code that uses it, and the
  row says the constant's `name`, `where` it is declared, its `number`,
  its `unit` and `why`. A constant named `_MS` says its row's number in
  `ms`, `s`, `min`, `h` or `d`; any other says the constant's own
  number, its unit in words. Rows go by `where`, then `name`.
  `tests/package/runtime/every-clock-has-its-row.test.ts` fails where
  a row and its constant say different numbers, where a row's constant
  is gone, and where a constant named `_MS`, `_AN_HOUR` or `_A_DAY`
  has neither a row nor a line in `clocks-waiting.txt` beside the rule,
  which only falls. So a number changes here in the change that
  changes it in code, and a new clock comes with its row. The table is
  not yet whole: the list holds the clock-named constants that stood
  before it, and a bound named another way has a row only where
  somebody wrote one. `version` changes only when a field changes
  meaning.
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
