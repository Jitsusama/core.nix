# Carry Test Helpers

What the carry tests share: two homes, one per machine, a bare origin
outside both, and clones of it with commits no remote has, changes never
committed and files never added, all through real git.

- `machines.ts`: the homes, the origin, its clones and commits.
- `start.ts`: a checkout a session was started in, files written
  into it and a moment to weigh them by, for the tests of what a
  carry takes of the files never added there.
- `gitleaks.ts`: a stand-in for gitleaks that a case writes, and the
  lines of one that reports as gitleaks does, for the tests of what
  a carry reads for a credential.
- `fenced-said.ts`: runs stood in for the ones a carry makes inside
  its session's fence, the checkout they are asked of and a pack as
  one writes it, for the tests of what a carry takes of a fenced read
  and a fenced pack.
- `fenced.ts`: a hypha's scratch in a home of its own, and a program
  written there and run in the agent fence, as a node's run of the
  hypha is, or as the account itself, for the tests of what a carry's programs write
  where the harness's state can't be written.
- `branches.ts`: a checkout of its own with other local branches,
  pushed and not, and the handover folder its carry writes into, for
  the tests of what a carry takes of them.
- `bundled.ts`: a checkout with commits past origin's main, the tree
  they arrive in, the bundle a carry writes of them and one whose pack
  leaves something out, for the tests of taking a tree's bundle.
- `parked-here.ts`: a session's park on this machine, for the tests
  of what is read of one where a log's use is asked.
- `arriving.ts`: a session carried into a handover and arrived on the
  other machine, for the tests of arriving, and what a machine hands
  an arrival with the steers that wait on its session.
- `left-scratch.ts`: a scratch whose one session was carried away,
  its carry's done file and what the landing's node hands of it, for
  the tests of what the machine it left lets go of that scratch.
- `scratch-left.ts`: the scratch a carried session leaves, what its
  done file and its arrival say of it, and an arrival that keeps what
  it was told of the scratch, for the tests of a scratch going with a
  carried session, in a plain archive and a gzipped one.
- `sent-ahead.ts`: a scratch on the machine a session runs on and
  the same hypha's where it would land, the passes sent ahead of its
  carry brought between them and laid, and its last pass packed and
  placed, for the tests of a scratch sent ahead.
- `came-without.ts`: a session recorded as come on without its
  scratch's archive, the archive packed and held back until a test
  lands it, for the tests of what lays one late.
- `rolled-arrival.ts`: a session carried on a rolled log and arrived,
  its whole log held back until a test lands it, for the tests of
  what lays that log.
- `laid-from.ts`: such a session with its scratch laid from the
  archive, which stands beside its done file, for the tests of what
  takes that archive away.
- `resting.ts`: a hypha resting on a machine and its carry, for the
  tests of what `pi-carry` carries once its sessions have carried
  their own.
- `room.ts`: a room to arrive on, with the trees its sessions share,
  its store of the origin and its folder for arriving trees; origin is
  moved away while an arrival there runs, so anything asked of it
  fails.
- `settling.ts`: one session's carry away and the settle of it, and a
  room holding a tree a hypha cut, for the tests of what a settle
  lets go beyond a worktree.
- `placed.ts`: a hypha's own tree cut in a checkout's hidden folder
  of trees and its session's carry away, which names it at a place
  of its own, for the tests of what that machine's settle lets go.
- `came-back.ts`: such a session landed on a second machine and
  carried back from it, and its arrival on the cloud room it left,
  for the tests of what a way back does with the tree left there.
- `ended.ts`: a machine holding an ended hypha's scratch and one ask
  to shed it, for the tests of what `pi-carry shed` takes of a scratch
  and of a temporary folder apart from it.
- `room-carry.ts`: a tree seated on such a room, its origin's
  branches moved elsewhere, and its carry away, for the tests of what
  a carry from a room brings and names.
