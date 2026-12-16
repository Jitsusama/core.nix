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

- tender.mjs: the tender. Plain JavaScript on node's own modules, with
  no import from the package, so it starts without the package's loader
  and holds little memory: one of these runs for every session with no
  screen on a machine. Its file's comment says each way it ends, and the
  one case left wrong.
