# A Need Sent On

A need reaches a cell by words its name, repository and subjects
share with what the need is about, and one shared word is enough. On
16 December 2026 five needs one cell put to the network in half an
hour each reached a live cell that answered «not mine», four of them
by a single word, and three more from another cell did the same.
Each cost its asker a second send, to a name it first had to learn
from the cell that was not the holder. Now the cell a need reached
says so with one word of `mesh_send`, and the need goes on by itself
([`extensions/mesh-workflow/tools/need-sent-on.ts`](../tools/need-sent-on.ts),
[`lib/mesh/need-onward.ts`](../../../lib/mesh/need-onward.ts)).

- **What a need's message carries:** in its `omni`, under `need`
  with the schema `omni.need/1`: the need's id, the words it is
  about, the words the cell it reached was found by, the cells
  that already said it is none of theirs, and the first of those it
  reached by one word alone, with the word. The cell it reached reads,
  under the need's words, that it came by those words and not by its
  name, and how to send it on.
- **Saying it is not yours:** `mesh_send` with `re` naming the
  need's message and `notMine` naming the cell that holds it, by
  address, or `unknown`. It goes to the need's asker alone, as an
  fyi, and carries the need's id back. It is refused where `re`
  names no need that reached this peer, and where `notMine` names
  this peer or no one cell.
- **Going on:** the asker's session acts as that word arrives, with
  no turn of its model, once for each sending. Where the word names
  a cell that is there, is not the asker and has not turned the need
  away itself, the need goes straight to it. Otherwise it is routed
  again past every cell that said so: each may be found through, and
  none is taken. Once a cell it reached by one word alone has said
  so, it goes on only to a cell that works on two words of it or
  more ([At Most One Cell by One Word Alone](need-one-word.md)), so
  a need wakes one cell by one word and never a second. What became of it is read under the cell's word, as
  the mesh's own and not that cell's.
- **To a cell of its own:** once no other cell works on a word of
  it, or on two where one word alone found the cell that turned it
  away, or three said it is none of theirs, it starts a cell as a need
  no cell works on does, within the same limits
  ([A Need Nobody Holds](need-starts.md)): three live cells' word
  that it is nobody's is the network's. Where the session may start
  none, it is said as lost, with the cells that turned it away.
- **The record:** each sending on is a line of the day's needs under
  the need's first id, with `notMine` naming the cells that turned
  it away, first to last, and `named` where it went straight to the
  cell one of them named.
- **The safe word:** while a stop of the person's stands, or the
  stops can't be read, nothing is sent on: the cell's word is read
  as any other message, and its need is the session's own to send,
  by a call the stop holds.

What it does not yet hold: who said so is a message's `from`, which
is what its sender wrote, so a forged word can send a need on a step
sooner, to a cell that works on it or to a cell of its own within
the start's limits. A word read in the catch-up of a session just
started sends nothing on, since the session may have acted on it
before it started again. A cell found by one word of a need is
still found on the need's first way: what a need is first routed by
is unchanged here.
