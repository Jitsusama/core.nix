# Bring a Closed Cell Back With u

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-u-reopens-a-cell` at `9bf87ec50c91`, in
the account's kitty under niri at scale 1.5. The window is opened
by `portal --realm check --hold` with no cell named, against a
stand-in node that holds eight cells and a stand-in for the
desktop's shell, on the path as `qs`. The cell closed here ran
under the strict fence, as the stand-in node's record of its
session says.

## Step by Step

| Picture              | Keys since the last |
| -------------------- | ------------------- |
| `17f-no-key-pressed` | see `dd-1`          |
| `17g-u`              | u                   |
| `17h-no-key-pressed` | none                |

Picture 17f is where `dd-1` ends: `/Launcher`, Escape, `dd` and
Return closed The Launcher Finds a Cell by Its Name, the node
said it had gone, the list is `0 of 7` and the line says it
closed.

`u` takes that close back (picture 17g). The portal runs
`qs ipc call sessions reopen` with one more word, an object
whose `sessions` lists the one session: its `id`, `id-LAUNCH`,
its `cwd`, `/home/joel/core.nix/trees/launch`, `"window": false`,
which asks the shell to open no window for it, and as `env` the
fence it ran under, `{"PI_SANDBOX":"strict"}`; and the stand-in
shell answers `taken`. The line says, at the right,

    bringing The Launcher Finds… back · its row returns once it
    runs

and the list is still `0 of 7`, since nothing runs yet. With no
key pressed, six seconds on, the stand-in node says the cell
again: its row is back, chosen, with its preview beside it, the
list is `1 of 8`, and the line says

    The Launcher Finds… is back

(picture 17h).

## What the Stand-Ins Hold It To

The stand-in shell refuses anything but the door's own words:
one object whose `sessions` lists each by a plain-word `id`, a
`cwd` from the root and `"window": false`, with an `env` that
names `PI_SANDBOX` as `fence` or `strict` and nothing else, or
no `env`. The stand-in node takes a session back only under the
fence its record says it ran under, so a portal that dropped the
fence would be answered `taken 0 of 1`, and one that dropped the
word for no window would be refused; the walk would fail either
way, the row never returning.

## What This Run Doesn't Show

Nothing in the check starts a session again, so that the real
shell begins it held, with no window, is the shell's own tests'
to show and not this run's. A close of several taken back at
once, `u` again for the close before, `u` from another list or a
finder floated again, `u` before a cell has ended, a cell that
ran on another machine or whose record names no fence, and a
shell that refuses or doesn't answer are held by the crate's
tests.

No run here was against Joel's desktop, the real shell, a live
node or a real pi, and no real session was closed or reopened.
