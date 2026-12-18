# The Rules Held Over Every File

The checks that hold every file in the repository to one rule of the quality
standard. Each is three entries: `<rule>.nix` builds the check, `<rule>.py`,
beside it, says what breaks the rule, and `<rule>-waiting/` lists the files
that broke it before the rule came in. A list only shrinks: fixing a file takes
it off, and nothing new goes on. `every-lock-agrees-with-its-manifests`,
`every-ruff-exception-hides-a-finding` and
`every-script-finds-what-it-imports` have no list, since nothing broke them
when they came in. `comments-name-what-exists` has no `.py`: code-health's
stale-paths measure says what breaks it, so the figure it counts each day and
the check held at each change are one rule, and its
`comments-name-what-exists.sh` first sees that measure refuse a planted tree
both ways, for a comment naming what isn't there and a waiting line nothing
matches, each named. `no-change-raises-a-held-count` has neither a `.py` nor
a list: it holds code-health's own counts of repeated lines, suppressions
and VM tests' lines at the figures `held-counts.nix` gives it, ruled
ratchets, so a change raising one fails at its own review rather than being
asked of a folder's owner at the read after it merged. code-health's hour
reads those figures, and the day each was set, from `held-counts.nix` as
the ref it counts holds it, so the hourly figures hold core where this
check does from the read after a raise is merged, and the flake gives them as
`core.lib.heldCounts` too. Its
`no-change-raises-a-held-count.sh` first sees code-health count a planted
tree as planted, refuse each of the three counted above a figure and pass it
at or under one, and read a count the tree keeps none of as none. The flake
refuses those figures, through `held-counts-name-their-days.nix`, unless each
has its day as a day of the calendar in YYYY-MM-DD form and no day names a
count that isn't held, since that reader holds core from each day on; the
`held-counts-name-their-days` check sees it refuse planted sets, 30 February
and 29 February 1900 among them, and take core's own.
`every-source-follows-the-launchers-open-waiting/` is the list of a check
kept with what it holds, the launcher's in `modules/quickshell/checks/core.nix`:
its list is here so merge-net and `waiting.nix` know it as they know the rest.
`every-module-says-whose-it-is` and `core-is-read-by-its-outputs` are rules
for a repository built on core, which core can't break: it holds nothing of
an owner's and takes itself as no input. Each `.sh` first sees its rule name
just what a planted repository breaks, and `checks.nix` runs the first over
no tree and the second over the examples. Their waiting lists are a machine
repository's, read with `core.lib.waitingLists`, and code-health counts
each by its folder's name wherever it lies (`modules/code-health/src/owed.rs`).
`checks.nix` runs the other nineteen on core itself, and
`bash tools/rules-here/rules-here.sh` runs those that are a script over the
tree on the working copy in about a minute, naming the rest.

Each waiting list is a folder holding a README.md, saying what waits, and a
`.nix` file for each entry, named for its key with each `/` as `+` and each
space as `@`: `every-long-file-says-why-waiting/modules+shaper+src+main.rs.nix`
holds `"modules/shaper/src/main.rs"`, and a count or a name's points are a set
of one, `{ "modules/shaper/src/main.rs" = 3; }`. Taking an entry off deletes
its file, and lowering a count edits only it. `waiting.nix` reads a folder
back into the list or set the rule takes, refusing a file named for another
entry or of another kind. A list was one file once, and two changes taking
off entries next to each other conflicted in it, so the second waited on a
rebase and a fresh review; one file an entry meets another change only on the
same entry. `waiting-lists-hold-one-entry-a-file`, in `waiting-checks.nix`,
sees a rule given a folder's entries, from `waiting-planted/`, pass and fail
as it did given the list, and a folder read with its list's old file back
beside it, from `waiting-beside/`, refused.

Many entries because each rule keeps its three files side by side, where a
reader opening one finds the others, rather than in a folder of its own.
`as-stored.nix` is no rule: it is the tree a check reads whole, as the
copy its flake made of it, so no check here or in `tests/repository/` writes
the tree into the store a second time.
`rust_source.py` is no rule: it reads Rust as code alone, past its strings and
comments, for `every-assert-says-what-was-wrong` and `every-fixed-wait-says-why`,
whose checks each take it beside the rule as one folder. The second first sees
itself name just the bare sleeps of a planted Rust test,
`every-fixed-wait-says-why-planted.rs.in`, which isn't named `.rs` so the rule
doesn't count it among core's own tests.
`every-read-after-a-reload-waits-for-it` reads QML and the JavaScript beside
it, and first sees itself name just the reads from before a reload in a
planted shell file, `every-read-after-a-reload-waits-for-it-planted.qml.in`,
which isn't named `.qml` so the rule doesn't count it among core's own.
`every-script-finds-what-it-imports` first sees itself fail a planted tree
and pass it once what it imports is on mypy's path, which
`every-script-finds-what-it-imports.sh` writes, and runs on Linux, as the
formatting check does, since core's mypy reads Linux's Python.
`every-ruff-exception-hides-a-finding` keeps its planted tree's config in
`every-ruff-exception-hides-a-finding-planted.toml`, a config it must refuse
in `every-ruff-exception-hides-a-finding-refused.toml` and one ruff can't read
in `every-ruff-exception-hides-a-finding-broken.toml`, and first sees itself
fail on all three and on a config that isn't TOML, which
`every-ruff-exception-hides-a-finding.sh` writes, as it says.
`daemons-agree` reads an evaluated account's units rather than the files
alone, so it's given a graphical machine's account too, and runs on Linux.
`commands-agree` runs each command on the terminal kit for its help, so it's
given those commands built, and runs on Linux, where the first builds. It
reads the scripts Nix wrappers build as well as the crates' programs, and
is given only the files it reads (`commands-agree-reads.nix`), so a change
to any other file leaves it as built; and
`commands-agree-refuses-an-unlisted-unit-option` sees its reading of what
starts a command fail on stand-in units and a Mac's stand-in jobs, and on
the levels of `commands-agree-stand-in.sh` it can't reach. It plants
`commands-agree-planted.nix` too, wrappers whose names Nix works out or
never spells, and sees the check hold the programs given it of one, each
opening with `commands-agree-planted-act.sh`, and fail on the rest, and on
a tree that lacks that script, which a tree narrowed too far would.
`every-rules-file-can-be-said-whole` holds each folder's AGENTS.md to the
16 KB core's harness says to a session whole, since every session working in
a folder reads its rules first and nothing but a limit takes a rule out; its
list holds each file's size in kilobytes, and it first sees itself name just
the files of a planted tree that are too long, grown or no longer waiting.
Every rule but `every-ruff-exception-hides-a-finding`,
`every-rules-file-can-be-said-whole` and `every-timed-step-allows-for-load`,
which are core's alone, is also given to other
repositories built on core, through `core.lib` in `lib-outputs.nix`, each but
`every-script-finds-what-it-imports` and `no-change-raises-a-held-count`
with a waiting list of their own. The first judges only what their treefmt
hands mypy, so it phases in by their excludes, and nothing fails an exclude
that's no longer needed; the second takes figures of their own. Those
repositories lint with core's ruff.toml, which
`every-ruff-exception-hides-a-finding` reads. That rule reads core's tree
alone, so an exception it tells you to take off may still hide a finding in
theirs, since each pattern matches their files from their own root: such a
removal shows in their treefmt check once they take core.

| Rule                                             | Holds                                                         |
| ------------------------------------------------ | ------------------------------------------------------------- |
| `every-long-file-says-why`                       | a code file past 800 lines or folder past 40 entries says why |
| `programs-live-in-their-own-files`               | no program past five lines is a string in Nix                 |
| `every-fixed-wait-says-why`                      | a sleep in a test says what it waits through                  |
| `every-failed-read-says-why`                     | a file read whose failure becomes nothing says why            |
| `every-timed-step-allows-for-load`               | a bound on a test step's time allows for a busy host          |
| `every-rules-file-can-be-said-whole`             | an AGENTS.md is within what a session is told whole           |
| `every-assert-says-what-was-wrong`               | an assertion that can't show each side says what was wrong    |
| `every-test-runs-or-fails`                       | a test that can't run fails rather than passing               |
| `every-read-after-a-reload-waits-for-it`         | a QML read of a file after its reload waits for that load     |
| `every-suppression-says-why`                     | a lint suppression says why, where it's made                  |
| `every-script-meets-shellcheck-at-its-strictest` | a shell script meets shellcheck's optional fault checks       |
| `every-test-function-lives-once`                 | no function in test code is copied into another file          |
| `every-lock-agrees-with-its-manifests`           | a Cargo.lock names what its crates' manifests take            |
| `every-ruff-exception-hides-a-finding`           | each per-file exception in ruff.toml hides a finding          |
| `every-script-finds-what-it-imports`             | each folder's scripts pass mypy handed to it alone            |
| `daemons-agree`                                  | every daemon keeps docs/daemons.md's convention               |
| `commands-agree`                                 | every command keeps docs/commands.md's convention             |
| `comments-name-what-exists`                      | a comment's path from a top folder names what's there         |
| `no-change-raises-a-held-count`                  | no change raises a count ruled a ratchet above its figure     |
| `every-module-says-whose-it-is`                  | a machine repository's module names what of its owner's it holds |
| `core-is-read-by-its-outputs`                    | no line of Nix follows core's input with a path into its source |

merge-net knows a file of a `<rule>-waiting/` here by its path: when main moves
one under a change it's merging, it reruns only that rule's check rather than
every check the change touches.
