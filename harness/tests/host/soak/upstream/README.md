# Where a Real Slice Sends Its Requests

A real-model slice of the soak sends its requests where the machine's
own config says, with the key its environment holds. This folder holds
that reading and the gate the slice's script asks before it waits. The
[soak's guide](../README.md) says what a slice is and how one is run.

- `soak-upstream.ts` reads the base from the machine's own config and
  the key from the soak's environment, as the host reads its own, and
  says each refusal by the setting and the file that mend it.
- `real-ready.mts` asks the same before `scripts/soak-real.sh` waits on
  the machine's memory, ending 2 with the refusal the soak would say
  after the wait, and refuses a stand-in the environment names.

Each has its tests beside it: `soak-upstream.test.ts` reads made-up
configs with no file, key or proxy, and `real-ready.test.ts` runs the
gate and the script's opening over a home of its own.
