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
later. Nothing but a reader refuses a change that does, and a row holds a
count, not the lines themselves, so one such line put in a listed file as
another is taken out passes. Both are wrongs taken with the list, since the
other way was to hold a tree out of core until its last such line had gone.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes lowering or
taking off different entries never meet in one file:
`{ "a/file.rs" = { by = "2026-12-13"; head = "the head's title"; lines = 2; }; }`.
`stands-alone` reads an entry's own file like any other, so its path and its
head are written without such a word, and a path holds letters, digits, ".",
"_", "-", "/" and spaces alone, since ripgrep is told it as a pattern.
