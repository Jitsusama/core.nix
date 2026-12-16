# The Kits a Machine's Nodes Are Given

A realm's kit is one folder in the store, whose `bin` a node puts first on
the path of each session and run it starts. A node is given it by a link the
system lays, where it lays one, so a switch that changes a kit moves no word
of a running node; the folder the link led to as the node started is then
kept by a root of the node's own.

| File               | What it holds                                         |
| ------------------ | ----------------------------------------------------- |
| `given.nix`        | each realm's kit as a folder, the links to them a     |
|                    | home lays among its packages, and the words a node is |
|                    | given its kit by                                      |
| `roots-its-kit.sh` | what roots, as a node starts, the folder its link     |
|                    | leads to, and on a Mac then becomes the node          |
| `roots-its-kit.nix`| that script as a program, with the tools it runs      |

`../home.nix` imports `given.nix` and `../units.nix` starts each node with
`roots-its-kit`; the script's cases are `../tests/roots-its-kit.sh`.
