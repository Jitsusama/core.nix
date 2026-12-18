# Hypha Library

Everything behind the hypha tool that isn't the tool itself, grouped by
what changes together:

- `documents/`: a hypha file's format, read and edited: front matter,
  the README's projections, body edits, and the Journey.
- `creation/`: making a hypha: its id, its first body, and what a URL
  seeds it with.
- `discovery/`: finding hyphae across the tree: the walk, its memo, who
  mentions whom, which hypha a folder belongs to, and the table of
  contents.
- `fields/`: changing a hypha's fields: the one journalled way to write
  them, reorders and reparents, the fields the workflow owns, the event
  said when a hypha or document is concluded or retired, and what a
  hypha takes from those above it.
- `workspace/`: where a hypha's work sits on disk: its trees, its
  scratch here and elsewhere, what it holds, and the git checks the write
  gate makes.
- `sessions/`: which pi sessions are open, on which hypha, alive or not,
  and what each is doing and is told first.
- `reopening/`: putting sessions and their windows back after a restart,
  a boot's end or another machine's.
- `re-id/`: giving an ended hypha its new long id, `HYPH-` where it
  was `QEST-`, with every mention of it in its own record.

Ten files stay at the top. `io.ts` (atomic writes and the hypha lock),
`dates.ts` and `status.ts` serve most of the folders. `lock-folder.ts`
names the hypha lock folder in the login's runtime folder and judges
it, for the lock and for the fence, which binds it through.
`write-journal.ts` is the journal of hypha writes `io.ts` keeps beside
the locks, which every host's discovery reads on from. `discovery-seed.ts`
stays because it keys its seed on a hash of every module under its own
folder, so a change to the parser anywhere here drops the seed.
`share-asked.ts` asks a cloud room's node to share a hypha with the
machine that made the room, once, and reads what it answered: a create
asks it of the hypha it made, and a look at a file of the hypha whose
record keeps the file. `group-read.ts` gives a shared record's group its
read of what a session's own shell laid under the attachments without
it, which the record watch calls after each call. `seal-yes.ts` says
what a yes to a close held for the person's word would be a yes to,
and what refuses the close in a rehearsal, where nobody is asked.
`rehearsal-apart.ts` holds a rehearsal to the hyphae its session
germinated: what refuses an act of the tool on any other, how its
sprout reads a seed's link, whether a hypha it has loaded is put
down and what it is told then, and the log entry that keeps what a
session germinated.
