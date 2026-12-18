/**
 * A cloud room with the cores for a gate's lanes to run beside each
 * other (scripts/gate-lanes.sh), for the tests of what the gates do
 * there: a room as room-gates.ts makes one, with a stand-in that says
 * its cores, a pnpm whose test:host says what it was given, and the
 * check a commit carries where it knows its lanes.
 */

import { chmodSync, copyFileSync, readFileSync } from "node:fs";
import { join } from "node:path";
// Imported only to be named, so `--changed` runs the files that use
// these when one changes alone: the script that runs the lanes, and
// the stand-ins for the check and for pnpm.
import "../../../scripts/gate-lanes.sh";
import "../gate-lanes-check.sh";
import "../gate-lanes-pnpm.sh";
import {
	answer,
	type Machine,
	program,
	ROOM,
	machine as room,
} from "./room-gates.ts";

/**
 * The check a commit carries, scripts/lent-check-run.sh's stand-in,
 * which names its lanes, waits for the lanes beside it and says what
 * it was given.
 */
export const LANED_CHECK = readFileSync(
	join(import.meta.dirname, "..", "gate-lanes-check.sh"),
	"utf8",
);

/** pnpm's stand-in, which runs test:host's. */
const PNPM = join(import.meta.dirname, "..", "gate-lanes-pnpm.sh");

/**
 * A cloud room whose cores are what a gate's `FAKE_CORES` says, a
 * run's share of the machine's where `FAKE_MACHINE_CORES` says more,
 * which goes with what `made` holds.
 */
export async function lanedRoom(made: string[]): Promise<Machine> {
	const on = await room(made);
	copyFileSync(PNPM, join(on.bin, "pnpm"));
	chmodSync(join(on.bin, "pnpm"), 0o755);
	program(
		on.bin,
		"nproc",
		"machine=$FAKE_MACHINE_CORES\n" +
			"if [[ $* != --all || -z $machine ]]; then machine=$FAKE_CORES; fi\n" +
			'echo "$machine"',
	);
	return on;
}

/** What `gate` answers for `sha` on a room of `cores`. */
export function onCores(
	on: Machine,
	gate: string,
	sha: string,
	cores = 16,
	given: NodeJS.ProcessEnv = {},
): Promise<{ code: number; said: string }> {
	return answer(on, gate, sha, ROOM, { FAKE_CORES: String(cores), ...given });
}
