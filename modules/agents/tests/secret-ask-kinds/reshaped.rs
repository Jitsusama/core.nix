// A stand-in for mycelium's src/node/secret_asks.rs, which the agents
// daemon's checks read (secret-ask-kind.nix): the kind as the stand-in daemon and
// shell spell it, declared in another form the pattern still accepts.
mod kinds {
    pub(in crate::node) const KIND: &'static str = "stood-in"; // As the harness says it.
}
