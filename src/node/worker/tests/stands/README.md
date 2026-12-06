# A Session That Stands, Past `../stands.rs`

The tests of a worker's session that stands without a connection,
past those in `../stands.rs`, each a module of it that shares its
helpers:

- `kept.rs`: a session kept while the hold it ran in is parked.
  Where its last word was that it parked, its presence stands and
  its leases go, until the program its hold wakes takes it over or
  the hold ends; the node marks which it kept beside the hold, and
  one started after it takes the presence up by that mark alone.
