# What a Machine Says of Its Sessions' Harness

What a machine names of the harness its sessions run under, for
mycelium's own programs to read: where that harness keeps its work, and
which hyphae the account's configuration names by their ids.

| File               | What it holds                                         |
| ------------------ | ----------------------------------------------------- |
| `state.nix`        | `harnessState`: the folder the harness keeps its work |
|                    | in, said to each node in its environment              |
| `hyphae-named.nix` | `hyphaeNamed`: the hyphae the configuration names by  |
|                    | their ids, written as the list a rename reads before  |
|                    | it gives a hypha its newer id                         |

`../home.nix` imports each and joins what it gives to the account's.
