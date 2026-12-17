# How a Realm's Links Are Named

What a machine may write for the machines its realm's node keeps linked,
and what the node is given for each kind: over SSH by a destination alone,
over SSH held to a host key, or through a provider's program.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `held.nix`    | what an entry of `links` may be, and for those written     |
|               | with a host key the file the node reads them from, each    |
|               | one's key file and the words that hold SSH to it           |
| `reaches.nix` | `vias` and `providers`: the machines reached through a     |
|               | provider's program, and the programs that may make them    |

`../home.nix` imports both and joins their words to each node's; the cases
that dial a real sshd with them are `../tests/holds-a-link-to-its-key.sh`.
