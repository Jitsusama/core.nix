// A stand-in for mycelium's src/node/secret_asks.rs, which the agents
// daemon's checks read (secret-ask-kind.nix): the kind named only in
// comments, its constant gone.
// pub(super) const KIND: &str = "secret-ask";
/// pub(super) const KIND: &str = "secret-ask";
pub(super) const LONGEST: usize = 64 * 1024;
