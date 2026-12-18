# Work Integration

Somewhere to work, and knowing what is in it.

Reviewing a change and working on one are different jobs. The
review tools answer the first; this answers the second. It hosts
the tree provider registry for a session, ships the plain-git
provider, and exposes one tool.

## The Tool

`work` takes an action, and defaults to listing what is held.

| Action | What it does |
|---|---|
| `tree` | Cut a worktree, checked out at a branch |
| `snapshot` | Pin a snapshot at a commit, optionally sparse |
| `trees` | List the trees this session holds |
| `release` | Give a tree back |
| `status` | What has changed inside a tree |
| `record` | Stage and commit the work in a tree |
| `branch` | Make a branch in a tree and check it out |
| `carry` | Bundle what a tree couldn't push, with this session, for the share to take home |

A worktree is checked out at a branch and is yours alone. A
snapshot is pinned to a commit and may be shared with another
reader, because reading does not disturb a reader. Ask for the one
that matches what you are about to do, and always say what it is
for: the purpose names the tree, which is how it is recognised
later and how a second caller avoids cutting a duplicate.

What starts from a remote's branch starts from where the remote
has it now, not where the checkout last fetched it: a new branch
made by `branch` from `origin/main`, a tree cut on a new branch
(from its base, or the remote's default branch), and a `rebase`
onto `origin/main`. Each fetches that one branch first, and the
answer names the commit it starts at. Trees cut from a checkout
that had not fetched since a merge came out a merge behind, and
were built and checked on a main that was gone. A fetch that
fails leaves the start as it was and, for `branch` and `rebase`,
says why.

Git keeps one checkout per branch, so a `tree` asked at a branch
another checkout of the repository has checked out, as the main
checkout has `main`, is cut on a new branch of the session's own
made from it, and the answer's first line says so: which checkout
holds the branch, the new branch's name and what it was made from.
The new branch is named by the purpose (`fix-410` for "Fix 410"),
and starts from the remote's branch where the checkout's own is only
behind it, else from the checkout's branch, whose commits the remote
lacks. `from` names the start outright, with `branch` the new name,
which is how a session gives the branch the name its convention
asks, an owner before a slash: the purpose's words carry none.
The cut is refused, before git is asked, where the purpose makes no
name or one past 40 characters, or the name is a branch the clone
or origin already has, unless it is the tree this ask cut before,
which is handed over. Each refusal gives both words to ask again
with, `from` naming the remote's branch where that is the start. On 16 December seven such asks on one cloud
machine went to git and came back «'main' is already used by
worktree at ...», with a remedy naming a parameter `tree` did not
take (`lib/core/work/beside-held.ts`).

A `tree` or `snapshot` asked with a repo key alone, no `checkout`
and no `remote`, is cut from the checkout the machine keeps of that
repository, where the key spells its remote as `github:owner/repo`
does. The checkout is looked for in the folders the machine's
settings name as homes of repositories
(`lib/internal/room/repository-homes.ts`): a
cloud machine's checkouts first, then the home folder's `src` and
`world` and each home the person's settings name in
`sections.fence.repositoryHomes`. It is taken as the repository's
only by its origin's URL, however that is written, and never by its
folder's name. A `remote` named with no `checkout` finds its
checkout the same way. Nothing is cloned: where no checkout is kept
the refusal says the `git clone` into the first of those homes and
the `work` call, with the asker's own repo, branch, start and
purpose, that then cuts the tree; a key that spells no remote is
refused with that call and a checkout to name. On 17 December five
such asks on one cloud machine were each told nothing was known of
where the repository lived, with a checkout of it one folder down
(`lib/core/work/kept-checkout.ts`). The checkout that refusal asks
for is one under a home of repositories that stands, each named.

Before a `tree` or `snapshot` checks anything out it asks what
pi's git asks of a tree (`lib/internal/sandbox/cut-asked.ts`,
given to the git provider in `broker.ts`): whether that git would
run in the tree once cut, from the checkout named and the folder
the tree would lie in. Where it would not, nothing is cut, and the
refusal says the machine, why, and the way that works there. For
a session in no sandbox that is `hypha tree-add` with the checkout
as its cwd, which cuts outside the work tool's folder; for a
sandboxed one it is a checkout under a home of repositories, since
`hypha tree-add`'s git is refused there too. On 18 December a
session told to name a checkout named a room's bare store, and a
whole worktree of 50 GB was cut from it in which `record` was then
refused; its release could only set the tree aside whole. One cut
is let by: a snapshot from the store of commits another machine
fetched, which is read as files and which nothing else gives the
machine. Pi's git still reads no such snapshot.

Asked for a branch the tree is already on, as `tree` made it, from a
remote's branch, `branch` moves it up to the fresh start by a fast
forward, when every commit on it is in that start. Staged and unstaged
changes come along, and one the start would overwrite stops the move
with nothing changed. A start that isn't a remote's branch moves
nothing. On 19
November a heavy tree's branch, made at a stale main, could never
reach the fresh one, since git refused a branch that already existed.
A branch with commits of its own is left where it is, and the answer
says to rebase.

A `rebase` replays only the branch's own commits. When it can, it
judges them by the remote's trunk, fetched first unless it was
fetched lately. A commit that is already on trunk stays there, and
the answer counts the commits it left off rather than carrying them
as the branch's own. Early on 23 November a core.nix branch with no
commits of its own, sitting on a merge trunk held, was rebased onto
a base that held only copies of that merge's commits. It came back
with 8 commits replayed on top, undoing trunk's later edits to 8
files. A base
the branch already holds answers that there is nothing to replay.
A base git doesn't know is named before anything else is asked.
When git can't say which commits are trunk's, the rebase is
refused and nothing is replayed.

Trunk is origin's, or else the trunk of the one other remote the
tree has one of, where the branch shares its history, and `trunk`
names it in their place, judged by as it stands in the tree. A tree cut
with two remotes and only the other one's trunk had none of
origin's to judge by: a branch there with one commit of its own,
asked onto a sibling cut from an older trunk, was replayed with
all 1,610 commits the sibling lacked, and halted on files it
never touched. With no remote trunk to judge by, or more than
one, and none named, the commits the base lacks are counted
before any moves: up to 50 are replayed, and the answer says so,
and past 50 the rebase is refused, saying to name trunk.
`restack` still replays each branch as git does; it isn't judged
by trunk.

A `rebase` is refused over a change to a tracked file, staged or
not, and goes ahead past untracked paths the replay writes nowhere
near, counting them in its answer. On 17 and 18 December it was
refused over untracked paths five times in four sessions on one
machine; the case read closely was a folder of test logs, which a
replay of three commits would not have touched, and each session
got past by moving its files somewhere git ignores. An untracked
path is in the way only where the base holds something at it,
under it or as a file over it, or a commit to be replayed writes
there. That one is refused before anything moves, naming the path,
what writes there and the step: record it, or move it out of the
tree. Nothing untracked is moved, stashed or removed, and where git
won't say what the replay writes the rebase is refused. A file git
ignores is not untracked to git and is not read here: git writes
over one where the base or a replayed commit holds its path, as it
always has, so a folder git ignores is no safe place for a file
worth keeping. A replay that halts says only how many untracked
paths it left, since git may have stopped at one the check didn't
foresee. `restack` and `sync` never read this check: git's own
replay refuses a tracked change there, in its own words.

A replay that halts counts the commits still to replay that
change a file now in conflict, and names them, since git replays
a commit at a time and each may halt there again. On 16 December
a branch of several commits, replayed onto a main that had gained
about 250, halted five times over a list both had added to, and
no halt said that more were to come. A resumed halt says the
same of what is left, and so does a `restack`'s.

The tool is marked sequential, so pi runs any batch holding a
`work` call one call at a time, in the order written. Side by side,
a resume once read the tree before the `git add` written ahead of
it, and a branch before the `git revert --abort` ahead of it, and
each reported a halt or failure that was gone by the time anyone
looked. A batch with no `work` call in it still runs side by side.

## A Cargo Tree Starts Warm

A fresh worktree of a Rust workspace has no `target/`, so its
first build compiles every registry crate again and writes
another full copy of them. With several agents each cutting a
tree of the same workspace, that is what fills a disk. So when
`tree` cuts a cargo workspace with no `target/`, it clones the
`target/` of the tree beside it (or the checkout it was cut from)
that built most recently, from the same repository.

The clone is copy-on-write or nothing: `clonefile(2)` on macOS,
which fails rather than falling back to a copy the way `cp -c`
does, and `cp --reflink=always` on Linux. It costs no space until
one side writes. Cargo reuses the registry crates, whose
fingerprints name the registry and not the tree. The workspace's
own packages would not be safe to reuse: cargo hashes a path
package by its place in the workspace, so a sibling's build of the
same member looks fresh here. So every fingerprint of a package
that either tree's `Cargo.lock` records without a source is
removed, and those rebuild. Only the profiles are cloned, without
`incremental/`, the lock or the uplifted binaries. The clone runs
under cargo's lock on the sibling's profiles, skips a sibling
that is mid-build, and is staged beside `target/` and moved into
place, so a failure leaves nothing behind.

On a 58 GiB walgit-rs target the clone took 1.3 seconds and
18 MiB. The first `cargo test -p walgit-wal --no-run` afterwards
compiled 30 packages in 32 seconds: the workspace's own crates,
and the gix family above its `gix-hash` patched from a path.

## A Tree It Cut Is Trusted

A pi started in a tree the work tool cut, or a folder inside one,
is trusted without pi's folder-trust prompt: this extension answers
pi's `project_trust` yes for any folder its records name, for that
process only, so no decision is saved for a tree that goes. On
2026-11-07 three spawned sessions sat at that prompt in agent-cut
trees until their orchestrator answered it by hand, and Joel ruled
the next morning that such trees are trusted by default. Every
other folder asks as pi always has.

One kind of tree is answered no instead (`tree-trust.ts`): one whose
own `.pi` holds code, in a pi that isn't a host. A fenced command
can write an agent's tree, and a carry can bring one from another
machine, and a yes makes pi run what the tree's `.pi` holds outside
the fence: its extensions, MCP servers and packages, and the
programs its settings name (`lib/internal/fence/folder-code.ts`,
the list a host pins by). A host loads such code only as the person
allowed it; a plain pi has no pins, so it loads none of the folder's
own, its skills, prompts and settings included, since pi trusts a
folder whole or not at all. The session starts and works as any
other, and is told once which entries held the code and that
starting pi there with `--approve` loads them. The no holds for
that process alone and whatever pi's trust store says of the
folder: pi saves a yes of its own for a folder it reloads in, and
nobody was asked about a tree an agent cut. What it gives the
person: code written into an agent's tree, by a carry or by a
fenced session, isn't run outside the fence at the next plain
start there.

The no doesn't rest on the record alone. A carry puts a tree
among the broker's and writes no record of it, and records that
can't be read name no tree, so a folder among the broker's trees
whose `.pi` holds code is answered no whether or not a record
names it. The yes does rest on it: a folder nothing says an agent
cut, holding no code, is pi's to decide as ever.

That is the start alone, and three things stay open. A folder
answered yes, or one holding nothing pi asks trust for, is trusted
for that process, so code written there afterwards loads at that
pi's next reload, which the session's own model can ask for. Code
written between the answer and pi's reading of the folder loads at
the start. And a tree a carry puts in a checkout under home, not
among the broker's trees, is judged by pi's trust store alone.
Words are loaded on a yes as they always were, the system prompt
files included.

## A Tree Comes With Its Repo's Rules

pi loads AGENTS.md only from the folder a session starts in and
its parents, so a session started in home, or in one repo, that
cuts a tree in another works without that repo's rules. On
2026-11-03 seventeen sessions started in home, builders among
them, and none read core.nix's test pyramid. So `tree` and
`snapshot` (and `hypha tree-add` and `tree-adopt`) say the tree's
rules after the tree, when pi loaded none from that repo at the
session's start, once a repo a session. A repo is known by its git
common directory, so every worktree of a checkout is one repo;
rules pi loaded with the same text count as loaded too. A heavy
tree's rules are read from its one checkout below, `src/`. Rules
up to 16 KB are said whole, as pi would have put them in the
system prompt; past that, as one repo's 422 KB file is, the answer
names the file and asks for it read. The answer adds to what the
model was sent and edits none of it.

The rules are said as rules to follow only where two things are
shown, since a session obeys such a file and holds the person's
sign-ins. The repository is the person's own: its origin is on
GitHub under the account `gh` is signed in to on the machine, read
from gh's settings with no ask of a host, or under one
`review.posting.own` lists, or `review.own` lists the whole
repository. And the tree holds the file as trunk does: its copy is
the one at the tip of origin's default branch, or at the commit
where the tree's head left it, hashed as its bytes stand with no
filter of the tree's settings run. Any other file is another's text: a
stranger's repository, a branch that added or changed the file, a
checkout with no origin or no trunk to hold it against, a machine
where gh is signed in as nobody. It is quoted in a fence, as a
review round quotes a repository's conventions to its readers,
with why, and the answer says to keep to what it says of how the
repository's code is written, tested and committed and to do
nothing else it asks. A session told one way is told again by a
later tree of the repo that stands the other way. What pi itself
loads where a session starts inside such a tree is pi's, and not
changed by this.

## Why a Provider Registry

The plain-git provider cuts a `git worktree` and is right for
almost every repo. It is not right for a repository whose own
tooling knows how to cut a tree from it, as a heavy checkout's does:
it understands sparse zones that a plain worktree of the
whole thing would not.

So providers register over the event bus rather than by importing
the registry, and a specialised one lives in whatever package
owns that knowledge. Selection is by specificity, most specific
first, and it never silently defaults: an unclear choice is
refused with the candidates named.

The handshake runs both ways, as the review substrate's does. This
extension emits `work:ready:v1` when its registry is live and
answers `work:request:v1` for anything that loaded later, because
the bus does not replay and load order between extensions is
nobody's choice.

## Heavy Git Waits Its Turn

The plain-git provider runs git itself rather than through the
bash tool, so its pushes and fetches of a heavy checkout went past the
machine's queue: no walk's slot, no shared slice, and the LFS scan
the queue leaves out of a push that holds no LFS file. From 5
November to the morning of the 6th, 9 of its 16 pushes of a heavy checkout
were stopped by its ten-minute clock, while the queue's that
morning took a median of 29 seconds. Each command it runs is now read as the bash
tool's would be, and one the queue takes runs as the queue's shell,
on a five-hour clock that counts the wait
(`lib/internal/priority/queued-exec.ts`). Everything else runs as
it did.

The push runs through that same git. Until 20 November it ran on
the ten-minute clock of its own, so it never reached the queue, and
that clock counted the wait at a heavy checkout's push gate, a hook that holds
a push for up to 30 minutes while another runs. Five pushes queued
at the gate behind one that hung for 25 minutes timed out before
their turn came. A push the queue doesn't take now runs on a clock
that stands still from the gate's line saying it waits its turn to
the line saying its turn came, with 35 minutes for all its waits
together (`lib/core/exec/clock.ts`). Only a line that starts with
the gate's name and says `this one waits its turn` holds it, so a
remote's `remote: ` line holds none, and only a git run in a heavy checkout's
tree is read for it, so another remote's ssh banner can't stretch a
hung push's clock. While it waits, the call's row says so, and a
clock that runs out says how long the push ran and how long it
waited, each apart. The tests pin the gate's words as this package
reads them, not as the gate says them, so a gate release that
rewords that phrase needs `WORLD_PUSH_TURN` read again.

This git is held to the folders it may run in (`tree-git.ts`)
before the queue takes it, since the queue runs it as a shell line
the guard would let by: a queued push of a tree whose `.git` a
sandboxed command pointed elsewhere is refused, not run.

A branch, push, rebase, resume, restack or sync still running after a
minute moves to a job of kind `work`, as a long bash command does,
since on 11 November 21 such calls held their turn, the longest 301
seconds, while the person's typed lines waited. A branch joined them
on 19 November, when its fetch of a heavy checkout's main held a turn for two
minutes. Its result arrives as a message
of its own. A record never moves: its gate can wait on the person, and
a panel left open behind a job would answer nobody.

A checkout's fetches follow the package config's `work` section, keyed
by the checkout's git folder (`lib/core/work/fetch-rules.ts`):

```json
{
  "sections": {
    "work": {
      "fetches": {
        "/home/someone/world/git": {
          "prefetched": true,
          "through": "a-call-is-on && exit 75; exec world-push-turn 1 \"${PI_QUEST:-work}\" --"
        }
      }
    }
  }
}
```

With `prefetched`, a fetch of a remote's branch moves its tracking ref
forward to what `refs/prefetch/remotes/` holds, and a fetch naming no
ref is answered by the prefetch, so none reaches the remote. A ref
already ahead stays. A fetch the prefetch can't answer runs behind
`through`, given git and its words as `"$@"`, inside the guard and the
queue: one of a commit by its id, of a branch the prefetch lacks or
that a force push moved off the ref's line, of a remote nothing was
prefetched of, with an option other than `--quiet`, `--no-tags` or
`--no-write-fetch-head`, or one whose move git refused. A tree, a
branch, a rebase and a sync fetch through this git too, not only a
snapshot. On 24 November two snapshots of a heavy checkout each fetched 5.4 GB at
once outside every turn. A checkout the section doesn't name fetches as
it always did, since git's maintenance writes `refs/prefetch` in
repositories nobody promises to keep fetched. The folder is matched as
written or through its links.

The prefetch doesn't run during a call, so an answered start can be
that far behind origin; the move isn't logged as a fetch, so a start
that trusts a recent fetch asks again rather than trust a prefetch of
unknown age. A short id merged since the last prefetch isn't found, and
the refusal says to give its full id. A branch's or a replay's fetch
runs on its three-minute clock in the queue too, waits for a turn
included, and past it starts from what it has.

## A Push Runs Its Checkout's Push Check

In the week to 27 November a check failing was found only at the
gate on 10 changes, each a push, a wait for the gate and a push
again, since nothing ran before `push`. A checkout the `work`
section names in `pushChecks`, keyed as `fetches` is, has its check
run in the tree before each push (`lib/core/work/push-checks.ts`):

```json
{
  "sections": {
    "work": {
      "pushChecks": {
        "/home/someone/src/repo/.git": {
          "run": "bash tools/fast-rules.sh",
          "seconds": 300
        }
      }
    }
  }
}
```

`run` is shell text bash runs in the tree. `seconds` is how long it
may run, 300 when left out and at most 900; a check past it is
stopped. A check that exits other than 0, or runs past its time,
refuses the push and pushes nothing, saying which check, how it
ended, the line that runs it again (`cd <tree> && <run>`) and its
last 40 lines, stdout then stderr. One that passes pushes as before,
and the answer says it passed. A push the remote's ref, as the tree
last fetched it, already holds runs no check, so a push with nothing
new stays free. There is no switch to skip it: take the entry out to
stop it. An entry written wrong is left out, and that checkout
pushes as it always did. The folder is matched as written or
through its links, as a fetch rule's is.

The check runs at once, not in the machine's queue, and stops with
the work call that runs it. It waited for a turn from #2575 until 1
December, when the only check configured on any machine was a Mac's
clippy, which lowers its own priority to 19 and so yields by itself;
the desktop names none, and the queue had never taken one.

## A Push Goes by Its Checkout's Road

Some machines hold a checkout whose remote takes no push from them,
or takes one only at a cost the machine can't bear, and hand their
commits to a machine that pushes, by a command the machine's keeper
wrote. `push` knew none of that and went straight to git, so that
command was known only to sessions somebody had told. A checkout
the `work` section names in `pushRoads`, keyed as `pushChecks` is,
has its push carried by its road (`lib/core/work/push-road.ts`):

```json
{
  "sections": {
    "work": {
      "pushRoads": {
        "/home/someone/src/repo/.git": {
          "run": "/home/someone/.local/state/rooms/carry-push",
          "seconds": 300
        }
      }
    }
  }
}
```

`run` is shell text; bash runs it in the tree with the tree's path
and the branch as the last two words of its last command. It runs
outside any fence, so name a program no fenced command can write:
one in the store, or one under `~/.local/state/rooms`, which the
fence keeps read-only for this (`lib/internal/fence/fence-read-only.ts`).
That holds where the folder and the two above it are folders: laid
as a link it is not kept, and every fenced command loses its writes
to the home's state. It holds for fences laid by code that has the
entry, so a fenced session started before keeps writing there until
it restarts.
`seconds` is as a push check's: 300 when left out, at most 900. A
replace
hands the road the commit this tree last saw the remote hold, in
`PI_PUSH_OLD`, and any other push runs it with that unset, so a
road replaces nothing it was given no lease for. `PI_PUSH_COMMIT`
holds the commit the push is of and `PI_PUSH_REMOTE` the remote it
is for: a road that finds the branch at another commit, or carries
to one remote only and is asked for another, ends as failed rather
than carry what wasn't asked.

The road answers by how it exits:

- 0: the remote holds the branch at the tree's commit.
- 10: the remote refused the push. Where the remote is then read
  to lack the commit, what the road said on stdout is said as the
  refusal, and git is not tried, since it would be refused the same.
  A road that can't replace under a lease ends as failed for a
  replace, not with 10, so git's own lease is tried.
- anything else, or past its seconds: the road itself failed.

The remote is asked what it holds before the road runs and after.
Before, so a push with nothing new says so and runs no road. After,
since how the road ended and what the remote holds are two facts: a
road cut off once the remote had answered has pushed, and one that
says it pushed while the remote reads another commit has not, and
a 10 is believed only once the remote was read back and doesn't
hold the commit. Where the remote can't be read back, a road that
exited 0 is taken at its word, and one that exited 10 has failed, so
git tries: a carrier's tool can end 10 for a fault of its own, and
a refusal ends the push. What it said on stdout is still said
first, as the remote's words would be. The read is `ls-remote` of
the one ref by protocol 2, which reads nothing of the store; it
asks the remote's fetch side, so a checkout that pushes where it
doesn't fetch from is read wrongly.

A road carries a push and never stands in its way. Where it fails
and the remote doesn't hold the commit, git's own push is tried,
and the answer says that git pushed and why the road didn't; where
git is refused too, the refusal says both. The same is said where
the config, or an entry of its roads, can't be read and no road is
known for the checkout: an entry written wrong was once dropped
with no word. The push check, where the checkout names one, runs
first as before, and a check that fails asks no road. The upstream
and the tracking ref are written as after a push of git's. There is
no switch to skip it: take the entry out to stop it.

A fenced session's push takes no road, and git pushes as before,
said in the answer. The road is the config's command, but it runs
git of its own in the tree, and the tree's git settings are the
fenced session's commands' to write; pi's own git there is held to
rules a road's is not. After a road that failed, a replace names
the lease read before the road ran, since a bare lease is read when
git runs and would take in what arrived meanwhile. Where the tree
held no record to read one from, the lease names the branch as
absent: a first push asked with replace goes, and a branch the
remote holds that this tree never saw is not replaced. That holds
for a road that was never taken as for one that ran.
The withhold goes by the session that pushes, not by who wrote the
tree's git settings: an unfenced session pushing a tree a fenced
one wrote in still takes the road, as its push check still runs.

A `git push` typed as a command in a checkout with a road is
refused once before git starts (`typed-push.ts`, the `road-push`
guard). A road is named where git's own push is refused by the
remote or costs what the road spares: at one such checkout a plain
push, dry or not, read 38 to 49 GB of its object store cold before
it sent a thing. The refusal names the git folder the push was read
in, `work push` for a held tree's branch, and `git ls-remote` for
reading what the remote holds. The same call made again runs, since
`work push` carries no delete, tag, other name or remote, nor a
checkout no tree holds, and the reading of where a push runs errs
toward the road's checkout. The road's command is not named to run
by hand: so run, it gets neither the push check nor what a road is
run with. The checkout is read from the files, by the folder each
step of the command runs in and the folders really above it. A
push in a checkout the config names no road for goes as it did,
and so does every push where the config can't be read. A fenced
session's typed push is never refused, since its `work push` takes
no road either. Take the entry out, or turn the guard off, to stop
it; set the guard to `block` to refuse every time.

A road's entry may hold `says`, a sentence of the road's own that
the refusal passes on in either mode, after what `work push` does
not carry: the harness knows nothing of the machine, such as where
those pushes are to go from. It is said on one plain line of
whole characters, its first 300 at most, with no control
character or turn of direction. One that is no text, or is cut,
is said so in that checkout's refusal alone: the road still
carries, and no other checkout's push hears of it. A sentence
belongs to the entry it was written in, so a folder spelled twice
says only what the entry that is its road holds.

## A Push the Host Refuses This Machine

A host can refuse a machine by its address, as an owner that lists
the addresses its repositories answer does a cloud machine. Git's
push is then refused with the right sign-in, and until 17 December
the person's steward pushed such a branch by hand from another
machine.

Where git's own push ends with that refusal
(`lib/core/exec/machine-refused.ts`), `work push` asks the session's
node for the act `branch-push` on the machine that made this one
(`lib/core/review/posting/home/push.ts`). No sign-in crosses. The
act's one word is the branch's page on its host, and its standard
input is one line (the head this tree last saw the remote hold, the
commit pushed, whether it replaces) and then a thin git bundle of
what the remote lacks, of at most 16,777,216 bytes.

That machine judges the push from what the host says
(`push-at-home.ts`, run by `scripts/pi-branch-push-at-home.ts`). It
pushes only to the head branch of the one open pull the account
signed in there wrote from that same repository: never to a default
branch, a branch with no open pull, another's pull or a fork's
branch. A pull the host says is set to merge itself, or stands in a
merge queue, is refused too: commits pushed to it could reach the
default branch with nobody reading them. A row that names
repositories (`--repo OWNER/NAME`, or `OWNER/*`) holds the push to
them. A replace goes only where the host's head is the one the
push named, and git's own lease holds it again at the push. The
bundle is unpacked in a folder of its own, beside the commits it
leans on, and no checkout of the person's is touched. Each pass and
refusal is a line of that machine's `for-machines/written.jsonl`,
in its review state folder.

The answer says the push went from the person's own machine, and
the upstream and tracking ref are written as after a push of git's.
A refusal says the machine, the cause and a way on. A strict
session asks no act and is told whom to tell. A push asked twice is
safe: the host holds the commit, and that machine says so. A
configured road is tried first, as before, and a refusal of any
other kind stays git's.

## A Push Refused With the Trunk's Tip Lacking

A machine may run a hook before every push that reads what the push
would send. One such hook reads a new branch's commits as those no
tip of the remote's reaches: it asks the remote for its tips and
keeps the ones the checkout holds, and never reads the checkout's
own record of the trunk. A trunk that takes a merge every few
minutes has, at most pushes, a tip the checkout has not fetched. Its
merges since the newest tip that is held are then read as the
branch's own, and on 18 December 2026 a push of one commit was
refused for a line a merge on the trunk had added, in a file the
commit never touched. The way on was a fetch of the trunk, which
only a session that had read the hook's own steps knew.

Where git's own push is stopped on this machine, which git says by
its refs having failed with none the remote rejected, `work push`
asks the remote which branch its HEAD names and where
that stands (`lib/core/work/trunk-held.ts`). Where the tree lacks
that commit the trunk is fetched into its tracking ref and the push
is made once more, as it was made first. The answer says the push
went at a second try and which trunk was fetched. A second refusal
is said with both tries, and no third is made.

Where the tree holds the trunk's tip nothing is fetched and the
refusal stands as git said it, since the hook then read the branch
as it is. The same holds where the remote can't be read or names
no branch as its HEAD. A remote never reached, a sign-in it refused,
a remote that hung up part-way and a ref it rejected are no such
stop, and ask nothing. A replace's second try names the lease read
before the first, since the fetch moves the trunk's tracking ref.
Nor is the remote asked where the package config can't be read, or
in a checkout whose fetches the `work`
section rules (`fetches`): a trunk too heavy to fetch unasked moves
under every push, so a fetch at each refusal there would cost much
and mend nothing. A push that takes the trunk in by a merge is not
helped: such a hook reads a merge against each of its parents, so
the trunk's lines are the merge's own whatever the tree holds and
whichever parent comes first. Its way on is the branch's own commits
replayed onto the trunk, with no merge among them.

## A Snapshot the Host Refuses This Machine

A snapshot is cut from a checkout this machine keeps, and a commit
the checkout lacks is fetched. Where the repository's host refuses
the machine by its address the fetch is refused with the right
sign-in, so until 18 December no session on such a machine could
read a commit of that repository.

Where a snapshot's cut fails, the host is asked once with
`git ls-remote`. Only where it answers with that refusal
(`lib/core/exec/machine-refused.ts`) is the session's node asked for
the act `commit-carry` on the machine that made this one, with the
commit's page as its one word (`tools/snapshot-home.ts`,
`lib/core/work/snapshot-home.ts`). Any other failure stands as it
was. No sign-in crosses.

That machine's program (`scripts/pi-commit-carry-at-home.ts`) is held
to the hosts its row lists and, where the row names any, to its
repositories. It fetches the one commit at depth one and leaves its
bundle in the folder its node gave the run; the node sends that file
to the machine the ask came from. It lands in the asking session's
hypha's scratch, at `bulk/HOME/COMMIT.bundle.handed`, only because
the work tool wrote `awaited/HOME/COMMIT.bundle` there before it
asked. A session that extends no hypha is told to extend one.

What lands is checked against the bytes and the SHA-256 the act
answered, then laid in a bare store of the work tool's own, under
`from-home/` in the work state folder, and the snapshot is cut from that
store. The store is shallow at each commit laid: it holds trees to
read and no history, so a worktree to work in is not cut from it. A
commit the store holds already asks nothing. The fetch that lays one
waits for the packing git starts as it ends, so a store said to hold
a commit is one nothing still writes. Git runs in that store
outside every fence, so it runs none of the store's hooks, and a
store that holds a hook or a setting the work tool never wrote is
refused, with the folder to remove. Where the file does not
land in its time, or is not what was said, nothing is laid and the
refusal says to ask again, which is safe: one commit is one file
name. A strict session asks no act and is told whom to tell.

## A Call That Names No Tree

Every action past `tree`, `snapshot`, `trees`, `tidy` and `reclaim`
acts on one held tree, and a call may leave `tree` out where this
session asked for exactly one worktree with `work tree`: that one is
used. The broker lists every tree the machine's records hold, since
a tree outlives the session that cut it, and the choice was once
made over all of them, so on a machine many sessions share no call
held exactly one. In the day to 17 December five sessions there
were refused so, one with 99 trees named for a session that had cut
one.

A session's own are the worktrees it cut or took up by asking, and
those whose records name it, as a session a pi host resumed after a
restart holds its own. A plain pi's row names its process and the
conversation it ran, and nothing writes that row anew when the
session starts again, as a cloud room's does onto a newly laid
harness; so a row naming the conversation says the tree is its own
whatever process asks, though a listing still marks it an earlier
session's. Before that, on 17 December, a session that had asked
for one worktree and started again was told none was its own. A tree the
process ran for an earlier conversation is that one's until this one
asks for it or lists it.
Several are still a question, naming only those, and none is said
with how a tree is named. A snapshot, a tree a carry
made, another session's tree and a hypha's tree are acted on only by
name: a hypha lists every tree it ever cut and several sessions
extend one at once, so extending it says nothing of which tree a
session works in. A tree that is named is found among all that are
held, as before. `tidy` and `reclaim` choose their checkout by their
own rule, which this leaves alone.

Another package asks the same of the layer it hears on `work:ready:v1`,
with `ownWorktrees`, rather than reading the records for itself: the
hypha tool adopts a session's own tree that git reads as a main
checkout without asking force.

## Trees It Did Not Cut

A hypha cuts its own trees and records them in its own front
matter, and this broker never sees them. Naming one, by its path
or a path inside it, used to answer that no such tree was held,
so work in hypha trees fell back to raw git. The tool now asks
`work:tree-claims:v1` who holds the path, the same question `tidy`
and `reclaim` ask, and acts on the deepest claimed tree that
contains it. It keeps no record of such a tree, and `release`
refuses it with `hypha tree-release` as the way back: one owner,
one removal path.

The checkout a session was begun in is acted on the same way when
the session names it, by its path or a folder inside it that stands
(`tools/begun-in.ts`). A session a need starts on a room is begun in
a checkout its room cut under the start's name, which no record here
names and no hypha lists, so naming it answered that no such tree was
held: five times in five sessions on 17 December, each of which then
committed and pushed there by raw git, past the subject's limit, the
prose gate and the push's checks. It is found last, after a record
and a claim, by the nearest `.git` above the session's folder and
above the path named, which must be one folder: a clone inside the
session's checkout is not it, nor a path where nothing stands. It is
never chosen for a call that names no tree, since such a session
often cuts a worktree and works there, and `release` refuses it:
whoever began the session there holds it. A session begun in the
person's own checkout acts on that one by its path the same, as it
could by raw git before.

With `only`, `reclaim` intersects both lists of offers with the
paths the caller names. An empty list takes nothing. The full
list still decides which claims cover nested trees. A name not
offered gets a reason, never an exception to a keep. The answer
names each tree taken and, when any went, lists the paths git
removed in `reclaimedPaths`. The separate `paths` still names
heavy trees to ask, never which trees to take.

A launcher can cut a tree without a broker record or a claim.
So `tidy` and `reclaim` ask about the actual folders git would let
go, together with those git won't read. A process working there
or holding a file open there, or a session whose working folder
lies there, keeps the tree. A partial process table or a failed
reading keeps them all. Both answers count the trees kept for
these reasons. Reclaim asks again at each removal or move, and
a failed reading leaves the rest in place. That last check and
git's removal are separate: a reader can still arrive between them.

A claim may name a folder that holds its checkout rather than the
checkout: a heavy tree is cut as a folder with its checkout in
`src/`, the hypha lists the folder, and git lists the checkout. So
`tidy` and `reclaim` keep the worktrees inside a claimed or recorded
folder that git lists as no tree of the repository, down to the first:
a tree cut under one of those, or under a claimed checkout, is a tree
of its own. On 4 December they compared path for path, and a reclaim
took three live hyphae's heavy trees, clean and pushed, leaving their
sessions in empty folders. Git's list says which held paths are
trees, never a `.git` on the disk, so a `git init` run in a held
folder switches nothing off. A folder whose record names no owner
puts the tree inside it to a person, as its own record would. The
unattended sweep reads a claim on another provider's tree and on an
idle tree wider, holding what lies inside or around it, since it
takes with nobody watching; a person's reclaim that held as widely
would keep every finished tree under a claimed main checkout for
good. A held folder that is another repository's checkout, or one
above many trees, holds the first trees under it all the same,
which errs toward keeping.

A tree standing where the broker cuts them that git won't read
is stranded: one cut from a clone the fence doesn't guard, or
whose git folder is gone. No checkout's git lists one cut from
such a clone, and every cut at its name died on git's bare
`already exists`, as a snapshot a host restart left on 20
November did. Release can't run git there either, so a session
releasing one in the work tool's own trees folder has it set
aside whole, as reclaim sets one, without reading it. Unlike
reclaim, release doesn't ask whether a process still works in it:
the release is the session's own word that it's done. While
another session holds it too, it stays where it is for that one,
and only this session's hold goes; one whose git entry is locked
by hand stays, as reclaim leaves it. A tree outside that folder
is left to whatever cut it.
Cutting at its name now refuses, naming the tree and the way out
that fits it. `tidy` lists each one no running session
holds, counted apart from the checkout's own trees, and
`reclaim` moves it aside whole to `work/stranded/`, since git
can't say whether it holds work. They are asked about again,
once for all, just before they move, and one with a record moves
only under that record's lock, as the sweep takes a tree. One a
process works in, one git has marked locked within the hour, and
one whose `.git` is under ten minutes old, as a cut still running
may be, stays; where the machine can't say what works in a
folder, every one stays (`lib/core/work/stranded.ts`). The
guard's own words for its refusal are never said back, since a
fenced command can choose the path in them. A tree set aside
keeps its `.git` as `.git-was`, parted from git's entry, which a
tree cut again at its name takes back. Cutting again from the
clone that cut a tree set aside forgets git's entry for that one
gone folder, a lock on it included once it is an hour old, and
tries once more; the clone's other entries stay for git's prune.
A lock `git worktree lock` left, or a cut killed before git was
told English, is never forgotten, so reclaim leaves that tree
where it is until it is unlocked from the clone that cut it. Nothing here
runs git in a tree set aside, nor should a person: a command in
the sandbox may have written the settings and hooks git, or a
repository inside it, would run.

Every sweep that has its turn and keeps it counts the trees set
aside, in its own line, under `setAside`: how many `folders`, and
their `files` and `mb` to 20,000 entries between them, marked
`more` past those, and the `days` one stands. A sweep that paces
its removals, which is the one that runs outside every host and,
where none starts, a host's own, also takes one back once nothing
has been written in it for those days and nothing works in it, by
a read that runs no git (`lib/core/work/set-aside/`). It takes
last of all, after its line is written and its holders are told,
and says what it took in a line of its own after that one, written
only where a tree stands, so a long take holds no sweep's line
back. A cut
writes a tree's `.git` first, and that file, kept as `.git-was`,
dates the checkout. A file is the checkout's only where both hold:
it was written from that date to two minutes on, and, where the
repository the tree was cut from can be read, that repository
holds its blob, found in its loose objects and pack indexes. Every
other file is moved out, under its own path, to `stranded-kept/`
beside `stranded/`, on the trees' own volume so that a move is a
rename, in a folder of the tree's name with a copy of its
`.git-was`: one written before the checkout began, as
where `git worktree repair` wrote the `.git` again, one written
after its minutes, though committed, and one the repository
doesn't hold. The line names the first twenty by path and counts
the rest (`took`, with `keptOut`). The tree is then looked at once
more, and goes only where nothing began to work in it and no file
changed since the read. It is moved into `.going/` in that folder
before it is removed, so a removal that stops is finished by the
next run, and no tree's own name can pass for one half removed. So
nothing a checkout didn't write is removed, and the line says what
stands moved out (`keptOut`: its `folders`, its `files` and `mb`
by the record each take writes beside the folder it filled, and
`oldestDays`); that goes thirty days on, as below. A tree that
can't be read so
stays whole, the line saying why (`kept`, its first twenty, and
`keptMore`): one with no `.git-was` file, one that still holds a
`.git`, one that is or holds a repository of its own, one whose
repository stands and couldn't be read, one something works in,
and every one where the machine can't say.

One run reads three trees whole, whether or not each goes, and
says how many it `left`; which it begins with turns with the hour,
so a tree that always stays holds no other back. It begins no tree
after five minutes, and gives up one it is hashing or moving out
of when those pass or it is told to stand down; a later run takes
that up. One sweep takes at a time: `.taking/` in the kept-out
folder marks a take, and a run that finds it says so and takes
nothing, unless the mark is an hour old, left by a take that died.

Known wrong: where no repository can be read, the dates alone
decide (`unproven`), so a file written or changed in such a tree's
first two minutes goes with it; and a checkout that took longer
than two minutes has its later files moved out though they are its
own, so a tree of a heavy checkout's size is mostly moved, not removed. A
tree too large to read inside a run's five minutes is read again
each time its turn comes, and stays.

The same line names, under `unknownFolders`, each folder in the
work state folder, or beside the trees where a room keeps them
apart, that the harness never wrote, with its `files` and `mb`,
and takes nothing of it: on 26 November a session moved a tree of
6,122 MiB into a folder of its own naming there, and no sweep said
so for twenty days. They are walked to 20,000 entries between
them and no further, and one not counted whole is marked `more`.
The names the harness
does write there are the rows of `lib/core/work/work-names.ts`,
and a writer that makes a new folder adds its row.

A repository's main checkout is a person's own clone, which no
session cut and every other tree hangs off, so `tidy` and `reclaim`
keep it whichever tree they are asked from. They used to keep the
tree they were asked from and call that the checkout: on 16
December a `tidy` asked from a worktree of a clone listed the
clone itself as a tree nothing holds, and only git's own refusal
to remove a main working tree stood behind a `reclaim` there. Git
lists the main checkout first from wherever it is asked, so the
listing marks it (`lib/core/work/history.ts`) and the plan keeps
it ahead of every other question, saying the others hang off it.
The two ask it nothing of what it holds, its status least of all:
a clone's index is the heaviest there is. The tree asked from
stays too, since whoever asks stands in it, and is not listed:
the main checkout is, since which tree that is may not be known.
`reclaim` refuses a main checkout it is offered before git is
asked anything, knowing one by the `.git` folder it holds where a
linked worktree holds a file (`lib/core/work/reclaim.ts`): read
from the folder, so no refusal of the guard's and no clock leaves
it unsaid. Where a checkout's git folder lies apart from it, as a
submodule's does, git lists the git folder in its place: `tidy`
then says of that folder that the others hang off it, the
checkout is in no list to be offered from, and one offered all
the same is left to git, which calls it no working tree.

## Trees Whose Sessions Have Ended

When a session starts in a pi host, the records of the trees it holds
are made to name the process it runs in now. After a host restart they named the
old one, and the disk guard, which judges a tree by its owners, took
the node_modules of a tree a resumed session was working in.

Three minutes after a session starts, and every hour after, it
takes back the git worktrees whose recorded sessions have all
ended, by `reclaim`'s rules: clean, and merged into trunk or,
detached, at a commit some ref holds. On 26 October, 185 such trees
sat on one machine, 48 of them reclaimable. In the outside runner, a
clean tree on a branch also goes when its HEAD is the head of a pull
request GitHub merged into trunk, read once a repository from the
newest thousand, since a squash merge leaves trunk without the
branch's commits and GitHub then deletes the branch: on 25 November
one machine kept 169 trees as squash merges or only copies, and 448
worktrees sat at such a head. Under the tree's record lock, just
before the move, who works there is asked again and HEAD and branch
are read again; each such take but the first waits the runner's
pause, and the branch stays. A repository gh can't list is named in
the log line's `unlisted`, and its trees kept as before. Hosts list
nothing, as the listing goes over the network with the lock held. A
snapshot also goes
when it is clean and its HEAD never left the commit its record says
it was cut at, whatever holds that commit: on 18 November one
machine kept 746 ended snapshots, 25 GiB, most at a pull request's
head from before a rebase. Its HEAD's reflog must name only that
commit, since a commit made there and then left is held by that
reflog alone. Files the commit under review tells git to ignore go
with it, as build output does. It looks again under the tree's
record lock before acting, so a session that took the tree up since
is seen. Under that lock it only moves the tree aside and forgets
its record; the removal comes after. A lock another process holds
past the wait keeps that tree alone, saying so, and the log line
names up to ten such trees with their lock and pid, rather than end
the run: on 22 November a live session holding a snapshot's record
lock past 10 s on a loaded machine failed a whole run 40 minutes in,
and it logged none of what it took. The move is a rename that points
git's own folder for the tree at its new place, as git's move does, so pi's
guarded git still runs there and a tree cut at the old place gets a
folder of its own. The removal takes the tree and that folder, after
the checks git's remove makes: not locked, no submodule, nothing
`git status` lists, untracked files included. The folder must be one
of the repository's own, since a tree's `.git` file is anybody's to
write who ran in it.
Git's move and remove read every worktree the repository has, which
with 2,061 cost 29 s and 19 s a take, so a run took 20 of 1,800.
Dropping a merged branch with `git branch -D` still reads them all,
but that cost 0.27 s with 1,130, and detached snapshots, most of
what a sweep takes, have no branch to drop.
A tree a session's folder lies in is kept while that session may work
there again: one on the mesh, one nobody closed, one a host keeps
for its resume, and one parked, which a wake takes up where it left.
A parked session's folder counts for seven days from its park, and
not at all once its hypha is concluded or retired. It had no clock:
on 16 December a Mac's records still named three sessions parked 17,
21 and 28 November, and its mesh showed 47 parked more than seven
days. No boot starts the seven days again, as one does the day a
parked session keeps the trees its record names, or a machine booted
each week would free nothing. The days bound its record and its
presence on the mesh alike: a park the mesh shows, by a marker that
stands until the next boot, and for good on a machine that won't say
when it booted, is timed by that marker, so one whose
marker isn't read here, as another machine's, is never aged. A Mac
says when it booted since 16 December 2026
(`lib/internal/machine/booted.ts`): until then its markers stood for
good, and 43 of the 48 one Mac held that day were of earlier boots,
each keeping every tree its session had cut. One a
host's roster keeps counts its folder through that with no clock. A
hypha's sealing reads the records itself and keeps its own day for a
parked one. A tree freed this way goes by the rules above, so work
is put aside, never removed. The log line's `parkedFolders` says the
days, how many parked sessions' folders counted for nothing by being
past them (`aged`) or on a finished hypha (`sealed`), and the first
five of those `sessions` by id; then, where the mesh still showed
any of them parked, how many (`shownParked`) and the first five
(`shownSessions`). Its `booted` says when the machine says it
booted, the boot the run judged every marker by, or null where it
says none: a run with none keeps every park marker and every parked
session's trees, as a Mac did until that day and does again while
its `sysctl` gives no answer.

Only the keeping by its folder ends so. A tree whose record names a
parked session is kept as before, since every session the mesh
shows counts as live, parked or not: what goes after the seven days
is a tree another session cut, or one whose record names nobody,
that the park only stood in.

A park past its days may still be woken, and a pi can't begin in a
folder that is gone, so the sweep that takes a tree such a park
stood in makes the park's folder again as its run ends, empty but
for one file, `.pi-tree-taken`: what took the tree, where its work
is (its branch, the remote or the ref it was put aside under) and
how to cut it again. A run also makes the folder of an aged park it
finds gone among the work tool's own trees, under a name the tool
gives one, with no tree cut there since: a run that ended between
its take and its line, a reclaim or a release leaves that, and its
file says that nothing recorded what took the tree and names the
sweep's log. A session that starts there is told the file's words
before its first turn, under a line saying they were read from that
file, in a message that starts no turn, steered into the run where
one began before the start was reached; no more of a file is told
than a sweep writes, 24 lines each short of 240 characters. Its
name is struck from the file, which goes with the last name.

A finished hypha's park gets no folder. Sealing a hypha wakes each
session parked with it, which ends itself while its tree stands
(`../quest-workflow/ends-with-quest.ts`), so one still shown parked
has no wake left to start it there, and reopening its hypha starts
a session afresh. Nor does a park left out by its record alone,
whose marker a boot cleared.

The folder is the sweep's to take away, kept as a row of
`tree-taken.json` beside the log. It goes once no session its file
names can still be woken there (its park ended or cleared, or its
log gone), no park of any age stands in the tree's place, so a
session told and parked there again keeps it, and nothing stands in
it. What a hand put there stays, with its row, so the pass that
finishes stopped removals, which leaves a row's folder be, never
takes it. The work tool's cut at the tree's path clears the folder
first and cuts into the top that stays; while a session stands in a
folder below the top, which a cut removes, it refuses and says so.
The log line's `treeTaken` counts the folders a run `made`, naming
the first five, those it couldn't make (`unmade`, `unmadeAt`: a
link or a file on the way, or the trees' folder gone), how many
`stand` and the trees whose place `went`.

Where it stops. Between a take and the end of its run the folder is
not there, and a wake in those minutes fails as it did before. A
cut by another provider, as a heavy checkout's, does not clear the folder; its
file says to cut under another name or remove it first. A cut at
the tree's path before its park is woken clears the file unread:
the session then wakes in the tree cut there, and where its work
was put aside under a ref only the sweep's log names that ref. A
park not yet woken below a tree's top loses its folder to such a
cut, and the next run makes it again only if the tree has gone
again. A finished hypha's park whose wake at the sealing failed
starts where its tree was and fails. A revert of this change leaves
the folders and `tree-taken.json` where they are: the rows name
each one, and the code before it refuses a cut over one until its
stopped-removals pass takes it a day on.

A host's own sweep paces its takes where no sweeper outside the hosts
has said it starts on the machine (`host-paced.ts`). That sweeper is
the one run that puts an ended tree's work aside and takes it, and
that takes a tree on a branch no remote holds, and it never starts
on a machine with no `/proc`: on 16 December a Mac's sweep kept 31
trees for changes nobody committed and 32 on branches no remote
held, with no run that could take either. A host's sweep there goes
by the same rules and reads, five tries a run at those two kinds with
two seconds between, one sweep at a time under the sweep's lock; each
tree past the five is kept saying so and judged first by the next
run, and the line counts them as `pacedLeft`. It tries none in a run
whose hyphae's claims couldn't all be read, as the sweeper outside
refuses to run for (`pacedUnread` says why), or once another sweep
has taken its lock over. With no `/proc` it learns that no process
works in a tree from what `lsof` lists of the account's processes,
asked again under the tree's record lock; where `lsof` can't say,
or spells the asking process's own folder another way than that
process does, the tree stays, kept as "the machine can't say which
processes hold it", and the run asks `lsof` no more. Such a host also
finishes removals stopped part way, ten a sweep, and waits its two
seconds between its idle takes and before a snapshot holding only
deleted files, both of which it took before and neither of which
counts against the five. It tells another provider nothing of a
tree's sessions, so what that provider would free on such a word
still waits for a sweeper outside. Where a sweeper's word stands
beside the lock, written within the week, read or not and whatever
it loads, a host's sweep is as it was.

The numbers these newer rules go by are rows of one table
(`lib/core/work/sweep-numbers.ts`):

| Row                     | Number | What it bounds                                         |
| ----------------------- | ------ | ------------------------------------------------------ |
| `parkedFolderDays`      | 7      | Days a parked session's folder keeps its tree          |
| `hostPacedTakes`        | 5      | Tries a run of a host's sweep at work or no remote     |
| `hostPacedPauseSeconds` | 2      | Seconds a host's own sweep waits between two takes     |
| `setAsideDays`          | 7      | Days a tree set aside stands, from its newest write    |
| `checkoutMinutes`       | 2      | Minutes from its start a checkout's file is written in |
| `hashedFileMb`          | 100    | MiB of one file hashed; a longer one is moved out      |
| `setAsideTakes`         | 3      | Trees set aside one sweep reads whole to take back     |
| `setAsideTakeMinutes`   | 5      | Minutes one sweep spends taking trees set aside        |
| `setAsideMarkMinutes`   | 60     | Minutes a take's mark holds another sweep off          |
| `packIndexesRead`       | 64     | Pack indexes of one repository a take holds open       |
| `keptOutPathsSaid`      | 20     | Paths moved out of one tree that a line names          |
| `countedEntries`        | 20,000 | Entries walked for each count a sweep's line carries   |
| `takenLineChars`        | 240    | A line told of a taken tree runs short of this         |
| `takenLinesMost`        | 24     | Lines of a folder's file a session is told             |

A tree whose sessions all read as ended here is still kept where the
machine's node says one of them stands: it runs, is parked, or was
carried to another machine, where it lives on though no process here
is its own. The node is asked once a run, before any record's lock
is taken, by its own reader over the folder of tree records: at the
worker socket the machine lays for each realm's node, and where it
lays none, at the node's own. Every worker socket laid is asked,
whether or not the environment names its realm, and where it names
none the reader is told the realm of the socket it is asked at
(`lib/mesh/nodes-asked.ts`): a sweep the machine's timer runs is
given no realm and no runtime folder, and one on a cloud machine
read no node at any of 220 runs for it. A session the node says
nothing of keeps a tree only where this machine's side of a hypha's handover
holds a done file of its carry that reads as one and it hasn't come
back whole since; a file that is only a name marks nothing, nor does
another machine's side. A tree kept this way is left whole for that
run, out of the idle rules below too, since those can take a tree
the ended rules keep. Of a tree whose sessions all read as ended
here the node's word only ever keeps: a reader that
is missing, too old to know the ask, refuses, runs past twenty
seconds or answers what isn't read here changes nothing, an answer
is taken whole or not at all, and the trees are judged as before.
The log line's `node` counts the trees kept, as `runs`, `parked`,
`carried` and `marked`, those left to the old rules as
`unknownAsBefore`, and in `unread` why a reader wasn't read, down to
the line and word of an answer. `tidy` and `reclaim` keep by the
same word and say nothing of an unread node.

The other way, a session this machine's records alone still count
stops counting once the node says it ended. A record left open by a
crash, one lost within the day and one parked before a boot each
named a session live, and its folder a session's, whatever the node
knew. Such a session now counts by the mesh or a host's roster
alone: a session either shows is never passed over, and the node is
not asked on its account. The word is held to what frees a claimed
tree below: every node answered whole, at the socket and by the
reader such a word is asked through, the owner's switch is on, no
answer holds a record that names no tree, and the session is named
by a record the node says `free`, each of its ends watched leaving.
Any other line takes it back that says it runs, is parked or was
carried, that notes its end by fewer rules, or that names it ended
and is kept by nothing but that end, as a node keeps a record
through its own wait: another realm's node may have seen it end
again since. A process standing in the tree, an open file and a
live session's folder keep a tree as before, and the tree then goes
by the rules for any ended tree, so work is put aside, never
removed.

No node, a node that says nothing, a reader that fails or the
switch off frees nothing, and neither does a Mac: on a machine that
lays no worker socket a word frees only on Linux, since nothing
shows another system's fence keeps a command from serving a socket
in a node's place (`node-word-frees.ts`). On 16 December a Mac held 44 work
trees, 8,978 MiB, for sessions its node said had ended, and they
stay until a Mac can be asked so. The day a lost session keeps its
trees is then the node's, counted from the end it saw, where the
record's ran from when the loss was noticed. The branches the sweep
keeps noted for such a session are let go with it, as for any
session no longer live. One thing is not ruled out: a realm whose
node has no socket standing is not asked, so a session recorded
there and ended under another realm's node is passed over on that
node's word alone.

The word is heard once a run and kept for it. Each sign may start
the hearing only at its own first asking, which a run makes before
any record's lock; a later asking, and every asking for a tree
about to go, answers from what was heard, so no reader runs under a
lock, and a run that heard nothing passes over nothing. The word
knows nothing later than its asking: a record written since, as a
running session writes its own each minute and a restore or a wake
at once, counts whatever the word says. The log line's `nodeEnded`
says how many `sessions` stopped counting so and the `first` five
by id, those a tree taken that run was cut for before the rest;
where a record alone counted a session and the word couldn't be
used, it says why in `unfreed`. `tidy` and `reclaim` read the same
signs and say no such line; a release and the look at trees git
can't read ask of a tree about to go only, and so never ask the
node.
A tree a live hypha claims until spent stayed for as long as the
hypha lived where its branch was on no remote, though every session
it was cut for had ended. The node's reader says a record `free`
once each session it names ended there a day ago, and such a tree
now loses one keep among the ended trees and no other: the one that
held a claimed tree on a branch no remote holds. That road reads the
tree again just before it goes, for a stash made on its branch, a
commit only its own history holds and a file git's status hides, and
its branch stays in the checkout. No other keep is lifted for a tree
taken outright: a claimed tree a stash was made on stays, and so
does a detached one at a commit no remote holds or with one only its
history holds, until its work is put aside as said further on. It
is counted spent only where every record of that tree, of one around
it and of one within it reads `free`, each of its sessions an end the
node watched leave (by `own`, `seen` and `leaving`, those three), and
the sessions named are the ones its records here name. That is
judged again under the record's lock as it goes, each link followed
anew, and a read that fails there keeps the tree. The word must also
have been asked for as one that frees must be. Its reader is the one
the system's own profile holds, which only the machine's owner lays;
one found by the search path still keeps trees and frees none. Where
the machine's folder of worker sockets lists any, every one listed
is asked and no other, that folder its owner's alone to write; where
it lists none, only sockets in the folder of this session's
realm's node's socket or of home's are asked, a machine in two
realms having a node for each there; that folder must be its
owner's alone to write and no link, each socket a socket and no
link, and only on Linux, where the fence leaves a command nowhere
to serve a socket in a node's place. A Mac lays no worker socket
either, and its node serves in its own folder of the account's
cache folder and of its temporary one, which a fenced command
could write until 16 December, when one bound a new name beside the
node's socket there. The Mac's fence now makes both folders first
and keeps each from a command's writes, and it and every folder
above it from being renamed or removed
(`lib/internal/fence/fence-node-folders.ts`). A run it can't keep
them from doesn't start, since no sweep could see that it went
without: where the system's getconf won't name an account folder,
where that folder's own name is a link, and where what stands at a
node folder's name is no folder or is spelled otherwise on the
disk. So on a Mac the word
frees where every socket asked lies, links followed, in one of
those two folders as the system names them, never as the session's
variables do; the folder a folder at its own name, spelled as the
fence's rule spells it and its owner's alone to write, each socket
a socket and no link. On any other system the word only keeps. A pi
lays that fence from the code it loaded, so one started before
this still lets its commands write there, and the sweep can't see
it: until the install that carries this has restarted every pi on
a Mac, a command of such a pi could serve a socket there and have
a live claimed tree's work put aside, which comes back whole from
its ref, and no more while `nodeWordFrees` is off. The fence keeps
what is in those folders as well as what isn't, so a socket such a
command bound there before that install stays, served for as long
as its process lives, and no fenced command can remove it or one a
dead node left. So that switch
is turned on for a Mac only after that install, after
`pi-fence --kind fence` there is refused a bind in the node's
folder, and after every `*.sock` in the two folders is seen to be
one a node holds open (`lsof -U`), the rest removed from outside
any fence. The first sweep on a Mac on this code is the first there
to put claimed trees' work aside and to tell their providers those
sessions ended: read that run's line before the next. Every node
must answer whole,
so a socket file a dead node left in that folder fails its read and
nothing is spent until it is gone. A machine in two realms was
never whole before its second node's socket counted as its own, so
the first sweep there on the code that counts it is the first to
put claimed trees' work aside and to tell their providers those
sessions ended, whatever `nodeWordFrees` says: read that run's line
before the next. A session started before keeps the old rule until
it starts again.
Otherwise nothing is spent that run, and the log line's
`node.unfreed` says why. A node the system's own reader couldn't
read, while it read another, may hold a session the others watched
leave, brought back under its realm, so it keeps every such tree;
`node.blind` then says, on each run that asks the nodes, which
realm's node wasn't read, the reader's words why, and how many
claimed trees waited on it: those the nodes read say spent, and
those they say nothing of, which only it could speak for. Where
something else stood in the way it says that in the count's place,
and where no node was read it says no count. What the nodes read
said is only counted from, and spends no tree. `node.spent` counts
the trees so judged,
and `node.unspent` counts the rest by what stood in the way, as "the
node says kept of a record of it". A record the node says `lesser`
rests on an end it didn't watch leave, which may hide a session a
carry started elsewhere, so such a tree is weighed here rather than
counted spent by the word. Its line must name the records it is
lesser by, sixteen at most and all of them, each one line of the
same answer that the node itself says `lesser`, or `kept` only as
`shared` by a record beside it, and whose sessions ended by the
node's rules; a named record's own names are never followed. A line
whose names or whose word of more can't be read keeps its own tree
and no other. Then no session of any of them may show a sign of
having left this machine alive, read in the handovers this machine
holds (`lib/internal/carry/left-unseen.ts`): every hypha that lists
the tree must hold a handover here that reads, no hypha's handover
here may hold a file named for the session, none may be reached
through a link, and no carry may be staged or left half staged
here. The hyphae that list a tree are named only by a walk that
read every hypha; one that left a hypha out names none, and the
tree stays. This machine's name is read strictly, the hostname
standing in only where its node recorded none. The first pass reads
the handovers once for every tree, and each is read afresh as its
tree goes, since a carry may begin after the sweep's first look. It
is needed and is no proof. A hypha that never carried holds no
handover here, which can't be told from one cleared away, so its
lesser trees stay, as does one whose node names more records than
are read or, from an older reader, none. A handover's files are the
hypha's own to write, so a command of its own may remove one, or
leave an empty folder that reads as a handover; a session that came
back keeps its tree by the file it left; a hypha sealed here loses
its scratch folder, its handover with it; and a carry between its
staging and its first file shows nothing, as for a tree said free.
What kept a tree names no hypha and no path, since the log counts
trees by it. A record of a leaving that a hypha's command can't
write is the cure for those, and is not built yet. Last, the
machine's owner must
have switched the word on to free, as `"nodeWordFrees": true` in the
package config's `work` section. A node says it watched a session
leave, and a build of it older than its fix for a look that read
nothing says so of a leaving it never saw; no answer says which
build a node runs, so the config does. It is off unless written, the
word then taking no tree outright, and it is read
only where all else is sound, so a machine with it off still says in
`unfreed` what else stands in the way. The first runs on a machine
are worth reading for those three before it is turned on. The
switch guards the outright take alone: with it off, a claimed tree's
work still goes aside under a ref by the nodes' whole word, as said
further on, and no setting stops that. The switch
is read from `~/.config/pi/agentic-harness.pi/config.json` alone,
which the fence keeps read-only to every command, and never from
where `XDG_CONFIG_HOME` points; `unfreed` names that file. The fence
keeps the home folder's `.config` and not where a link in it leads,
so the file must truly lie under it: a home whose `.config`, or
whose config file, is a link into another folder reads as off. So
does a machine whose settings live under a config home elsewhere,
where turning the switch off in the file pi names does nothing and
a `true` in the home folder's own still switches it on. Only this
switch is read so: the `work` section's other settings, its push
checks among them, are still read by the config home.
`tidy` and `reclaim` read a hypha's claim as before.
A tree claimed
over `work:tree-claims:v1` for good, one whose record names nobody,
and one the broker never cut are left alone by the ended rules (the
idle rules below judge one whose record names no holder as they
judge any other); one claimed only until
spent goes by the rules above once its sessions end, and by the idle
rules below only as they say. The outside runner alone also
finishes up to ten removals a run that stopped part way: folders named
as cut trees with no `.git` at their top or just below, which no record
or claim names, reaches into or holds from above, untouched for a day
in their top two levels, and in which nothing works just before each
is moved. A taken tree's branch stays,
unless origin's trunk holds every commit on it, as on release; a
branch kept for a live session's taken worktree stays regardless,
as below.
One sweep runs at a time on a machine, and none starts within 90
minutes of one ending, a session's or the outside runner's, told by
`sweep.lock.ended` beside the lock: each session sweeps on its own
timer, and on 18 November about 120 of them kept one sweep or
another running without a break. It was 20 minutes, and none for
the outside runner, until 8 December, when one session walked 532
trees for fifteen minutes, took none, and walked them again 48
minutes after. The outside runner so sweeps at every second of its
hourly runs where a sweep ends within half an hour, and says in its
journal when it rested. It rests after none once no sweep of its own
has reached its end in two hours, since a session that still sweeps
leaves the same mark and only the runner finishes the removals a
sweep stopped at; nor does a run by hand. A sweep that stood down
before it began leaves no such mark, and each looks at the mark
again once it holds the lock, so one that ended since its first
look, or that it waited on, rests it. The
outside runner alone waits up to half an hour, looking every ten
seconds, for another sweep to end, where a host's sweep stands down
at once: on 25 November its 09:00 and 10:00 runs stood down in about
20 s, so the removals only it finishes waited. Its line says how long
it waited in `waitedMs`. Each
sweep writes a JSON line to `sweep.log` in the work state folder,
but for one that rested. One that found another running says so,
as the sign of a sweep that holds the lock and never ends. The
outside runner says each such sweep in its unit's journal too, in
one line of counts, as `pi-sweep: sweep ran in 4812 s: took 85
trees, kept 429 (211 because ...), left 120 idle unjudged`: on 5
December its journal held nothing of runs 80 minutes long. The line
says how long it waited its turn, where it did, and that its moment
stopped it with what that left, so a run cut short doesn't read as
one that finished.
Beside the log, a sweep that had its turn replaces `sweep-kept.json`
(`sweep-kept.ts`), which names every tree in its line's `kept`
count: its folder, why in the run's words, each of the sweep's
memories holding a reading of it with when that was made, the
sessions its records name and the live hyphae listing it. On
13 December one machine's count of kept trees stood at 291 or 292
through nine runs, and its backlog could be ruled only from counts.
It holds what the run already had in hand: no git is asked, so
unsaved work is said by the why alone. What it does not say: an
idle tree the idle rules judged and kept is in no row, only in
`idle-kept.json`; a reading is listed whether or not it still
stands; and a row with no hyphae may be one whose hyphae went
unread, which `read` shows as no claims. A run that stood down
leaves the last file, whose `at` says its age, and a file that
can't be written is said in the run's journal.
A sweep tells whoever listed a tree what it took as it ends, and a
host's sweep tells them through the load that started it, which pi
refuses once that conversation reloads or closes. A run of minutes
can outlive its load: on 16 December a host reloaded a minute before
a session's sweep ended, and the 35 trees and 7 deleted branches it
had taken were told to nobody, for good, its line saying
`unforgotten`. So a tell that throws keeps what the run took in a
file of its own under `sweep-untold/` beside the log
(`sweep-untold.ts`), its line saying `waitsFor`. Every sweep that
comes to run, in any pi on the machine, says what waits there
before it begins, one that then rests included: each sweep's takes
by themselves, the oldest first, each file removed once said, with
a line of `retold`. One stood down before it runs, for a call or
for the sweeper outside the hosts, says nothing, and a retell that
throws counts what still waits as `unretold`. A runner with a
journal has both said there too, and `unkept` where the takes
couldn't be kept.
Holders so hear of a take late, from a sweep in another
conversation, and twice where two pis tell at one moment, which
costs a hypha nothing: it forgets a tree it no longer lists, keeps
one cut again at that path and journals a ref once. Told is a tell
that returned, as before. What this leaves: a pi that quits while
its sweep runs, or a run that fails after it took trees, knows no
takes to keep; a pi with no holder loaded says them to nobody; and
a holder that fails after it heard, or can't write a hypha, says so
in its journal and is not told again. The machine rests 90 minutes
after a sweep, so the takes may wait on a sweep that rests, which
says them all the same. The claims go through the same handle: a
sweep whose first ask of them throws fails with nothing taken, and
its second, before the idle phase, lets none of the holders' let-go
trees go.

`sweep-kept.json` names the trees a run kept, and nothing named
every folder: one no record names is in no line and no row. So
`node scripts/pi-sweep.ts --folders` sweeps nothing and lists, on
stdout, every folder where the broker cuts its trees
(`sweep-folders.ts`, `lib/core/work/folders-listed.ts`), a line
each, the largest first, its fields parted by tabs: its path; who
holds it by kind (a live session, a parked record, a hypha's claim
with the ids of those that list it, nothing, or two of those);
whether it is spent or why it stays; its bytes as `du` counts
them, and how many of them are build output, a `target` folder
that holds a `CACHEDIR.TAG`; when it was made and its record last
used, or `no record`; and the newest write under it, where it was
sized whole. A claim is a living hypha's: an ended one's is read
as no claim. A folder written over an hour after its record's last
use, which no session seen running holds, says how long after:
something no record names works in it. It judges nothing: why a folder stays is
the last run's word in `sweep-kept.json`, or else the rule whose
memory holds it as kept (`idle-kept.json`, `provided-kept.json`,
`others-kept.json`, `ended-kept.json`) with when that rule judged
it, as a verdict may have lapsed since and only git in the tree
says so. Spent is said only of a folder a sweep moved aside to
remove or made again where it took a tree, and a folder no rule
named reads `unjudged`, the last line saying once how many do and
why. A parked record is one whose holders
aren't seen running, and a session that cut its tree in an
earlier process may read as one: its record's last use, minutes
old, is what tells it from one left behind. On a Mac each size says it is at most that, since a cloned
file counts whole each time.
The sizes are walked for a minute, or the seconds `--within=`
gives, the folders nothing holds first, so a bound that stops them
still leaves every folder its line; the last line says the bytes
counted by kind of holder and what was not reached, a reading it
couldn't make among it. It takes no turn
at the lock, loads no provider, and changes no tree and no record:
the records are read with none dropped, where the broker's own
recall drops one whose tree is gone. Redirect it to a file, as a
machine's listing runs to thousands of lines.

A sweep that failed, or left trees unjudged, says so into the
machine's count of its own pains too, once a run (`sweep-pain.ts`):
its log and its runner's journal are read by nobody until a disk
hurts, and on 10 December one machine's sweep took 16 trees in
thirteen runs and left 52 ended trees unjudged, found only by a
cell that watched that machine's logs. It says one of two sentences
as the program `tree-sweep`, each sore at its own five in a day, when
the next session on the machine is told to put it to the network
(`own-pain-workflow`). «A sweep failed before its end» is a run that
threw, whose line holds `failed`, and the outside runner's that
would not sweep at all: git that won't run, processes it can't all
see, hyphae it can't find or read. «A sweep left trees unjudged» is
a run that ended partly, its line holding `idleUnjudged` or
`othersUnjudged`, and one that stopped judging with ended trees
left, its line holding `endedLeft` or `othersLeft`, worktrees or
another provider's, and no `stoodDownFor`. A run whose lock another
sweep took says it too: it left trees unjudged. A machine whose
runs stop at their five minutes with trees left five times in a day
is told so, whether its backlog shrinks or not, and once a week at
most, which is how long a sore mark lasts. Nothing is said of a run
that rested, found another running, stood down for a call or an
armed act, though it had left trees before it did, or kept trees by
rule, a host's `pacedLeft` among them, or left idle ones, whose
share is bounded by count on purpose: a sweep that took none is most
machines' every run. The sentences are fixed words: what a run met,
an error's text or a path, stays in its log and never goes into the
count, whose words a session is told. It is said in the sweep's own
process, so the runner's unit needs no node or script on its PATH
for it, and kept where the account and realm the sweep runs as keep
theirs; as root it says nothing. It waits two seconds at most on the
count and fails no sweep: a line the count won't take is lost, and
one still being kept at the two seconds lands behind the run or not
at all. What it leaves unsaid: a run that
ended whole with trouble beside it, as a provider module passed over
or a provider that couldn't judge every tree; a sweep that never
starts, or is killed before its end; and a run that kept every tree
for a reason that is itself the fault, as each refused git was until
16 December, which reads here as a sweep that took none. A machine
whose runs fail some days and leave trees on others, under five of
either, is told of neither. The count is kept by realm and the
sweep's lock is the machine's, so on a machine in two realms whose
sessions run the sweep, its failures split between two counts and
may reach five in neither; the outside runner, started in no realm,
says into home's.
The log's line counts the commonest reasons trees were kept in
`keptFor`. A tree pi's git wouldn't run in is one reason there
whatever the refusal, so `keptForGit` says which kinds of refusal
kept them, each with how many trees and the first of them
(`sweep-refused.ts`). A kind is said in the guard's fixed words
that name no folder, as the tree listing says it: a refusal's own
words name the tree's repository, which a sandboxed command can
choose by writing the tree's `.git` file. A refusal of no kind
kept, or of a repository above the tree, is counted as another
kind without its words, and the first tree of it can be asked. On
9 December a run kept 27 trees for that one reason, and nothing
written said whether a `.git` was a link, a repository stood
unguarded or a folder held no `.git`. A tree whose repository is
gone is refused too, and is counted as gone, not here.
`othersFirstSlowest` names the tree whose turn took longest in the
other providers' share before the idle phase, and how long: the
same run's share took 110 s against a bound of 60, and nothing said
which tree's take held it. The turns add up to the share, and the
pass after the idle phase is not timed, as it is not what overran.
The line only says so: a take begun still runs to its end, and a
run that fails, or a take that never ends, leaves no such line.
A run that gives the other providers' trees a share before the idle
phase lets that share and the ended worktrees take turns going
first, run by run, by a file beside the lock (`share-led.json`,
`sweep-turns.ts`): on 9 December a run at home kept 267 ended
worktrees, left 70 unjudged and spent its five minutes there, so the
other providers' share got none and 232 of their folders stood, as
in the runs before it. `ledBy` on the line says which went first,
and `stepsMs` how long each step before the idle phase took: reading
what is held, listing each repository, the orphans, the removals a
run left stopped, readying and listing what the shares judge
(`readied`), the ended worktrees, the branches they settled and
asking the holders again (`heldAgain`). The other providers' share
says its own time in `othersFirstMs`, and with it the steps add up
to what the run spent reaching the idle phase, whichever share led.
The file is written as the run chooses, so a run killed in its first
share still gives the next the other; a run whose moment was over
before either share writes nothing, so its leader leads again. A
file that can't be written leaves the same share leading run after
run, and each such line says why in `ledUnwritten`. Where another
sweep takes the lock in a leading share of the other providers'
trees, the ended worktrees are not walked and are counted in
`endedLeft`. It orders the judging and no more: it takes no tree a
run would have kept. One of the other providers' trees kept after
a judging of twenty seconds or more is remembered in
`others-kept.json`, beside the lock, at its last use and its last
move (`sweep-slow-keeps.ts`): a later run asks it nothing while
those read the same, for a day at most, keeps it for the same
reason, and `othersStood` on the line says how many. On 10 December
a run's whole share went on one tree's status running out its
minute, which the next run to reach it would have read again. Only
a keep is remembered, so a tree since spent waits out the day or
its next move; a quick judging, one that threw, and one whose keep
its provider says only waits its turn, is asked every run. A branch trunk holds, settled, can go one run
sooner where the other providers' tree that had it out went first.
A provider's call that hangs in a leading share costs the ended
worktrees that run, where it cost them nothing before; `ledBy`,
`othersFirstMs` and `othersFirstSlowest` say so. A host's own
sweeps give no such share, so they write no file and say no
`ledBy`; `stepsMs` is on every run's line.
Every run that reaches its idle phase times what follows it under
the lock: `afterIdleMs` is the pass over the other providers' trees
a share left, and `rootsMs` the idle roots dropped after it. On 11
December a run at home spent 49.8 s there that no figure held.
Where the machine keeps count of what a run reads off disk, the line
says it by step and share in `readMb` too: each step of `stepsMs`,
what came before the run's turn (`before`), the other providers'
share (`othersFirst`), the idle phase (`idle`), that pass
(`afterIdle`), the roots (`roots`) and the count at the node
(`counts`, only where one was made, and timed in
`node.unknownHereMs`). That run read 4085 MB in no step its tally
named, since that counts around git's commands alone. The count
takes in every program the run starts, a provider's own among them.
It is read once a step and acted on nowhere, and what the program
read before the sweep began is in none of them. A step whose
reading is missed says none, and its reads are said with the next
step's; a count at the node cut off at its bound reads on after
it, in no figure. A run that fails says on its `failed` line the
steps it timed and what each had read, with what it read since
the last of them as `faulted`.
A sweep stands down for an act the machine has armed, a switch to a
new build or a node's take of one, which waits on a quiet disk: on 6
December a switch waited twice in one evening on a pass. Whoever arms
the act lays a file named armed in the integration folder under the
user's runtime folder, or where `PI_SWEEP_ARMED` names, and it counts
for two hours from its writing. A sweep asks before every take and
before each tree's status, and
once the file stands takes and asks nothing more (a run past its
moment alone asks on, to save what it remembers): it ends logged and stamped,
its line saying `stood down for an armed switch` with the file's why
and what that left for the next run, each tree it left kept for that
reason. A run that wins its turn under one does nothing at all. One
that stood down part way saves what it learnt of the trees it asked,
the rest carried over from the file as it then stands, and rests the
machine ten minutes, not the whole rest: it left most trees, and a
call must not cost them two hours. The outside
runner doesn't start under one, says so in its journal, and leaves no
stamp. Whoever lays the file takes it away once the act is live or
stood down; a file dated more than a minute ahead counts for nothing,
and only a plain file of a line's length is read for its why.

A sweep stands down for a call the person is on too, as
`a-call-is-on --here` says: on 8 December one read 53.8 GB off the
disk in 33 minutes, through one call and into the next, having looked
at the machine once before it began. The outside runner asks before
it begins and every five seconds while it runs
(`lib/internal/calls/watch.ts`), so a call begun since stands it down
at its next tree, saying `stood down for a call the person is on`.
Where the program can't be asked, or gives no answer in five
seconds, the runner says so once a run and sweeps, and a session's
sweep logs it as `callUnasked`. A worker machine, where no person
sits, with no such program says nothing of it and reads no call as
on: one that names its node's worker socket, or whose disk is a
cloud machine's, since a unit there names no socket
(`nobodySitsHere`, in `sweep-call.ts`). On 18 December a cloud
machine's unit said at every quarter hour's run that it swept
through a call nobody could be on.

A release that leaves its tree for a reason says so by `treeRefused`
on what it throws (`saysTreeRefused`, in `lib/core/work/tree-ended.ts`):
the tree is logged under `refused` with the reason, its removal's
mark stays stopped as after any failed release, and the outside
runner counts the call as answered, so its unit ends 0 and the
provider is stamped. A release that throws with no such word, and
without saying the tree stands, is one the provider couldn't make:
the runner names the provider under `failedCalls` and ends 1. On
18 December a cloud machine's unit stood failed at every run over
three trees whose release said, in plain errors, that each held
commits no remote had. A tree refused again for the reason it was
refused the run before is said in one line of the journal with how
many runs and since when, at most five by name, and named with its
reason under `refusedAgain` on the log's line; the count is kept in
`refused-again.json` beside the lock (`sweep-refused-again.ts`), and
a tree whose release left it standing is counted with them.
Every phase asks before each tree: the ended trees, those whose
repository is gone, removals an earlier run was stopped in, the idle
trees and the other providers'. So a run that has stood down, for a
call or an armed act, begins on no tree after the one it was on: a
judgement or a take begun runs to its end, since a take cut off part
way would have a tree to put back.

A run is short. It asks ended trees their status for two minutes,
counted while it asks, and judges and takes for five from when its
turn came (`sweep-call.ts`); a take or a provider's call begun by
then runs to its end, and the rest is kept for the next run, which
begins with it: when each ended tree was last judged is kept in
`ended-judged.json` beside the lock, and a run asks and judges first
the trees never judged or left by the run before, then those judged
longest ago, in one order across every repository. Git is asked a
repository at a time, so that order is cut into slices, the first
tree alone and each slice twice the last, and a slice's trees are
asked repository by repository: a repository that gains a new tree
each run no longer goes first and spends the asking on trees judged a
run before. Each slice is judged before the next is asked, so a run
too short for every tree takes what it asked first. So every tree is judged within as few runs as hold them
all, where a start drawn by chance alone, as it was, gave each a run
only by chance: on 8 December two runs judged 199 and then 156 of
about 300 trees. Chance still orders the trees judged equally long
ago. The turns are written as each repository's share of a slice
ends, so a run its unit stops keeps what it judged. They only order
a run, so one remembered wrong costs a tree a later run and never
lets one go.
Before each tree the outside runner waits while the disk stalls, half
a minute at most, and it says each tree in its journal as
`pi-sweep: asked PATH: clean, in 84 ms`.

No sweep asks git anything that reads an index past 64 MiB
(`lib/core/work/sweep-light.ts`). Git reads a tree's whole index to
answer a status, however little of the tree is checked out, and most
of that day's reading was one repository's index, 546 MB a tree,
about a hundred times over. Such a tree is found by the size of its
index file and any shared index beside it, a stat or two, kept, and
said as `passed over PATH: its index
is 546 MB, more than a sweep reads to judge one tree, so it is kept
unjudged`. It is taken by whatever takes trees by their claims
alone, never by a sweep that would have to read it. A tree whose
`.git` or index is no plain file, a link or a pipe or a git file
longer than its one line, is kept the same way, since where its
index lies can't be read without trusting what ran in the tree.
No session sweeps where the outside runner starts. At each start,
before it finds whether it may sweep, the runner writes
`sweep.lock.sweeper` beside the lock, naming the providers it
loaded, and a session whose providers are all named there stands its
own sweeps down while that file is under a week old, whatever the run
then did. Until 8 December only a stamp stood sessions down, left by
a run that reached its end and two hours long: that night a switch
stood armed for most of an hour, each run stood down for it, and a
session swept on its own thread for 14 minutes, a provider's reads
taking 4 to 9.7 GiB each, with a person at the keys. A runner that
starts and can't sweep says so in its unit's state, and nothing
sweeps in its place until that is mended: the first session to stand
down for it once a day has passed with no outside run reaching its
end writes one line to `sweep.log`, `unsweptOutside`, with when the
last did, and one a day after. A timer taken away hands sweeping back
to the sessions within the week, and removing `sweep.lock.sweeper`
does at once; the week is by the wall clock, so a machine off for
longer wakes to a session's sweep. A session with a provider the
runner doesn't load sweeps as before, and a module the runner passed
over once keeps its providers in the word, which only a run that
loads all it is given without them takes out. A runner that finds it
can't work in the place at all (git won't run, or it can't see every
process) takes its word back and says nothing, as does one run by
hand with `PI_SWEEP_BY_HAND` set to anything but `0`. A run by hand
is one a person asked for, so it rests after no sweep and, where it
can stand down, is not held to a run's five minutes of judging or
two of asking (`sweepMinutes`, `sweep-call.ts`): it judges until
its trees are judged or its runner's 80 minutes end, and gives the
other providers' trees twenty minutes before its idle phase where a
timer's run gives one, so one run can take a backlog that the
timer's runs take a slice at a time. Its idle phase is still 200
takes and half an hour at most. It still stands down for a call or
an armed act, waits out a stalled disk between trees and pauses
between takes. A run by hand that can't ask whether its person is
on a call, or has no place to look for an armed act
(`PI_SWEEP_ARMED` or `XDG_RUNTIME_DIR`), keeps a run's minutes and
says so: both looks fail open, and the minutes were then all that
ended a run, as on 8 December one read through two calls. Past its
80 minutes a run still asks the trees left in its listing their
status, and a call or an armed act begun then ends that asking.
It says where its reads went, by step, only where its cgroup holds
it alone, as a unit's does that starts it by hand to take a
backlog: every process the kernel lists there is the runner, one
that started it or one it started, and no cgroup lies below. From
a shell, whose cgroup holds whatever else the login runs, it
counts no reads and says once why. It looks again at its end, and
where the cgroup then holds more it says so after its reads, which
may count another program's; what came and went between the two
looks is not seen.
Left as they are: a run by hand that a call stands down part way
leaves the timer's runs their whole rest, so whoever started it
starts it again; one killed part way loses the statuses it read,
which the next run reads again; and it runs under none of its
unit's limits unless whoever starts it gives it a scope that has
them.
Each tree in its `taken` says `why`, given where it was taken and
saying only what that rule read: that every session its record named
had ended and what holds its commits, which provider judged it, that
a removal of it had stopped part way, that it sat unused in a live
session, that its clone was gone, or that its folder was already gone
when its release failed. A snapshot taken at a commit no
branch or tag holds names the commit. On 5 December a line named
three worktrees by path alone, which read as a loss until the source
was read.

A sweep asks git's status only of the trees it could take, one at a
time, never of the other worktrees beside them: on 25 November it
asked about 2,000 an hour, eight at once, while Joel's browser
waited on the disk. A tree git said was dirty, whose HEAD, branch,
index and top folder are as they were at the last sweep, is answered
from what git said then, kept in `sweep-status.json` beside the log,
for at most a day. An edit, or a file added or removed below the top
folder, changes none of those, so a remembered answer can be stale,
and only a dirty one is kept: it can keep a tree a day longer, never
offer one. A tree that reads clean is asked each sweep, so no take
begins on a stale answer. Only a sweep that ran saves, never one that
rested or found another running, and it keeps, for the rest of its
day, what an earlier sweep learnt of a tree it didn't reach, since a
run asks for two minutes and the next begins with what it left.

`tidy` and `reclaim` ask git one tree at a time as well, since the
status loop is one for every caller: on 12 December a `tidy` asked
seventeen trees of a very large repository eight at once, read
44,731 MiB from the disk, and the kernel twice gave up reclaiming
memory. Naming a tree only picks the repository: every tree beside
it that no session holds is asked, each for a minute at most, for
two minutes in all. A tree not reached is kept as not asked, the
answer says how many, and the session's next asking begins with
them. `reclaim` reads who holds what again before it takes any tree,
so one taken up while the trees were asked stays.

A tree whose index is past 64 MiB is asked only by name. One status
there reads the whole index, up to 10.6 GiB that day, and a call
that names no tree never said it meant that one. So `tidy` and
`reclaim` keep such a tree unasked, saying its index's size, and
ask it when the call names it among `paths`, which costs what a
person's own status in that tree costs. A name written from home
with a tilde, as an answer prints a path, is that tree's. A named
tree that stays is always said with why, beside whatever the call
takes, and the answer's closing words count the trees passed by and
say what asking one costs, since its list may be cut before their
lines. A tree whose index can't be
found plainly is kept whoever names it. They remember no answer, on
purpose: the sweep's memory never holds a heavy tree, and an answer
a day old would keep from an attended `reclaim` a tree its person
has since cleaned. Not built yet: a `tidy` beside the sweep, or two
sessions' at once, still stand in line together; and `tidy` still
sizes the spent trees it names eight at once, at the lowest
priority, for fifteen seconds in all.

An ended tree kept for holding more than a branch no remote holds, or
for sitting at a commit no branch or tag holds, is remembered in
`ended-kept.json`, beside the lock, at the stamp an idle tree's keep
is remembered at below. A later run passes the first over once its
status is read, since a landed head or a remote coming to hold it may
still take it, and the second with its status unasked, each while
its stamp reads the same, for a week at most. `endedStood` says how
many a run passed over, and its journal names each one it passed
over unasked, with why. A ref other than origin's trunk coming to
hold such a commit shows in no stamp, so that tree goes once its
verdict lapses; removing its entry, or the file, has the next run
judge it again. One kept for its changes is not remembered here,
as the statuses above already answer it without git, nor is a keep
made while git didn't answer, or of a tree whose record can't say
when it was last used.

In the outside runner, a tree kept for work only it holds has that
work put aside whole and then goes (`sweep-put-aside.ts`): one with
uncommitted changes, one at a commit no branch or tag holds, and one
holding more than a branch no remote holds. On 9 December one machine
kept 39 trees for those three reasons, about 45 MB each, with its disk
past its person's line. Once the tree is moved aside under its
record's lock, git stages all it holds by its own index, ignored
files that no build makes again included, and writes it as a commit
under `refs/pi-aside/` in the tree's repository. A commit beside it
keeps what was staged apart from what was not, and each commit only
the tree's reflog held is made a parent. The tree's entry in `taken`
names the ref as `aside` and the checkout whose repository holds it
as `asideIn`. The sweep tells whoever listed the tree both, and a
hypha that listed it journals them, a finished hypha too, since its
listing goes with the tree and no hypha reads the sweep's log. A tree
whose leftovers then wouldn't go is refused, and its entry names both
the same way, so its hypha is told as well. The ref's commit says the
git commands
that bring the tree back as it stood, each word quoted for a shell:
cut it at the commit it stood at, write its files, stage what was
staged, then stand it on its branch, which stays. Where the tree
can't then be removed, its refusal names the ref that holds its work.
What is held is every file, so a secret git ignored is now an object
in the repository's store, shared by every worktree of it, and a
push that mirrors every ref carries `refs/pi-aside/` with it.
Never a tree nothing recorded the cutting of, and only once its HEAD
has stood still a day. A tree a hypha claims goes this way only once
its claim is spent: claimed until spent, with every record of it
read `free` by the nodes' whole word, by the rules above for a claim
counted spent, and with nothing weighed, so a tree a node says
`lesser` of stays. The switch for a word that frees is not read for
this. It guards a tree taken outright, and this one comes back whole
from its ref where the word was wrong. Such a tree goes where the
claim alone kept it too, for a branch or a commit no remote holds,
its branch staying. One a stash was made on stays whatever else it
holds, since a stash lives in no tree and the ref would hold none
of it. The tree's records are read again under their lock against
what the nodes said, and one whose records name another session by
then is kept, saying its claim no longer reads as spent. The ref's
commit names the hyphae that claimed it and the word their claim
was counted spent by, its entry in `taken` names them as
`claimedBy` where the claims name any, and the log line's
`node.asideClaimSpent` counts such trees apart from `node.spent`.
Its `node.asideUnspent` counts, by reason, the claimed trees the
whole word counted unspent, as `node.unspent` does for the word
that frees; a run that paces no removals judges none and says
neither. A tree kept for such
work that a run does not put aside says every reason after its
keep, a keep a spent claim alone made among them: the run paces no
removals, as one inside a session's host doesn't; a hypha claimed it
and its claim is not spent; a stash was made on it; nothing
recorded its cutting; git didn't read a snapshot's reflog; or its
HEAD is not known to have stood still a day. A run remembers the
keep alone, so a later run that may put the work aside does. A tree
whose work
can't be held whole is put back as it was, its index byte for byte,
and kept saying both reasons: a rebase, merge, pick, revert or
bisect part way; a submodule or a repository inside it; a file git
was told to assume unchanged; a file on disk its sparse checkout
leaves out; more than 256 MiB of untracked and ignored files; a
reflog of more than 2,000 commits; a git that failed at any step, a
reflog it could not read among them; or a file or the index changed
within the day. Neither that last nor a keep made while git gave no
answer is remembered in `ended-kept.json`, so the next run asks
again. A file below a folder git ignores whole is read by its own
time, not the folder's.

A node says `free` only of a session it watched end, so a claimed
tree whose every session it says nothing of stays for a claim no
word will ever spend. A run that paces its removals counts such
trees by what this machine itself holds of their sessions, and no
more (`lib/core/work/unknown-here.ts`): the log line's
`node.unknownHere` says, by reason, how many a run that went by
those signs would put aside and how many stay. No tree goes by it,
no keep changes and nothing is put aside. Only a tree every line of
every record of it, around it or within it says nothing of is
asked of. The signs are read as the run ends, after its lock is
given back and for twenty seconds at most, so they spend none of
its judging; `node.unknownHereMs` says what they took, and
`node.unknownHereFault` what a sign that threw said. A run that
stood down reads none. A session counts as ended only where it is
on no mesh, somebody closed it, no park marker names it and every
log named for it was last written over seven days ago; a log, a
folder of logs or the park markers not read whole keep it, as a
link among them does. A tree whose sessions ended so stays where
whatever weighs a carry says a session may have left alive, in
that look's own words, where a process works in it, or where its
hyphae let idle rules take other trees and not it. Where the claims
let idle rules take no tree at all every such tree stays for that,
with no sign read, and one the run took is said as gone. The rest
are counted by the keep the run made: `would be put aside` where the
claim alone keeps the work, `another guard keeps its work` where a
stash, an unrecorded cut or a HEAD moved within the day would, and
`its claim is not what keeps it` otherwise. A count is of one
run's trees, so two runs' counts can't be added. A conversation
that rolled over lives on under a new session, and a record still
naming only the old one reads as ended after a week: no rule may
go by these signs until that is read.

While a tree's work is being put aside the sweep keeps a note of it
beside its lock (`aside-going.json`, `sweep-aside-going.ts`): the
tree is under another name, its record forgotten and its index part
way to holding every file, the index as it was copied beside it as
`index.before-aside`. A run that ends there leaves all three, so the
next run reads the note before it judges anything and puts the
index, the tree and the record back, saying the tree as kept. A
copy of the index found with no note keeps the tree, never written
over.

Work kept so goes in its turn (`lib/core/work/kept-work/`,
`sweep-kept-work.ts`). A ref under `refs/pi-aside/`, and a folder
moved out of a tree set aside to `stranded-kept/`, is kept thirty
days from its making: the moment a ref's own name carries, the
newest write of a folder or of its record. The sweeper outside
every host then takes it, five a run and the oldest first, pausing
before each as before an idle take, in a run that had its turn and
before it ends the owner rows, under the sweep's own watch for a
call, and beginning none once it has spent ten minutes. One stays past its days while a
hypha it was kept for has a living session on this machine, by the
reading the sessionless rule goes by
(`extensions/quest-workflow/sessions/living-hyphae.ts`): a ref by
the hyphae its commit's record says claimed the tree, a folder by
a living hypha listing a tree of its name, and a room's tree put
aside by a living hypha listing the tree at the place it was put
aside from. What works in a thing is asked again after the pause,
the moment before it goes. It stays too where that
reading isn't whole, where a record says the tree was claimed and
names none of its hyphae or more than it lists, where its making can't be
dated, and, for a folder, while the tree it came out of still
stands set aside or something works in it. One whose record names
nobody goes by its days alone. A ref is deleted only while it
names the commit that was read, and never through a symbolic ref
laid among them; the commit then stands until that
repository's own collection prunes it, and after that nothing
brings the work back. So each taking is a line of the runner's
journal and of `sweep.log` (`keptWork`), naming the ref with its
repository and its whole commit, or the folder with its files and
size, and a line says how many stand, how many are past their
days and why each that stays does. A machine takes nothing until
a run of it has named a thing that would go: that run names each,
the first five in the journal and up to two hundred in `sweep.log`
(`keptWork.listed`), takes none and leaves a mark beside the notes
saying when, and the run after takes them. A run that finds
nothing past its days leaves no mark, so the first taking never
follows a listing of nothing. Once the mark stands, every run
whose reading of living hyphae was whole writes it anew, and one
that finds it
older than the week a session counts as living lists again and
takes none: a machine off that long reads every hypha as left
until its sessions are back. A repository's refs have a first run
of their own, kept in its note, so one git couldn't list when the
machine's mark was made is still named a run before any ref in it
goes. Each taking is logged as it begins (`keptWorkTaking`), so a
run that dies in one leaves a word of it; a folder or a tree that
wouldn't go whole is said as one part of which may be gone.

The refs lie in the repositories, and a sweep reads only those
whose trees ended that run. So each putting aside notes its
checkout under `aside-refs/` in the work state folder, and the
refs made before the notes were are found once from `sweep.log`,
which names the checkout of every one (`asideIn`). A note goes
once its repository holds no such ref, or once its checkout is
gone from a folder that still stands (`keptWorkNotesDropped`);
where that folder is gone too, as on a disk not mounted this hour,
the note waits. A repository git couldn't list, one the fence's
guard won't run git in, and one whose list can't be parted whole
into refs, as a record holding the parting bytes leaves it, is
said and judged by no run until it can be.

Left as they are: a ref in a repository no note and no line of the
log names is never found, so it stays until someone deletes it; a
machine whose `sweep.log` went with its lane finds only the refs
put aside since; a ref made by a run that died before its note
was written is found only if the log named it before that one
reading; a session that later resumes on a tree taken so is not
told the ref; a hypha whose only session has been parked, or has
run with no window and no host, for over a week reads as left; and a host's own sweep, which paces nothing,
keeps such trees as before and takes no kept work.

A session that joins a snapshot as a sweep takes it finds it gone
once its own claim is written, and cuts it afresh.

A holder whose record names no pid namespace is ended only by a
sweep in the machine's first pid namespace. An older version of
this code wrote such records, and a sweep in a nested namespace
(a seat with a process table of its own) sees no process of any
other seat, so it read every one of them as ended: from inside one
seat, 408 of 500 worktree records and 13 of 16 of another
provider's trees read so, their holders running beside it. Such a
sweep now keeps those trees whole, judged by neither the ended
rules nor the idle ones, which take what the ended rules keep; and
tidy and reclaim there keep them too. So does a reader that lists
namespaces and can't read its own, which may be such a seat. Its
log line counts them in `heldUntold`, and in `heldUnseen` the
trees it kept with no holder seen running for another reason:
from a seat, mostly a holder whose record names another seat's
namespace, and else that the machine's processes couldn't be read
well enough to end one. A tree a record with a holder seen
running keeps, or something in use, is in neither. The outside
runner's journal line says both. Left as it was: what a session
asks of a tree by name (taking one up, releasing it, marking or
re-owning it) still ends such a holder, since refusing would bar
a seat from every worktree an older version filed; so a release
inside one seat can still remove a shared snapshot that such a
holder in another seat reads, and a session re-owning its trees
still drops such a holder from a record it shares. A half-removed
tree such a holder joined is kept and counted in neither.

A session started anew in another seat (a park woken, a harness
laid anew) runs in a new pi, in a pid namespace of its own, and
the records of its trees still name the pi it ran in before, which
it can't see ended. Asked by name, that row counted as another
holder: on 16 December a release of a clean, pushed worktree gave
up only the session's share, took its id off the record and said
«Released» of a folder, a git entry and a row that all stood, 906
MB of them; an hour on the session was refused that worktree as
«another running session (pid 2)», pid 2 being its own pi. A
plain pi's row now says which session it ran, and a row that says
the asking conversation's own session, started before the asker
in a pid namespace the asker can't see, and not seen running, is
read as the session's own earlier pi and no holder
(`lib/core/work/holders.ts`). So the session releases its tree
whole and takes it up again, and the sweep's log says each row so
set aside (`ownEarlier`). A release that leaves a tree for other
holders says how many and that nothing was removed, and a refusal
says a holder counted in another pid namespace is not seen to
have ended, never that it runs. A row written before rows said
their session, as on every tree cut before this, still counts,
since nothing says whose it was, until the sweep outside every
fence ends it, as the next paragraph says; and a sweep sets no row
aside by this rule, since it asks nothing by name. Not known from
a fence: that the earlier pi ended. The rule rests on a session's
log being one pi's at a time; of two pis on one session in two
fences, the later reads the earlier as ended.

A release says «Released» only where the tree's folder is gone,
which it looks at once the release has answered. On 18 December a
release of a clean tree on a cloud machine said «Released» while
its folder stood whole, 71 GB of it, and the disk gave nothing
back: the provider's answer was taken on trust. Where a provider
answers as done and the folder stands, the broker's release throws
inside the removal (`lib/core/work/folder-stands.ts`), so the
tree's records are put back as they stood and the session holds it
still, the record being all a second release finds the tree by.
The answer is then a refusal (`tools/release-stands.ts`): where
the folder stands, what it holds at its top, and which provider to
tell where a second release leaves it too; its details carry
`stands`, `provider` and `held`. What the folder holds is one
reading of one folder, never a walk, so no size is said: counting
a standing tree reads its whole disk. Where another removal held
the tree's record, a sweep's or another session's release, the
provider is asked nothing and only the session's hold goes, which
was said as «Released» too: it is now said as that, with `stands`
in its details, while the folder stands. Left as they are: the
sweep's own releases, which take a provider's answer as the tree
gone.

A release asked of a tree that holds uncommitted work was refused
in the words that guard a repoint, which offered a commit, a stash
or another tree and no way to give the tree back: on 18 December
five sessions in a day were each refused so. The work is now put
aside whole first, as a sweep puts an ended tree's
(`tools/release-aside.ts`): one commit under `refs/pi-aside/` in
the tree's repository, noted for the sweep that takes it when its
days are up, and then the tree goes. The answer says the ref, the
repository, the days it is kept and the git command that says how
the tree is brought back; its details carry `aside` and `asideIn`.
Only a worktree the tool's own git cut goes so, under the record's
lock, which is held while git stages the work. Another provider's
tree stands, as does one whose work can't be put aside (a rebase
part way, a submodule, too many untracked bytes): the refusal says
a release was asked, why the tree stands, and `record` then `push`
then the release again. Where the work is kept and git then can't
take the folder away, the tree stands held with that work staged,
and the refusal says the commit and the removal to run.

A holder whose record does name a pid namespace reads «unknown»
from every other seat, running or gone: a seat sees no process of
another. So a row whose pi had ended still counted as a holder to a
session asking by name, which was refused the worktree, and whose
release left it. On 16 December one cloud machine held 60 rows on
64 records; read from its first pid namespace, 50 named a process
that had gone, on 47 records whose trees all stood. A Mac has no
pid namespace, and none of its 200 rows named one.

The sweeper outside every seat ends such a row: last in a run that
had its turn, it writes `ended` on each row whose process it sees
gone (when, and that the machine's first namespace read it), and
logs each once as `rowEnded` (`sweep-rows.ts`,
`lib/core/work/rows-ended.ts`). The row stays, since a record that
names nobody is judged by no ended rule again. Only a row of this
boot named by its start in ticks is ended, on a listing that saw
every process and is later than the record; no seat writes one,
nor a Mac. A reader in a seat takes the row's word only where it
can't tell of itself, never of a process it sees; the first
namespace reads the process and never the word, and a reader with
no namespace reads its own table. So that sweep judges a tree
exactly as before, and takes none by a row it ended that run. A
session in a seat then meets the rules for a tree whose other
holders have gone: it takes the worktree up, a release takes it
down, and tidy and reclaim offer it, keeping one with a change
nobody committed.

A record is a file a sandboxed command can write, so an `ended`
is believed only as far as the record is. The sweeper takes one
off a row it sees running, logs it as `rowEndedWrongly` and fails
its unit for that run; one it couldn't take off, its record
unwritten, fails the unit too. A pass it couldn't read is logged
as `rowsUnread` and each record it couldn't rewrite as
`rowsUnwritten`, and its journal says both. A record whose lock is
held past its wait ends the pass, so a run waits on one lock at
most, and a run after it asks again. A seat's own sweep, which
left such a tree as held by somebody it couldn't see ended, then
judges it by the ended rules the sweeper goes by, and no other:
clean and landed, it goes.

Left as they are: a release or a reclaim removes a tree with
git's own `worktree remove`, which takes the files git ignores
with it, as on every machine before this. An `ended` forged on a
row whose process runs is believed by other seats until the
sweeper next has its turn, which a rest or a stand-down puts off.
The word is taken wherever a record named by its start in ticks
is read, while only a tree's rows are looked over. A record's
lock is told by a pid, which a seat reads in its own table, so a
session there can take the sweeper's lock over: the sweeper
awaits nothing between reading a record under its lock and
writing it, and what such a session wrote in that moment is
written over. And a row counted in the first namespace itself is
never ended, though a seat can't see it either.

A snapshot a session still open holds goes too, once nothing has
used it for four hours: clean, with no untracked file, at its pin,
not locked and holding no submodules. So does one whose record names
no holder, as records from before the broker stamped them do, and a
worktree of that kind by the day-long rule further down: such a
record read as held for good, and on 16 December a Mac's `tidy` said
of 16 trees that nothing recorded who cut them. The idle rules go by
a tree's use and by who stands in it, never by who holds it, and the
line says "its record naming no holder" of each taken so.

A snapshot a live hypha claims stayed from that rule for as long as
the hypha was unsealed, worked on or not: a hypha lists every
snapshot a review round of its cut, and on 16 December the list of
one benched a month named 75 that stood on a Mac. A hypha with no
living session for seven
days (`sessionlessHyphaDays`) now keeps no clean snapshot pinned to
a commit. Its holder names its trees in `idleMayTakePinned`
(`extensions/quest-workflow/sessions/sessionless-claims.ts`), and the two
rules for idle snapshots, git's and another provider's, judge a
snapshot named there as one nobody claims; its line ends "and the
hyphae that list it have had no living session for 7 days". Nothing
else is lifted. A tree with a change, a file git doesn't know, a
commit made in it, a process standing in it or a use within the
idle window stays as any does. So does a git snapshot named there
that holds a file git ignores, unless a build makes it again, or a
file marked assume-unchanged or skip-worktree, as the idle worktree
rule reads both (`staysForIgnored`): the snapshot rule reads
neither, and until its claim was let go the claim kept such a
snapshot whole. One that stays so is read again each run, as any
unclaimed snapshot that isn't clean is, costs none of a run's takes
and is counted nowhere. Another provider's snapshot is judged by its
provider, which says what it loses by going. A worktree on a branch
named there
stays claimed, since only `idleMayTake` lets one go; and the rules
for an ended session's trees still read the claim whole, so the
work in such a tree is never put aside for it. A clean snapshot
whose pin no remote branch holds goes too, as an unclaimed one
always has, and its line says the pin's sha whole: it is cut again
while its repository still holds the commit or a remote still
serves it, as a pull request's head is served, and a commit
nothing else holds is git's to collect. A tree a hypha with a
living session lists too is never named, and the holders are asked
again as the idle phase begins, so a hypha a session came to since
keeps its trees; an ask that fails then, or names none, keeps every
one and the line's `idleLetGoNone` says which. None is named where
the reading isn't whole: a hypha left out of a walk, a realm passed
over, a registry of session records that can't be listed, or a
record that wouldn't read and was touched inside the week, which may
be a living session's on any hypha; the holder's journal then says
which, in a line opening `[sessionless-claims]`, since a machine
where the rule never names a tree otherwise reads as one with no
hypha left. And the sweep lets none go where
the holders' answer says a claim went unread. The line's
`idleClaimed` counts the aged snapshots a claim kept from being
judged, which no reason names, and the journal says "left N idle
snapshots a claim keeps". It is the most the claims keep, not what
would go without them: a snapshot counted may hold a change too, and
one another rule set aside before the claims were read, as another
provider's whose record names no holder, is not counted.

Whether a hypha has a living session is read from what this machine
holds and from no other machine, so "on any machine" means what this
one can read (`lib/internal/quest/sessions/last-living.ts`), in
every realm it keeps: the hyphae are read from every realm's store,
so the session records are read from every realm's registry
(`records-seen.ts`). A
session this machine holds a record of counts by that record: when
it left the hypha, when it closed, a park among them, or its last
heartbeat where the record stands open, so one a crash left open
ages out. A session it holds no record of, another machine's, counts
by the `started` its hypha's README gives it and by nothing else,
whatever its status reads: a copy of a README can say `active` for
good once the machine that wrote it is gone, and a snapshot on this
disk serves only sessions here. So a session elsewhere that began
over a week ago and still runs keeps no snapshot here, and a date
that can't be read keeps every tree its hypha lists. A session with
no window and no host gets no record on its own machine either, and
counts by its `started` too: a README keeps no pid namespace, so
asking after its process read a session inside a fence's as gone.
What such a session uses stays by the sweep's own guards, a process
standing in a tree and a use within the window; its hypha's other
clean snapshots go. The week is the clock's: a machine off for one reads
every hypha as left at its first sweep after, and what goes then is
cut again by asking. A closed record is forgotten after
`sessionRetentionDays`, thirty by default; set under seven, a
session that closed inside the week counts by its `started`.

Files deleted from a snapshot and not staged are no change to it:
its commit holds each. A snapshot at its pin whose status names only
such files (`onlyDeleted`) is judged as a clean one by the idle rule,
by the ended rules and by `tidy`, and is removed though git would
refuse. Just before it goes its status is read again, and that its
HEAD is still that commit and names no branch; `reclaim`, whose
remove by force lifts git's refusal of a tree holding submodules
too, also leaves one that holds any to git. Never a tree on a
branch, where deletions are work begun; never a snapshot with any
other line; and never one a hypha claims, whose session comes back
to it. The sweep's memory of statuses never serves such an answer,
so no take begins on one a day old, and a take by this rule says so
in its `why`, since git itself would have refused. On 16 December
a Mac kept 30 snapshots of one repository for one line each, a file
the repository tracks under a folder named `node_modules`, which the
disk guard had emptied as an install. Its use is the latest of its
record's own file, which every ask rewrites on any version of this
code, the record's date, git's HEAD, index and log, and the folder.
A claimed snapshot, or one a process works in, runs from or holds a
file open in, is kept. That reading comes from `/proc`, before
choosing and again for each under its record's lock, and only from
the machine's own process namespace; where it can't be read, or a
process's files can't for a reason other than permission, nothing is
taken, and the sweep's line says why in `idleUnjudged`. A reader that
opens files by path and keeps none open leaves no sign, so four hours
is its protection. At most 20 go a sweep, oldest first, each logged
with its sessions and commit; the sweep outside the hosts takes up to
200, each judged only once the one before is taken, pausing 2 seconds
between takes, and up to 30 more while the disk's ten-second full
stall stays past 1.4%, and starts judging no more past its first 20
once 30 minutes have gone since it reached them, the ended trees
before them not counted. A run its count or time stops gives in `idleLeft` how
many it left unjudged, those seen busy aside, though judging may
refuse some of them, and every run that reaches them gives in `idleMs`
how long they took, its census of processes, its pauses and the dating
of every live snapshot included.

An idle snapshot pi's git won't run in is kept, and said: it is in
`kept` with the ended trees kept for that, so the line's `keptFor`
and `keptForGit` count it and `sweep-kept.json` names it. One git
ran in and the rule kept is said nowhere, as before. On 16 December
one cloud machine had kept a clean snapshot 46 hours idle, every git
refused for two days, on lines that read "took 0 trees, kept 2",
while another held 264 clean snapshots nothing took: the guard lists
a tree's index in a shell it found by PATH, and the PATH of the
unit that sweeps a cloud machine holds none. The listing now starts
the system's own `sh` (`listingShell`), so a sweep reads its trees
whatever PATH its runner was given.

A snapshot another provider cut, as a heavy checkout's are, goes from a session
still open too, once nobody has asked for it for a day: a session that
stays open for weeks otherwise keeps every one it ever asked for (one
held 2,100 of a Mac's 2,601 on 5 December, the disk 96% full). Only a
snapshot pinned to a commit, unclaimed, with no process working in it,
whose provider is loaded and says it loses nothing by going, as it
says of an ended session's. Its use is read as a git snapshot's is,
the latest any record of its folder shows. Its records
are marked going before its provider removes it, since that removal
outlasts what a record's lock may be held for, so a session asking
meanwhile waits and cuts afresh; one asked for since the sweep looked
is left unmarked. A removal that fails leaves its record saying a
removal stopped, as an ended tree's does, so whoever asks for it next
finishes the removal and cuts it afresh, and the run takes no more of
them. A removal that fails saying the tree stands leaves it whole and
its record as it was: it rests, remembered in `provided-kept.json`
for a day at most (`RELEASE_REST_MS`) while nothing uses it, each run
saying in its line that it rests and why, and the run goes on to the
next. Until 16 December such a one, the oldest, was tried first at
every run and ended that run's takes. One its provider keeps is logged with why and remembered in
`provided-kept.json`, beside the lock, at the use it was judged at; a
later run passes it over unasked while that reads the same, for a week
at most, and `idleProvidedStood` says how many. A keep its provider
says only waits its turn to be judged (`waitsItsTurn`, a provider's
own word of a reason its `whyKept` gave) is logged the same and
remembered by nothing, so the next run asks of the tree again
(`keep-waits.ts`): a provider that reads a few trees a run answers
the rest so, and on 11 December 24 snapshots told once to wait were
never asked of again. One whose record
names no holder is judged the same way, as a git snapshot's is, and
its line says "its record naming no holder": kept for that alone it
stood for good and no line of any run named it, as a session on a
Mac read of one hypha's snapshots on 16 December. Where a folder has
several records the line is read off one that names a holder, if any
does. Should its removal fail with the tree standing, its record
names whoever tried: the sweeping process, or in a host the
conversation the sweep ran in, which then lists the snapshot among its
own until it closes. The ended rules judge it once that has ended.
They go last, oldest
first, with a share of their own as large as the others' together,
and `idleProvidedLeft` says how many a run left.

A worktree a session still open holds goes too, once nothing has used
it for a day, by the same signs of use and the same reading of
processes, and only with nothing found only there: on a branch, its
head on a remote-tracking branch, no change, untracked file or ignored
file beyond what builds make again (ignored links, as Nix's `result`,
and ignored folders builds name, as `node_modules/` and `target/`; any
other ignored folder, as `.worktrees/`, may hold work), no file marked
skip-worktree or assume-unchanged, no stash on its branch, no commit
only its HEAD's reflog holds, not locked and no submodules. One a
holder claims stays, unless it claims it only until spent and some
holder names it in `idleMayTake`, one list for them all: a live hypha
names there each tree it lists on this machine in a known repository
but that repository's last whose folder stands, and never one any
live hypha keeps, so the tree its session reopens in stays. The
holders are asked again as the idle phase begins, since a tree they
kept may have gone since they chose, and the rules take only what
both answers name; an ask that fails lets them take none. A list of
claims, which can't be asked again, lets none go once the run took or
refused a tree it kept. Once any tree the holders kept goes during
the idle phase, the rest of the run takes none they let go. A taken tree leaves its
hypha's list, but its branch's alias stays while the branch does, so
a change on that branch still finds the hypha, and goes once a sweep
deletes the branch. One whose record names no
session stays, as nothing could tell or keep its
branch for it. Worktrees go first, with half the share, so a backlog
of snapshots never starves them, and `idleWorktreesLeft` says how many
a run left. One a run judged and kept is remembered in `idle-kept.json`,
beside the lock, at a stamp of what its keeping rested on: its last use,
which its git or folder moving changes, its branch on origin, its lock,
its checkout's stash log, and whether origin's trunk (its HEAD, else
`main`) holds its head. A later run passes it over unjudged while that
stamp reads the same, for a week at most, and `idleStood` says how many
it passed over: on 1 December three runs in a row spent their half hour
judging the same oldest kept trees again and took none. A keep git
didn't answer for, a read past its clock or never started, isn't
remembered. The file is written as verdicts are made, at most every
half minute, and only while the run still holds the lock.
Before one goes a note in `kept-branches/`, beside the lock, keeps its
branch at its head while any session it names lives, written aside and
renamed in, and taken back if the tree stays where it was; a second
take of the branch adds its sessions. Under the record's lock all of
it is read again, branch and head included. The work tool's listing
names each branch taken from the session first, at its head, until
that branch is checked out at its path again, when its note goes too;
asking for the branch checks out the same branch and head.
`idleMs` is awake time, which stops while the machine sleeps, and the
line's `ms` is wall time. Without a suspend, `ms` less `idleMs` is the
rest of the run: before the idle snapshots, the claims, the census of
trees in use, the ended trees, the stopped removals and the
settled-branch search, and after them, the other providers' trees and
the dev shells' roots; across a
suspend, it isn't even that. A session that asks for one again gets
it cut afresh, with a line in `sweep.log` saying why.

A tree cut from a clone in a hypha's scratch folder outlives the
clone, which goes when the hypha concludes or retires, and git can
no longer read it. Once that hypha has finished and the tree's
sessions have ended, its folder goes too. A tree whose repository
went any other way was kept for good, said as «its repository is
gone» run after run: on 16 December one cloud machine kept 141 of
them and a desktop 12. Nothing can say whether one holds work nobody
saved, so the sweep removes none where it stands: a run that paces
its removals, the only one told where the broker cuts trees, sets
each aside whole in `work/stranded/`, as `reclaim` does by hand, under its
record's lock, its `.git` kept as `.git-was` and its record
forgotten, at most 20 a run (`sweep-gone-aside.ts`). Never one a
process works in or holds a file open in, one git's entry marks
locked, one cut in the last ten minutes, one a quest claims or one
standing outside the folder the broker cuts trees in; and none
where the machine can't say who works where. Its line says them in
`goneAside`, apart from `taken`, since a tree set aside frees no
room: it goes by the rule for every tree set aside whole, once its
quiet days have passed.

An ended tree pi won't run git in goes the same road
(`sweep-refused-aside.ts`): a worktree of a repository the fence
doesn't keep read-only, as a snapshot cut from a clone in a quest's
scratch folder, which nothing could judge and which was kept for
good once its sessions had ended. It is set aside whole by the same
guards, where its `.git` is a file of its own, and the two kinds
share the 20 moves of a run, those whose repository is gone first.
The line says these in `gitWouldntRunAside`, apart from `goneAside`,
and `keptForGit` still counts each one kept. Its repository stands,
so the rule that later takes it back asks that repository's objects
which files are its checkout's: a read that runs no git and writes
nothing, though a fenced command could have written what it reads.
A snapshot of a session still open that pi's git refuses is no tree
of these, and stays kept by the idle rules.

A tree another provider cut, such as a heavy checkout's, goes through
that provider's own release, and only once the provider says nothing
would be lost. While it is removed, its record names the sweeping
session, so no other session is handed it. One a live hypha lists
stays for as long as the hypha is live, unless every record of it
says it is a snapshot pinned to a commit: a snapshot is cut again for
the asking, and a hypha lists every one a review round of its cut,
which alone kept 131 of one machine's 140 snapshots of a heavy checkout on 6
December. Such a one goes only once who works in it has been read
again, and its hypha then lists it no more. A tree whose provider
can't judge it is kept, and so is a shareable one asked for within a
day. So is one that moved within a day, its HEAD or, with no git, its
folder, and its provider isn't asked: on 13 November a heavy tree, clean on its branch, was taken
while the session working on it stood in another folder.

The hourly run ends with the stores it doesn't sweep as trees
(`sweep-stores.ts`), at every run but one stood down for a quiet
disk; `sweep-passes.ts` makes those passes in their order, each
under a look for a call of its own, and the runner then makes the
pass over the folders a start made sessions under a cloud machine's
trees (`extensions/quest-workflow/sessions/lanes-swept.ts`) and,
last, the pass over the trees of hyphae nobody will come back to
(`scripts/pi-sweep-hypha-trees.ts`,
`extensions/quest-workflow/sessions/trees/ended-trees-swept.ts`). The tree
sweep passes a tree a hypha cut by, since the work tool keeps no
record of it, so that pass reads the hyphae's own records: for a
tree a hypha scaffolded on this machine whose hypha is sealed, or
is live and has had no live cell on any machine for seven days, it
asks the release the hypha's own sealing would, of the provider the
tree's record names and no other, never with force. It lists before
it takes: each tree it would release is said in the run's journal
and written to `hypha-trees-listed.json` beside `sweep.log`, and
released only by a pass a day or more after the one that first
listed it, judged afresh then. A tree whose provider couldn't be
told its work has ended stays, where a sealing would ask a plain
release of it, and so does one its provider refuses, asked again a
day on and
said with the provider's own words, as
`pi-sweep: hypha tree PATH (512 MB), of ID, which is sealed: stays,
since its provider refused it: WHY`. It takes nothing where this
machine's node gives no word of how sessions stand, since the node
alone says which cells live on other machines, or where a hypha, the
cells present on its mesh or the list can't be read or written. The
node is asked by the reader the system's own profile holds, at the
sockets and under the check a word that frees a tree is held to
(`node-word-frees.ts`), which the runner hands the pass; it is asked
how sessions stand since that is the one thing a worker socket says
to a process in no hold, as the sweep's unit is. Until 18 December
2026 the pass asked for the node's list of sessions, which a worker
socket refused it, «this process runs in no hold here», so on a
cloud machine it took none at any pass. A cell present in any
realm that says it extends the hypha, or stands at the hypha's own
address, keeps its trees, the hypha sealed or not. A presence file
that holds no presence a reader here reads may be such a cell's, so
the node is asked of the session it is named for, and unless the
node says it watched that session leave every tree stays that pass,
said as `pi-sweep: hypha trees: this machine took none, since the
presence file PATH holds no presence a reader here reads and its
node doesn't say its session ended`; that lifts once the file reads
or is removed, or its session is known ended. A file counts as read
only by what it holds itself, and one named for no session's id has
no session a node could say ended. The line each pass ends on says
how many cells it read present on the machine's mesh, since a pass
that read none where cells stand keeps no tree for a cell and reads,
in every other line, like one that read them all. Each take waits as an idle take does, none is begun
under an armed act or a call the person is on, and `sweep.log` gets
a line as each is asked (`hyphaTreeAsked`, with its hypha, why and
size) and as it ends (`hyphaTreeReleased`, with what its provider
said, or `hyphaTreeKept`, with why). A provider told a tree's work
has ended may keep what the tree held uncommitted aside, and says
where: the line the pass writes in the hypha's Journey as the tree
goes carries those words, as `The machine's sweep released the tree
at PATH, since the hypha is sealed. Its provider said: WHERE`, or
says that its provider said nothing of keeping any of it aside, so
one line says that a tree went and where its work is.

A machine is held to listing by a file: while
`hypha-trees-list-only` stands beside `sweep.log`, in the work state
folder (`~/.local/state/pi/agentic-harness.pi/work/` unless
`XDG_STATE_HOME` moves the state), every pass that would take only
lists. It says each tree, counting as an hourly pass counts, writes
no list, so no tree's day begins, and releases nothing; its first
line says so, as `pi-sweep: hypha trees: this machine's passes only
list, writing no list and releasing nothing, while FILE stands`,
FILE being the file's whole path, with the file's own first line,
which is for who holds the machine and why. That line is how to
know the hold is read: a file laid at another name, or under
another state folder than the one the sweep's unit reads, holds
nothing and no line says so. A pass asked only to list says the
hold too, so `--hypha-trees=list` run as the unit runs tells at
once whether a file just laid holds. The file is looked at again
before each take, after the wait between two, so one laid while a
pass releases stops the rest of that pass, said as a pass that stood
down. Removing the file
lifts the hold. A day that began before the hold runs on under it,
since a held pass writes nothing: a tree first listed a day or more
before is released by the first pass once the file is removed, and
any other a day after its first listing, and each held pass says of
each tree which it is. A held pass drops nothing from the list
either, so a tree listed before the hold that stopped being one to
release and is one again goes at the first pass after it. Removing
`hypha-trees-listed.json` beside it starts every tree's day anew. Where it can't be told whether the
file stands, the machine is held. The file is any session's to lay
or remove, as the list beside it is any session's to write: it is a
brake for a machine's owner to read its first list by, and keeps
out nobody.

A machine's whole sweep is held to listing by one file more:
while `sweep-list-only` stands in the same folder, beside
`sweep.log`, every pass that removes, moves aside or releases
anything takes nothing, in the sweeper outside every host and in a
host's own sweep alike (`sweep-held.ts`, and
`lib/core/work/sweep-held.ts`). It is for a machine stopped longer
than the sweep's clocks count, which would otherwise wake with
every clock past and take, at its first run, trees that each
session cuts again at once; a file on disk stands through a boot,
until it is removed. Under it:

- the tree sweep stands down as it begins, before anything is
  asked, read or removed, and its log line says `stoodDownFor` with
  the file: no ended tree, idle snapshot or worktree, other
  provider's tree, tree set aside for a repository gone or a git
  that won't run, stopped removal, settled branch or dev-shell root
  goes, and no tree set aside whole is taken back;
- the work kept for ended sessions is neither listed nor taken,
  and the run is not marked as made, so the run a taking follows is
  one made after the hold;
- the engine's folders are neither marked seen unheld nor taken,
  and no pass over the strict sandbox's folders begins, so neither
  counts what a later pass would take by;
- the session folders under a cloud machine's trees, the trees of
  ended hyphae, the trees a carry brought and the temporary folders
  of sealed hyphae are listed as their `=list` passes list them,
  each saying the hold first, with no list written, no session told
  and no session's end marked.

The file is read again before each take, so one laid under a run
stops the rest of it, the branch and dev-shell drops too, which
stand down for nothing else; only a pass over the sandbox's
folders already begun runs to its bound. A held run of the sweeper
still says it starts here and leaves its stamp, so no session
sweeps in its place, and says the hold once, with the file's first
line, in its journal (`pi-sweep: held to listing: ...`) and in
`sweep.log` (`heldToListing`). A day that began before the hold
runs on under it. `hypha-trees-list-only` goes on holding the pass
over hyphae's trees alone. Run by hand while the file stands,
`PI_SWEEP_BY_HAND=1 node scripts/pi-sweep.ts` is the one command
that lists what a held run would take: its journal names each
session folder, hypha's tree, carried tree and temporary folder
that would go, and
says of every other pass only that it took none, since the tree
sweep and the passes over kept work and the engine's and sandbox's
folders have no listing. Two passes are left out, each removing no
tree and no work: the end of an owner row whose process is gone,
and the bounded passes whichever pi starts next runs over review
rounds, fleet runs, tool results, page captures and compiled code.
Known wrong: a session's own command can remove the file; and a
host on a build from before the file was read sweeps through it,
so on a machine that wakes held the sweeper must run before any
host's sweep, its word then standing every host down.

`node scripts/pi-sweep.ts --hypha-trees=list` makes that pass
alone and only lists: each tree, its hypha, why the hypha is
nobody's, its size walked whole, and what a pass would do; it
changes nothing and writes no file, and anything else after the
flag's equals sign lists too. `--hypha-trees` makes the taking
pass alone. A provider of hyphae's trees from outside the harness
reaches the sweeper by a module the machine already names for it:
beside its default export, the working layer's providers, a module
may export `hyphaTreeProviders`, a function giving the providers a
hypha cuts and releases by (`sweep-provider-modules.ts`). A tree
whose record names a provider no module gives stays, and is said so
at every pass with the way a session releases it.

First of those stores, the host engine's folders: it marks each one no roster
holds with the moment it was first seen so, and removes the ones
long let go, a bounded pass at a time
(`lib/core/session/engine-pass.ts`). A pass frees two gibibytes at
most and rides only in a run begun 06:00Z to 10:00Z or while the
person's word says away, 55 minutes or more after the last, never
beside an armed act, under a call or within three minutes of a
switch or an install (`lib/core/session/engine-pass-when.ts`). A
folder goes only once it was seen unheld seven days and nothing
wrote in it for seven; a key's first sighting dates what stood
there at its last write. The run says what the pass took and each
kind it left, or why it took none.

One kind is left at any age. Before a folder is moved aside its
store, `durable.sqlite`, is read
(`lib/core/session/engine-holding.ts`), and the folder stays where
the store holds a task that has not ended or an input that has
not settled, or where that can't be told: a store that won't open
or gives no answer in five seconds, one without those tables, one
with anything beside it but its log and its shared-memory file
together. It fails closed: a task or an input in a state this
code has never heard of counts as held. The read makes no file
and moves no date a pass goes by. The run's line ends «store
still holding work N (B bytes); store that can't be read N (B
bytes), the first KEY/ID: WHY», the why being the first such
folder's, in one line, and names each folder left for an input,
as «left for an input still queued: KEY/ID», twelve at most and
the count of the rest. These are counts of the folders the pass
reached before it stopped, not of every store on the disk.
Nothing takes these: whoever keeps the machine reads that line
and decides, and a folder that should go is removed by hand, its
host stopped. A folder with no store at all, or one never
written, holds nothing an engine would take up and goes by its
age; the line counts those it took, as «of those taken, with no
store K», so a store that went missing shows.

To hold every pass off on a machine, lay a file named
`engine-pass-held` in the package's state folder, beside
`host-engine`: `~/.local/state/pi/agentic-harness.pi/engine-pass-held`
unless `XDG_STATE_HOME` moves the state. While anything stands at
that name no folder is taken at any hour, away or not, and no pass
is stamped; the run's line reads «engine folders: none taken this
run: held by FILE, until that file is removed», FILE being the
file's whole path. That line in the next run's journal is how to
know the hold is read: a file laid at another name, or under
another state folder than the one the sweeping pi reads, holds
nothing and no line says so. Where the file's name can't be looked
at, the line says that and the fault in place of «held by», and
none is taken either.

Last the run counts hyphae's scratch folders and takes none
(`lib/internal/quest/workspace/scratch-count.ts`). A hypha's
scratch goes only at its conclude or retire, so one made again
after, or left by a hypha that ended before that was so, stands
until someone asks. The line reads «hyphae's scratch folders under
ROOT, counted and not weighed: N of M; of a hypha concluded or
retired N (W top a week quiet, C a checkout within three
folders)», then the same three counts «of a hypha under way», «of
no hypha read» and «hyphae not read whole», and ends «not a
hypha's folder K; would not list K; not reached in time K». M is
every hypha's folder that stands, N those it looked at, so an
hour its half minute cut short never reads as scratch gone. ROOT
is the folder it looked in, so a sweeper reading another than the
sessions write shows; where that folder is not there or won't
list, the line says so and gives no count.

Each count is a floor. Top a week quiet: neither the folder nor
anything lying directly in it was written in seven days, which
says nothing of a clone worked in deeper. A checkout within three
folders: a git folder lies in it or up to three folders below,
whose work may be on no remote; one deeper is not seen. A folder
whose look stopped short, at two thousand folders listed, at the
half minute or at a folder that won't list, is counted «not
looked through», never as holding none. The statuses come from
the hyphae the sweep read for its claims
(`questStatusesAt` in the hypha extension), and where those
can't all be read every folder stands under «hyphae not read
whole», since a hypha left out would read as nobody's. An entry
named with a dot is the machine's own, as where carries stage,
and is counted nowhere. No folder is weighed: the spend tool's
disk report does that on asking.

After those passes the runner makes the one over hyphae's temporary
folders, where a machine keeps them apart from the scratches, as a
cloud room does (`scripts/pi-sweep-temps.ts`,
`lib/internal/quest/workspace/temps-swept.ts`). A hypha's goes with
its seal on the machine that seals it, or at its node's ask of its
scratch, so one of a hypha sealed from another machine whose scratch
here was gone, or made again after, stood for good: on 18 December
2026 one cloud machine held 93 of them, 57.5 GiB. The pass takes a
hypha's where its record here says it is sealed, no session of it
runs, may run or is parked here by the records of every realm, a
park's marker of any boot and the node's word, nothing stands in a
tree its record names whose folder is here, whichever machine the
record says, no carry of it from this machine is owed
a settle, and nothing in it was written within a day; the taking is
the one the node's ask makes (`lib/internal/carry/shed-ended.ts`),
which reads the record again, keeps it for a process that works in
it or in its scratch, and writes its going in the machine's record
first. A folder of a hypha that is not sealed, or that no record
here names, is never taken, and a hypha any realm's store says is
under way is read as under way. Each folder is judged just before
it goes, and what stands the sweep down is asked before each. Where
the hyphae can't all be read, a realm may go unnamed, the run is
told no store the scratches lie in (`PI_QUEST_WORKSPACES`), where a
carry's record is read, or the node gives no word, it takes none and
says «temporary folders: this machine took none, since WHY; a pass
once THAT judges them.» A machine's first pass that would take one
lists each with its bytes and takes none, by a mark of its own
beside that record (`.listed-by-sweep`), which a pass that stood
down before it judged every folder doesn't leave. Each folder taken
is said
as «temporary folders: PATH, of hypha ID, autolysed: taken, N
bytes.», each sealed hypha's that stays as «temporary folders:
PATH, of hypha ID, autolysed: stays.» with why and
what lifts it, and the pass ends on one line of counts: taken and
their bytes, sealed and left, of a hypha under way, of a hypha no
record here names, and what is no hypha's folder. No link is
followed: the folder of them and each hypha's are read only where
each is a folder itself. `--temp-folders` makes the pass alone and
`--temp-folders=list`, or the flag with a word after it that is no
flag, says what it would take and changes nothing; the list doesn't
ask what works in a folder, which the taking asks as it goes.

A run reads the hold once, as it sights, and goes by that reading:
a file removed a moment later ends the hold at the next run, not
this one. A hold laid after that reading is read again by the pass
before it begins, before each key it walks and before each folder
it takes, so a pass under way stops there; its line then ends its
count with «stopped by the hold at FILE», or with «stopped, since
whether the hold's file FILE stands can't be read» and the fault,
and its stamp says it was stopped by a hold. What a cut-off pass
left in a key is settled once the key is begun on, with no reading
between two of them.

Under the hold a host key never sighted before is left unsighted
where no pass has yet stamped, so its first sighting, which dates
what stood there at its last write, is whole for the first run
after the file is removed. A key sighted before the hold goes on
being marked under it, as does every key once a pass has stamped.
Removing the file is all that ends the hold: the next run sights
again, with no restart, and the first run after it that may carry
a pass takes what was then quiet over seven days. That is the run
to watch, so remove the file in the pass's hours or while away;
removed at another moment, the taking run is the first one in
those hours.

A folder's last write is the latest of its own date and its
files', but for a store's shared-memory file and an empty log:
reading a store in place dates those anew and writes no word. The
folder's own date always counts, since it is the one trace of a
host that held the conversation between two sightings and wrote
nothing. So a read that makes those files, as a read-only open of
a store with neither does, still reads as a write: read such a
store immutable. The count below reads it the same way.

At the same moments, and under a look for a call of its own, made
as it comes to take, it passes
over the strict sandbox's folders (`sweep-sandbox.ts`,
`lib/internal/sandbox/folders-pass.ts`): each strict session's
temporary folder and its folder of gcloud's settings, under
`~/.cache/pi-sandbox`, and the temporary folder of a process with
no session. One goes once nothing in it changed for seven days, no
roster holds its session, no session of its name is on the mesh
and no process stands in it; what that costs is the temporary
files of a session resumed after a week it changed none of them
in. The pass removes through the folder held open, since fenced
commands may write `~/.cache` and could turn a removal by path. A
machine takes none until a pass of it has counted a folder that
may go: that pass says how many and the bytes they hold, and the
pass a day on takes them, two gibibytes or two hundred thousand
files at most and for five minutes at most, the longest unchanged
first; one that stopped there is taken up an hour on. A pass that
can't stamp its start only counts, since nothing would hold the
next one off. A session's folder stays where the mesh can't be
read whole, which is where a realm may be left out, a folder of
presences can't be listed, or its own presence stands and can't be
read as one; on a machine no host ever kept a roster on, no roster
holds it. Its line says what it took and counts what stayed, each
under why: `sandbox folders: took 3, holding 1048576 bytes; left:
held by a roster or on the mesh 4;` and so on, naming the first
folder that wouldn't go, or `sandbox folders: none taken this
run:` with the reason, as where what the pass asked the machine
failed.

Then it says two things and removes nothing by them. One is what
the host engine's folders hold, counted. The other is what each
bounded pass last took, read from its stamp: the engine's folders
by the pass above, and review rounds, fleet runs, tool results, page
captures and compiled code, each aged by a pass that runs in
whichever pi starts
next, which has no journal, so what a pass took stood only in its
stamp until this line. It says when the pass began, how long it
ran, what it counted and whether it stopped full; a store with no
stamp or one that can't be read is said as that. Each count is
said under words this file gives for that store, since `folders`
is folders read for
tool results and folders removed for compiled code, and a count the
file doesn't name for a store is not said. A stamp holds one pass:
the next pass's start writes over it, so a pass with no end may be
running now, and what a pass took can go unsaid where another began
before the hour's run.

## Dev-Shell Roots Nobody Uses

Entering a tree with direnv roots its flake's dev shell and every
flake input under `.direnv`, and a `nix build` there leaves a
`result` link; each keeps its store paths, and with `keep-outputs`
what built them, from the collector for as long as the tree
stands. On 10 November 1,364 of the desktop's GC roots sat in work
trees. So each sweep, held or not, drops a recorded tree's roots
once none was touched in three days and no process stands in it:
nix-direnv's flake inputs and profiles with their `.rc` files, and
the `result` links naming a store path. nix-direnv touches its
roots on every entry, so their age is when the tree was last
entered, and direnv builds the shell again on the next one. The
sweep's log line names each tree and how many went. `tidy` lists
the trees beside a checkout by the roots they hold, saying which
the next sweep drops, and `release` takes them with the tree, since
git removes the ignored `.direnv` with it.

## What Stands on Origin

A merge and a close by the review tools end the branch they
settled, and the sweep reads no remote. So a branch pushed and
never proposed, and a draft nobody closed, stood on origin for
good, and no listing of a checkout showed them: on 11 December
2026 one repository held 136 besides its trunk, 104 of them a week
or more old.

`tidy` now says them, in its answer's closing words, which a cut
list never loses: how many stand besides trunk, counted by what
became of each one's change (under an open change, and how many of
those are drafts; proposed by none; merged into another branch;
closed unmerged; merged; with more changes than its host listed),
with the tips over a week old counted apart. Each is a record
under the answer's handle, named `origin/NAME`, holding the tip it
was judged at.

The census errs toward keeping. Only a change merged into trunk at
the branch's tip lets it go. One closed at its tip is a person's
call, since whoever opened a change may close it; so is a branch a
week old that nothing proposes, or whose change merged into a
branch that is not trunk. One under an open change or under a week
old is kept, and so is one with more changes than the twenty its
host lists, which is judged by none of them. A change that settled
at an earlier tip settles nothing, since the branch has moved on.
An age is the tip's, as its committer wrote it.

Trunk is the branch its host calls the default and the one `tidy`
was asked of, said bare or as origin's: both are left out, and a
merge into either counts. So a tidy asked of another name never
judges the real trunk.

It is one listing, asked of the host by name through `gh`
(`lib/core/work/standing-branches.ts`) under a clock of twenty
seconds, and it takes nothing: no branch is ended here, and
`git branch -d` reaches none of origin's, which the answer says.
An origin on another forge is asked nothing and said nothing of; a
listing that fails or runs past its clock, or holds a line that
names no branch, a change it can't read or two trunks, is said in
a line and trusted for nothing, and the rest of the answer stands.
A branch's name is said as origin holds it.

## Carrying a Hypha to Another Machine

Joel, 2026-11-07: "how do i take over work from one personal
laptop to another?" `mycelium carry <quest> --to <machine>` does
it, and the harness does the half only it knows how to: what each
session holds, and putting it back on the other side.

Each of the hypha's sessions with a pi running or parked is steered
to `carry` ([A Steer's Acts](../mesh-workflow/notes/steer-acts.md) says how
it takes that). The
rest goes by `pi-carry`, which mycelium runs once those have
carried:

```sh
node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON scripts/pi-carry.ts <quest> --to <machine>
node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON scripts/pi-carry.ts arrive <quest> --from <machine> --session <id>
node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON scripts/pi-carry.ts settle <quest> --session <id>
```

The first carries the hypha's sessions nobody closed that no pi
runs, each with the trees the broker's records say it holds,
leaving out any a later session continued (another log names its
log as the parent) or whose pi died before a turn of its own. It
then carries every tree of the hypha no done file names yet (those its
README lists here, and those the broker cut for any of its
sessions) under a done file named for the hypha. A session a
host's roster on this machine keeps that no pi runs stays, and the
trees the broker's records say it holds with it: nothing can tell
it to carry itself, and its host takes it up here again, so a
carried copy would be a second writer on its log. A resting
session that holds a tree with one that stays, stays too. While a
roster can't be read, a host may keep any session: each one that
would be carried stays, and each tree a session of the hypha
holds, unless that session's done file is written. A tree such a
session only works in, which no record says it holds, still goes
with the hypha. It prints a JSON line a tree, then
`{"kind": "done", "files": [...]}`, and, where a session or a tree
stayed, a last `{"kind": "failed", "why": "..."}` that names each
session that stayed, its host or the roster, and what ends the
stay; it then exits 1.

Everything goes in the hypha's scratch, under
`handover/<this machine>/`, the machine named by its hostname's
short form as mycelium names it (the `carry` action writes there
too). Each session writes `<session id>.done.json` last, whole,
once every file it names is in place:

```json
{
  "session": "<id>", "quest": "<quest>", "cwd": "~/src/app",
  "title": "...", "sessionFile": "<its file, beside it>",
  "trees": [{"path": "~/src/app", "origin": "<url>", "branch": "topic",
             "head": "<commit>", "bundle": "<file>", "needs": [...],
             "patch": "<file>"}],
  "fence": "none" | "fence" | "strict",
  "notes": [{"text": "...", "tags": [...], "source": "..."}],
  "at": "2026-12-07T12:00:00.124Z"
}
```

A session's file goes as it is up to 64 MiB and gzipped past that,
named with `.gz`, which arriving unzips. Every file but the done
file is held to the 512 MiB mycelium's share takes, a log's gzip
included, and a log longer than the 2 GiB an arrival unzips one to
is refused where it leaves. A carry refused so writes no done file,
and its session stays. Until a log is whole on the other machine
its session runs on neither, so a long log is a long wait.

Paths are within home, since the other machine's home is
elsewhere. `bundle` holds the commits no remote has and is absent
when a remote has them all; `needs` names what a remote holds that
the tree needs first, each commit with the remote branch it was on
(with no bundle, the head itself). A carry from one cloud room to
another also bundles what a remote has and the room's store lacks,
since the room it arrives on makes the tree from its own store, and
asks origin only for a branch that store lacks a needed commit of,
which the store then fetches once (a carry to any other machine is
as before,
since that machine fetches what the bundle left out): a branch
pushed since the store's image goes in the bundle, which then needs
only commits the store holds. On a room the store, not the tree,
says which branch a needed commit was on, with or without such a
bundle: the branch the store itself is on where that holds it,
since a tree is cut from it and arrives needing its view of it;
else a store branch standing at the commit; else the first of the
store's that holds it, by name, which may never have stood there.
The store's own branch holds every commit merged into it, so where
it has moved past the commit and another branch stands there, it is
named only if the commit is on its own line of first parents:
else the tree was cut from the branch standing there, and that one
is named. Only a branch of a name the tree views, or the store's
own, is named. Where no such store branch holds it, a branch of
`origin` in the tree that does: the one origin's own HEAD names
there, else one standing at the commit, else the first by name,
however that tree's git is set to list them.
Another remote's is named only where origin holds none of it,
since a tree arriving with `origin` alone could not fetch it. Where
git can't count a branch's line, the store's own is named. It
takes the leaving room's store for the other's, so a room whose
store is behind still refuses the tree until its store has caught
up. `patch` holds
every change never committed, untracked files included, made
from a copy of the tree's
index so the tree's own index and files are never touched, and is
absent when it was clean. In a sparse checkout it takes what stands
outside the patterns too, an edit to a tracked file there and a
file never added, which a plain `git add` passes over or refuses
(`--sparse`); that needs git 2.36, the first to look for a file it
is told to skip; under 2.35 the edit stays behind and its tree is
kept. By git's release notes, not run here: 2.34 knows no
`ls-files --sparse`, so a settle there keeps every tree, and an
older git knows no `add --sparse`, so no tree's changes are taken
and each is refused.
An edit to a file git is told to assume unchanged goes too, since
git is had to look at each such file once more before the add, on
one thread and asking no file monitor, either of which would vouch
for the file unread in a tree of a thousand files or more; one so
marked and then removed is not seen, and its removal stays behind.
It
can't take a file whose index entry says to skip it though it
stands, where no sparse checkout has git look for it: one a person
marked by hand in a tree that isn't sparse, or one in a tree whose
git is told to expect files outside the patterns
(`sparse.expectFilesOutsideOfPatterns`), which a carry on a cloud
room tells its own git for a tree whose sparse index keeps folders
closed. Git shows no change to one, the carry says nothing of it,
and letting the tree go keeps it and names the file. A tree on no
branch, or one gone
from the machine, is passed over, its files left where they are; one
git can't read as a tree of its own is refused; the rest still go.
A tree whose own settings name another folder as its work tree
(`core.worktree`) is refused too, before anything of it is read,
and kept where it is when let go, since git would take that
folder's files as the tree's; the git that takes a tree's changes
is told its work tree besides (`own-top.ts`).
On a cloud room, where a fenced command writes a tree's own git
settings and the carry's git runs outside every fence, each git a
carry runs in a tree is given that tree's own settings put aside
first, read as that git is asked for (`room-git.ts`, by
`own-settings.ts`): a filesystem monitor, hooks, a pager and the
like are the machine's or git's own, and a tree whose settings name
a program that can't be put aside, as a clean filter or a textconv
driver is, has no git run in it but the ones that ask only where
its head or top stands, in the words a carry asks them today, and
is refused, naming the setting to
unset, since taking its changes without the filter would carry
other changes than it holds; on no branch it is passed over as on
any machine. A fenced command there can make a
repository inside a tree too, with settings of its own, and name
its folder in the tree's index, where git starts as it reads the
tree: so each git is also told to enter no repository inside its
tree, and to say one that changed in a line whatever the tree's
`diff.submodule` says, and what such a folder holds stays behind,
which no carry takes. The folders are listed from the index that
git reads, the copy the changes are taken on included, found as
git finds it from the tree's `.git`, by a git told to fetch
nothing: with no setting put aside, one that opened a closed
folder fetched its tree by the transport the settings name. An
index that git couldn't list whole for that is one that can't be
listed, since the git after it fetches the tree and would enter a
repository the listing left out; a plain git that reads the index
whole cures it. A tree
is refused for one only
where its index can't be listed for them or a folder its sparse
index keeps closed stands in it. A tree any of whose gits wasn't
run is refused in the words of
the first, since a commit count that wasn't run would read as no
commits to bundle. Letting a carried tree go there (`pi-carry
settle`) reads it with the same git, and then removes it with a
git that isn't. This stops a setting laid and left, and doesn't
end what a fenced command chooses: a setting written between that
reading and the git it is for is not seen, nor a folder named in
the tree's own index between its listing and a git that reads it,
so a command that keeps writing either can win that turn, and one
that watches the tree's git folder, or lays a named pipe where git
reads its head, can choose it. Such a pipe holds each reading on
the caller's thread until its time runs out. Where a tree keeps a
split index, git reads all but the latest changes from the shared
index in the tree's own git folder, whatever copy it is given.
Only programs are put aside: a tree's `core.worktree` still names
the folder an `add` reads. A git that meets an object the tree
lacks still fetches it from the remote the tree names, by the
machine's own transport. Off a
room the carry's
git runs as before: the fence there keeps a repository's settings
read-only, and nothing keeps that git out of a repository inside a
tree.
A tree every record of its folder names a snapshot pinned at a
commit, whose `.git` names its entry in a checkout that is gone
and that git therefore reads no tree in, is passed over with
why: nothing of it could go, and one such snapshot kept every
other tree of its hypha from going on 8 December. That the
checkout is gone is read from the disk, since git gives up the
same way for a config it can't parse or a folder it doesn't
trust; and a git that was stopped or never started still
refuses the tree. Only the checkout's own folder being gone
counts: an entry pruned from a checkout that stands is refused
as before, since that checkout may hold a branch the snapshot
was put on. A checkout that was renamed, or whose volume is not
mounted, reads as gone, so the why names the checkout it looked
for. A snapshot git can read is carried or refused as any tree:
one put on a branch may hold commits nothing else has. One its
owner's earlier done file names a bundle or a patch of is
refused too, naming that done file and what ends it: a carry
takes its owner's earlier done file out with what it names, and
that may be the last copy of the snapshot's work on the machine.
For the same reason no carry places anything while its owner's
earlier done file names work of a pinned snapshot git reads no
tree in, whichever carry tried the tree or none: a session's own
carry is then refused whole, and the hypha's holds its trees
back, each before anything is staged where no tree it carries is
the snapshot; one that carries the snapshot stages first. Git is
what says so, asked of each such snapshot whether the carry
takes it or not, since the tree's `.git` is read here less
exactly than git reads it and a disk that can't say whether the
checkout stands says nothing of the work: one git reads holds
no carry, whatever its `.git` reads as here. Only a tree read
at the snapshot itself counts: git walks up from a folder that
holds none, and a tree above it is no tree of the snapshot's. A
git that was stopped, or never started, read nothing, so the
hold stands and its why says only to carry again. Every such
snapshot is named in the one refusal, once, however often the
done file names it. The why names the done file and the
way on, in two parts. A checkout that only moved, or isn't
mounted, is put back where it was, which loses nothing: git
reads the snapshot again. Otherwise, once the earlier carry has
arrived or its work is fetched from beside that file, a person
removes the snapshot's folder by hand, since the work tool's
release runs git in the tree and so never lets such a snapshot
go; that drops anything changed in the folder since that carry,
and the why says it is a person's to do, since an ordered carry
hands its refusal to the session as a turn. Nothing here tells
that the earlier carry arrived, so the hold stands until one of
the two is done. A folder made again at the checkout's path, as
by a fresh clone, is not the checkout: git still reads no tree
in the snapshot, so the hold stands, as it does where the disk
can't say whether the checkout is there, and the why then says
the checkout isn't known to be gone and to mend what keeps git
from reading the snapshot, or else that a person removes its
folder. The checkout's path, and the path of a tree git reads
above the snapshot, are each said in quotes, bounded, with any
quote in them made plain: the snapshot's own files choose both.
Another
owner's carry leaves the snapshot, since it takes nothing of
that done file out. A done file that can't be read names no
work, read once for the carry: one that can't be read at that
moment and can as the carry places is taken out with what it
names. A done file lies where a fenced command can write one, so
such a command can have a carry held and its why name a snapshot
of its choosing as the folder for a person to remove; the why
names the done file that says so. A snapshot whose folder is gone, or that the records
no longer pin, is weighed no more, so the next carry of its
owner takes its earlier bundle out as it does any tree's it no
longer holds. That holds as far as the carry knows its
snapshots: a session that let one go and whose process doesn't
list it as pinned places as it did before this. A session
carrying itself learns which are snapshots from the listing its
process already keeps: one whose record that listing doesn't
hold yet, as one cut by another process a moment before or
listed by code from before this, is still refused, and a
worktree record another process filed for the folder since is
not weighed. To a room the ask comes first, and judges where
the tree lies: a dead snapshot outside the places a room takes
is refused there for its place, before any of this is reached.
Where no screen takes it, having none or throwing as it is
told, and always in a host, whose screen may have nobody at it,
what stayed is said on standard error: a line a tree, each
naming the carry and its session.
`fence` is how the session's commands were fenced (its
`PI_SANDBOX`), and `notes` are its hypha's remembered facts,
which live in each machine's own memory store; older harnesses
leave both out. `at` is when the file was written, by its
writer's clock, for the node that ordered a carry to tell this
carry's done file from an earlier one's; an ordered carry says no
time before its order's steer's millisecond plus one. Nothing in
the harness reads it, and older harnesses leave it out.
`harness` names the harness the session runs (`ran`) and the one
its machine has in its place (`laid`), and is written only where
the two differ by name: on an install whose `current` has moved,
as inside the bar it gives a session to reload, and on a room,
whose seat only a start made again moves. Which of the two is
the newer isn't read. The session is told both in its
conversation before that is carried, and a host's journal is
told on one line; both are written before the carry goes, so
they say a carry is made by it, not that it went. Nothing in
the harness reads the field. The hypha's own done file holds
trees and `at` only.

`pi-carry arrive` runs on the machine the hypha went to, before
`pi --session <id>`. It waits up to ten minutes for the done file,
since the share may land late, saying `{"kind": "waiting", ...}`
each half minute. The files the done file names are given ten
minutes at the least, and where its `sizes` (bytes by file name,
which a newer harness writes) says how much is still to come, five
minutes and a minute for each MiB of it, counted from the last file
that came. It never waits past four hours, or past the time all it
lacked at first was given where that is longer (a file of 512 MiB,
the largest a share takes, is given 517 minutes), and no size is
given longer than 4 GiB would be, the most a shared folder holds;
the waiting line then carries `owed`, those bytes. A look that can't read a done file it read
before goes on by what that one named for a minute, and after
that as an arrival with no done file. Then each tree is
cloned where nothing is, or fetched where it stands with that
origin and nothing changed, given what it needs from the remotes
named, the bundle's commits, its branch at its head and its patch.
A patch that changes a file the sparse checkout leaves out is
applied through the index, which is then put back as the head has
it, since a plain apply refuses the whole patch for the file not
being there; a file the patch removes there is then unmarked, so
git shows it removed rather than left out. One line each, `{"kind": "tree", "path",
"branch", "did": "cloned" | "fetched" | "refused", "why"?}`. A
folder with another origin or changes of its own, or a branch
holding commits the carried one lacks, is refused, never written
over; a tree that already stands as carried is left as it is. One
such branch gives way: the arriving session's own, standing with
nothing uncommitted at the commit the done file of its last leaving
of this machine names, in a tree on that branch which the work
tool's records say it alone holds and this carry never arrived in,
the carry made since that leaving, no pi here running the session
and nothing working in the tree. A branch that stays says which of
these didn't hold. The commit it stood at is kept under a ref in
`refs/pi-aside/`, which the sweep of kept work takes past its days
where its git runs in that repository, and which goes sooner with a
tree given back whole at its hypha's end. The line names that ref
in `gaveWay` once the branch has moved, and the session is told of
it as the tree comes. On a
room, where a tree placed in the trees its sessions share is made
from the room's store and never written into, the tree its session
left at that place before, behind what it is carried back with,
makes way whole: it is renamed into `.pi-work/.returned` in those
trees, the carried one takes its place, the line names where it is
kept in `earlier`, a refused line too where the carried one then
couldn't be made, and a line that found another arrival's carried
tree there once the earlier one was aside; the session is told by
a steer, written as that tree came, before the records are asked
of it, and tried again as the arrival ends, so only an arrival
killed within the call that moved it tells nobody: its retry
finds the carried tree standing, or, killed before that one was
put there, an empty place it makes a tree at with no word of the
one put aside, which lies in the room's folder for those under its
place's name.
Only a tree the broker's records say a carry made and this session
alone holds, with no process and no hosted conversation working in
it and no pi here running the session by now, is put aside, so no
tree is moved from under another session or from under the session
itself; any other is refused where it stands, saying which of those
it failed. Every record of the folder is read, however it spells
the path: one must say a carry made it, and none may name another
session. That record also says, in `arrived`, which folder the
arrival made, by the disk's number for it and when it was made,
looked at before it was put in place, and the last twenty carries
that arrived in it, each by its done file's `at`. Every write of
the record keeps what it says of that as read under its lock, so a
session that takes the record up from an older copy writes none of
it back. The folder that stands there must be that one, since a path
outlives what stood at it, and the arriving carry must not be among
those, since a carry started again after the session worked in its
tree would move that work aside; a done file that says no `at`
puts aside no tree a record says an arrival made.
A tree the room's own work tool cut has no carry's record, since
its session left the room with it and comes back to it. It is put
aside too, by the same rule of who holds it and what works in it,
where the carried tree builds on it: it stands on the carried
branch at a commit the carried head has behind it, which git says
in the carried clone and never in the tree that stands there. One
committed in since it left, on another branch or none, or come
back to with nothing committed since, stays, so a first return
with only unsaved edits is still refused on the room that cut its
tree. Once it has come back, the folder that stands there is one
an arrival made, and the work tool's own record is told so as a
carry's is: which folder, and each carry that came to it. From
then on it is judged as any tree an arrival made, by the record
and never by what git says of it: a carry that came before moves
nothing, however the branch was wound back since, and a later
return with only unsaved edits has it put aside. The record stays
the work tool's, under the key it cut the tree by, though what
stands there by then is a repository of its own.
An arrival told nothing of whether a pi runs
the session, or whose session record can't be read, names no
process or names one this machine can't ask of, counts one as
running, and so does one a host's roster keeps. The roster is asked
only of a session whose record stands here: one with no record
counts as not running, whatever a roster keeps. An arrival killed
between putting its tree in place and its record leaves a record
that names the folder put aside. Where that record is a carry's
own, the session's next return there is refused until a person
moves the tree out. Where it is the work tool's, of a tree it
cut, and no carry's record names the place, the word says
nothing of the folder that stands and the tree is judged as
before any arrival, by what the carried tree builds on: the
session has its way back, and a carry the record lists still
moves nothing. A carry it doesn't list is known only by git, the
killed arrival's own among them until it is started again with
the tree still as carried, which lists it: started again once
the session has wound its branch back, it puts the tree aside,
kept whole. A record that says nothing of how its tree came, as
a first return's lost write leaves it, is told of no carry that
finds the tree as carried, so there that cost stays, and a done
file that says no `at` is asked nothing.
It costs that a return with only unsaved edits is
refused there, and that a folder made again at the place since
reads as that stale word does: on the carried branch at a commit
the carried tree builds on, it is put aside as the session's
own, kept whole. A tree an arrival made before arrivals wrote such records
stays where it stands until a person moves it out of the place.
The records read are this account's own, so a room whose
sessions keep separate state folders judges by less than that; a
second session a node seated in the same folder is seen only while
a process of it works there; and a record goes on naming a session
that was since carried on from here.
Only the folder that was judged is left put aside: it is known by
the disk's own number for it and when it was made, what the rename
moved is looked at again, and a folder that took the place in
between is moved back and the place looked at once more before the
arrival is refused. Where it couldn't be moved back, the line names
where it lies in `stranded`, never in `earlier`, and the session is
told in words of its own that a folder which isn't its tree was
moved, to tell the person. Where the machine says no making time
for a folder and gives the time it last changed instead, a folder
moved reads as another, so each tree a return there would put
aside is put back and that return refused, and nothing is lost.
Both renames of the tree put aside go through the folder its place
lies in, opened before the first and held open, never by that
folder's name: a link put above the place between the look and a
rename sends neither wherever it leads, and where the folder is a
link as it is opened nothing is moved. A folder moved back goes
into the folder it came out of, and the line says where that lies
by then where it isn't where it was. Only Linux names an open
folder as a path; elsewhere the renames go by name, and on Linux a
process that can't name its open files holds no folder, so nothing
is moved. The rename that puts the carried tree in its place goes
through that folder held the same way. A tree whose place came to
lead elsewhere as it was put in, or whose folder was moved from
there, is removed in that folder, by a removal started in it and
told the tree's name alone, never by its place's name, which would
remove whatever that leads to by then; the arrival is refused. It
isn't moved back to where arrivals make their clones, which no
fenced command reaches: what stands under its name in that folder
by then may be a folder a fenced command put there, and that is
what goes, the clone lying on under whatever name it was given.
For the moment the place stands empty between the two renames, a
reading of the records by another process drops the record of a
tree whose folder is gone, as it does one removed by hand, and the
carries that record kept go with it.
A tree put aside is kept thirty days, counted again from the last
time its own git moved, and then taken by the sweeper outside
every host as other work kept for an ended session is
(`lib/internal/carry/earlier-kept.ts`); the session is told so as
it arrives. One put aside carries no name of whose it was beyond
its place and time, so it stays past its days only while a living
hypha lists the tree at the place it was put aside from, which is
the carried session's own by then. An older carried tree isn't told from a
newer one standing there, so a session carried back with less than
it left, by a carry that hasn't arrived there, has the tree with
more put aside, whole. Each tree an
arrival made is written down in the broker's records as held by the
session, as the work tool writes one a session takes up but naming
no process, so a carry onward from here takes it; a tree with a
record keeps it and gains the session. Its record is filed under
`carried-`, its place and a print of its path, never under the name
the work tool gives a tree it cuts there: a folder's name is a done
file's word, and the tool hands whatever stands in a record under
its own name to the next session that asks for that tree. The key
spells out no more than the end of a long place, so its file's name
fits a disk's, and carries enough of the print that no done file
can be written whose tree takes another's key. So the work tool
finds no record of its own for a carried tree. Asked for the branch
one stands on among its own trees, it reads the folder as it does
any left there with no record: a git tree on that branch is handed
over as already cut, and filed under the tool's own name beside the
carry's record; anything else is refused, saying a folder stands at
the place. The
carry onward reads such a tree, as it does any room tree its
session holds, with the tree's own settings put aside (above),
since on a room a fenced command may have written them. Where two
records spell one folder two ways, as the carry's under home and
the tool's own as home's link leads, a carry takes the folder once,
under home, as a done file names a tree and where a room takes one
(`lib/internal/carry/held-once.ts`): each spelling taken for a tree
refused a carry to another room before it began, and named the
folder twice to a desk. A tree the room's own tool cut in its
shared trees has the second spelling alone, so a carry spells it
under home itself, as that link reaches it: named where it lies on
the room's disk, no session holding one could be carried to
another room. A done file written so names a pinned snapshot under
home too, which code from before this doesn't weigh as that
snapshot's last copy: so where this is undone, let each handover a
room wrote since arrive, or be fetched, first. A carried tree is
filed as cut by
`carried`, a worktree cut from a checkout here too, which the tree
sweep and the tool's release never take, and which never reads as a
tree an agent cut when a folder's trust is weighed. `release`
refuses one in a line of its own, whether git runs in it or not: its
record is what the session's return finds the tree by. It goes two
ways, neither the tool's: as its hypha is sealed on the machine it
stands on (`lib/internal/quest/workspace/carried-here.ts`), and by
the sweeper's own pass over carried trees
(`lib/core/work/carried-swept.ts`, `scripts/pi-sweep-carried-trees.ts`),
which before 18 December nothing did: 68 such trees stood then on
three cloud machines no session sat on. That pass takes a worktree
that only a carry's records name,
never a repository of its own, by `git worktree remove` in its
checkout, unforced, once every session its records name is over
(ended by the node's word, or of a hypha that is sealed, or seven
days without a live cell with no other machine keeping that session
attached), every holder its records name is proved
gone from the machine's own pid namespace, nobody works in it, and
it holds nothing its remote lacks as the sealing judges that. It
lists each tree a day before it takes it, in the sweeper's journal
and in `carried-trees-listed.json` beside the sweep's log, judges
it afresh then, the node and the hyphae asked again, under the
going mark a sweep's removal runs under, puts a tree's records back
as they read before that mark where it stays or its pass was
stopped, says each tree it keeps with why, and takes none where a record,
the node's word or the hyphae go unread; `--carried-trees=list`
lists and changes nothing. `release` refuses by any name: a folder the tool has since filed
under its own name too is still a carry's while any record of it,
by the path as written or as followed, says so. A sweep holds to
the same: a worktree its open session left idle a day is passed
over where another provider's record names its folder too, by the
folder as the disk has it, so such a folder stands however long
unused; before, the tool's own record of it let the folder go, and
the carry's record with it. It is kept apart
so because what it holds came from another
machine, and it may be the person's own checkout. Code from before
these records reads one as a tree an agent cut, so where this is
undone, remove each record whose `providerId` is `carried` from
the work tool's records folder first; and a pi that started before
this reads one so until it is started again, so a machine's pi and
hosts are started again before an arrival runs there. A tree that stood
here before the arrival gets no record, since a done file can name
any, and that holds for one an arrival made and was killed before
writing down. Where the record isn't written the tree still
arrives, and its line says so in `unheld`; the session that arrived
is steered by each such arrival, as the machine's `pi-carry`, with
up to five such trees in quotes and why, to push what it commits
there before it is carried on; the rest are in the arrival's
record. No later arrival writes that record, so a carry onward
leaves such a tree behind. Trees carried under the hypha's own id
get none. Each
note the memory store here lacks for the hypha, judged by its text,
is added, so arriving twice adds nothing. The session's file is
placed where pi finds it from its folder here, by that folder's real
path, as pi reads it however the node's shell entered it, over any
older copy, and it ends with `{"kind": "sessions", "sessions":
[{"id", "cwd"}], "fence"}`, the fence naming what the session ran
under; the node starts pi under that one, never another. It exits 1
when a tree was refused, the notes couldn't be added or nothing
came, so nothing starts half arrived, and 64 when it was asked
wrongly.

A tree is cloned from a twin, a repository near where it goes with
the same origin that is neither shallow nor partial, with
`--shared`, so it borrows the twin's objects and writes nothing
into it; its origin is then set to the carried one, and what it
needs comes from there one branch at a time. Only with no twin is
the origin cloned whole. A tree cloned here takes the sparse
checkout it left in. Each arrival writes every line it said, and
whether it came whole, to `arrivals/<session>.json` in the hypha's
scratch, since a held start's output ends with its hold. One that
isn't whole also leaves `<session>.arrival.json` beside the done
file (`{"session", "at", "whole": false, "why", "lacking",
"again"}`: each tree refused and the last failure said, the files
still lacking by name, and what a hand types to try it again, on
the machine it arrived on and as one who sees the folders its
sessions see), for the machine the session left; one that came
whole takes it away. It starts no pi, so until those words are
typed the session stands nowhere. `again` is left out where the
hypha, the machine or the session isn't a plain name, since it is
typed into a shell. Neither is done through a handover that is a
link.

`pi-carry settle` lets the old place go, on the machine the session
left. The node runs it once the arrival is confirmed and the carry
has passed the launcher's Carried day, so a Carry Back within the day
finds its trees whole. Each worktree the done file names goes, by
`git worktree remove`, which keeps its branch, only when it is on the
branch carried, at the commit carried, with uncommitted changes byte
for byte the patch that went; files git ignores go with it, as the
carry left them out. A tree holding a file git is told to pass
over, its index entry saying to skip it though it stands, is kept
and the file named, since no patch says what was written there and
removing the tree would delete it; so is one marked that way by
hand and never edited. None is looked for in a sparse checkout
whose git looks itself (git 2.36 or later, not told to expect
files outside the patterns), and a file only assumed unchanged
keeps no tree, its edit having gone with the carry. One holding
anything since keeps every tree,
named with why, as does one a live session holds by the broker's
record or any process works inside, since a hypha's sessions share
its trees, and a pi running the session here again. A tree let go
leaves the broker's records too. A
checkout of its own stays, being the person's. One line a tree,
`{"kind": "tree", "path", "did": "let go" | "gone" | "stays" |
"kept", "why"?}`, then `{"kind": "settled", "session", "let"}`. It
exits 1 when it kept them, and settling again finds each tree gone
and settles.

## What It Will Not Do

**It will not clone.** A repo known only by remote is refused,
with the missing checkout named. Cloning a heavy checkout takes ten minutes
and nobody asked for it, so a dead end that names its input beats
a surprise that spends the time.

**It will not discard your work.** `release` reads the tree first
and refuses while anything is uncommitted, using the same sentence
that guards a repoint. An untracked file counts: overwriting a
modified file is bad and recoverable, and overwriting an untracked
one is neither. A tree git won't run in can't be read, so it is
set aside whole with everything in it rather than removed, unless
something still works in it or holds a file open there, when it
stays held, as reclaim keeps one; where the machine can't say, it
moves and the answer says so. Its
branch stays, but git's entry for it, with its index and HEAD, goes
when the clone that cut it next cuts that name, or at `git worktree
prune` there. A snapshot was on no branch, so whatever was committed
in it hangs only from that entry's HEAD: give it a branch from the
clone before then. A tree whose `.git` became a repository of its
own, or a link to one inside the tree, keeps what was committed
there only in what was set aside, and the answer says so. Run no git in what was
set aside: a command in the sandbox may have written the settings and
hooks git would run. One whose `.git` names a worktree's git folder
whose repository isn't there, as when its checkout moved, stays and
is refused, since `git worktree repair`, run from that checkout, can
mend it where it is.

**It will not keep a branch trunk already has.** Releasing or
reclaiming a tree deletes its branch, and the `[branch]` section a
push wrote, when every commit on it is on the remote's trunk as last
fetched, since trunk then holds all of it. A branch with any commit
trunk lacks, pushed or not, stays, and so does one another checkout
has out. On 19 November core.nix's checkout held 5,734 local
branches and 518 KB of config from released trees, read by every git
command there, the host's presence publish among them. A branch
whose tree went before it merged goes later, when a sweep finds
trunk holding it, no tree on it and its reflog unmoved for a day.
One another branch is stacked on, or with no reflog, stays. A sweep
takes at most 500 a checkout, the next the rest, and its line names
each that went with its commit, under `branches`, so
`git branch <name> <commit>` puts one back.

**It will not record nothing.** `record` reads the tree first and
refuses when it is clean. Committing nothing succeeds at the git
level and leaves the caller believing work was saved, which is the
worst kind of success.

**It will not accept a branch name git would take but nothing else
should.** A branch called `-rf` is a valid ref and a flag to every
command that later receives it, so names are checked before git is
called rather than after, and they are refused rather than
corrected. Quietly renaming somebody's branch is worse than
declining to make it.

## What Is Not Here Yet

Stacks. `gs` tracks a stack in a way plain git cannot be asked
about, so that is a facet rather than more actions on this one.
