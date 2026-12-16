# A Node's Look at What It Would Stop or Start, in Cases

What `../stops_starts.rs` keeps in files of their own:

- `armed.rs`: the file that arms a node, which root lays outside
  the node's state folder and which names the machines it may stop:
  how it is read, what is taken, what a line says of a machine the
  node's book of makes doesn't hold, and what the log is told as
  the arming changes.
- `acts.rs`: what an armed node does by its look: which line has
  it ask to stop a machine, how seldom it asks, and the asking
  itself, which stops only a make of the node's own book, or a
  machine the file says the place and asker of that says this
  node made it, on which the machine's own record and the node
  say nothing is there.
- `tests/`: the cases of those two.
- `tests.rs`: the cases of a node's dry look at the machines that
  cost money: when it is the one to act and how long it listens
  first, what its line says, how its log is told that it stood back
  and how seldom, what word has it look and from what folder, and
  how its lines are kept.
