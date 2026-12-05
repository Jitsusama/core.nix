// A stand-in for mycelium's src/node/secret_asks.rs, which the agents
// daemon's checks read (secret-ask-kind.nix): the kind declared twice,
// as two things.
pub(super) const KIND: &str = "stood-in";
mod later {
    pub(super) const KIND: &str = "other";
}
