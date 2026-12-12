# What the Home Node Is Told of Placement

What a machine names for its home realm's node about where work may go,
each told to the node only where the source it is built from knows the
word, read as text from that source's `src/main.rs`.

| File         | What it holds                                               |
| ------------ | ----------------------------------------------------------- |
| `taints.nix` | `viasTaints`: the file the node reads taints from, a line   |
|              | of which keeps work off one machine                         |
| `guards.nix` | `guards`: the networks the node guards, each told once as   |
|              | `--guards NAME`; core names none                            |

`../home.nix` imports each and joins its words to the node's.
