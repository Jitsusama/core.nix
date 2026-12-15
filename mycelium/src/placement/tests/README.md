# Cases of Where Work Goes

Cases of `../../placement.rs` kept apart from its own `mod tests` for
its length, each a module of it:

- `kits_with_space.rs`: a machine without space is weighed as one
  naming no kit, so it goes by headroom beside a machine that names
  none, and a refused kit goes last still where its machine has no
  space.
- `lends.rs`: a machine that declares the share of its cores it lends
  to runs while it holds sessions is ranked, for a run that names
  cores, as lending that share of them, rounded down, while a session
  runs there; one that says no share, holds no session or lends all is
  ranked as lending all; a run that needs cores is never refused for
  the cores kept, and a run sent is counted by the same rule.
