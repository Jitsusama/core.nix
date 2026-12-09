# A Portal Names Its Cell Again When Focus Comes Back

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-names-the-cell-on-focus` at
`373f4f35b844`, in the account's kitty under niri at scale 1.5.
The window is opened by `portal --realm check --hold` with no
cell named, against a stand-in node that holds eight cells. The
cell shown here is STEWRD, "The Steward Keeps What Waits on
Joel", chosen in the finder as `names-the-cell-1` pictures.

## Key by Key

| Picture              | What was done since the last        |
| -------------------- | ----------------------------------- |
| `29-a-cell-chosen`   | see `names-the-cell-1`              |
| `29-focus-come-back` | niri to the workspace below, then   |
|                      | back up; no key pressed             |

Picture 29-a is where `names-the-cell-1` ends: the keys are
the cell's, the line's left says `Shift+Esc normal`, and the
name that stood over the cell as the window came to show it is
gone by itself.

niri is then told `focus-workspace-down` and
`focus-workspace-up`, which takes the desktop's focus from the
portal's window to an empty workspace and gives it back. No
key is pressed. The window hears kitty report that focus came
back and names its cell again (picture 29-focus-come-back): a
band the window's width in the accent over the middle of the
cell's screen, the name in bold with its letters set apart,
the address STEWRD beneath. The cell is drawn above and below
it as it was, its cursor at its prompt, and the keys are still
the cell's. The check then holds that the name is gone with no
key pressed and that the keys are the cell's, before it sends
the cell Page Up.

## What This Run Doesn't Show

The name stands a second and a half, which a busy builder can
miss: the check pictures it where a look comes in time and is
held only to its being gone after. That it stands from when
the window heard focus come back and for that moment, that
focus leaving names nothing, and that under the finder it
isn't drawn but stands once the finder is put away within its
moment are held by the crate's tests and not walked here.

Going to another window on the same workspace and back is not
walked; it is the same report from the terminal.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
