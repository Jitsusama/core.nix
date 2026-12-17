# What a Machine Tells of the Machines That Cost Money

What a machine that keeps the realm's readings says of its paid machines
each hour, to the groups `jitsusama.mycelium.tellsPaid` names, from the
lines `mycelium-balance` keeps each minute, so no node is asked and no
session's turn is in the path. A machine that asks providers also asks
each what it rents, once an hour, and says the machines on no list of
its node's.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `tells.nix`   | the options, and each unit's name and words                |
| `paid.sh`     | the hour's line: how many there were, how busy, and how    |
|               | many the work needed                                       |
| `unneeded.sh` | the line told, with a notice, where more were up than the  |
|               | work needed                                                |
| `needed.sh`   | how many the work needed and what is rented, in one record |
|               | the two above read                                         |
| `needed.nix`  | that program, built for them and for its check             |
| `unlisted.sh` | the hourly ask of each provider which machines it rents,   |
|               | laid against the node's book, and the finding of a machine |
|               | two hours running on no list                               |

`../home.nix` imports `tells.nix` and makes the units and their timers;
`../tests/` holds each script to its cases.
