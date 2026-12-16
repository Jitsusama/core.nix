# The Readers a Node Is Told

What the home realm's node runs to read what this machine's sessions
wrote, for an ask that reaches it from another machine. Each is a
command a module names by its store path, or by the link the system
lays to it among an account's packages; the node runs it outside any
session's fence and passes on what it prints.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `told.nix`    | what every such reader has in common: the words it may be  |
|               | named by, the arguments that tell the node them, and what  |
|               | the switch refuses or warns of                             |
| `recalls.nix` | `recallsWith`: the reader that answers a search of what    |
|               | the sessions wrote                                         |
| `entries.nix` | `entriesWith`: the reader that says the entries of one     |
|               | session's log, which the portal's `:Record` asks for       |

The readers of outside sources that the cells sense are another thing,
and stay in `../readers/`.
