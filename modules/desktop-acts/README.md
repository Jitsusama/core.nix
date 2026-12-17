# The Acts on the Desktop

What a machine's node does on the desktop its account is signed in at, for
a session that may be on any machine of the realm: the programs its named
acts run (`../mycelium/acts/`). A session at the machine reaches its
desktop by the session's own environment. A session on another machine has
none of it, so it asks the node of the machine the person is at for an act
by name, hands it data alone, and the act's program finds the desktop
itself.

| File            | What it holds                                           |
| --------------- | ------------------------------------------------------- |
| `open-page.sh`  | opens one https address in the account's browser        |
| `open-page.nix` | that program, with the niri it asks                     |
| `checks.nix`    | what the programs do on a real niri, nested             |
| `tests/`        | the cases, and the stand-ins they open things in        |

An act's command is handed no environment, no folder and nothing to read,
so a program here takes nothing of whoever asked but the one word its act
takes, which its node has already held to the hosts the machine lists. It
asks the session's niri to start what a press in the launcher starts, so
what opens has the session's environment and a scope of its own, and
nothing of the node's. The session's niri is the one whose process a
session started (`--session`), found by its socket in the account's
runtime folder; a niri nested in a window is never asked. Where no one is
signed in, nothing opens and the asker is told so.

A program here only starts something on the desktop. None reads the
desktop back: what a screen, a clipboard or a list of windows holds may be
no work of the realm's, and stays on the machine.
