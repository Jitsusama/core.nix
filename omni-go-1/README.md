# The Portal Reached Through Omni

Core's branch `jitsusama/omni-opens-a-session` at `ad21366311c6`
(pull request 8751): `omni mycelium session go` runs the portal with
every word after it.

`1-opened.png` is the screen once `omni mycelium session go --socket
SOCKET --hold` had opened in the account's kitty on niri nested in a
build's sandbox, against the stand-in node of core's check
`portal-takes-keys-in-kitty-on-niri`. That check was run once by
hand with kitty starting the portal by those words in place of
`portal --socket SOCKET --hold`, and nothing else changed: it passed
every step, and its five pictures were the same files byte for byte
as the five in `in-kitty-1`, so only the first is kept here. The
keys typed and what the check held after each are in that folder's
table.

## What a Terminal Says

Typed at the omni and the portal built from that commit, in a shell
with no terminal on standard input for the last two:

```text
$ omni mycelium session
Usage:  omni mycelium session COMMAND

An agent at work, which mycelium calls a cell

Commands:
  list  Every session, or what one is
  go    Goes to a session here: one named, the first needing Joel, or the finder
  new   Starts a session on a link or words
  talk  Steers a session from standard input
  move  Carries a session to another machine

Run 'omni mycelium session COMMAND --help' for more on a command.

$ omni mycelium session go --help
Usage:  omni mycelium session go [WORDS]...

Goes to a session here: one named, the first needing Joel, or the finder

Arguments:
  [WORDS]...  Given to portal as typed, flags included

Examples:
  omni mycelium session go  Runs portal
  omni mycelium session go -- --help
                            Portal's own help

Run 'omni --help' for the options every command takes.

$ omni session go ABC < /dev/null
✕ portal draws on a terminal
  its window is the terminal it's typed in, and this isn't one
  try  mycelium cells
(exit 64)

$ omni session g < /dev/null
✕ g is short for go
  a short word is read only at a terminal, so no script depends on one
  try  omni session go
(exit 64)
```

The third shows omni become the portal: the refusal and its exit are
the portal's own. The fourth is the kit's rule for a word cut short
in a script; at a terminal `omni session g` runs what `go` runs.

## Not Shown

- The portal reached through omni on Joel's own desktop against the
  live node: the room can't run one.
- The finder opened this way: the stand-in node has one cell that
  needs him, so the portal goes to it.
- Tab after `omni mycelium session go`: omni's completion offers no
  session's name there yet.
- A machine without the portal, where the route ends 69 naming it,
  as omni's own tests hold of any route.
