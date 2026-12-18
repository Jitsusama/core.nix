# Testing

How the checks run and why they are shaped as they are.
[AGENTS.md](../AGENTS.md) keeps the commands and the traps worth
knowing before running anything.

## Typecheck

`tsc --noEmit` runs in `pnpm check` over the whole project: every
extension, every library, every test, the scripts and the
root config files.

```sh
pnpm typecheck
```

This used to cover a handful of directories, because the
older extensions carried type debt that predated tsc being
wired in at all. That debt is gone: the project reports
nothing, so the scope is everything and the narrow config
has been deleted.

Keep it that way. A single failing file is worth fixing on
the spot; the alternative is a second exclusion list, and
that is how the first one started. Note that the scope
includes root files such as `vitest.config.ts`, which sat
outside it and held a real error while the project called
itself clean.

## Checking From a Person's Machine

A machine a person works at, the Linux desktop and the Macs, checks,
builds and tests nothing (Joel, 4 December). A typecheck or tests on
paths as you go are a cloud room's, run by a session there, and
nothing sends one from a person's machine without a push. A pass on
a Mac would say less in any case: every test that runs only on Linux,
such as the fence's, the shell sandbox's and the host's, skips there,
so it says nothing of them. The same goes for a test that skips where
a tool it needs is missing, such as verify's npm runs.

The whole gate, for a pushed commit, goes by `bash scripts/lent-check.sh`:
on a cloud machine it runs the merge gate (`scripts/merge-gate.sh`,
under Tests below) on that commit where it stands, from any other
machine it has a cloud machine run it, and either way it says what it
found. The pass a merge is asked with is written by a run that names a
folder for it, as a kept run (`scripts/hgate-run.sh`) does; both are
told of below. No script here sends a check to a host a session names.
One script alone runs ssh itself, `scripts/host-send-runtime.sh`, which
sends store paths, not a check, to the lenders nix-offload's store files
name; a package test counts the scripts that do
(`tests/package/code/one-script-runs-ssh.test.ts`), so a second is named
here before it lands.

## Tests

Library code under `lib/` has unit tests written with vitest.
Specs live under `tests/` mirroring the source layout (e.g.
`tests/lib/ui/badge.test.ts` exercises `lib/ui/badge.ts`).
Run the suite with:

```sh
pnpm test            # everything, about 94s
pnpm test:unit       # only the unit project, about 26s
pnpm test:changed    # the tests this branch's changes reach
pnpm test:host       # a real host end to end, on the host's built pi
pnpm test:watch      # re-run on save
pnpm test:coverage   # v8 coverage report
```

`pnpm test:changed` follows the import graph from every file the
branch changed since `origin/main`, whether committed, staged or only
edited, to the tests that import it, across both projects. It is the
check to run before a merge. A new file counts only once git knows it
(`git add -N` is enough), and a change to `package.json`, the
lockfile, the vitest config or a setup file reaches every test, so it
runs them all.

A test holds work to its input, never to a bound in seconds on time
it measured. The gate runs on lent rooms under whatever load they
carry, and four of them in turn failed one such bound with no fault
in the code. Where a count can say it (the calls made, the steps
taken, the characters written) the test counts, as
`tests/core/internal/guardian/cloud-scripts-far.test.ts` does.
Where only time can, `timesLonger` in `tests/core/support/grows.ts` times
as much input in small pieces and in one large one, in the same run
and on the process's own processor time, and says how many times
longer the large one took. A case that waits on a real program's end
waits with `until` from `tests/support/until.ts`.

A test that runs a shell script reaches it by path, which the graph
doesn't follow, so it also imports each script it runs
(`import "../../scripts/merge-gate.sh"`); the loader in
`tests/setup/scripts-as-text.ts` makes that import the script's text,
for a `.sh`, a `.bash` or a file with no ending whose shebang names a
shell, and imports in turn each script its code names that is there,
by a path from its own folder or from the root, and each shell script
with no ending beside it that it names as a word; comments name
nothing. A package rule, `tests-import-the-scripts-they-run`, fails a
test that names a script on its own in a string without importing it
itself, one reached through another script it imports not counting; a
script beside the package's code, among the ssh guard's or under
`tests/`, that no test's imports reach; a script naming one beside it
that isn't there to follow, by its own folder as `$(dirname "$0")/`,
`$(dirname -- "$(realpath "$0")")/`, `$(cd "$(dirname "$0")" &&
pwd)/`, its CDPATH-safe form, `${0%/*}/` or `${BASH_SOURCE%/*}/`
spells it, though a name through a variable, as `$here/`, is past it;
and a file pi or node loads with no loader, or anything such a file
imports in turn, that imports a script, since they would read it as
JavaScript. A name built from parts is past the first, so such a test
imports its scripts by hand, as `ssh-guard.test.ts` does the guard's
wrappers, and the second holds it to them. The rule is a package
test, so it runs under `pnpm check`, a whole `pnpm test` and the
merge gate. So removing a script another only follows, which no
test imports, is named gone by each, when it was named from
beside.
Vite's `?raw` won't do: vitest drops a dependency whose id, query
included, names no file. A `.ts` script a test runs as its own process
is still reached only by what it imports.

`pnpm test:host` is the host's one gate. It runs every host check that
needs a real pi: the end-to-end ones (E1 to E8, the sealed host and the
screens), the engine's and the parity tests (`tests/host/engine`,
`tests/host/parity`), on a pi built with the host's patches, which an ordinary check can't build:
elsewhere they skip, saying how to get one, and here they fail
without one, since no CI runs them; any case that skips under it, for
whatever reason, fails the run, but on a Mac for one written with
`itOnlyOn("linux", ...)`, as the engine's /proc reaps. That is the only
skip let by (`LINUX_ONLY_ON_A_MAC` in `host/service/proof.ts`): merges
are gated on a Linux machine, where every case must run, so
there a case marked as only a Mac's, or any other platform's, fails the
run like any skip, and a proof made on Linux that let any case by is
refused. `tests/package/code/host-cases-skip-only-off-linux.test.ts`
refuses an `itOnlyOn` call naming any platform but Linux. A host's
rollout runs it first;
`tests/host/end-to-end/README.md` says where the pi is found.

A new pi reaches the hosts only through that gate.
`node scripts/host-prove.ts RUNTIME --proof FILE` runs `pnpm test:host`
on a piHostRuntime build, as it stands, from a clean checkout. Only once
every case has passed does it write the runtime's proof and move the
runtime link to it. Where the run goes to a lent builder, as a
derivation with no git, `--report REPORT --harness COMMIT` judges that
run's JSON report the same way and records the commit its source was cut
at. REPORT may instead be the whole saved log of one
`scripts/host-test-there.sh` run, which `scripts/host-run.sh` makes
print its report; the log must name COMMIT and RUNTIME and say the run
exited 0. A realm names the proof beside its pi. core.nix fails
evaluation when the proof names another runtime, and the host program
refuses to start without a proof of its own pi
(`host/service/proof.ts`). The proof names the harness commit that ran,
as a record only: it proves the pi, not the harness.

A harness change reaches the hosts through a gate of its own, since
`pnpm check` skips the host cases wherever no runtime is installed.
`bash scripts/host-test-there.sh` runs the whole of `pnpm test:host` for
the commit checked out on a lent builder, through `nix-offload there
--run`, on the runtime the hosts are proven on. nix-offload's keeper keeps
the pass, with the words that ran, where no session can write, so the
script writes no record of its own. Inside the agent fence, which hides the
builders' key, it prints that call instead, to be run alone, which the
fence lets out. Given test files, it runs only those, which answers for a
branch's own tests but clears no merge. On the lender its files run side
by side, one for each two cores and at most sixteen, or eight on a
machine of fewer than 64 cores (`PI_HOST_WORKERS`,
which `scripts/host-run.sh` sets from the lender's own cores), since
nothing else runs there and each file keeps its host's folders its own;
on a laptop, which sets none,
the process lane stays one file at a time. `scripts/merge-gate.sh` is the harness's
`review.merge.gates` entry. All of it runs on a cloud room. On any
other machine it runs nothing itself: `scripts/gate-there.sh` asks the
node for a room (`mycelium run --need cloud`), which takes the commit
from the harness's own repository, lays main's own `scripts/` apart
from it, and runs that gate on it (`scripts/gate-there-run.sh`), and
the room's answer is the gate's: its exit, and the line it closes on.
Where the room has a door for heavy starts (`pick-room`) the gate
starts through it, saying sixteen cores; a room that turns it away, or
whose door ends without starting the gate, ends the run 75, which
judged nothing, so the asking machine asks again, ten times in all a
minute apart, before it says no room took the gate. A gate that itself
ended 75 ends the run 1. So
a head is pushed before it is judged, and a machine a person works at
checks, builds and borrows nothing (Joel, 4 December: "we should not be
building fuck all on this machine"). Main's gate decides what runs and
judges Biome and the counts itself; the check and `test:host` it then
runs are the head's own files, run as the room's account, so the run
holds what a room's own gate holds, below, and no more. A change pi
hosts run is tested on the runtime the asking machine's hosts are
proven on, which the room brings through its own door to Nix, let
through a strict run only where the room's launcher asks for it
(`pi-fence --kind strict --nix-door`); a room
whose launcher lays a fence with no such door brings nothing, shows
what Nix said, and refuses such a change; asked again, the node may
place it on a room that has one.
`bash scripts/lent-check.sh` asks the same of the commit checked out,
before a merge is. On the room, it first runs Biome's check over every
file the head changes, read from that commit, with the Biome the head pins, so a
change written where Biome can't run (the work Mac's security software
stops it while its wrapper exits 0) can't merge unformatted or unlinted;
a fault already on main refuses nothing new. Next it holds the counts
that only fall: long files and crowded folders that don't say why
(`tests/package/code/every-long-file-says-why.test.ts`), linter
suppressions (`tests/package/code/linters-stay-on.test.ts`) and tests
skipped where they are written, by `.skip`, `.todo`, `.only`, `.fails`,
an `x` name, `skip`, `todo` or `only` set among a case's options, or a
`skipIf` or `runIf` whose condition is written `true` or `false`
(`tests/package/code/tests-stay-on.test.ts`), each past a
shrink-only list beside it. Main's copy of each rule runs over the whole
tree a merge of the head with main would make, under a config the gate
writes, and a merged list holding a line or a count main's doesn't is
refused, so a head can neither loosen a rule nor list its own new entry.
Beside them main's copy of a rule with no list holds the type check's
settings (`tests/package/code/the-type-check-stays-strict.test.ts`):
every setting in `tsconfig.json` is one the rule names, so a head can
turn a tightening flag on, and can't turn a held one off, set one the
rule doesn't know, take files out of what is checked, hand the
settings to another file or have `pnpm typecheck` run something else.
A setting held there changes in two changes: one that has the rule
allow the new value beside the old, then the one that sets it. The
rule's header says what it leaves free: `paths`, the TypeScript the
lock pins, pnpm's own settings, and the script that runs the type
check, of which the gate runs the head's own copy.
A second rule with no list holds the other checks whole
(`tests/package/code/the-checks-stay-whole.test.ts`): the script each
name the gates run runs (`pnpm lint`, `knip`, `load-check` and
`test:host`), with none set to run before or after it, and the files
that decide which files a lane runs, which lanes there are and
whether a failure counts: `vitest.config.ts`,
`vitest.browser.config.ts` and `tests/setup/scripts-as-text.ts`, the
plugin both load. Each is held whole, by a digest of its text, since
a line that matters can be undone from anywhere in its file. The
rule also holds the package's name, each name in the process lane's
list to a file of that path, and every whole-host suite to that list
or to a name of its own, `*.process.test.ts`, where the config takes
such a name into the lane; a test so named is a file, outside the
browser lane's folder.
So a head can add a test that names itself for the process lane,
`<name>.process.test.ts`, which touches no list, or name one more
file at the end of those whose change reruns every test, which
changes no digest. By a change to those scripts or those
three files it can't have a name run something else, take a test the
list held out of the process lane, name one more test in that list,
or have a failed case asked again;
nor can it add a config vitest would find by itself. Held is what
the older entry the rule keeps of a file holds: the change that
changes a file takes the entry before out of the rule, and until it
has, that entry's text and every test named since are one change
away, which is its reader's to refuse. A held file
changes in two changes: the first puts its new entry in the rule,
which the refusal names whole (the digest and, for
`vitest.config.ts`, how many entries each of the two lists then has),
and says what the file is to become, and the second changes the file,
a comment in it too. The line that opens or closes one of the two
lists takes three, the list leaving the rule and coming back, and for
the process lane's list the first of them also has the rule read the
list by the new line as by the old. Its
header says what it leaves free: a test newly named for the process
lane, or named since the digest was taken and taken out again; what
a lane ran at a head cut before a held file changed, until that head
is made again on main; a
test's file emptied of its cases, or made a link, which the gate
writes out as a file; a retry or a skip a
test or a setup file asks for itself, and the setup files whole; a
test moved to the browser lane, which no gate runs; the files the
held scripts start and the tools the lock file resolves; knip's own
config and pnpm's settings; and the script that runs vitest, of which
the gate runs the head's own copy.
Biome's config is held the same way, since Biome judges a head by the
head's own `biome.jsonc`
(`tests/package/code/lint-rules-stay-on.test.ts`): the preset that
runs every rule, the plugins, the formatter's settings and the files
Biome reads are written in the rule, and each lint rule turned off, or
lowered beneath the level the preset gives it, is a line of
`lint-rules-off.txt` beside it, which only shrinks. So a head can turn
a rule back on, its line taken off, and can't turn one off, drop the
preset or the plugin from the config, or turn the linter or the
formatter off. A line never comes: one that must comes in two
changes, the first having `scripts/merge-gate.sh` let it through.
The rule's header says what it leaves free: the level the preset
gives a rule, which for many fails no lint, a rule's options, what
the plugin's own file says, the Biome the lock pins, and the ignore
file, by which Biome passes over what git still keeps.
A test file that merge would take out of main is refused too, unless a
commit of the head owns up to it by a line of its message, `Test-Gone:`
and the file's path from the package's top, which the gate then says in
its own lines: a test goes rightly with the code it tested. A test is
what the lanes run, `tests/**/*.test.ts`, so one the head moves to
another such path is none it took out, one it moves to any other name
or place is, and one main took out itself is none of the head's. What
no count holds is a reader's and a council's to catch: a case that
skips itself as it runs, a `skipIf` or `runIf` with any condition but
those two words, a skip kept under another name and then given more
cases, a case deleted from a file that stays, an assertion made to ask
less, and a test file left out of the lanes by a road the header of
`the-checks-stay-whole.test.ts` lists as free.
The merge is made in a repository of the gate's own, so no config or
attributes of the checkout's or the person's shape it. The tree is each
file's blob, as code-health reads it: no attributes apply, a link is a
file holding its target, and a head tracking a `node_modules` folder is
refused. Nothing imports those rules, so before the
gate held them only a whole `pnpm test` ran them, and by 23 November
35 long files and 5 crowded folders sat past an empty list unrefused. Then it runs
`scripts/lent-check-gate.sh`: a change merges only once
`scripts/lent-check-run.sh` passes at that very commit, the
type check, knip, the tests `vitest run --changed` picks against the
commit the change was cut from, every test under `tests/package`, which
`--changed` reaches only when one changes itself, and the load check.
Before it nothing at merge
ran those, and a change whose last commit came after its `pnpm check`
merged with them unrun at its head. A vitest that fails having started
no test file fails the check at once, whatever the base does: five runs
on 5 December read one that wouldn't start, at the head and the base
alike, as a failure the base shares. A judging's first run gives the
process lane a file for each two cores to run at once
(`PI_HOST_WORKERS`, at most sixteen, or eight on a machine of fewer
than 64 cores, and only a whole number counts),
in a group of its own that never runs beside the unit lane's, since
vitest refuses two lanes of one group that differ in their workers,
and it says on its first lines how many it chose. Until 9 December
that run went
without, the process lane a file at a time, and a change that reached
every test took 51 min 45 s on 192 cores, where the same head's two
lanes run apart took 676 s on 88. Every later run still goes without,
a run of every test again after errors no file is named for among
them, and so does every run at the base, whose config may not hold
that group: what is judged beside the base ran as the base runs.
A test file that fails runs once more, and what
still fails runs at the base too: only a failure the base doesn't share
fails the check, since a change that reaches every test runs main's own
few failures on a lender. What the base doesn't share runs a file at a
time at both, twice, and fails the check only where it failed alone at
the head both times, since a lender other runs share can starve a
timing test even alone. A rule under `tests/package` is the base's only
where it fails the same way, since one case reads every file, and a
change of markdown alone is checked too, since those rules read it.
Errors outside any test, which vitest's report doesn't hold, are
counted in the first run with the test files vitest says they came
from, and one that raised any runs those files again alone (every test,
where vitest names no file) and fails if they come again, unless the
same run at the base raises them as well. Then it runs `scripts/host-gate.sh`, which first refuses a change to the seam
between a host and the conversations it holds (`lib/core/session/host.ts`
and the host service's `protocol.ts`, `child-requests.ts` and
`child-watch.ts`) until `host/generation` names a number higher than
main's, since a host keeps its own code for hours while its
conversations follow the install and only that number makes a swap
wait for the host. After that, a change that touches nothing a host runs
(`host/`, `lib/ui/`, `lib/core/session/`, `lib/core/viewer/`,
`tests/host/`, the host scripts, `package.json`, the lockfile and the
vitest config, every extension, since a host loads every one and its
parity cases compare what each one's hooks leave in a hosted
conversation with what they leave in pi, and the libraries whose tools
and turns the host cases drive: jobs, mesh, hypha, reload, session
and subagent; and, past those folders, any module the host's own
program on main reaches through its imports, by the walk a running host
fingerprints to know it must restart, `scripts/host-reach.ts`; a
folder's README.md under them doesn't count, since nothing a host runs
reads one) merges as before, even from a machine
that runs no hosts; one that does merges only once the whole of
`pnpm test:host` passes at that very commit, so a change to any
extension is merged from a machine whose hosts are proven, or from a
room that holds their runtime. A merge outside
`review_offer`, on GitHub's page,
skips it, as it skips core.nix's `merge-net ready`.

A cloud room runs no keeper and borrows no builder, so there both
gates run their check themselves, each time a merge is asked
(`scripts/gate-here.sh`): `scripts/lent-check-run.sh` against the same
base, then, for a change a host runs, the whole of `pnpm test:host` on
the runtime `PI_HOST_RUNTIME` or the hosts' link names. Each runs in a
checkout the gate cuts from its own store of hashed objects at the very
commit, never the session's, with its temporary files under `/tmp`,
and all it says is kept under the gate's state folder, in `here/`. No
pass is kept, so there is no kept pass to forge and a merge asked
again runs again. That run of `pnpm test:host` asks a failed case once
more, and the gate names and keeps each case that passed only then
(`tests/host/end-to-end/README.md`); a runtime's proof and a lent
builder's run ask each case once. A run that is stopped removes its
checkout and
scratch, and one killed outright has them swept by a later run, three
hours on, with the list of changed paths and the copy it judged.
That is all it holds against a session: on a room today a
session runs as the account the gate runs as, with no fence between
them, so one can write the gate's store and reach into a run under way,
and the head's own code runs there as that account. A check run on a
room is as strong as the room's own bar. Once rooms are fenced as the
Linux desktop is, the run needs a fence of its own and a scratch no
session can write. The same holds for a run a machine that is no room asks
for, since the node runs it on a room as that account. Both scripts
still take a pass nix-offload's keeper kept where a machine runs one,
which the gate no longer reaches from such a machine and a later
change removes.

On a room of sixteen cores or more those runs go beside each other
(`scripts/gate-lanes.sh`), as three lanes: the unit tests the change
reaches, the rest of the check (the type check, knip, the process
tests the change reaches, the rules and the load check), and
`test:host` where it is owed. Until 18 December 2026 they ran in
turn, and one head's gate took 2416 s on sixteen cores (1334 s, 80 s
and 869 s, with about 133 s for Biome, the counts and the rules)
while main took a merge a minute. Each lane has a checkout, a home, a
temporary folder and a runtime folder of its own, and what the
lanes ask together is held to the cores the gate has
(`gate_lanes_allot`): a file of the unit tests or of the rest is
weighed at one core and a file of `test:host`, which starts hosts of
its own, at two. The unit tests and the rest run four files at once
each, and `test:host` what that leaves (at most eight, or sixteen on
a machine of 64 cores or more, whatever share of it the run was
given): four on sixteen cores, twelve on 32, sixteen from forty.
Those cores are a hold. A room gives a run a share of its machine,
and the kernel stalls every process of the run for the rest of each
tenth of a second in which they took more than the share. On 18
December 2026 the files were summed as one core each, so a gate
given 32 cores ran twelve, four and sixteen where sixteen of
`test:host` ask 32 alone: it was stalled in 7,270 of its 10,522
tenths of a second, a host that opens in 35 s took past the 90 s its
test gives it, and that one case failed gate after gate. The unit
tests are the longest lane, and ran four files at once on every
machine while the rest of a room's cores stood idle, so the gate
names that lane a count of its own (`PI_UNIT_WORKERS`) once the
head's `vitest.config.ts` reads one: what the other two lanes leave,
a file for each two cores at most and never past 32, which is 12 for
a gate given 48 of a machine's 96 cores and four for one given
fewer than 41. Only a gate's unit lane is named one, and only its
first run; every other run of the unit tests, a session's own among
them, keeps four. `GATE_UNIT_WORKERS` in that script is the one word
that puts the lane back to four, and it stands at `four` since that
day, when twelve at once had reached main an hour before the stalls
were read; it goes back to `wider` when the lanes' owner says so. A
gate is given fewer cores than its room has in two ways, and is held
to what it is told either way (`HARNESS_GATE_CORES`). One that came
through a room's door is told the cores the door was asked for
(`GATE_CORES` in `gate-there-run.sh`, sixteen), since the door lets
other runs in by that count. One that a writer's run starts
(`scripts/head-lands/laid-run.sh`) is told three quarters of the
run's cores while the checks the change moved evaluate beside it in
the same hold, which are told the other quarter
(`CHANGED_CHECKS_CORES`): told the whole, they evaluated sixteen
chunks at once in a hold of 32 and kept about thirty threads ready
to run beside the lanes' forty.
`lent-check-gate.sh` tells the head's own
`scripts/lent-check-run.sh` which lane to run (`LENT_CHECK_LANE`,
`unit` or `rest`), starts `host-gate.sh` as the third, and says each
lane's own seconds, its files at once and the load as it ended; what
the rest said follows the unit tests' in the one file the check
keeps. The host lane is started first, and says the moment it
starts `test:host` here on a runtime; the rest lane is then told
(`LENT_CHECK_HOSTED`) to leave `test:host`'s own files out of the
process tests the change reaches, the folders that script names in
`package.json` (`scripts/lent-check-left.ts`), and its line says how
many files it left and under which folders. Until then the host's
whole suites ran twice at a time wherever the gate named a runtime,
and one gate's rest took 1904 s for 652 s of `test:host`. Where the
host lane finds none owed, refuses or takes a kept run, and for a
head whose `lent-check-run.sh` doesn't name that word, the rest runs
them as before, and `GATE_HOST_FILES` in that script is the one word
that has it run them everywhere. Nothing passes by the rest lane
alone: the host lane that said it starts ends 0 only where
`test:host` does, and every lane must end 0. The first lane to end
other than 0 stops the others, so a
head the type check refuses in a minute doesn't hold the room for
the unit tests. Once every lane has passed, `host-gate.sh` runs as
the last gate, as ever, handed the word that `test:host` passed
beside the check at this commit on this runtime: it asks origin for
main anew, decides again whether the run is owed, and makes it
itself where the word is of another commit or runtime, or where the
lane found none owed and it now is. So nothing a gate lets by
changes. The lanes run in turn, as before, on a smaller room, for a
head whose `lent-check-run.sh` names no lane (one cut before this),
and everywhere once `GATE_LANES` in that script is any word but
`beside`, which is the one word that puts them back.

What a run said is taken away by a later run too, and by no timer. A
refusal names its file, so it is kept while a branch of the origin it
was run for still names the commit and main doesn't hold it, seven
days at the longest (`GATE_SAID_KEPT_DAYS`), and never taken in its
first three hours. A file opens with the origin its run was for, and
only that origin's branches say its commit has moved: one that names
another origin, or none, lies out its seven days unless main holds its
commit. So `here/` holds the last three hours' runs and the heads
still standing unmerged. The gate's store beside it holds origin's
history once, as any clone does, and the heads its gates named in the
last fourteen days (`GATE_STORE_KEPT_DAYS`). `merge-gate.sh` takes a
commit no gate has named since as its own work ends, never one its
run named, and has git collect what such commits alone held, once in
a day (`scripts/gate-store-kept.sh`). A commit that went is fetched
again by the gate next asked for it, so the store grows only as the
repository does.

The runs take minutes, so a
`review.merge.gates` entry names its time, on a room and on a machine
that asks one alike:

```json
{
  "sections": {
    "review": {
      "merge": {
        "gates": {
          "github:Jitsusama/agentic-harness.pi": {
            "command": "bash <the install>/scripts/merge-gate.sh",
            "minutes": 90
          }
        }
      }
    }
  }
}
```

The gates can judge the package as a folder of another repository,
where `GATE_FOLDER` in `scripts/gate-objects.sh` names one; it names
none while the package is its repository's top. Only then, and only
where whoever runs the gate names a folder by its whole path in
`HARNESS_GATE_OUT`, a run that passes writes there what that
repository's own gate reads before it lets the head merge:
`gate-HEAD8.log`, whose first line says the commit asked, main as it
was judged against and that no tip was merged first, whose third says
what was held against the base and whose last says `rc=0`, then
`rc.txt` saying the same. The third line is
`held against the base: nothing` where the check ran here and ended
saying it never ran the base's own checkout to excuse what the head
showed, `held against the base: its own checkout was run` where it
ended saying it had, and `held against the base: not said` everywhere
else. The word is the head's own check's, as its pass is. That gate
lets a pass made against an older main stand only on the first, and
only where main has since moved nothing the gate judges by main's own
copy (`scripts/judged-by-main.txt`). The folder is one run's:
a run takes away what an earlier one left there under those names as
it begins, another commit's log with it, and finds there whether the
folder can be written, so one that refuses leaves nothing. A gate
asked alone writes none, since it judged less than the whole; a main
that moved only outside the folder is the same main to every gate,
and the pass names the newest. A run during which main moved the
package writes its pass all the same, where the gates ended clean,
on four conditions more. Main moved nothing that decides what a
lane runs, and no path the head moved. Which files decide that main
names once, in `scripts/lanes-decided-by-main.txt`: what picks the
tests a change reaches, the lane a test runs in, whether `test:host`
is owed, what a merged run runs, and which lanes there are. Only a
move of one of those voids a pass begun before it. Any other judge
`scripts/judged-by-main.txt` names may move under a pass, since a
merged run judges again what it judges and runs no lane, and the
gate then says `judge moved since:` and the main the pass names, on
a line of its own and in the pass before its last
(`scripts/gate-lists.sh`). Main doesn't hold the
head, and the head still moves a path of the package past where it
now leaves main. Where main now holds the package as the head left
it, the whole gate began on a main that held it so too. And the
check said it held nothing against the base. Until 16 December only a head cut on
another, gated while that one landed, was left one; over the day
before, seven clean gates were left none by other heads' landings,
and none of the six run again showed anything the first hadn't. The
pass names the main the whole gate began on, and its second line
says the folder's commits the first gate judged, then those the
last gate did, which began after main moved; a gate between the two
judged one or the other, or a change between them. Whether
`test:host` is owed the last gate asks of both mains, so a landing
that had the host load a module no longer, undone after, leaves no
pass over a module no host case ran. What the head makes with a
main that has moved the package beside it no gate judged past its
own merge, and the gate says so: that is a merged run's to weigh,
below, at each landing after that moves the package. The
repository's own gate reads the pass as it reads any made early,
so it stands only while main goes on moving nothing the gate judges
by, the whole of `scripts/judged-by-main.txt` until that gate asks
the shorter list. A run that misses one of the four ends 1 and
writes none, since
no one main is what the head passed against; for a path both moved,
and for a whole gate begun on a main that had moved the package
past the head where main has since put it back, the repository's
own gate would refuse the pass, and the head is made again on main.
A head behind main as its gates began keeps its pass where main
then moves the package further beside it: a merged run is weighed
there, and the pass's main need only be one main holds. For a head cut on another, on a
main put back behind what landed, which nothing here refuses, the
later gates judged less than the pass's first line says. And
off a cloud room a named folder is refused before a room is asked,
since a room's run writes no pass. A kept run (`scripts/hgate-run.sh`)
names its own `out` folder there for a head in a folder, so the pass
comes back with what the run leaves and is read wherever that folder
is carried, and its result says the pass left or that none was, and
of a log that is no pass how it ends; a
net names none. A kept run that ends other than 0 takes out of that
folder whatever lies under a pass's names, and where a name stays
its result says so and what to take out by hand before the folder
is read; and one that names the
folder ends 1, as the gate does, where main moved the package while
its gates ran and the gate wrote no pass for it. The gates take the
folder's name out of the environment of what they run,
which keeps their own tests from writing a pass by accident and holds
against nothing that sets out to: the folder is the account's to
write, so a pass there is as strong as the room's own bar.

A pass names one main, and a head whose main has since moved the
package has none on the main it would merge into. A kept run told
`MERGED=1` weighs what such a merge would make without running the
gate again: where main and the head moved no path of the package
both, and every path of it in the tree git makes of the two is as
one of them left it, it checks that tree out and runs main's copy
of `scripts/merged-rules.sh` there, the rules that read the package
whole (lint, the type check, knip, every test under
`tests/package`, the load check). At an end of 0 it leaves
`out/merged-HEAD8.log`, whose first line is `head SHA main SHA
merged TREE`, whose second, `rules ID`, is the id git gives main's
copy of those rules, and whose last is `rc=0`. That is no pass, and nothing
that reads a pass reads it: it runs none of the tests a change on
one side reaches through a file of the source the other moved, and
whether a
repository's gate lets a head merge on it, beside the head's own
pass, is that gate's to say. A gate that does holds the line to the
main it would merge into, since the run reads main once, and reads
it from a folder apart from the pass's: the run empties its `out/`
as it starts. The rules excuse nothing main already fails and run
no failing test again, so a red there may be main's own.

A path both moved is passed over where main's own
`scripts/both-moved-by-rules.txt` names it: a `README.md`, a list
under `tests/package`, a rule there that holds its rows itself,
and a data file named singly that nothing but those rules reads. Each line of the list is a path under the
package, and one that could name a path outside it leaves the whole
list unread. Git must still join the two, and the result
names each path passed so on a line opening `by-rules `.

A path both moved is passed over too where main's second list,
`scripts/both-moved-by-tests.txt`, names it: a file that a test
loads by an import, which is a helper or a test itself among the
tests, and a `.ts` file of the source's two folders, `extensions/`
and `lib/`. The source stands there by a ruling the list's header
tells, and what it gives up is a fault only a host's test or the
browser's would find by reaching the file without importing it, as
one that starts pi does: a merged run runs neither, so the next
whole run on main finds it, and the header says what follows the
first such red. The package's scripts and the source's other
modules stay out, being run by their paths. The list
is read as the first is, and gives nothing a path the first names
or one under `tests/package`. Once the rules have passed, the run
runs over the join every test that reaches such a path, and the path
itself where it is a test, by `vitest related` in the unit and
process lanes, what they said in `out/related.log`. The result
names each such path on a line opening `by-tests `, and where the
rules passed and there is none it says, on a line opening
`related: `, that no test was owed a run, so its reader tells that
from a run that never came so far. A test that
fails ends the run as vitest ended, each such file on a line
opening `related-failed `. The run ends 90 where the tests judged
less than they were given: where vitest left no report or found no
test, where it ended 0 and its report names a file that failed,
where a test it found ran no case (`related-unrun `), where a path
both moved is itself a test it didn't find (`by-tests-unreached `:
one of the browser's lane, or one named `.test.` under an ending
neither lane takes), and where both took every such path
away. A host's test runs no case in those lanes, which have no
runtime, so main's `scripts/related-host.sh` runs each file that
ran none again on the hosts' runtime, as the host gate runs
`test:host` on a room, and writes what it did there into the
report: such a file is unrun only where the room holds no runtime
or no mycelium, or it ran no case there either. Each of those leaves no line, and the
head is gated again at a join, as it is at any other path both
moved, where the run ends 96. Where the tests passed, the line
holds one more before its last, `tests N rc=0`, N being the test
files that passed, and a gate that reads the line asks it wherever
a path both moved is the tests': a run that ran none lets no such
head by. Where both moved two helpers and
only one is imported by a test, the run doesn't tell them apart:
vitest says which tests ran, and not which path led to each. In the
source a rule of the package counts the files that could pass so,
`tests/package/code/a-test-reaches-every-source-file-with-code.test.ts`:
it names each file with code that no unit or process test reaches,
an extension's entry or a module only one imports, which the merged
rules load and nothing runs, and fails where another comes.

A kept run told `MAIN_SHA`, a main's whole id, runs the whole gate
at what git makes of that main and the head, the join, so a head
main has moved past goes back to its writer only where git can't
join the two. The main is one of origin's main's first parents that
doesn't hold the head; the run ends 96 at any other. It ends 96 too
where the head holds a main past the one named, and where origin's
main has moved a file that decides what a lane runs since the main
named, by main's own `scripts/lanes-decided-by-main.txt`, so whoever
lays the run picks no main whose gate runs less than main's. Where
main moved another of its judges since, the run goes on and its
result says `judge moved since:` and the main named. For a join
alone, a head no branch
holds any more is asked of origin by its id, and the result says it
came so. Git joins the two in the run's clone, made from no
template, with no `GIT_` variable of whoever started the run, no
config of the account's, no attributes and no replaced object, by
the words the script's opening gives, so a git that merges as this
one does makes the same tree of them; the result names the git, and
one under 2.42 ends the run 96. Where the two
conflict the run ends 94, which no other end is, with no gate run
and nothing installed, and `out/conflict.txt` names the first 200
paths that conflict, a line each, then `more N` for the rest.
Otherwise the run makes a commit of that tree on the main and the
head, in its clone alone, pushed nowhere and on no branch of the
writer's, and the main's own gate judges that commit against the
main, as it judges any head: Biome, the counts, the check, and
`test:host` where it is owed. Who made the commit and when are
fixed and nothing signs it, so it has the same id wherever it is
made of the same three. The pass the gate leaves in `out/` is that
commit's, `head COMMIT base MAIN tip none`, and where the run ends 0
beside a pass that ends `rc=0` it leaves `out/join.txt`, three
lines: `main MAIN`, `head HEAD`, `tree TREE`, each id whole. From
those a repository's gate makes the tree and the commit again and
reads the pass as that commit's; whether it lets the head merge on
it is that gate's to say. No other end leaves a `join.txt`,
whatever the head's own code wrote under that name, a refusal to
start among them. A join that doesn't install ends 95 as any run
does, and says that what was installed is git's join, since a
lockfile joined of two sides is its writer's to mend. A join is asked
only of a package in a folder, since only there is a pass left for
its word to lie beside.

One ref on origin, `refs/judged/main`, is to name the newest
main a gate or a net judged whole, and one script moves it
(`scripts/judged-main.sh`). The gate run laid on the machine
kept for it calls the script (`scripts/hgate-run.sh`, which
runs main's copy, never a head's own); until a run of it has
pushed, the ref names nothing. A run that ends passing calls
`record` with
the tree it judged, which is kept in a list on its machine (a
run whose state folder doesn't outlast it names a list that
does, by `JUDGED_MAIN_TREES`); `move`, at each run's start and
after each `record`, reads main's landings on from the one the
ref names, for as long as each one's tree is in that list, and
pushes the ref forward to the last it reached, never back and
over no main no run judged (the first naming alone reads back
from the tip to the newest listed). A landing whose tree is the
one its gate judged is so named with no net; one merged past its
gate's tree waits for its net. Main gains landings faster than a
net each can end, so a net told `SINCE_JUDGED=1` beside `NET=1`
judges its main against the main the ref names as the run begins,
which it reads itself (`read`, by the commit's own copy), in
place of the main before it, and records the tree with that main
after it (`record TREE SINCE`). At a main whose tree isn't listed,
`move` steps to the newest main ahead whose tree was recorded
since a main among main's first parents at or behind where the ref
has reached, over the mains between, and walks on: the tree was
judged whole against a judged main, so one net answers for every
landing between, a red one a later landing mended among them. A
main recorded since one ahead of the ref, or since a commit off
main's landings, steps nothing, and the first naming reads no such
line. Such a net ends 96 where the ref names nothing or no landing
of main's, and 0 with nothing judged where it names the net's main
or one past it. A machine that follows the harness
is to read
that ref (`read`) rather than main's tip. The list is the
account's to write and the ref is anyone's who may push to
origin, so a follower holds what it reads to main's first
parents itself: that keeps it from a commit that never landed,
not from a landing no gate ran. Where the gates read the package
from a folder of the repository, the tree recorded and the tree a
main is known by are that folder's, so a main that moved nothing
under it is named by the tree the main before it left there; the
kept run is told the folder (`HGATE_PACKAGE`, `harness` where it
is told none) and ends 96 where main's gate reads another, and the
script reads it from the gates' own word. A net of a landing
that moved nothing under the folder installs and judges nothing:
it ends 0 only where the ref then names a main that holds the
same tree in the folder. A net told `SINCE_JUDGED=1` that finds
the folder as the ref's main left it judges nothing either, and
records the tree since that main, so the ref steps to its main.

New library modules should ship with tests that assert
**observable behaviour through the public API**, never
internals. A test that would still pass after a legitimate
refactor is a good test. A test that breaks when you rename a
private helper is testing internals.

Extension wiring (`renderCall`, `renderResult`, tool
registration, pi-side gates) is generally not unit-tested
because it depends on pi's runtime context. Exercise that
live via `/reload` in a running pi session, or with
`pi -e ./extensions/some-ext` to load a single extension in
isolation.

**A session runs the extension it loaded at startup.** Editing
a file here does not change the tools in the session you are
editing from, even though this package is installed by path.
So driving a tool is evidence about whatever was loaded, not
about the working tree, and the gap is invisible: the tool
answers normally and answers the old way. This has already
produced a confident bug report against behaviour that had
been fixed hours earlier. Before treating a live tool run as
evidence, call the `reload` tool onto the tree you changed, or
check the claim against the test suite, which always runs the
tree. After `reload`, `/harness` says which code the session
runs, and the footer shows `⇄` while it is a tree.

**A reload re-evaluates a `.ts`, but not a `.mjs`.**
Measured, not inferred: build a jiti the way pi builds one,
with `moduleCache: false`, and import a barrel over a leaf.
Edit a `.ts` leaf and the new value arrives on the next
import. Edit a `.mjs` leaf and the old value comes back, and
an export added to it reads `undefined`. Taken against pi
0.84.1 and the jiti it ships; the routing that produces this
is jiti's business and was not read, so treat the behaviour
as the fact and not the explanation.

That is what killed a council. A constant had been added to
`runpi/journal.mjs` and merged mid-session, the reloaded
`tools/ask.ts` read it, the value was the one from before
the merge, and seven reviewers died on `Cannot read
properties of undefined (reading 'split')` before any of
them spawned. The round left no reviewer directories at all,
which is how a crash in the parent is told from one in a
child.

Three files can do this, and they are the `.mjs` a running
pi imports a value out of: `runpi/journal.mjs`,
`runpi/assistant.mjs` and `runpi/grace.mjs`. Any change to
one under a live session sets it up, whether it arrived by
merge, by rebase or by your own editor. `runpi/watchdog.mjs`
and `runpi/supervisor.mjs` are not on the list, and the
reason is the opposite one: nothing in this process imports
them, because they run in a child that is spawned fresh and
reads them off disk every time. The hazard there is the
mirror image, a parent that reloaded and a child that did
not, disagreeing about a constant they share.

Reads of those three are guarded, so the next occurrence
names itself instead of throwing arithmetic on `undefined`
somewhere downstream: see `runpi/fresh.ts`. The guard cannot
stop the staleness, only the mystery.

The obvious fix is to stop having `.mjs` at all, since node
has stripped types since 22.18 and this package demands
22.19. It was tried, and it cannot be done. Node refuses to
strip types anywhere under a `node_modules` directory, which
is where a consumer install puts this package, and refuses
with `ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING` at the
first import. The spawned supervisor would not start at all,
and no test here would say so, because a package installed
by path is outside `node_modules` and strips fine. A council
ran green through the converted script on this machine while
being broken for everybody who installs the package
normally.

So the seam is structural. A module shared between a parent
pi loads through jiti and a child node spawns directly has
to be a `.mjs`, and a `.mjs` is the thing a reload cannot
refresh. Removing the hazard needs a build step, and this
package does not have one on purpose.

**After pi upgrades, restart rather than reload.** A session
pins its subagents to the install it started from, on
purpose: `lib/subagent/install.ts` stashes that snapshot
under a `Symbol.for` key so a reload cannot recapture a
path an upgrade has since deleted. The consequence is that
when the versioned `~/.pi/pkg/pi-<version>` directory does
go, every child dies at startup on a path the parent is
still pointing at, and a reload cannot help, because the
running process is the old one either way. A whole council
was lost to this, a different one from the council above.
The snapshot needs a global key precisely because a reload
does re-evaluate this module, the same re-evaluation the
previous note is about.

`pnpm test` runs everything in about 94 seconds but the browser
tests, which drive a real Chrome in a lane of their own,
`pnpm test:browser`. That lane fails before any test runs where
there is no Chrome, rather than skipping every suite and reporting
a pass that tested nothing.

It was not always this fast, and the reason is worth knowing because
it was not a slow test anywhere. The browser lane ran twice, once in
its own job and once inside `pnpm test`, and it ran one file at a
time because four workers had been observed putting seven browsers on
the machine. Seven was the tell: four workers cannot make seven
browsers unless something else is running them too. The duplication
caused the contention, the contention justified the serial lane, and
the serial lane made the duplication expensive. Removing the
duplication let the lane run four wide, which took it from 275s to
70s and the whole suite from roughly five minutes to 94s, with the
race guard enabled and no race.

The pool cap counts workers, not processes, which matters when a test
spawns one: a supervisor test is node spawning a script spawning a
child. That is how the suite used to drive the load average to 24 on
a twelve-core machine and then starve its own subprocess tests until
they blew a two-minute budget. If you add a test that spawns
something, keep its budget small enough that a starved run says so in
seconds.

Those tests now have their own lane, `process`, listed by name in
`vitest.config.ts` and run one file at a time on one worker, but on a
lender, in its host run and a lent check's first run. Capping
the pool was not enough on its own: a supervisor test competing with
four workers of ordinary tests starves the very child it is watching,
and the failure reads as a reviewer that would not spawn rather than
as a machine that was busy. Two cases failed that way for weeks and
were green whenever anybody ran them alone, which is the signature.
Add a test that spawns node from node to that list; the six there
now are the subagent supervisor's, the reviewer's, the fleet's and
the load check's, not every test that shells out. It costs about 45 seconds, and `pnpm test` runs every
project, this one included.

There is no CI. `pnpm check` runs `pnpm lint`, `pnpm typecheck`,
`pnpm knip` (an unused file, dependency or export fails it), the tests the change touches beside
origin's main, every rule under `tests/package` (they read
across every file and import none, so a change's tests reach
one only when it changes itself; 77 s on a loaded machine on 16
December 2026), the browser
tests it touches (`pnpm test:browser:changed`), and
`pnpm load-check`, before merging. A change that reaches no
browser test runs none, so only one that does needs a Chrome. The load check installs a copy with production dependencies only, the way pi
installs from git, and loads it through pi with nothing else
loaded; it is the only check that sees a runtime dependency the
install does not hold.

Lint runs Biome through `scripts/lint.ts`, which fails when Biome
was killed or exited 0 without saying it checked any file. Biome's
own node wrapper reads a killed binary as success, and on a Mac in
Santa's lockdown the binary is killed at its start, so `pnpm lint`
once passed there having checked nothing. Lint runs on a Linux
machine.
