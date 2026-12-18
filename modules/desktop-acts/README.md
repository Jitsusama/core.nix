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
| `system.nix`          | declares the acts a Mac has too, for what a machine |
|                       | names                                               |
| `nixos.nix`           | declares beside them the acts that ask niri alone   |
| `open-page.sh`        | opens one https address in the account's browser    |
| `open-page.nix`       | that program, with the niri it asks                 |
| `open-page-mac.nix`   | that program for a Mac, with macOS' opener          |
| `copy-text.sh`        | puts the text it is fed on the session's clipboard, |
|                       | once the shell shows a sign of the copy             |
| `copy-held.sh`        | what niri starts to hold that text, from its file   |
| `copy-text.nix`       | those two programs, with the niri and the shell     |
|                       | they ask                                            |
| `raise-window.sh`     | brings a session's own window to the front          |
| `raise-window.nix`    | that program, with the niri and mycelium it asks    |
| `open-file.sh`        | opens one file of this machine, to be read          |
| `open-file.nix`       | that program, by what it opens                      |
| `open-sent.sh`        | shows the bytes it is fed, to be read               |
| `open-sent.nix`       | that program, by what it opens                      |
| `asks-to-show.nix`    | how both are built, with the niri they ask          |
| `show-file.sh`        | what niri starts to show either: kitty and Neovim   |
| `view.lua`            | how that Neovim shows a file and runs nothing of it |
| `show-file.nix`       | that program, with the kitty and Neovim it starts   |
| `desktop-session.sh`  | names the niri of the desktop signed in here        |
| `desktop-session.nix` | that program                                        |
| `checks.nix`          | what the programs do on a real niri, nested, and    |
|                       | what a machine declares                             |
| `tests/`              | the cases, and the stand-ins they open things in    |

A machine declares each act once it names what that act may take, and no
act it names nothing for. Every act here does something before the person, so its
node runs one only for a session it saw them write to lately
(`jitsusama.desktop-acts.typedWithin`, half an hour unless the machine
says otherwise). `open-page` takes the hosts whose pages may be asked for
(`jitsusama.desktop-acts.open-page.https`): the page opens as whoever is
signed in to the browser, at an address the asking session chose, so a
machine names only hosts where opening a page does no more than show it,
or names beside them the shapes of path that only show
(`jitsusama.desktop-acts.open-page.paths`). The program then opens only
an address whose whole path is of one, with no query, no escape and no
part that is dots, each of which a browser or the host would make
another page of. `copy-text` takes the most bytes of text the clipboard
may be handed (`jitsusama.desktop-acts.copy-text.bytes`), 65536 at the
most, and is fed the asking session's input to that count: the next
paste is then text that session chose, and a paste into a terminal runs
as whoever pastes, so a machine names a count only where its node holds
each ask to a session its person is at. `raise-window` takes the seconds within which the
person wrote to the session that asks
(`jitsusama.desktop-acts.raise-window.typedWithin`), and runs within
those or the shared seconds, whichever are fewer. `open-sent` is three
acts, `open-sent-text`, `open-sent-diff` and `open-sent-markdown`, each
fed the asking session's input to the bytes the machine names
(`jitsusama.desktop-acts.open-sent.bytes`) and showing it as that kind.
No machine declares `open-file` yet.

A NixOS desktop and a Mac declare from the one file, so each names the
same things and its node is told the same. A Mac has no niri, and needs
none asked: its node is its account's own agent, started in the account's
desktop session, so what the node starts is of that session already.
There `open-page` is the same text built to start macOS' own `open` on
the address, as a click on a link does, after holding it to the same
shapes. The other programs ask niri, so a Mac declares none of them:
`nixos.nix` declares those, beside what `system.nix` does for both.
`copy-text` is among them though macOS has a clipboard tool of its own:
a copy is made only once a sign of it is shown, and a Mac has no sign
to show. Until one has, a Mac declares no `copy-text`, has no bytes to
name for it, and no program here sets a Mac's clipboard.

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

A clipboard changed unseen is pasted where it can't be taken back, so a
copy is signed: `copy-text` asks the desktop's shell to show one line for
a moment, naming the session and how many bytes it copies and never the
text (`../quickshell/CopySign.qml`), and makes the copy only where the
shell answers `shown`. The sign names the session the node proved is
asking: the act takes no word of whoever asks, and its node hands it
that address, as it does `raise-window`. The shell is asked as
`qs ipc --any-display call clipboard copied ADDRESS BYTES`, five seconds
at the most, and found as the account's own programs find it: under the
runtime folder the session's niri listens in, the home the account's
record names, since an act is handed none, and a locale, without which
Quickshell warns where its answer is read. So the shell asked is the one
started as the account's default configuration, and a shell started any
other way shows no sign and gets no copy. A sign the shell dropped,
since the person couldn't have seen it, an ask it refused, as of more
than 65536 bytes, an answer that is anything but that one word, none in
time, and a call that failed all copy nothing and end 69. Each is told
in the same words, that no sign could be shown and nothing was copied:
why the shell showed none, that the person is away, the screen locked, a
call on or the screen shared, is read from the desktop and told to no
session. Every ask that copied nothing is told the way left to it, to
say the text in its reply, which its person reads. The sign comes
first, so where niri then fails to start what holds the text, a sign
was shown for a copy never made, which the asker is told; never the
other way round.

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
seconds after its last run, so no session takes the keys over and over;
a machine says more seconds of the act itself
(`jitsusama.mycelium.acts.raise-window.apart`).

A file is shown in the account's editor, Neovim in a kitty window of its
own, but never by the account's own Neovim: its plugins start language
servers, ask git and read a folder's settings, each of which runs
something a file's folder may bring. `show-file` starts the bare program
on `view.lua` alone, at the root folder, with the file read-only and
unchangeable. It reads no settings line in the file and no `.nvim.lua`,
`.nvimrc`, `.exrc` or `.editorconfig` beside it, starts no plugin and
keeps no swap, undo or history; a kind of file brings its colours and
nothing else. It wears the account's colour scheme. The window takes the
keys as it opens, so keys meant for another window may land in it: its
shell is a program that runs nothing, so none of them runs a command.

A path is followed through every link and opened only where it ends at a
file under a folder the act's own words name (`--under`), each followed
the same way. Whoever asks adds one word, so names no folder. They hear
that the desktop was asked, or one refusal: a path that isn't there, one
that is no plain file and one that leads out from under those folders are
refused alike, and the place a link leads is never said. So an asker
learns whether a file to read stands at a path under those folders, and
nothing more of the machine. The root folder names no file. Anything of
the account that may write under those folders can still turn a path
between its being followed and its being read; whoever asks can't. The
colour scheme is the account's own Lua, read from its Neovim's folder in
each window as its own Neovim reads it at each start, so whatever of the
account writes there runs here too.

What a session sent is held in a file of the account's runtime folder
under a name made here, its ending told by the act's own word (text, a
diff or markdown), never by whoever asks. Neovim takes the file away as
it reads it, so the window holds what was sent and no file does, and
`show-file` takes it away once the window closes where Neovim never
read it.

A program here only starts something on the desktop, or moves what is on
it. None reads the desktop back to whoever asked: what a screen, a
clipboard or a list of windows holds may be no work of the realm's, and
stays on the machine. A session whose copy was made knows its sign was
shown, and one refused knows only that none was.
