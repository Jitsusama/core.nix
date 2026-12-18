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
  slow for the case to judge by. It answers a steer as the node does, or,
  by the address it is for, hangs up on it, holds it or refuses it.
  Beside it is a socket that listens and takes no connection, its backlog
  full, until a case opens it.
- `acting.rs`: the acting name, which serves only what Nix built and each
  feed, sends every other path to the first plain name and forbids the
  framing of every answer, where a plain name serves as it did.
- `acts.rs`: what a page's hello says it may ask (the feed's acts on the
  acting name, none on a plain name with the origin that may, none and
  nowhere on a feed naming none), and an act asked of a feed, refused to
  a page on a plain name and
  on a feed naming none, each of the seven sent as the steer the server
  writes, an answer asked of the launcher's daemon and never of the node,
  whole, with a pick no session heard told as kept and the daemon's
  refusal told in its words, a second for a session refused while the first waits, one never
  sent told from one sent and unanswered, the node's refusal told, and
  the line kept of each act asked, which holds none of a talk's words
  and no line a page made.
- `house.rs`: an act on the house, from a proven browser, reaching the
  stand-in as net's own ask and nothing else the page said, an unlock
  only once marked sure and then unmarked, and once for each proving
  of its browser in the last minute, none from a browser holding the
  word alone, net's refusal told in its
  own code and words, and a line kept of each; a server that proves no
  browser takes none. The stand-in answers net's `home` ask done, or
  for one device refuses it as net does.
- `proving.rs`: a browser proven as the person's, where the server keeps
  a word: a page in one that isn't is told no act and the link that
  proves it, and its act is refused and kept; the prover's ticket proves
  a browser once, on the acting name alone, and is kept in a cookie of a
  minute for an unlock to spend; a ticket nobody laid proves
  nothing; a server told no folder asks for no proof, and takes no talk
  and no answer; and a word is kept
  in nothing but a folder of the account's alone.
- `waits.rs`: a try kept waiting, by a socket that takes no connection or
  a daemon that never answers, and what a page is told meanwhile.
- `relapses.rs`: a daemon that answers and then fails, try after try,
  however long it was away before it answered, and what a page joining
  its outage is told first.
- `rests.rs`: feeds with nothing to hear, which wake the server for
  nothing, by the kernel's own count of how often its threads slept,
  and still hear at once what comes next.
- `starts.rs`: a server that can be given no thread for its clock. It
  also says whether the limit on an account's threads holds the account
  the cases run as: it holds no root, so as root each case that stands
  on it fails saying so, rather than pass for what it couldn't judge.
- `threads.rs`: a server short of threads once it serves, for a
  connection, a watch's follower or an ask asked once, each told so in
  words with nothing ended; and how many asks asked once a socket that
  takes no connection may keep waiting.
