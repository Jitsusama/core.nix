# What a Machine Tells of the Machines That Cost Money

What a machine that keeps the realm's readings says of its paid machines
each hour, to the groups `jitsusama.mycelium.tellsPaid` names, from the
lines `mycelium-balance` keeps each minute, so no node is asked and no
session's turn is in the path.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `tells.nix`   | the options, and each unit's name and words                |
| `paid.sh`     | the hour's line: how many there were and how busy          |
| `unneeded.sh` | how many the work needed, told with a notice where more    |
|               | than that were up                                          |

`../home.nix` imports `tells.nix` and makes the units and their timers;
`../tests/` holds each script to its cases.
