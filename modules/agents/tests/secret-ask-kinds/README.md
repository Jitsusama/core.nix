# Stand-ins for the Node's Secret Asks

Files as the three places that spell a secret ask's kind might come to
read, which `checks.nix` shows `secret-ask-kind.nix` refusing or passing,
so its patterns can be made neither too loose nor too strict unseen. They
spell a kind of their own, `stood-in`, and are read only against each
other, so a real rename of the kind moves none of them.

The node, mycelium's `src/node/secret_asks.rs`:

- `reshaped.rs`: the kind as the stand-in daemon and shell spell it,
  declared with another visibility, type and depth, which passes.
- `renamed.rs`: the kind renamed, which the daemon's and the shell's
  spelling each part from.
- `commented.rs`: the kind named only in comments, its constant gone.
- `twice.rs`: the kind declared twice, as two things.

The daemon, `modules/agents/src/joels.rs`:

- `daemon.rs`: the kind as the node's.
- `daemon-renamed.rs`: its kind parted from the node's, the shell's not.

The shell, `modules/quickshell/Waiting.js`, as `.txt` so no linter reads
them as the shell's own:

- `shell.txt`: the kind as the node's.
- `shell-commented.txt`: the kind named only in a comment.
- `shell-shadowed.txt`: the kind declared again, as another, inside the
  function that reads it.

One more, a file that isn't there, needs no stand-in.
