# Vim's Words, Pairs That Wait, and a Chord the Terminal Delivers

Twelve screens from two real runs of the portal built from the branch
`jitsusama/portal-vim-words` at `ad6405d93dac`, in kitty under niri at
scale 1.5, each taken after the keys named beside it. The node is a
stand-in fed the realm's cells; the cell's screen is a stand-in script,
whose line `if a == b.c->d { e_1 += x[0]; }` is the one to watch.

## Key by Key, in Kitty as It Names Itself

| Picture       | Keys since the last   | What it shows                                    |
| ------------- | --------------------- | ------------------------------------------------ |
| `01-at-rest`  | open the portal       | The line names `Shift+Esc normal`.               |
| `02-7k-0`     | Shift+Escape `7k` `0` | The block on `if`, the line's first square.      |
| `03-w-w`      | `w` `w`               | On `==`: one stop for the pair of marks.         |
| `04-w-w`      | `w` `w`               | On the dot of `b.c`: a stop the old `w` passed.  |
| `05-W`        | `W`                   | On `{`: all of `b.c->d` is one big word.         |
| `06-B`        | `B`                   | Back on `b`, where `b.c->d` starts.              |
| `07-E`        | `E`                   | On `d`, where `b.c->d` ends.                     |
| `08-3-g-5`    | `3` `g` `5`           | The line says `g 5 not here`; nothing moved.     |
| `09-j`        | `j`                   | Down one line, not thirty-five.                  |
| `10-g-wait-g` | `g`, three seconds, `g` | The top of what scrolled off: the pair waited. |

The run ends with Shift+Escape, `:q`, Return, which closes the window.

## Key by Key, in Kitty Naming Itself `xterm-256color`

| Picture                     | Keys since the last | What it shows                          |
| --------------------------- | ------------------- | -------------------------------------- |
| `11-other-terminal-at-rest` | open the portal     | The line names `Ctrl+\ Ctrl+N normal`. |
| `12-ctrl-backslash-ctrl-n`  | Ctrl+\ Ctrl+N       | Normal: the chord it names is taken.   |

The run ends with `:q`, Return.
