# Starts

Where a pi that was just started settles its session before it draws
anything. `../index.ts` asks each in turn as the extension loads, and
a pi neither takes starts as any pi does. Their tests are in
`tests/extensions/quest-workflow/spawn/`.

- `launched-spawn.ts`: the pi the desktop's launcher starts for a
  spawn hands itself to its realm's host where the setting says so,
  and ends, so its window closes with no frame drawn; and what
  `scripts/spawn-decide.ts` decides of the same before any window
  opens.
- `held-start.ts`: the session that holds a hypha, told to the
  launcher before it opens anything for a start on it, as the line
  `held <address> <machine> <session> <live|parked>`; and the cheap
  read of the hypha's record and the presence files that spares the
  judge where no session could hold it.
- `hypha-holder.ts`: who holds a hypha, read by the judge of who is
  live at its tip (`../sessions/at-the-tip.ts`), loaded only for a
  hypha a session may hold.
- `no-screen-start.ts`: a pi started in a hold with `PI_SCREEN=none`
  hands its session to its realm's background host, bound with no
  screen, and becomes that session's tender (`host/tender/`), the
  same process, so its hold lasts as long as the session.
