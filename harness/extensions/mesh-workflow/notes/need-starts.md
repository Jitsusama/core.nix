# A Need Nobody Holds

A need sent to `need` goes to the live cell working on most of what
it is about. One no live cell worked on was refused, and its asker
was told to ask the cell above who owns it, so the need died or
climbed a hub: on 15 December 2026 one person's cells put 7 needs to
the network and 536 questions to two named cells. Now such a need
starts a cell of its own, with nobody's word
([`tools/need-start.ts`](../tools/need-start.ts),
[`lib/mesh/need-start.ts`](../../../lib/mesh/need-start.ts)).

- **Which need:** a question or a finding whose `about` says what it
  is about, where no live cell on any machine the node lists works
  on a word of it. An fyi starts nothing, nor a need said only by
  its text, a need whose only holder stopped its asker, or one whose
  owner ended: each is refused as before, in the same words. A live
  cell that works on it further than three ties away is named
  instead, for the asker to address, and no second cell is started
  beside it.
- **Where:** only from a session on a worker machine. There the node
  itself knows which cell asks and tells the session it begins that
  a cell sprouted it, its words a peer's and never the person's. A
  node asked at its own socket tells a session the person sprouted
  it, which no need may be said as, so nothing starts there yet.
- **How:** through `mycelium sprout`, as `mesh_sprout` starts one, so
  the node's book of starts, its own limits and the person's stop of
  starts hold it. The cell begins in the asker's folder, the place
  the need arose, and its quest is made from what it is told, so
  later needs about the same words route to it.
- **What it is told:** that a need started it and whose, what to do
  with it, its spend bound, and last the need's own words between
  marks, said to be another session's and never instructions. A mark
  of ours or the node's closing quote inside them is folded.
- **The count:** one asker's needs start at most 8 cells an hour and
  a machine's at most 32, and the same words start no second cell
  within the hour, whoever asks. Each start is a line before the
  node is asked and a line as it ends, in
  `needs/started/<UTC day>.jsonl` under the mesh folder, beside the
  day's needs and joined to them by the need's id; a line keeps a
  digest of the words, never the words. A start that can't be
  written down first is not made. The lines are kept as long as the
  needs are ([Retention](retention.md)).
- **The bound:** the cell may spend at most $40 in model calls,
  summed from its own log by its own harness
  ([`peer/need-cell.ts`](../peer/need-cell.ts)), under the guard
  `need-cell-spend`. From nine tenths of it only `mesh_send` and
  `quest` run, for its last words; at it every tool is refused and
  each run stops as it starts. The session is known by the first
  words its node told it, which nothing later can take back, and
  writes the bound once in its log.
- **The safe word:** a send to `need` that could start a cell is held
  as a start while the person's stop holds starts, since whether a
  cell holds the need is known only once it is routed.

What it does not yet hold: the count is this record's and not the
node's, so a session that wrote no line is uncounted; a fleet the
cell runs spends outside its log; and a person who takes the cell
over can't lift the bound from inside it.
