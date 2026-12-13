# Files Taken in Before They Stand Alone

The files core took in while they still name what builds on core.nix, in one
of the words `stands-alone` refuses (`../stands-alone.nix`), which reads past
each file here. Each is a row: how many of the file's `lines` say such a word,
the `head` that takes them out, and the day they are gone `by`, as YYYY-MM-DD.
`stands-alone-dated` fails a file that says more than its row, one that says
fewer until its row is lowered, one that says none or is gone until its row is
deleted, and any row whose day is before the day the check is built on, in
UTC. A tree built before that keeps its pass where it was built, so main is
red from the first merge built after a row's day until the lines go.

The list only shrinks: never add a row, raise one's lines or move its day
later. No check of the tree refuses a change that does, so `merge-net ready`
refuses a head where the rows that change here as it lands hold more lines
together than main holds in them, or more due on any day or later
(`tools/merge-net/src/ready/lists/rows.rs`). A row holds a count, not the lines
themselves, so one such line put in a listed file as another is taken out
passes: a wrong taken with the list, since the other way was to hold a tree
out of core until its last such line had gone.

Two days were moved later all the same, one wrong against that rule, said
here so no reader takes it for leave to move another. On 12 December 2026 the
two rows then standing for files under `mycelium/src` went from 13 to 18
December, days in UTC as the check reads them, by the word of the crate's
lead. One file's line stands until every node is started with its networks
named, and no start names one until two heads of the crate, neither of them
main that day, have landed and been read; the other's is a test of that line,
taken out by the head its row names. The other way was a main red over a date
from the first merge built on 14 December. Neither day moves again: a line
that still stands on the 19th leaves main red until it goes.

Rows were added once all the same, the other wrong against that rule, said
here for the same reason. On 13 December 2026 the agent harness's tree came
into core under `harness/` in one merge, and with it 33 rows for that
folder's files, 121 lines between them, each gone by 27 December, fourteen
days on, a day set by the writer of the six heads those rows name. The other
way was to keep the tree out until its last such line had gone, while every
change to it went on landing in a repository of its own, past none of core's
checks. No row arrives otherwise: `stands-alone` refuses a line saying such
a word, written under `harness/` or anywhere else after that merge, in a
file with no row, and a row written to let it by is refused by `merge-net
ready`, as above.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes lowering or
taking off different entries never meet in one file:
`{ "a/file.rs" = { by = "2026-12-13"; head = "the head's title"; lines = 2; }; }`.
`stands-alone` reads an entry's own file like any other, so its path and its
head are written without such a word, and a path holds letters, digits, ".",
"_", "-", "/" and spaces alone, since ripgrep is told it as a pattern.
Many entries because each is a file of its own, so a change touches only the
entries it changes.
