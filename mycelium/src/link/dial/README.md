# Dialling: The Ways a Node Dials

`any.rs` holds the one kind a node's ways are kept as, a way over SSH
or a provider's program, and asks each as the way it is. It is kept
apart from `../dial.rs`, which holds the ways themselves, so that
file grows no longer.
