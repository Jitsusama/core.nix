# The Launcher's Providers

One provider per kind of thing the launcher finds, each starting from
[`Provider.qml`][provider], with the `.js` rules it works out apart from
drawing beside it. Beside them are the pieces several providers share, such
as `ReadyRows.qml`, `Recents.qml` and `Previewer.qml`, the word lists and
tables some read (`words/`, `*.nix`), and the programs that make those
tables (`*.py`). Each file's opening comment says what it is for, and [the
shell's guide][guide] says how the launcher fits together.

Many entries because every file here is named by where it sits: by its
neighbours' relative imports (`import "Order.js" as Order`), through `qs`,
by the shell's views above it, by the install lists and by the checks that
copy files one at a time. Moving one rewrites every place that names it, so
the folder is split into kinds at a quiet moment its owner chooses, not
alongside other work.

## The Rows For You's Head Counts

The journal says which rows make each figure of For You's head, in lines
that open `Now: For You's head counts` ([`RowsCounted.js`][rows-counted]).
The first names every figure with each row it counts, once a shell's
sessions, to-dos and looks were each heard and the rows stood still, or
after a minute, naming what was not heard. From then each change of the
counted rows writes one line: what each figure that moved counted before
and now, the rows it gained and those it let go.

A row is named by what it is and the id, address or key it is kept by, as
`ask:ADDRESS:KIND` or `to-do:HYPHA:ID`, never by a word of it, since a
title may hold what Joel typed. The lines read the rows `Now.qml`'s
`headRows` hands them, the ones its three counts read, so a change to what
the head counts changes those rows with it.

[guide]: ../AGENTS.md
[provider]: Provider.qml
[rows-counted]: RowsCounted.js
