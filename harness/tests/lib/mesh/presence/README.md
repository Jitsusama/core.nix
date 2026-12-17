# Presence Tests

The tests of `lib/mesh/presence.ts` and of what this session's own peer
publishes through it, one file for each thing a presence says. Each
case keeps the describe it had in the single file these came from, so
a run names the same cases; a reload's effect on a step, a pause or a
move is tested beside that step, pause or move.

| File                    | Tests                                                   |
| ----------------------- | ------------------------------------------------------- |
| `store.test.ts`         | presences kept on disk and read back                    |
| `sweep.test.ts`         | the sweep of files no reader can read, and what it kept |
| `window.test.ts`        | the window title and terminal window the desktop finds  |
| `quest.test.ts`         | what its hypha and folder say, and the groups they give |
| `orchestration.test.ts` | its place in an orchestration                           |
| `activity.test.ts`      | what it is doing, and what it waits on its person for   |
| `panel.test.ts`         | the panel a want carries, whole where a node reads it   |
| `words.test.ts`         | the words only a person reads, told at most once in 30 s |
| `moves.test.ts`         | what a node needs to move it                            |
| `carry.test.ts`         | how a carry ordered of it stands, and what one leaves   |
| `kept.test.ts`          | the groups, stops and landings it keeps across a reload |
| `landings-withdrawn.test.ts` | the landings it took back from its person's list   |
| `trees.test.ts`         | the trees its session holds, named by repository        |
| `subjects.test.ts`      | the subjects it says it works on, owned and declared    |
| `serves.test.ts`        | the needs its hypha took, as the node reads them        |
| `lineage.test.ts`       | the cell its hypha split from, as the node reads it     |
| `mission.test.ts`       | what its hypha's cell is for, as the node reads it      |
| `signs-as-itself.test.ts` | what it signs with and holds on a far node's word     |
| `strip.test.ts`         | the strip its session says, held and read strictly      |
| `kept-home.test.ts`     | a hypha that keeps its documents home saying its id alone |
| `carries-on.test.ts`    | the session it says its own log rolled from             |
| `outgrown.test.ts`      | when its session was last told its work outgrew a cell  |
| `scrubbed-once.test.ts` | one listing of the environment's credentials a record read |
| `reread.test.ts`        | what a file replaced keeps of the presence it read as   |
| `stuck.test.ts`         | its own stuck word, held still and never said of a pause |
| `to-dos-held.test.ts`   | which to-dos it still holds, running and as it ends     |

- `support/`: what they share, this session's id, a peer's presence and
  the surroundings its own peer runs in.
