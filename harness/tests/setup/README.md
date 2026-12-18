# Test Setup

What vitest runs around every unit test, named in `vitest.config.ts`: every
XDG directory and the home folder pointed at a throwaway tree, none of the developer's
session left in its environment (its sandbox, desktop and `MYCELIUM_`
variables), one temp root per run with a
short folder for sockets in /tmp (`PI_TEST_SOCKET_ROOT`), the hypha
workflow's signal listeners taken back out, the hypha lock pointed at an
empty runtime folder rather than the machine's own, the process taken
to share the machine's own pid namespace (`pid-namespace.ts`), so a run
on a room or in a fence signs and knows its mesh messages as one on a
desktop does, and a note of which
pi install the suite runs under. `xdg-sandbox.test.ts` proves the sandbox holds.
The home folder is there for what follows no XDG variable: the fence
reads the repository homes the person's settings name, and pi's record
of each, from the home folder alone, so a test that named no home of
its own read the account's and could write its record. A case that
means the account's own home asks the system for it, as
`tests/lib/internal/carry/listed-here.test.ts` does.
`held-session.ts` picks which `MYCELIUM_` names go: all but those a caller
chose for the run, such as `MYCELIUM_BIN`, which `held-session.test.ts`
proves on an environment it plants.

The run's end removes its temp root and short folder. The short folder
also keeps the links the run's long sockets are named by
(`PI_SOCKET_NAMES`): a socket whose path passes what a Unix address
holds, as nearly every one does under a session's temp folder, is bound
and reached through a link to its folder
(lib/internal/socket-name.ts), and the harness keeps such links only
in the runtime folder or where the environment names. Where /tmp may not
be written, or isn't there, there is no short folder; a /tmp that isn't
there, or isn't a folder, is said. A run killed
outright leaves its short folder in /tmp, so each run first sweeps this
account's whose process is gone, reading only names in the setup's
shape. A pid is judged only in the pid namespace that wrote it, since
each fenced command on Linux has its own. A folder whose pid lives stays
at any age. One whose pid can't be judged goes after a day unchanged.
A live run touches its folder hourly while its process runs, and one
asleep or stopped that long makes its folder again at its next touch if
a sweep took it. One with no run file, or an empty one, goes after an
hour if nothing else is in it, whoever made it; one with anything else
inside is left as it is. One whose run file isn't the
setup's stays. `temp-root.test.ts` proves the setup and the sweep.

`scripts-as-text.ts` is a loader each project takes, so a test can
import a shell script it runs, as its text, and `--changed` follows an
edit to that script, or to one it sources or runs, to the test;
`scripts.d.ts` gives such an import its type. `scripts-as-text.test.ts`
proves what it follows, and `scripts-as-text-changed.test.ts`, in the
process lane, that vitest's own `--changed` then runs the test.

`xdg-sandbox.ts` also points what a machine's launcher says at a path
where nothing is laid: a worker machine lays the real file, and a
suite that gives its sessions an environment would else be judged by
that machine's launcher.
`tests/lib/internal/reload/launcher-says.test.ts` proves it holds.

`lanes-start-together.test.ts`, in the process lane too, starts
vitest itself on this repo's config: the unit and process lanes run in
one run while the process lane is given files to run at once, as a
lent check's first run starts them.

`tests-have-one-lane.process.test.ts` is in the process lane by its
own name, in no list, and asks vitest itself which lane it gives each
test file: the process lane alone for a file so named, and one lane
for every test file.

`asked-twice.test.ts`, there too, starts vitest itself with the host
suite's reporter on `fails-its-first-asking.test.ts`, a case that
fails once where a mark is named and passes at once in any other run.
Where a room's gate asked for a second asking the run passes and the
reporter names the case; where nothing asked, it fails.

`chrome-present.ts` is the browser lane's, named in
`vitest.browser.config.ts`: it fails the lane before any test runs where
there is no Chrome to drive. `chrome-present.test.ts` proves it refuses.
