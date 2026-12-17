# The Acts a Node Does as Root

What a machine lets its node do as root, each under a name: one command
with its words fixed in the machine's configuration. A session asks for an
act by its name and passes nothing; the machine does it by its own road.
An act that needs no root says the node's own account does it, and is
done by no road to root at all.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `system.nix`  | the option, the words the declaration hands the node for   |
|               | each act, and a Mac's road: one sudoers line for each      |
| `nixos.nix`   | NixOS's road: a unit for each act, and the polkit rule     |
| `start.rules` | that rule, with a made-up account and unit                 |
| `checks.nix`  | what both roads grant, and what an act the account does    |
|               | is, read from a machine's evaluation                       |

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

An act that says `as = "account"` is one program the system links, on
NixOS and on a Mac alike, which the node's own account runs: it goes to
the root folder and runs the command with no environment and nothing to
read, and is ended once it outlasts `lasts`. No unit, rule or sudoers
line is made for it. What it writes goes back to whoever asked, which on
NixOS root's road never does: there a unit's writing goes to the journal
and the asker hears how the act ended. So a read is such an act. It
reads and changes whatever that account may, fenced by nothing, for any
session the node answers: on a person's own machine that is the person's
account, so name only a command that is safe whoever asks it.

Such an act that only reads says `reads = true`, and on NixOS its
command then runs under bubblewrap: every file system as it is and
read-only, a `/tmp` and a bare `/dev` of its own that go with it, no
network, and ended
with what started it. A socket in a folder still answers it, so it
reaches the account's systemd and bus; it reaches nothing over the
network and writes nowhere that lasts. A Mac has no such fence yet, so
the word is refused there, as it is for an act root does.

An act that costs something each time it runs names the seconds its runs
are held apart (`apart`), which the declaration hands the node as
`apart_s`. The node keeps them: it refuses an ask made sooner after the
last run it began ended, or after its own start where it has run none,
saying the second to ask again at. They bound what is asked through the
node and nothing else of the account, and each realm's node on a machine
keeps its own: a machine that joins two realms holds an act apart once
for each.

An act meant for the sessions of some hyphae alone names them by their
ids (`hyphae`), which the declaration hands the node as they are. The
node then refuses a session of any other hypha, and one it holds no
hypha of, naming the machine and the first of those the act runs for.
What it judges is the hypha the asking session's own node says of it:
a filter that keeps an act from the sessions it wasn't meant for, and
no proof against a node that says otherwise. Left empty, the word is
left out and the act runs for any session the node answers; a node
from before the word leaves the whole act out and runs it for no one.
