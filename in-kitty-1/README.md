# The Kept Check's Own Pictures

Five screens that core's new check
`portal-takes-keys-in-kitty-on-niri` gave as its output, built from
core's branch `jitsusama/portal-in-kitty` at `f2f0a409bdc1` (pull
request 8739). These are not from a splice run by hand, as every
folder before this one was: they are what the check writes each time
it passes, the portal in the account's kitty with the account's own
kitty and niri configuration, on niri nested in the build's sandbox
at 2880 by 1800 and scale 1.5. Every build of it that passed, 32
so far across four versions of the check, gave the same
five files byte for byte. One build failed, and showed a fault of
the check: on a busy builder the release of a key came later than
the account's repeat delay, kitty repeated the key, and the search
read "/waitss on". The check now runs niri with no key repeating,
which is the one thing of the account's niri it changes.

The node is a stand-in holding eight made-up cells, one of which
needs Joel and two of which are stuck. The cell is a script that
asks kitty for what pi asks of a terminal, then prints forty lines,
three standing lines and a prompt. No cell of his realm is in it.

`lines.png` is the bottom of the five, stacked.

## Key by Key

| Picture                    | Keys since the last   | The line after                                        | What the check holds before the next key                                              |
| -------------------------- | --------------------- | ----------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `1-opened`                 | None: `portal --hold` | "Shift+Esc normal"; "1 of 1 needs you".               | niri's one window is titled by the cell that needs him; kitty's screen has its words. |
| `2-shift-escape`           | Shift+Escape          | NOR; "2 stuck".                                       | The portal's line opens with NOR.                                                     |
| `3-slash-a-pattern-return` | `/waits on`, Return   | NOR; "1 of 1 · search hit BOTTOM, continuing at TOP". | The line held the search as typed; after Return it opens with NOR.                    |
| `4-capital-v`              | `V`                   | V-L; "1 line · 2 stuck".                              | The line opens with V-L.                                                              |
| `5-y`                      | `y`                   | NOR; "1 of 1 · 2 stuck".                              | The clipboard holds "waits on  rooms link to rooms" and its end of line; NOR again.   |

The run ends with `:q`, Return. The check holds that the line held
the command as typed, that niri then lists no window, and that
the portal and kitty each ended with no failure. No picture is taken of that: there is
nothing left to picture.

The title it waits for is "◉ π - The Mirror Builds Every Hour -
core.nix", the mark read from the account's theme.

## Not Shown

- The portal against the live node in Joel's own kitty: the room
  can't run one.
- The finder, the leader's float, the command line's completion and
  every other key: the portal's own tests hold those through a
  pseudo-terminal, and this check types only what is above.
- `V`, `y`, `/` and `:` with Shift held as a keyboard sends them:
  wtype types them as text. Only Shift+Escape goes with Shift held.
- A narrower window: the column is maximized, some 230 columns.
- The check failing, which leaves no pictures, since a failed build
  has no output; it says what kitty's screen read instead. Broken on
  purpose, it failed with Shift+Escape left out ("Shift+Escape
  hadn't given Normal"), with no cell needing him in the stand-in
  node (on the title), with the last Return left out (the window
  stayed open), with kitty's folder of the account left out (at
  the first read of kitty's screen, which only the account's
  kitty.conf allows), and with the portal's end written as 7 ("the
  portal ended with 7 once :q was typed").
