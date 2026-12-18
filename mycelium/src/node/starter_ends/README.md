# A Starter's End: Its Parts

`words_first.rs` holds what the node does before it ends a hold for
the cell that started it: the question it says to the session in
the hold, running or parked, for what that session learnt and
leaves undone, and the wait on that session's next turn's end. It is
beside `../starter_ends.rs`, which takes such an end from another
machine's node, and is called wherever a starter's end is taken.
