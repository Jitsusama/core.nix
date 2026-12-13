# Change Reads

How another package tells the change reader
(`extensions/change-read-interceptor`) which calls read the state of
one host's changes, so a session's second read of a change is taken
as a wait and the machine's node watches the change instead.

- `host.ts`: the contract. A host is an id and two functions, which
  changes a call reads and which read a unit of the node's names. It
  registers over pi's bus, so it imports nothing of the reader's and
  either may load first.
- `hosts.ts`: the list of hosts one load of the reader asks, its own
  first, and what it takes of what they answer: a read in the shape
  the node names a change in, under a label of plain letters, named
  back the same by the host that told it.
- `asked.ts`: whether a `view` or a `checks` of a change asks for
  what a watch tells, for the hosts whose tools take `gh pr`'s verbs,
  and what ends a word of a command, what ends a change's number and
  where a program's name starts, so each is read whole or not at
  all.
- `index.ts`: what the package exports as `./change-reads`.

A host registers as its extension loads and answers at once. A watch
a move carried is taken up once, when a session's extensions have
loaded, so a host that registers later finds that watch ended.
