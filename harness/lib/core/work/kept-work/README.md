# Work Kept for Ended Sessions, Taken Back

A sweep takes an ended tree only once the work no commit, branch or
remote held has a place of its own: a commit under `refs/pi-aside/`
in the tree's repository (`../sweep-put-aside.ts`), or, for a tree
git won't read, a folder beside the trees set aside holding every
file its checkout didn't write (`../set-aside/`). Here is the rule
by which each of those goes in its turn, and the listing of each.
A release asked of a tree holding uncommitted work makes such a
commit too, and notes its repository the same way
(`extensions/work-integration/tools/release-aside.ts`).

Each is kept thirty days from its making, then taken by the sweeper
outside every host, a few a run. It stays past its days while a
hypha it was kept for has a living session on this machine, and
where that can't be read whole. Nothing taken here can be put back:
a ref's commit stands in its repository only until git's own
collection prunes it. So each taking is said in the sweep's log and
its runner's journal by name, with the commit or the size it had,
and a machine takes nothing until a run of it has named a thing
that would go: that run takes none, and the run after takes it.
So does its first run after a week with none, and so does the
first run to read a repository's refs.

- `goes.ts`: the rule: which things are past their days, what keeps
  one all the same, how many a run takes, and what it says of each.
- `aside-refs.ts`: the refs under `refs/pi-aside/`, read from the
  repositories a note names, and the notes: one written at each
  putting aside, and those of the refs made before the notes were,
  read once from the sweep's log.
- `moved-out.ts`: the folders of what trees set aside held that was
  no checkout's, each with what keeps it a run more.

A room's trees put aside for a session carried back go by the same
rule, listed by `lib/internal/carry/earlier-kept.ts`.

The numbers they go by are rows of `../sweep-numbers.ts`. Which
hyphae have a living session is read for them by
`extensions/quest-workflow/sessions/living-hyphae.ts`, and they are
given this machine's folders and git by
`extensions/work-integration/sweep-kept-work.ts`.
