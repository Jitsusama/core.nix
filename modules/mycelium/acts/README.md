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

An act takes nothing from whoever asks. On NixOS its unit starts with
systemd's own environment, is ended once it outlasts the seconds the act
names (`lasts`), and is left to end when a switch lands beside it. On a
Mac its program goes to the root folder and runs the command with no
environment and nothing to read, since sudo keeps some of its caller's;
nothing there ends an act that never ends. Only the node of the account
the machine names is told of the acts.

The grant is to the account, not to the node: any program of that account
may start an act as the node would, and on NixOS in any of systemd's job
modes, which the rule can't see. So name only what is harmless run again,
by anything of that account, at any time.

An act that costs something each time it runs names the seconds its runs
are held apart (`apart`), which the declaration hands the node as
`apart_s`. The node keeps them: it refuses an ask made sooner after the
last run it began ended, or after its own start where it has run none,
saying the second to ask again at. They bound what is asked through the
node and nothing else of the account, and each realm's node on a machine
keeps its own: a machine that joins two realms holds an act apart once
for each.
