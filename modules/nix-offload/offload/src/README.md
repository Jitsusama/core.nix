# nix-offload's Source

One module for each part of nix-offload: the lender and what it proves of
its builders (`standing.rs`, `proof.rs`, `lines.rs`), the daemon behind
each door to them (`door.rs`), the builds sent there
and what comes back (`there.rs`, `bring.rs`, `changed.rs`, `kept.rs`,
`passed.rs`), a
switch's hold on new ones (`switching.rs`), what a machine that sends
every build away says of where they go (`away.rs`), the
relay to a builder and the ways a copy back takes to it (`relay.rs`,
`ways.rs`), and the commands Joel and the gates run (`gate.rs`, `queue.rs`,
`help.rs`). `main.rs` says what each command does and which module holds it.

Many entries because a module with parts of its own is both a file and a
folder of one name, so the seven that have grown parts or tests of their own
take fourteen entries, and each of the rest is one command or one reader that
`main.rs` calls on its own: grouping them by kind would put a command's
file away from the folder holding its parts. A part that grows parts of
its own takes a folder.
