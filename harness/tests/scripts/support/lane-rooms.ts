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
import { scriptsHolding } from "./gate-folder.ts";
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

/** The line of gate-lanes.sh that holds the gate's word for its unit lane's count. */
const UNIT_WORD = /^GATE_UNIT_WORKERS=.*$/m;

/**
 * The gates' scripts in `from` with their word for the unit lane's
 * count set to `word`: `from` itself where that is its word, and
 * otherwise a copy with the word written in, made once for the test
 * file that asks and gone when its tests end. The word is the
 * scripts' own, which nothing a gate is given can set, and one line
 * puts the lane back to four files at once or lets the gate name it
 * more. So what a gate does at either word is held whichever way the
 * word stands, and a head that moves the word moves no case.
 */
export function scriptsNamingUnit(word: string, from: string): string {
	const line = `GATE_UNIT_WORKERS=${word}`;
	return scriptsHolding("gate-lanes.sh", UNIT_WORD, line, from);
}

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
