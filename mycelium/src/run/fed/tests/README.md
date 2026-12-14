# A Fed Run's Tests, Kept Apart

Tests of `../../fed.rs` that `../tests.rs` keeps apart from its own,
each a module of it:

- `said.rs`: what a log says of runs refused for the input they came
  with, counted by a list each case makes for itself. Sixteen
  machines are named of each kind and each kind is closed once, so
  34 lines and no more; a list handed in counts apart from every
  other; an asker past the log's bound is answered in full, by the
  name it asked of, the log left as it was; and a kind's closing
  line says which kind it closes.
- `shut.rs`: a feed its record's count has shut. A feed holds one
  piece, a send beside it finding it full; the first piece refused
  the count shuts it, so the send after fails; and the sends that
  waited behind that piece each fail, none of them let in, so
  nothing more is handed on and nothing is counted.
