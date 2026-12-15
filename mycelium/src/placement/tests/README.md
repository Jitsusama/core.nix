# Cases of Where Work Goes

Cases of `../../placement.rs` kept apart from its own `mod tests` for
its length, each a module of it:

- `lends.rs`: a machine that declares the share of its cores it lends
  to runs while it holds sessions is ranked, for a run that names
  cores, as lending that share of them, rounded down, while a session
  runs there; one that says no share, holds no session or lends all is
  ranked as lending all; a run that needs cores is never refused for
  the cores kept, and a run sent is counted by the same rule.
