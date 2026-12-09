# The Portal Lists Its Own Keys

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-lists-its-keys` at `ce5c9bca4585`, in
the account's kitty under niri at scale 1.5, each taken after
the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node. Before the first
picture the window is in Normal, with no list floating.

## Key by Key

| Picture                   | Keys since the last                 |
| ------------------------- | ----------------------------------- |
| `17i-f1`                  | F1                                  |
| `17j-slash-its-words`     | `/`, `leaving the cell`             |
| `17k-escape-j-return`     | Escape, `j`, Return                 |
| `17l-space-question-mark` | `:q`, Return, Space, `?`            |

F1 floats the finder over the cell on a list titled Keys
(picture 17i). The title says `124 of 124`: the 113 keys the
portal's key file lists and the 11 places they work in. A place
is a row that starts as a sentence does, in the file's own
words, and ends in how many keys are listed under it: While
the cell has the keys, 3; In Normal, 54. Each key is a row set
in under its place, its chord and then what it does, every
row's from one column. The choice is on the first place, and
the preview beside the list says it whole: its words and
`3 keys`. A row longer than the list is cut with an ellipsis,
as Escape's is.

`/` types over the list, and `leaving the cell` is words of
what a key does, not of any chord (picture 17j). Three keys
hold them, under two places: Space w and Z Z in Normal, and
Z Z in the finder's list, which closes the finder and not the
window. The title says `5 of 124`, the three keys and their two
places, and each place counts the keys found under it. No
other place is a row.

Escape gives the keys back to the list and `j` goes down to
Space w (picture 17k). The preview says the chord, where it's
pressed and what it does. Return opens nothing and presses no
key: the line at the bottom says `nothing to open: Space w is
pressed in Normal`, and the window is still open with the list
still floating.

`:q` and Return put the list away and leave Normal. Space and
then `?` list the keys again, as F1 did, with nothing typed
and the choice on the first place (picture 17l).

After the picture `Z Z` puts the list away, `:help` and Return
list the keys a third time, and `:q` and Return put them away
again. The check holds on each of those and takes no picture of
them.

## What This Run Doesn't Show

`:h`, `:h` followed by words to type over the list, `:help`
typed while another list of the finder's floats, `-` going out
to the Portal's lists where Keys is the ninth, `dd` on a row
saying there is no cell on it to close, Return on a place's
row, a key found by its chord or by where it works, a word
that finds no key, and the node's word of its cells leaving
the choice where it is are held by the crate's tests and not
walked here. The leader's float listing `? keys` as its fifth
row is held by a test and not pictured. `gg`, `G`, a count
before `j` and `yy` are the finder's own over any list, held
by tests on its other lists and by none on this one.

Escape with nothing typed closes nothing here, as in every
list of the finder's; `:q` and `Z Z` close it. F1 and Space
then `?` list the keys only from Normal: while the cell has
the keys they go to the cell, and over a list of the finder's
neither lists them, where `:help` still does.

No run here was against Joel's desktop, a live node or a real
pi. Whether the desktop's own kitty or niri takes F1 before the
portal sees it is not shown by this run, whose kitty and niri
are the account's as the check builds them.
