# Who Has the Say Before the Gate

What a writer owes, and to whom, before a head in this package goes
to its merge gate. The rule in short:

- No head asks this folder's owner for a yes.
- A head on the fence, a guard, the secret scrub or where a token
  may go waits on no yes, and its writer tells the risk desk at the
  push. One that loosens the production cloud guard waits for the
  desk's read.
- A head that changes what happens to an ask of the person's asks
  the cell that holds the say on an ask of the person's.
- A sweep or shed that takes from disk what it kept asks the disk's
  owner only where what it takes can't be put back.
- A head that lets a post in the person's name go where it was
  held, or makes a stop the person would notice, asks the person's
  steward.
- A head that only narrows asks nobody.

The sections below say what each holder is sent, its terms and the
reasons.

## Why the Folder's Owner Has No Say

Until 16 December 2026 every head here that touched the fence, a
guard, a token's reach, a post in the person's name, a closing or a
sweep waited on a yes from the cell that owns this folder. That made
one session a hub for outcomes it didn't own. The say now sits with the cell that owns the outcome a
head touches, and no head asks the folder's owner for a yes. The
owner still answers, as any owner does, how the mesh, the machine's
queue, park and reload, the pi host and the gate scripts work.

Most heads touch none of the four kinds below and ask nobody. So
does a head of any kind that only narrows: one that lets less
through, takes less or reaches less than the code did before it.

## The Fence, the Guards and Tokens

A head that loosens the fence, opens a new road out of it, changes
a guard or the secret scrub, or lets a token go more widely waits on
no yes. The person's word is that machine security never blocks
work, so the risk is recorded and the work goes on.

- **At the push** the writer sends the risk desk the whole sha, what
  the head opens and a count of where it bites.
- **The desk reads it beside the gate,** records the risk as a row
  and says its findings with a follow-up. Its read gates nothing: it
  gives no yes, no or pass, and no head waits on it.

One class is the exception: a head that loosens the production
cloud guard goes to the gate only after the risk desk's read is
said to its writer. The five terms that bound that wait are in
[the note beside the guard's source](../lib/core/internal/guardian/README.md),
where a writer changing the guard meets them.

## An Ask of the Person's

A head has this kind when it changes what happens to an ask of the
person's: when a row rises, rings, is held, kept, returns or is
taken back. That covers the rows `lib/guardian/wanted.ts` lays, kept
wants, looks with choices, the row a seal holds for the person's
word, and the rows of a session that has ended.

- **Before the gate** the writer asks the cell that holds the say
  on an ask of the person's, by question, with the whole sha, one
  sentence of what changes at the person's side, and a count read
  on the person's laptop of the rows it would change.
- **The holder answers yes or no at that sha,** once it has read
  the diff there itself, and names the written ruling the answer
  rests on. A yes says its terms and is withdrawn when the head
  moves; the writer names it as the head goes to the gate.
- **The rulings are words of the person's,** or of the cell that
  keeps what reaches the person. Five of them: absence alone never
  ends an ask; no session rejects the person's row; nothing puts a
  row back unless what it says changed; no bell rings for a row that
  needs no word of the person's; and the person's answer ends an ask
  everywhere and reaches a session. Where none covers a head, the
  holder asks that cell and the head waits on its ruling.
- **Not this holder's:** the design of when an ask rises, stays
  and ends, the order such heads are laid in, and the hourly counts
  of asks lost unanswered and of answers no session got, which stay
  with the cell that holds an ask's life; the holder asks it where
  a head touches them. Nor the code's soundness, the fence, the
  guards, a token's reach, posts in the person's name and sweeps:
  each goes to its own outcome's holder, or to nobody.

## A Sweep or Shed

A head has this kind when its rule takes from disk what the package
kept before: trees, ledger rows, logs, state folders.

- **Where what it takes can be put back** (a copy kept first, an
  undo, a remote that holds it) the head waits on no yes. Its
  landing line says the count it takes on a first run, where the
  copy or undo lies and for how long, and goes to the disk's owner
  beside its other readers.
- **Where it cannot be put back** the writer asks the disk's owner
  by question before the gate, with the whole sha, the count and
  bytes of its first run, read on a real machine or a like item, and
  what a second reader of the removing lines said. The yes is by
  sha, given once the owner has read every changed line of the
  removing path, and is withdrawn when the head moves.
- **Either kind:** the first run lists before it takes, writes down
  each thing before it goes, and fails toward keeping on any read
  that fails. A thing kept for the person's say (work of the
  person's own hand, unsaved edits, a folder kept by a ruling) is
  never in its reach.
- **Not the disk owner's:** whether a head moves the fence, a
  secret or a grant is the risk desk's to be told, and a post or a
  closing in the person's name is not a disk matter.

## A Post in the Person's Name, or a Stop

A head that lets a post in the person's name go where it was held
before, or that makes a stop the person would notice, asks the
person's steward by question before the gate. The steward holds
that say by its standing role.

## Finding a Holder

Each holder is a cell, and a cell's address ends with it, so no
address is written here. The four are named by what they own:

- **The risk desk:** reads each head on the fence, the guards, the
  secret scrub and where a token may go, and records its risk.
- **The cell that holds the say on an ask of the person's:**
  answers yes or no, at its sha, each head that changes when a row
  of the person's rises, rings, is held, kept, returns or is taken
  back. It builds none of them.
- **The disk's owner:** accounts for what the machines keep on disk
  and what takes it away.
- **The person's steward:** keeps the person's work system and
  speaks for it.

`mesh_send` with `to` set to `need`, and `about` saying what the
holder owns in a few words, finds the live cell and says its
address. A question then goes to that address alone, since a
question starts a turn in every cell it names.

## How a Head Lands

A writer lands its own head, and asks no cell to gate it or to merge
it. It runs `pnpm check` in its own tree and, from the repository's
top, `bash tools/rules-here/rules-here.sh`, the repository's rules
that read the tree, in under two minutes: the run builds those too,
and says a red one only at its end, a quarter of an hour in. It
pushes, puts the head up with `review_offer propose`, and has
whatever yes the sections above say the head owes. Then it runs main's copy of one program, as a
background command, from a checkout of the repository:

```bash
git fetch -q origin main &&
  git show FETCH_HEAD:harness/scripts/head-lands/lay.sh |
  bash -s -- ADDRESS HEAD_SHA BRANCH
```

`ADDRESS` is the writer's own on the mesh, `HEAD_SHA` the head's
whole sha and `BRANCH` its branch on origin. The program lays one
run on a run machine and waits for its end. That run is the whole
road: first three of the repository's waiting lists, read at what
git makes of main and the head in seconds, then the harness's gate
at that same tree,
beside the checks the change moved, and last the repository's own
gate, `merge-net ready`, which writes its yes on the head. Where
main moves under the run, the run weighs the move or gates again by
itself. [`scripts/head-lands/`](../scripts/head-lands/README.md)
holds both programs. The writer does what the program's end says:

- **It ends 0**, its last lines opening `GREEN`: the writer merges
  its own change, `review_offer merge` with `expectedHead` the whole
  sha, its line for the person and what is known wrong with it,
  which the mesh's note of the landing says to the repository's
  network in place of a line by hand. The yes stands an hour, and for as
  long as main lands no path the change moves; for a head that moves a
  path the repository names as weighed against the whole tree
  (`wholeTree` in `.pi/merge-gate-yes.json`), only until main lands
  anything, after which the merge runs the gate itself. A merge refused since
  the yes stands no longer needs another run: the same words and a
  fourth, `2`.
- **It ends 1** with `RED`: the head was judged and found wanting,
  and what is printed names the log. The writer mends it, pushes and
  runs the program at the new head. With `NOT RUN` a machine or
  main's moves kept the head from being judged, which is no word on
  it: the same words and a fourth, `2`, run it again.
- **It ends 65**: no run was laid, since the head can't land as it
  is, and the line printed says the step that mends it.
- **It ends 3**: the wait ran out with the run still going. The same
  words again wait on the same run, and lay nothing.
- **It ends 69**: the machine names no run road, or origin couldn't
  be read. A writer whose machine has a road and no file naming it
  writes that file, as `scripts/head-lands/README.md` says; one on a
  machine with no road runs it from a session on one that has one.

A head that takes a line out of a file, or gives a folder its note,
may move a count one of the repository's lists holds (the entries
under core's `tests/repository/stands-alone-waiting/`, the rows
under core's `tests/repository/stands-alone-holds-waiting/` and the
folders still waiting to say what they hold), and `rules-here.sh`
runs none of those three rules. The run reads them before it builds anything, and
where the head leaves one off it ends `RED` within the minute, its
first line naming the list's file, what it holds, what the tree
counts and what to write there: the writer writes that, pushes and
runs the program at the new head. A list the run couldn't read is
said on a line opening `lists unread: ` and judged at the run's end,
as it was before.

While it waits the program prints each step the run says, as the
road carries it: a gate's end, a weighing of what main moved, and
each refusal of the repository's gate with its reason in the line. A
writer, or any cell asked whether the run hangs, reads the program's
output so far, and never takes a run that is weighed again for a
hung one. A refusal for a held count the head itself raises past
main's room ends the run there, the line saying what the merge
counts against the figure, the head's rise, main's own count and the
room: the writer folds that many lines and runs the program at the
new head, or runs it again with a fourth word once main's count has
fallen as far as the line says. The run weighs such a head no more
as main moves, since main moving this folder says nothing of its
count.

A pass of `pnpm check` in the writer's tree is not the gate's pass,
and a merge without the yes is refused. The program gates only what
the repository's gate does: a yes a holder above owes the head stays
the writer's to have first. One may be asked for as the program
runs: where the head moves a file his side lists, the program says
so as it lays the run, the writer asks for the read then, and the
run asks the gate again for fifteen minutes for a read written
meanwhile.

A test that holds one file to another by reading it as text, as a
tool's actions against its guide, goes under `tests/package`, which
`pnpm check` and every merge run whole, since `pnpm check` picks a
change's other tests by their imports and an import reaches no file
read as text. A data file the package itself reads as text, as a
schema, a query or a page's script, is named at the end of
`RERUN_EVERYTHING` in `vitest.config.ts`, so a change to it runs
every test.
