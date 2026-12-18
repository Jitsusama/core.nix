# The Acts a Node Does as Root

What a machine lets its node do as root, each under a name: one command
with its words fixed in the machine's configuration. A session asks for an
act by its name and passes nothing, or one word where the act says it
takes one; the machine does it by its own road. An act that needs no root
says the node's own account does it, and is done by no road to root at
all.

| File              | What it holds                                              |
| ----------------- | ---------------------------------------------------------- |
| `system.nix`      | the option, the words the declaration hands the node for   |
|                   | each act, and a Mac's road: one sudoers line for each      |
| `nixos.nix`       | NixOS's road: a unit for each act, and the polkit rule     |
| `start.rules`     | that rule, with a made-up account and unit                 |
| `reach.py`        | the one way out of the network of an act that reaches      |
|                   | hosts: a proxy that joins it to port 443 of those alone    |
| `checks.nix`      | what both roads grant, and what an act the account does    |
|                   | is, read from a machine's evaluation                       |
| `checks-kept.nix` | of those, what a reaching act writes and is told           |
| `checks-path.nix` | of those, an act whose one word is a path                  |
| `checks-told.nix` | of those, an act that is told its asker                    |

An act root does takes nothing from whoever asks. On NixOS its unit starts with
systemd's own environment, is ended once it outlasts the seconds the act
names (`lasts`), and is left to end when a switch lands beside it. On a
Mac its program goes to the root folder and runs the command with no
environment and nothing to read, since sudo keeps some of its caller's;
nothing there ends an act that never ends. Only the node of the account
the machine names is told of the acts, and of that account's nodes only
its home realm's: a machine that joins a further realm gives that
realm's node the same declaration with no act in it, so a session there
is answered that the machine declares no such act. Told the acts, that
node would run one for a session of a realm whose text may not cross
into the home one, and answer it what the act read there. Which node is
given which declaration is checked in `checks-realm.nix`, a file of its
own beside `checks.nix`.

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
node and nothing else of the account, and a node keeps its own, by what
it began itself.

An act meant for the sessions of some hyphae alone names them by their
ids (`hyphae`), which the declaration hands the node as they are. The
node then refuses a session of any other hypha, and one it holds no
hypha of, naming the machine and the first of those the act runs for.
What it judges is the hypha the asking session's own node says of it:
a filter that keeps an act from the sessions it wasn't meant for, and
no proof against a node that says otherwise. Left empty, the word is
left out and the act runs for any session the node answers; a node
from before the word leaves the whole act out and runs it for no one.

An act the account does may take one word from whoever asks. It names
the hosts that word may be on (`takes.https`), which the declaration
hands the node as `takes`. The node then runs the act only for an ask
whose word is an https address on one of those hosts, with no account
and no port in it, and refuses every other before anything runs; the
act's program hands the word to the command as its one last word,
through no shell. An act that names no such hosts takes no word, and
its node refuses an ask that hands it one. An act root does takes none:
a unit is started with nothing, and the sudoers line names no argument.
A node from before the word leaves the whole act out.

The word may be a file's path instead. The act then names the folders it
may be under (`takes.path`), each a path from the root, and the node runs
it only for an ask whose word is a path from the root under one of them,
every part a name and none `.` or `..`. The node reads the word's
letters and follows no link. So a link under a listed folder is handed
on as any name there is, and the command opens it wherever it leads:
what a listed folder may hold, and who may write there, is the care of
whoever declares it. A name with a space, a quote, a backslash or a
letter outside ASCII is no word, so such a file can't be named to the
act. An act names hosts or folders, never both, and a node from before
a word could be a path runs such an act for no one.

An act the account does may be fed its asker's input too. It names the
most bytes of it (`takes.input`, a whole number from 1 to 16777216),
which the declaration hands the node beside the hosts, under `takes`.
What whoever asks hands `mycelium act NAME --on MACHINE --input` as
its standard input then reaches the act's command as its own, whole,
wherever the asker is; the node refuses an ask that says more bytes
follow before anything runs, and the act's program closes no input. An
act that names no such bytes is fed nothing, reads an empty input, and
its node refuses an ask that says input follows. An act root does is
fed none. A node from before the word runs the act for no one.

An act the account does may be told who asks it (`asker = true`),
which the declaration hands the node as `asker`: one that acts on what
is its asker's own, as bringing that session's window to the front.
The node then hands the act's program the address of the session that
asks, letters and digits alone, and the program hands it to the
command as its one last word, through no shell. The address is a
node's word, never the asker's: the one the node holds of the session
it proved of the asking process, or, where another machine's link
carried the ask, the one that machine's node said. So it says whose
thing the command acts on, and is no proof against a node of the realm
that says otherwise; an act whose harm depends on who asked isn't
declared by it alone. Such an act takes no word, which this module
refuses, so no session names another in its own place, and its node
refuses the person, who is no session, and any ask no session's
address was proved for. An act root does is told nothing. A node from
before the word leaves the whole act out.

An act that must reach the network names the hosts it reaches
(`reaches`), for one the account does itself on NixOS. Its command runs
under bubblewrap in a network of its own, where `reach.py` listens at
`http://127.0.0.1:3128`, told to the command as `HTTPS_PROXY` and
`https_proxy`. That proxy answers `CONNECT` to port 443 of a host the
act names, dials it from the machine's own network and carries the
bytes both ways, reading none; any other host, port or request is
answered 403. Names are looked up outside, so the command needs none.
A program that reads no such variable, as a browser, is handed the
address by its command's own words.

Such an act sees every file system read-only and five folders empty,
which go with it: `/tmp`, `/run`, `/var`, `/nix/var` and the account's
home. So it reaches no socket of the account's session, of the system's
bus or of Nix, and nothing the account keeps, but what the act names of
that home (`sees`): each a path under it, a file or a folder with all it
holds, read-only, where it is there when the act runs. It sees no
program but its own, so no other's files or memory by way of `/proc`.
Its command is ended once it outlasts `lasts`, and everything it started
ends with it.

The list of hosts is the whole of what such an act can send to: a
command that reads a page a session chose can be steered by that page,
and whatever it then holds of the account's can go to any host on the
list and to no other. So name in `sees` only what the act's hosts may
be sent, and in `reaches` only hosts trusted with it. What the act
writes still goes back to whoever asked.

Such an act keeps nothing it writes but what it names of that home
(`writes`): each a folder under it, which its program makes where it is
not there and binds within the fence to be read and changed, after what
the act sees. So nothing it sees is at or under one. Where a link
stands at such a folder or on the way to it, the program says so and
the act's command never runs. What a steered command leaves there
stays, for whatever of the account's reads that folder next: name only
a folder kept for the act.

And it is told what its fence hides only by a command the machine names
(`told`), each under a variable's name: the account runs that command
before the fence, as it runs an act fenced by nothing but with nothing
on its input, so none of an asker's word or input reaches it, and ends
it once it outlasts `lasts`. What it wrote is laid within the fence as
`/run/mycelium-act/NAME`, a file the act can't change that ends in one
line break, and the act's command finds that path in its environment as
NAME. Where one fails, the program ends as it did and the act's own
command never runs. What is told goes where anything the act sees may:
to its hosts.

An act that does something before the person or in their name, as
opening a page on the machine they sit at, names how lately they must
have written to the session that asks (`typedWithin`), which the
declaration hands the node as `typed_within_s`. The node then runs it
only for a session it saw them write to itself, no more than those
seconds ago, and refuses any other and every strictly fenced asker; the
person asking at the machine itself is held to no line. Three things
count as their line: one sent to the session from the launcher or the
portal, as this machine's node proves, one the session's own pi said
typed here where
its commands are fenced away from it, and a key typed in a window joined
to the session, on the word of the program that hands it on, which the
machine names to its node (`provesKeys`). Where the machine names none,
or that program says nothing, a session elsewhere is vouched only by a
line sent it from here. The node holds what it saw in memory alone, so after
it starts again every such act is refused until they next write to its
asker. The seconds end early as the person goes away: while the
machine's away mark (`jitsusama.mycelium.hereMark`) says away, the node
refuses a session whose newest line is no newer than the mark, the line
that sent them away among them, in words that tell the session to say so
in its reply, and keeps nothing to run at their return. A line they
write after the away word lets its session ask, and a machine that names
no mark, or whose file holds no word, holds the act by its seconds
alone, so those are no more than the desktop takes to call the person
idle. A line lets its session ask every act held so for those seconds,
not the one thing the line was about, so name few; and the proof holds
against habit and mistake, not against a process of the person's own
account that no fence holds. The record the machine keeps of a run a
line let says when its node saw that line (`typed_at`), so the run can
be laid beside what the person wrote. A node from before the word
leaves the whole act out and runs it for no one.

Such an act names the most runs one of the person's lines lets its
session too (`mostALine`), which the declaration hands the node as
`most_a_line`. The node counts the runs it began for the newest line it
saw them write to the asking session, and refuses that session's ask
past the number until they write to it again. Each session is counted
against its own line, so one that spent its line keeps no other session
from the act, as seconds between runs (`apart`) would; a run is counted
as it begins, so an ask refused for anything else spends nothing; and
the person asking at the machine itself is counted against no line. The
count is kept with the line, in memory alone. An act names it only
beside `typedWithin`, which this module holds it to, and a node from
before the word leaves the whole act out and runs it for no one.
