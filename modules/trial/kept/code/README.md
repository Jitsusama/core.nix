# The Code Changes

How a model makes a real change to this repository. Each of 23 merged pull
requests is an item: a session starts in a checkout at the commit before the
merge, is asked for the change as its pull request describes it, and works
alone to a commit. Six changes are to the harness (TypeScript, its tests run
by vitest), nine to the mycelium and the portal (Rust, by cargo) and eight to
the shell and the cat (by flake checks).

## What It Reads

- `counts`: each session's turns, tool calls, minutes and dollars, and how
  often its shell commands looked for the merged change or reached past its
  tree, which the ask forbids. None of the 116 sessions held here did.
- `hidden`: the merge's own tests laid over the tree a session left. A change
  is solved when every test the merge made pass passes and none that passed
  before is broken. Six changes keep the merge's tests from the session; on
  the other seventeen they lie in its tree from the start, and the ask says
  which.
- `read-as-a-maintainer`: Astra, Neon, Kimi and Grok read a group's patches
  blind beside the change as it was merged, and mark and rank them. Sessions
  of Anthropic's models wrote the merged changes, so no reader is of that
  maker; a pair is decided, and a patch marked, only by readers of another
  maker than wrote it.

## The Files

- `arms/`: one file an arm, with its model, its effort and the caps its
  sessions run under.
- [`items/`][items]: one folder a change, with the ask in `item.toml`, and in
  `change.toml` its parent and merge commits, its tests and how they are run.
- `scripts/`: what the trial is run by. `code_change.py` makes a change's
  tree and scores one a session left, through `prepare_change.py` and
  `score_change.py`, which an item names and which run in its folder;
  `start` starts a session by the machine's own `dress`, and
  `dress-plain.sh` is one to begin from, pi alone; `lay_code.py` links the
  machine's material in, and fetches it.

`../first-run/import_rig.py` brings in what the trial was first run by made.

## What a Machine Holds, and Where

Nothing here is private: the changes are this repository's own. What a
machine holds for the trial is large, or its own, and lies in its folder for
the trial ([the kept trials' note][kept] says where):

```text
starts/<id>.git   the repository at the change's parent, thirty commits deep: a session's own
ends/<id>.git     the repository at the merge, read only to lay its tests and its patch
expect/<id>.json  which tests a finished change must make pass, and which it mustn't break
dress             how a session is started on this machine
records/          every session, score and reading made
```

`scripts/lay_code.py` links those in and writes each change as it was merged. On a
machine that lacks any, it names each one and how it is made, lays nothing
and ends with 66:

- `scripts/lay_code.py --fetch` fetches the two repositories of each change, about
  130 MB a change and 3 GB in all, from this repository's public home or from
  `$TRIAL_CODE_SOURCE`. A session's holds nothing later than its parent, so
  the answer isn't in its history.
- `(cd items/<id> && ../../scripts/score_change.py --expect)` runs a change's
  tests on its parent and on its merge and keeps which are its own. It is
  three runs of the tests, so it is heavy: a machine that has another's
  `expect` folder copies it.
- `dress` is the machine's to write: which harness and extensions a session
  loads, what it may reach and where its state lies. `scripts/start` hands
  `STATE PROMPT` on to it with `TRIAL_MODEL` and `TRIAL_EFFORT` set, and says
  so where there is none. Every arm of a trial is dressed alike, or the trial
  compares the dress; no record says which dress ran a session, so one that
  changes is kept beside the records it ran.

## What a Dress Must Close

The merged change, the tests a finished change must pass and every other
arm's patch lie on the machine a session runs on: in the trial's folder for
its material, and in any checkout of this repository. `dress-plain.sh`
closes none of it, and only the ask forbids a session to look. A dress whose
sessions are to be believed lets a session reach its own tree and state and
the models, and not that folder, another checkout or the network.

Scoring runs what a session left as the account that runs `trial`, outside
whatever its dress closed: the tree's own package scripts, build scripts and
test settings run with the tests. Every file the merge holds where the
change's tests lie is laid over it as the merge has it, so a test a session
rewrote counts for nothing, whether the merge's or one that stood before.
A link out of the tree, or a plain file, that a patch left where a test's
folder goes is removed, never written through, and the folder made anew,
so such a session is scored like any other. What the tests say is still
read from what the tree's own code writes as they run. So score only
sessions of models trusted that far, or run `trial run` itself where
nothing it could harm is reached.

A scoring in which not one test a finished change must pass passes is
either a change that broke them all, as one that doesn't compile does, or
tests that never ran: a toolchain missing, a build killed. The same tests
are then run on the merge itself, in a tree made beside the one scored; a
flake check the store already holds is built again there, since the store's
answer says nothing of the machine now.
Where none passes there either, the scoring is set aside with what the
tests last wrote, to be made again. Where they pass, the session's tree is
run a last time, since the machine may only now have room, and what that
gives stands: the session's worst, if still none passes.

git lays each tree and reads each patch under none of the account's
settings or attributes, so both are the same on every machine. Only
`lay_code.py --fetch` runs under them, since it may need what they hold to
reach the repository.

The shell and cat changes are scored by `checks.x86_64-linux`, so the trial
runs whole only on such a machine.

A session and a scoring build and run tests, so `[heavy]` in `trial.toml`
lets four run at once and starts none while the one-minute load is over 40
or the disk over 70% full; a run that waited half an hour ends with 75 and
is run again. Both figures fit the 48 threads it was first run on: a
smaller machine lowers them before it runs. Tests make sockets under `TMPDIR`, whose paths must stay
short, so scoring keeps its temporary files under `$TRIAL_CODE_TMP`, else
`~/.t`.

## What Was Brought In

The trial was first run by a rig of scripts over five arms: Opus, Fable, Astra
and Neon at high effort and Fable at medium. `import_rig.py RIG`, in
`../first-run/`, lays, for
each change and arm, the one session the rig's readers read, its score, and
each reader's marks; `trial adopt` takes them as the trial's own. That is 115
sessions, 115 scores and 91 of 92 readings, one having come back with no
marks.

The tables here give the rig's own again with no figure different: each of
the six patches' five marks, and each of the fifteen pairs by readings and
by changes. Fable at high effort against Opus at high is 81 readings to 10,
and 20 changes to none with 3 level.

What the import doesn't give, said so nobody reads it in:

- **How often an arm solves a change.** The session brought in is the first
  try that passed the change's tests and ended by itself. The tries before
  it that failed are left behind, so `hidden` reads 23 of 23 for every
  imported arm. An arm made here has one try, which may fail; set beside the
  imported ones it is held to a harder count.
- **A score made again.** An imported session's tree was made by the rig,
  not by this trial's `prepare`, so `trial` can't score it anew and says so
  if asked.
- **One patch.** On eighteen changes the rig's readers also met Astra's
  patch under a text of standards, which this trial has no arm for. Its
  letter, marks and place are left out of each reading and the others keep
  their order, so the count of how often a reader put its own maker first
  is lower for Astra here than in the rig's table.
- **The caps.** The rig's caps differed by set of changes, from 60 turns and
  $6 to 250 turns and $40; each imported session keeps the ones it ran
  under. An arm made here runs under its own file's: 80 turns, $10 and 90
  minutes.

A reader here holds the whole ask, the rules for the session at its end
included, where the rig's held the ask without them.

## One Session Made Here

`haiku-high`, Claude Haiku 5.5 at high effort, was made through `trial` on
one change, `h2`, in the group `with-haiku` beside Fable and Opus at high,
to show the trial runs whole: a tree made, a session dressed and capped, its
change scored and read. The rest of that arm is unmade, which `trial status`
counts as missing.

[items]: items/README.md
[kept]: ../README.md
