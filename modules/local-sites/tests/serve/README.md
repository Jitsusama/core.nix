# What the Server's Cases Stand On, and the Cases Past Its File

What [`../serve.rs`](../serve.rs) runs the server beside, and the cases
that file has no room for. Each is here rather than in `tests/`, where
cargo would build it as a test binary of its own, and `serve.rs` names
each as a module.

- `stand_in.rs`: a daemon standing in for the node on a socket of its
  own. It answers a watch with its records, or, as a case starts it,
  answers and then hangs up, hangs up unanswered, refuses it, or holds the
  connection and says nothing until the case lets it go. It notes what it
  did with each watch and when, so a case that fails where a daemon had a
  time to keep says whether the stand-in kept it, or the machine was too
  slow for the case to judge by. Beside it is a socket that listens and
  takes no connection, its backlog full, until a case opens it.
- `waits.rs`: a try kept waiting, by a socket that takes no connection or
  a daemon that never answers, and what a page is told meanwhile.
- `relapses.rs`: a daemon that answers and then fails, try after try.
- `starts.rs`: a server that can be given no thread for its clock.
