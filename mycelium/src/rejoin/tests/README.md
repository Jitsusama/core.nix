# A Join's Cases, a File Each

`../tests.rs` holds what these cases share: a join whose tries end
as scripted, the stand-in nodes and windows they are run against,
and the lines a window is held to. The cases are here by what they
hold:

- `led.rs`: a join led on from a hold its session left to the one
  it stands in: what it says, how often it is led running, and
  which rows of which node may lead it.
- `node.rs`: what a join asks of its machine's node and reads of
  what answers: when a session has ended, a key heard before an
  answer, an ask left unanswered, an answer of another account,
  a watch whose node went or serves none, and an event of a kind
  a later build sends, which both watches pass over.
- `opens.rs`: a join that waits for a window as it opens: what it
  reads of its node first, and the session it keeps beside its
  hold.
- `stays.rs`: a window that stays on a join that ended: what it
  says, what closes it and what joins it again.
- `tells.rs`: a node told of a join's window: how often, and what
  each answer leads to.
- `tries.rs`: the loop's tries: how long it waits between them,
  what it says of a link that is lost, and what ends it.
- `words.rs`: the words a join runs over ssh, and a join elsewhere
  served as one here.
