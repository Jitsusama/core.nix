# Quickshell's Checks

The shell's checks, one file for each place the launcher names and for each
surface beside it, named as the launcher names it: `heat.nix` for Heat,
`clipboard.nix` for Copies. Two places' changes then never share a file,
where one `checks.nix` holding all of them made every change wait its turn.
Many entries because each place keeps its own file: grouping them in folders
would only add a level every place's checks are found through.

A check goes with the one place whose QML it copies. One copying several
places', or the launcher's own machinery (its prompt, rows, keys, pacing and
the launcher on niri), goes in `core.nix`, and the kinds that are no place's
have their own: `shell.nix` for how the shell is built and linted,
`looks.nix`, `words.nix`, `terminal.nix`, `command-line.nix`,
`ready-rows.nix` for the rows the daemons serve, and `turned-on.nix` for
which places a machine turns on.

`helpers.nix` holds what more than one file uses: stand-ins for the shell's
singletons, the shell as the account gets it, and the harnesses that run it
offscreen or on niri. Each file takes what it needs of these by name, beside
the folder's own arguments. The reader's, mpv's and Inkscape's launcher
checks import it too, for `programStep`, the shell's files a program's step
is drawn from.

`judged.nix` holds the cases' throw guard, given to each file the same
way: it runs a case's shell and fails the case where a line of the shell
threw while it ran. The Wi-Fi cases and the Go To cases are built with it.

`go-to-ends.nix` holds the journal lines the two Go To checks want of the
shell, read by `sessions.nix` alone, which stays under its length without
them. `held-start-laid.nix` holds what the check of a start on a hypha a
session holds lays before its case, apart for the same reason.
`session-starts.nix` holds the checks of a session started from the
launcher, which `sessions.nix` gathers with its own and gives its harness
and stand-ins: a start changes for other reasons than a reopen or a screen
does. `session-rehearsals.nix` holds the checks of a rehearsal's want, what
a session started as a rehearsal asks, and of what its own row in Agents
says of it, gathered the same way and apart for the same reason.

A check copies the shell's own files with `copied` from `helpers.nix`,
naming only the ones it uses. `imports.nix` says what each file imports of
the shell's, and `copied` brings those with it, so a file gaining an import
changes its row there and no check. A file whose imports differ from its row
fails every check that copies it, naming the file, so the table can't drift.

The folder's `checks.nix` lists every file here by name, never by reading
the folder, so a new place adds its file to that list and nothing else
changes there. A check name two files give stops the evaluation.
