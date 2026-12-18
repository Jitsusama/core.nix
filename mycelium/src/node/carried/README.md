# A Carry as the Node Orders It

The methods of the node's shared state for a carry from this machine
and for a pass ahead of one, kept apart from `../mod.rs` for its
length. The opening comment of `mod.rs` says what each file holds, a
line to a file, and is the one list of them: this note lists none, so
a change that adds a file writes one line and no second.

Many entries because `../mod.rs` gives up one concern of a carry to a
file at a time: each file here is one concern, read and tested by
itself, and a file a concern reads better than fewer, longer ones. A
concern that grows several files gets a folder, as `claim_ended` has.
