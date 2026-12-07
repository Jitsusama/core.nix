# Normal Mode With Vi's Cursor

Fourteen screens from one real run of the portal built from the branch
`jitsusama/portal-says-its-keys` at its head `d5a810115a03`, in kitty
under niri at scale 1.5, each taken after the keys named beside it.
They replace the thirteen taken at `2b58dd3306cd`: the head since fixes
three faults a review found, and `01b-escape` is the one that shows.

## Key by Key

| Picture                | Keys since the last | What it shows                                       |
| ---------------------- | ------------------- | --------------------------------------------------- |
| `01-opened`            | open the portal     | The finder over the first cell, as before.          |
| `01b-escape`           | Escape              | The finder gone, `NOR`, the block at the prompt.    |
| `02-at-rest`           | `i`                 | The cell, and under it no bar: `Shift+Esc normal`.  |
| `03-shift-escape`      | Shift+Escape        | `NOR` on a shaded bar, a steady block at the prompt.|
| `04-5-waits`           | `5`                 | The count waiting, at the line's right.             |
| `05-5k`                | `k`                 | The block five rows up, the count gone.             |
| `06-w-w`               | `w` `w`             | Two words on.                                       |
| `07-dollar`            | `$`                 | The line's last letter.                             |
| `08-0-20k`             | `0` `2` `0` `k`     | The line's start, then twenty rows up.              |
| `09-gg`                | `g` `g`             | The top of what scrolled off: `13 lines back`.      |
| `10-ctrl-d`            | Ctrl+d              | Half a screen down, the block going with the view.  |
| `11-G`                 | `G`                 | The bottom again.                                   |
| `12-i-hello`           | `i` `hello`         | The keys the cell's again, typed at its prompt.     |
| `13-colon`             | Shift+Escape `:`    | `CMD :` with what it would take, as before.         |

The run ends with Escape, Shift+Escape, `:q`, Return, which closes the
window.

## What Changed Since the First Set

- `01b-escape`: leaving the opening finder by Escape, or opening a cell
  by Alt+n, left the block in the top left corner for good. It now
  stands where the cell's cursor is until a key of his moves it.
- A cell that took the other screen (an editor, a pager) while the
  block stood back in what scrolled off ended the window at the next
  frame. A test proves it no longer does; no picture shows it.
- `gg` or `G` onto a row with nothing on it left the block at the
  row's far right. It rests on the first square now, as Vim's does.

## What the Pictures Don't Say

- The cell is a stand-in: a shell script that prints sixty lines and a
  prompt that looks like pi's. The node is a stand-in too, fed the real
  list of the realm's cells. A room can't reach the live node.
- One scale, one opening. In a second opening within one nested run the
  picture harness's Return reaches the portal as a bare Escape. An
  events log proved it is the harness (wtype under a nested niri), not
  the portal.
- `g` then `g` must come within 300 ms, as a pair's first key waits
  today. His Neovim waits as long as he likes. That is the next change.
- `w`, `b` and `e` part words at spaces, brackets, quotes, commas and
  colons only, where Vim also parts at every other punctuation mark.
- Search, selection, the finder as a modal list and `:ls` are the
  changes after this one, each with its own pictures.
