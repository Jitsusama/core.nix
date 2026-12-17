# The Code Changes

How a model makes a real change to this repository. Each of 23 merged pull
requests is an item: a session starts in a checkout at the commit before the
merge, is asked for the change as its pull request describes it, and works
alone to a commit. Six changes are to the harness (TypeScript, its tests run
by vitest), nine to the mycelium and the portal (Rust, by cargo) and eight to
the shell and the cat (by flake checks).

## What It Reads

- `counts`: each session's turns, tool calls, minutes and dollars.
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

```text
items/<id>/item.toml     the ask, and which scripts make and score the change's tree
items/<id>/change.toml   its parent and merge commits, its tests and how they are run
scripts/code_change.py   what makes a change's tree and scores one a session left
scripts/prepare_change.py, score_change.py   what an item names, each run in its folder
scripts/start            starts a session, by the machine's own `dress`
scripts/dress-plain.sh   a `dress` to begin from: pi alone
lay_code.py              links the machine's material in, and fetches it
import_rig.py            brings in what the lane was first run by made
```

## What a Machine Holds, and Where

Nothing here is private: the changes are this repository's own. What a
machine holds for the lane is large, or its own, and lies in its folder for
the lane ([the lanes' note][lanes] says where):

```text
starts/<id>.git   the repository at the change's parent, thirty commits deep: a session's own
ends/<id>.git     the repository at the merge, read only to lay its tests and its patch
expect/<id>.json  which tests a finished change must make pass, and which it mustn't break
dress             how a session is started on this machine
records/          every session, score and reading made
```

`lay_code.py` links those in and writes each change as it was merged. On a
machine that lacks any, it names each one and how it is made, lays nothing
and ends with 66:

- `lay_code.py --fetch` fetches the two repositories of each change, about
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
  so where there is none. Every arm of a lane is dressed alike, or the lane
  compares the dress.

A session and a scoring build and run tests, so `[heavy]` in `trial.toml`
lets four run at once and starts none while the one-minute load is over 40
or the disk over 70% full; a run that waited half an hour ends with 75 and
is run again. Tests make sockets under `TMPDIR`, whose paths must stay
short, so scoring keeps its temporary files under `$TRIAL_CODE_TMP`, else
`~/.t`.

## What Was Brought In

The lane was first run by a rig of scripts over five arms: Opus, Fable, Astra
and Neon at high effort and Fable at medium. `import_rig.py RIG` lays, for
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
  not by this lane's `prepare`, so `trial` can't score it anew and says so
  if asked.
- **One patch.** On eighteen changes the rig's readers also met Astra's
  patch under a text of standards, which this lane has no arm for. Its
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
to show the lane runs whole: a tree made, a session dressed and capped, its
change scored and read. The rest of that arm is unmade, which `trial status`
counts as missing.

[lanes]: ../README.md
