# What the Guardians Decide With

Two things live here. The first is what the commit, history, PR and
issue guardians decide with: commit message parsing and format
rules, the destructive git commands, and the glue that runs the
prose, section, title and redirect gates against a signature store.
The second is how the production cloud guard reads a command:
`production-cloud-gate.ts` and each `cloud-*.ts` beside it find a
cloud call in a shell's words, a script file or an HTTP request, and
say whether it reaches a production project and whether what it does
there is grave. What the guard does with that reading, and what it
misses, is in
[its extension's README](../../../../extensions/production-cloud-guardian/README.md).

Many entries because the cloud guard's reader is one program split
into a file for each thing it reads (a shell's words, a script,
curl, wget, kubectl, SQL), and those files import one another and
the gate that judges with them, so they stay beside it.

## Before a Head Loosens the Production Cloud Guard

A head loosens the guard when it lets through a call, an account, a
project or an address the guard refuses today. Such a head goes to
its merge gate only after the risk desk's read of it is said to its
writer. No other head in this package waits on a read. This one
does, because the person's word is that nothing risks production
systems, and a guard loosened by a slip is found only after the
call is made.

Five terms keep that wait from becoming a queue:

- **(a) The writer asks.** The writer sends the head to the risk
  desk as a question, by address, with the whole sha, what it opens
  in one sentence and the diff's guard lines. A question it is,
  since a finding starts no turn in an idle cell.
- **(b) The read is a fact, never a yes.** With no finding ranked
  high in it, the head goes to the gate on the writer's own word,
  in that minute.
- **(c) A finding ranked high stops the head.** The risk desk takes
  it to the person's steward in its minute, with what breaks, and
  only the steward's word or the person's moves the head.
- **(d) Thirty minutes with no read.** The writer then asks the
  person's steward by question, and the steward reads the guard
  lines itself, so the desk's absence holds nothing for long.
- **(e) A head that only narrows asks nobody.** Neither does one
  that touches the guard's tests alone.

The risk desk is the cell that reads each head on the fence, the
guards and where a token may go, and records its risk. The person's
steward is the cell that keeps the person's work system and speaks
for it. Neither is named here by address, since an address ends with
its cell: `mesh_send` with `to` set to `need`, and `about` saying
which of the two is wanted, finds the live one.
