# Tab on Portal's Row Holds the Portal's Keys

No pictures, and no keys pressed: the room has no desktop, so the
launcher never ran here. This is the launcher's own key map
(`KeyMap.qml`), run in Quickshell by its check
(`the-launcher-groups-every-shortcut`) over the account's real keys,
asked what Portal's row asks it: the keys of the program whose desktop
entry is `portal`. It was asked with Neovim's window focused and no
portal open, built from core's main at `59ed2b34419d` (before) and
from its branch `jitsusama/portal-row-tab` at `3634d7f45cb0` (after,
pull request 8711).

## What Changes

| On Portal's row          | Before                               | After                                  |
| ------------------------ | ------------------------------------ | -------------------------------------- |
| Tab, no portal open      | Nothing: the row only starts one.    | A step opens, Shortcuts its third row. |
| Tab, a portal open       | A step with its window, no keys.     | The same step, Shortcuts before Quit.  |
| A search listing both    | Portal, and Portal the layer of keys | One Portal, the program, as Neovim is. |
| Return on Shortcuts      | Not there.                           | The portal's 67 keys, in seven groups. |
| Return on the row itself | Goes to the open portal, or starts.  | Unchanged.                             |

The seven groups are Cells, Moving, Scrolling, Searching, Selecting,
Finder and Command Line, each holding the keys the portal answers to,
with where a key works when that is narrower than the whole portal.
`after.txt` is the whole of it as the key map gives it; `before.txt`
is what the same question got on main.

## Not Shown

The step itself was never drawn. What stands beside Shortcuts in it
is the launcher's own, unchanged, and is read from its code, not run
for Portal's entry: New Window, New Window Below, Shortcuts with no
portal open, as btop's row holds; with one open, Go To first, then
those, its windows, Shortcuts and Quit. On optimus, after the switch
that carries it: open the launcher, go to Portal, press Tab. A step
should open with Shortcuts in it; Return on Shortcuts should list
Cells, Moving, Scrolling, Searching, Selecting, Finder and Command
Line, and the keys under each should be the ones the portal takes.
