# Stand-ins for the Node's Secret Asks

Files as mycelium's `src/node/secret_asks.rs` might come to read, which
`checks.nix` shows `secret-ask-kind.nix` refusing or passing, so its
patterns can be made neither too loose nor too strict unseen:

- `renamed.rs`: the kind renamed, which the daemon's and the shell's
  spelling each part from.
- `commented.rs`: the kind named only in comments, its constant gone.
- `reshaped.rs`: the kind as core spells it, declared with another
  visibility, type and depth, which still passes.

A fourth, a file that isn't there, needs no stand-in.
