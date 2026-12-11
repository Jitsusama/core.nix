# The Acts a Node Does as Root

What a machine lets its node do as root, each under a name: one command
with its words fixed in the machine's configuration. A session asks for an
act by its name and passes nothing; the machine does it by its own road.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `system.nix`  | the option, the words the declaration hands the node for   |
|               | each act, and a Mac's road: one sudoers line for each      |
| `nixos.nix`   | NixOS's road: a unit for each act, and the polkit rule     |
| `start.rules` | that rule, with a made-up account and unit                 |
| `checks.nix`  | what both roads grant, read from a machine's evaluation    |
