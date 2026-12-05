# The Store's Tests, by Area

The store's tests past those in `../tests.rs`, one file to an area, each a
module of its `tests` that shares its helpers:

- `reached.rs`: a machine back in reach over a new link. Its record
  reads as ready again, and says no word its node alone says until that
  node says the machine again.
- `stopped.rs`: a machine its way in said is stopped. It stays among the
  machines, read as stopped since when and on whose word, rather than
  leaving or reading as lost, until a link to it comes up or its way in
  says anything else of it.
