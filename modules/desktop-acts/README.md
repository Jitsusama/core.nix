# The Acts on the Desktop

What a machine's node does on the desktop its account is signed in at, for
a session that may be on any machine of the realm: the programs its named
acts run (`../mycelium/acts/`). A session at the machine reaches its
desktop by the session's own environment. A session on another machine has
none of it, so it asks the node of the machine the person is at for an act
by name, hands it data alone, and the act's program finds the desktop
itself.

| File                  | What it holds                                       |
| --------------------- | --------------------------------------------------- |
| `nixos.nix`           | declares the acts, for what a machine names         |
| `open-page.sh`        | opens one https address in the account's browser    |
| `open-page.nix`       | that program, with the niri it asks                 |
| `copy-text.sh`        | puts the text it is fed on the session's clipboard  |
| `copy-held.sh`        | what niri starts to hold that text, from its file   |
| `copy-text.nix`       | those two programs, with the niri they ask          |
| `raise-window.sh`     | brings a session's own window to the front          |
| `raise-window.nix`    | that program, with the niri and mycelium it asks    |
| `desktop-session.sh`  | names the niri of the desktop signed in here        |
| `desktop-session.nix` | that program                                        |
| `checks.nix`          | what the programs do on a real niri, nested         |
| `tests/`              | the cases, and the stand-ins they open things in    |

A machine declares each act once it sets that act's limit, and no act it
sets none for. Every act here does something before the person, so its
node runs one only for a session it saw them write to lately
(`jitsusama.desktop-acts.typedWithin`, half an hour unless the machine
says otherwise). `open-page` takes the hosts whose pages may be asked for
(`jitsusama.desktop-acts.open-page.hosts`): the page opens as whoever is
signed in to the browser, at an address the asking session chose, so a
machine names only hosts where opening a page does no more than show it.
`raise-window` takes the seconds within which the person wrote to the
session that asks (`jitsusama.desktop-acts.raise-window.typedWithin`),
and runs within those or the shared seconds, whichever are fewer. No
machine declares `copy-text` yet.

An act's command is handed no environment, no folder and nothing to read,
so a program here takes nothing of whoever asked but the one word its act
takes, which its node has already held to the hosts the machine lists, or
the bytes it is fed, which its node has held to the count the machine
lists. It asks the session's niri to start what a press in the launcher
starts, so what opens, or holds the clipboard, has the session's
environment and a scope of its own, and nothing of the node's. The
session's niri is the one whose process a session started (`--session`),
found by its socket in the account's runtime folder (`desktop-session`); a
niri nested in a window is never asked. Where no one is signed in, nothing
is started and the asker is told so.

Text for the clipboard is held as plain text whatever its bytes look like,
and waits for niri in a file of the account's runtime folder, which is
memory; what niri starts takes the file away once the clipboard holds it,
and the next ask takes away one that was never started on.

A session's window is the one opened with the app id a node of the
machine says the session is in, as the shell finds it: whoever opens a
session's window tells the node its app id, and a hosted session's viewer
is named for the session. A title is never read, since any program sets
one and two sessions share one. An act is told no realm, and a session
elsewhere is joined here through the node of its own realm, so each node
of the machine is asked. `raise-window` reads niri's list of windows only
to find that one, and says nothing of the list: where none, or more than
one, was opened with that app id, it raises nothing and says only that the
session has no window open here. It opens none.

The window raised takes the keys, as going to a session from the launcher
does, since niri brings a window forward no other way. Keys typed as it
comes land in the session's line, so the act takes no word of whoever
asks: its node hands it the address it proved its asker stands at, and a
session raises no window but its own. Its node runs it only for a session
the person wrote to within the few seconds the machine names, and a few
seconds after its last run, so no session takes the keys over and over.

A program here only starts something on the desktop, or moves what is on
it. None reads the desktop back to whoever asked: what a screen, a
clipboard or a list of windows holds may be no work of the realm's, and
stays on the machine.
