# A Run's Tests Apart

What `../tests.rs` keeps apart from itself:

- `act.rs`: an act a session names in its command's place. Asked of
  the machine that made this one, or through it of a machine no
  link here reaches, it crosses as the act's name, its machine and
  the session's address, as a strictly fenced agent's, and is kept
  in the record of runs by its name. One that names a command too,
  or no act's name, its own machine, or is asked from a strict hold
  asks nothing.
- `at_commit.rs`: a run at a commit a session asks. It is asked of
  a worker machine beside this one, of the machine that made this
  one, or through it, as the run the node's own socket takes: its
  command beside its commit, as a strictly fenced agent's, kept in
  the record of runs with its commit. An act beside a commit, a
  commit in no shape a machine lays one by, and one that names no
  command ask nothing of any machine.
- `maker.rs`: a run asked of the machine that made this one. It is
  asked of that machine as a strictly fenced agent's, for the quest
  its session's presence says, needing that machine and nothing
  else, and kept in the record of runs. It is refused where no link
  here reaches that machine, and to a hold its node says is strict.
- `through.rs`: a run naming a machine that is neither a worker
  beside this one nor the machine that made it. It is asked through
  the machine that made this one, needing the machine named and
  nothing else, as a strictly fenced agent's, and kept in the record
  of runs with the machine it went through. What that machine says
  of it reaches its asker as it came. This machine itself stays
  refused, as does any such machine while no link reaches the
  machine that made this one. A machine a link here reaches is
  asked through no other: it stays refused for what this node lacks
  of it.
