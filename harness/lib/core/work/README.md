# Core's Work

The working layer: branches, commits, trees and stacks. Reviewing
a change is `lib/core/review`'s job; working on one is this
module's. It is not called git because git is one way to do it,
and on a stacked workflow the backend that tracks the stack knows
what git can't be asked. The files at the top hold the broker that
hands out trees and takes them back, choosing the provider that
cuts one, and the commits, rebases and stacks worked on in them.
`index.ts` is the whole surface.

Many entries because each is one verb or one sweep over the single
tree record the broker keeps, and each changes for its own reason;
the eighteen sweep files, which share the most, are the first to go to
a folder of their own.

## A Record Before Its Tree

A tree is written down before it is cut, where its provider says where
it will stand (`willStandAt`), marked as being cut, and the mark goes
once the provider answers (`cut-afresh.ts`). A cut that throws clears
the record unless it left something standing; a cut that was killed
leaves it, so the next ask has the provider finish the tree and a
sweep judges it as any other. A provider that can't say where is
written down after its cut, as every provider once was.

A record whose path doesn't read is its provider's to judge
(`stands`), asked through the memory the session's broker keeps
(`standsBy`, `being-cut.ts`). Only its word that the tree is gone drops
the record. A provider without the method is asked of the folder
alone, and a record nobody can speak for, its provider not loaded or
its folder unreadable, stays on disk and out of every listing.

## A Repo Named by Its Key Alone

A request whose repo names no checkout is cut from the one the
machine keeps of it (`kept-checkout.ts`): the git provider is told
the folders the machine's settings name as homes of repositories,
walks them only then, and takes a checkout as the repository's by
its origin's URL, read from git's config with no git run, never by
its folder's name. The remote compared is the one the request
names, else the one its key spells, as `github:owner/repo` does.
Nothing is cloned: with no checkout kept, the refusal says the
clone and the `work` call that then cuts the tree, and a key that
spells no remote is refused with that call and a checkout to name:
one under a home of repositories that stands, each named, or the
word that none stands.

## A Cut Asked Before It Is Made

The git provider takes a question to ask of a cut (`cutRefused`),
with the checkout, the folder the tree would lie in and whether it
is a snapshot. It asks once a standing tree has been handed over
and before any fetch or cut, and a refusal is thrown as it was
given, with nothing checked out. The work tool answers it with
the rule pi's git is held to in a tree
(`lib/internal/sandbox/cut-asked.ts`), so no tree is cut that
`record`, `status` and `push` would each then be refused in. A
provider given no question cuts as before.

## Hosted Holders

Tree memory records the calling conversation's session owner in a host,
not just its pid. B sees A as another holder even when both run in one
process, and releasing A removes only A's claim. Liveness checks consult
the host's open-conversation list after confirming its process identity,
using kernel ticks where available so suspend cannot retire a live hold.
Plain pi retains its existing process holders.

A session outlives its process, so `reownSession` names the process a
session runs in now on every record with an owner naming the session.
It drops the session's earlier entry and any holder whose process has
gone, and keeps every other holder. A tree that lists the session only
as the runner of the subagent that cut it is left to that subagent.

A plain pi's row names no conversation, so `reownSession` leaves
it; it says the session it ran instead, as `ran`. A session started
anew in another pid namespace, as a fence's is, can't see the pi it
ran in before ended, and `holders.ts` reads a row that says its own
session, started before it and not seen running, as no other
holder. Whoever makes the memory says which session is its
conversation's own, as `own` beside `sessions`, and may hear of
each row so set aside, as `aside`.

A holder in a fence is seen only from the machine's own pid
namespace, so `endRowsSeenGone` (`rows-ended.ts`), run there alone,
writes on each row whose process it sees gone that it ended, and
the row stays. A reader in a fence takes that word only of a
process it can't see (`standingOf` in
`lib/internal/process-ticks.ts`). `tree-record-file.ts` names the
file a tree's record is kept in, for both.

## The Work Section

The package config's `work` section keys three things by a checkout's
common git folder, taken by its real path with no trailing slash
(`byGitFolder` in `fetch-rule-config.ts`):

- `fetches`: how its fetches are made, from a prefetch or behind a
  command taking the fetch's turn (`fetch-rules.ts`).
- `pushChecks`: a check run in the tree before each push, as
  `{"run": "<shell text>", "seconds": 300}`, `seconds` optional
  (300, at most 900) (`push-checks.ts`). `publish.ts` runs it unless
  the remote's ref already holds what is pushed, and a check that
  fails or runs past its time refuses the push, naming the check,
  how it ended, how to rerun it and its last 40 lines.
- `pushRoads`: a command that carries each push in place of git's
  own, written and bounded as a push check is (`push-road.ts`).
  `publish.ts` runs it after the check, as `<run> <tree> <branch>`;
  it exits 0 once the remote holds the commit and 10 where the
  remote refused, and where it fails any other way git pushes and
  the answer says so.

A push stopped on this machine, as a hook run before the push stops
one, has the remote asked for its trunk's tip (`trunk-held.ts`).
Where the tree lacks that commit the trunk is fetched and
`publish.ts` pushes once more, since such a hook may read the
trunk's own merges as the branch's until the tree holds the tip. A
checkout with a `fetches` rule is never fetched so. What the
checkout keeps of a published branch, its fetch refspec and its
tracking ref, is `publish-tracking.ts`.

A snapshot's commit that this machine's git can't fetch, because
the repository's host refuses the machine by its address, is asked
of the machine that made this one (`snapshot-home.ts`): its node is
asked for the act `commit-carry` with the commit's page, that
machine's program fetches the one commit at depth one and leaves
its bundle for its node to send (`snapshot-at-home.ts`), and what
lands in the asking session's hypha's scratch is checked against
the bytes and the sum the act answered, then laid in a bare store a
snapshot is cut from.

Beside those it holds one switch, `nodeWordFrees`, which only as
`true` lets the node's word take a claimed tree outright
(`node-frees-config.ts`); the sweep's notes in
`extensions/work-integration/README.md` say why it is off by default.
It guards that take alone: off or on, a sweep that paces its removals
puts a claimed tree's work aside under a ref by the node's whole word
(`sweep.ts`).
With it on, a tree the node says `lesser` counts as spent only once
its caller's `leftUnseen` finds no sign of a session of it having
left alive (`node-frees.ts`): one look (`unseenLook`) for a sweep's
first pass over every tree, and an ask afresh as each tree goes.

A sweep that paces its removals also counts, and only counts, the
claimed trees every node says nothing of by what this machine itself
holds of their sessions (`unknown-here.ts`): read as the run ends,
for a bounded time, with no tree taken and no keep changed by it.

An entry written wrong is left out, and that checkout fetches and
pushes as it always did. `extensions/work-integration/README.md`
says why each exists and shows the section written out.

## Trees a Carry Brought

A tree a carry's arrival made is filed as cut by `carried`, no
provider's, so the tree sweep and `release` pass it by. The
sweeper's own pass takes it (`carried-swept.ts`, judging each by
`carried-judged.ts`) once every session its records name is over, by
the node's word or by its hypha's end, every holder they name is
proved gone and nobody works in it: a worktree only, one that only
a carry's records name, by `git worktree remove`, its records
marked going while git runs. One that holds nothing its remote
lacks goes unforced. One that holds changes nobody committed, files
never added or commits its HEAD reaches that no remote has goes
keep-first, since no session is left to push them: that work is put
aside as a commit under `refs/pi-aside/` in its checkout by the
tree sweep's own keep (`sweep-put-aside.ts`), its checkout noted
first as one that holds kept work, read back there and said with
its ref before the tree is touched. The tree is then looked at once
more and only then removed: unforced where the keep holds no file
of it, told to be where it does. Where its checkout can't be
noted, the work can't be kept so, a file of the tree changed since
its first listing or since the keep, or git won't remove it, the
tree stands with its index as it was, and a pass a day on keeps
its work afresh. Each git of the pass is held to start no program
the tree or its checkout names (`carried-own-git.ts`), since the
pass runs outside every fence in trees a fenced session wrote. As a
tree is about to go the node and the hyphae are asked of it again,
and a record written since the pass began keeps it. One that stays
has its records put back as they read before the mark, as has one
whose pass was stopped as it removed it, with the index a keep of
its work had staged, by the next pass. It lists
before it takes. `listed-first.ts` keeps the list such a pass
writes of what it would take, and holds each tree a day from its
first listing; the pass over ended hyphae's trees keeps its own by
the same file's helpers.

## Folders

- `providers/`: the providers this package ships to cut trees.
  `git.ts` is the general case, a git worktree of a checkout on
  disk, so the broker works before anything else registers; a
  downstream provider that knows a repo is more specific and wins.
- `kept-work/`: when the work kept for an ended session goes (a
  ref under `refs/pi-aside/`, a folder moved out of a tree set
  aside): thirty days from its making, and the listing of each.
- `set-aside/`: what a sweep counts of the trees set aside whole,
  the read with no git by which it takes one back, and the folders
  in the work state folder that the harness never wrote.
