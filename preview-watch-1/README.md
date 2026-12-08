# The Finder's Preview Follows the Chosen Cell

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-preview-watches-the-session` at
`ff24bc5108b2`, in the account's kitty under niri at scale 1.5, each
taken after the keys named beside it. The node is the check's
stand-in, unchanged: it answers the watch of a session and, five
seconds on, says that what the session does now has changed.

## Key by Key

| Picture            | Keys since the last | What the preview's `now` line says |
| ------------------ | ------------------- | ---------------------------------- |
| `5-y`              | (the check so far)  | No finder: Normal, on the mirror.  |
| `6-space-f`        | Space f             | "Reading what the build said"      |
| `7-no-key-pressed` | none                | "Cutting the next build"           |

The whole run, key by key: open the portal, Shift+Escape, `/waits on`,
Return, V, y (pictures 1 to 5, as before this change), Space f, no key
for five seconds, Escape, `:q`, Return, which puts the finder away, and
`:q`, Return, which closes the window.

Between `6-space-f` and `7-no-key-pressed` nothing was typed. The
check waited on kitty's screen holding the second line, which only the
portal's watch of the mirror's session could bring: the stand-in says
it on that watch's connection and nowhere else.

## What This Run Doesn't Show

The stand-in answers the watch at once, so no screen here says "its
lines aren't read yet"; the crate's own tests hold those words, and
that a read session keeping no lines says nothing there. The node on
Joel's machine wasn't asked: the room can't reach it.
