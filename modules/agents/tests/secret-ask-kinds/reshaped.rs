// A stand-in for mycelium's src/node/secret_asks.rs, which the agents
// daemon's checks read (secret-ask-kind.nix): the kind as core spells it,
// declared in another form the pattern still accepts.
mod kinds {
    pub(in crate::node) const KIND: &'static str = "secret-ask"; // As the harness says it.
}
