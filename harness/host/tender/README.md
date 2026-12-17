# Host Tender

What a hold keeps for a session that runs with no screen of pi's.

Such a session runs in its realm's host, which binds it with no screen
(../engine/headless.ts). Its node still started it in a hold, as it
starts any session, and reads that hold to know the session lives. So
the pi the hold started hands the session to the host and becomes this
program (../../extensions/quest-workflow/starts/no-screen-start.ts), which
keeps one connection to the host (../service/tended.ts) and ends when
the session does. The hold then lives as long as the session, and
stopping the hold closes the session.

The session's process is its host's, so nothing the node reads says
which hold it is in. The tender tells its machine's node, on a second
connection it keeps, and tells it again whenever the node closes that
one (mycelium's PROTOCOL.md, A Session's Tender). That word ends
nothing: where the node refuses it or isn't there, the session runs on
and only reads as held by no hold.

The way back to pi's screen is a move to plain pi, steered by the
session's person through its machine's node (`{"act":"move","to":"pi"}`).
The session leaves its host once nothing of its own is out, the host
tells the tender `released` with the session's log and folder, and the
tender becomes the pi it was handed as it started: the same process, on
that log, in that folder, without the variable that asked for no screen
and without what its first start alone was given. Handed no pi, or
where the folder can't be entered, it says so and ends, and the session
is opened again from its log.

- tender.mjs: the tender. Plain JavaScript on node's own modules, with
  no import from the package, so it starts without the package's loader
  and holds little memory: one of these runs for every session with no
  screen on a machine. Its file's comment says each way it ends, and the
  one case left wrong.
