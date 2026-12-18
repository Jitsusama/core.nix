# Script Fixtures

Programs a test under `tests/scripts/` runs in a node process of its
own, so that what it proves holds for a process, not a function:

- `fence-child.mts`: pi-fence's run of a command, as `scripts/pi-fence.ts`
  does it, without the fence around it, so a test can signal it and see
  what it leaves running.
- `pi-carry-kept-in.mts`: pi-carry as `scripts/pi-carry.ts` starts it,
  but keeping its compiled code in the folder its environment names,
  so `tests/scripts/pi-carry-kept-compiled.process.test.ts` starts the
  program with node's compile cache on, which the script turns on only
  in a login's runtime folder.
- `pi-resume.mts`: `pi --session <id>` as pi's own session manager opens
  it at startup, run in the folder a carried session's node enters, so
  `tests/scripts/pi-carry.test.ts` holds an arrival to what pi resumes
  there, failing where pi would ask a question a held start can't answer.
- `stand-in-pi.mts`: pi in RPC mode as far as the restart probe drives
  one, sending the provider it is given what its tree's `request.json`
  holds, so `tests/scripts/lay-cost.test.ts` and
  `tests/lib/internal/cache/restart-probe.test.ts` hold what is done
  around a pi without loading one.
- `sudo-road.mts`: loaded ahead of `scripts/pi-fence.ts`, it answers the
  script's census with whether sudo's road out of the fence stands as
  the test laid it, so `tests/scripts/pi-fence.test.ts` reads the same
  on a machine whose image has the road and on one without.
