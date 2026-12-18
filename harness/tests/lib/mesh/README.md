# Mesh Library Tests

The tests of `lib/mesh`, a file for each of its modules, and for
`need-route` seven more:

- `need-route-subject-words`: the words a cell's declared subjects give it.
- `need-route-subjects`: routing by the subjects cells declare.
- `need-route-service-units`: subjects naming a service unit whole.
- `need-route-ids`: needs found by an id a cell holds, as leg-26.
- `need-route-plain-words`: the words that name no work, left out.
- `need-route-reach`: a need's owner, an ended cell it would reach.
- `need-at-a-workers-door`: a need and a cell's ties read at the door
  a worker machine's node serves its sessions, `node`'s `tiesAmong`
  among it.

For `sprout` one more:

- `sprout-worker`: a sprout asked from a worker's session.

- `support/`: the needs, cells and ties the need-routing tests build,
  the runner the sprout tests answer through, a stand-in node that
  keeps the marks of typed lines it is told and says which it holds,
  a stand-in node that answers each line it reads at a socket in a
  folder of the test's own,
  and the parked peer and the message to it the parked-peer tests share.
- `fixtures/`: a program a test runs as a process of its own: the
  stand-in node the `nodes-program` process test asks which build it
  runs, which a node in the test's own process could not answer, and
  the asker the `own-freeze` process test stops and continues with
  the kernel's own signals, which a test can't do to itself.

Many entries because they mirror `lib/mesh` file for file, so a split
here would have to split the library first.
