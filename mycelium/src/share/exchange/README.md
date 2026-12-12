# The Exchange's Files Apart

What `../exchange.rs` keeps in files of their own: its tests past those
in its own `tests`, under `tests/`, and:

- `ended_here.rs`: whether a quest has ended on this machine, as its
  README and its ledger say.
- `seat_shared.rs`: how a quest stands once a seat of its room asked
  the room's node to share it, and what that seat is told of it.
