# There

The keeping machine's side of a close asked from another machine: what
the program `scripts/pi-hypha-close-at-home.ts` does when its
machine's node runs the act `hypha-close` for a session elsewhere.
Nothing here is loaded by a session; the asking side is
`../close-asked.ts`.

- `wire.ts`: what crosses, read by both ends: the act's name, the ask
  (which hypha, which close, why, and whether to change nothing), the
  answer, and how the program ends. Who asks is never in it.
- `judged.ts`: whether this machine closes the hypha, from what it
  alone holds, and the words of each no.
- `closed.ts`: the close itself, its undo, and the line each writes
  in the hypha's log.
- `here.ts`: this machine as the program reads it: its hyphae, the
  rows its sessions keep, who extends what, what waits on the person,
  and a scratch's size. The program loads it only once it has bound
  pi's packages to the machine's own pi, since the logs are read as a
  session reads them, by code that loads pi, and the harness's install
  carries none.

## Who May Close

The node hands the program the address it proved of the session that
asks, as the act's last word. The program closes only where the
hypha's record names that address as its asker, by its own `asker`
line or the hypha that leads it, and never where the record names the
person, names its asker only by a `split-from` line, or marks the
hypha a steward. A cell that is not the asker is refused, and told
who is.

It then refuses whatever a session here would hold for the person or
is still using: a row a session here keeps over the close, a session
here that still extends the hypha, anything waiting on the person for
it, a line of theirs with no finished reply in one of its sessions,
a session whose log this machine can't read, and, for an autolyse, a
record that is not whole. A refusal lays no row and changes nothing.

This is narrower than a close by id asked on the machine itself,
which also closes a hypha with nothing left open whoever asks.

## What It Changes

A close seals the record as a close by id does: the status, the
priority, the stages of its documents and a Journey entry. It removes
nothing. The scratch stands where it was, with its size said, so the
undo the same cell asks puts back the status and the priority and
finds the scratch as it left it; the machine's own keepers of its
disk take an ended hypha's scratch later, by their own rules. It
closes no draft the hypha proposed and prunes no tree.

## Known Wrong

- The act's command must name the machine's pi in `PI_PACKAGE_DIR`.
  Without it the program closes nothing and says so.
- Over a link the address is the asking machine's node's word, so a
  node that lies closes a hypha for the cell it names. The same
  address undoes it.
- The undo does not put back the stages of the documents the close
  ended, as no undo does.
- Reading the logs says, beside the README, what a log here held of
  a session listed detached, on a dry run too.
