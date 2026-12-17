/**
 * The take-ups a /host case's plain pi started (scripts/host-take-up.ts).
 * Each runs on its own so it outlives that pi, so nothing a case stops
 * reaches it: a case that typed /host ends what is left of them itself,
 * and reads what one said from the log /host gave it.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { processesHere } from "./left-behind.ts";
import type { Seal } from "./seal.ts";

/** The script a take-up runs, as its command line ends its path. */
const TAKE_UP = "/scripts/host-take-up.ts ";

/** How long a killed take-up may take to go, and how often it is looked for. */
const GONE_MS = 5_000;
const GONE_LOOK_MS = 50;

/** The take-ups running in `seal`, each by its pid. */
export function takeUpsIn(seal: Seal): number[] {
	return processesHere()
		.filter(
			(one) =>
				one.environ.includes(`HOME=${seal.home}`) &&
				one.command.includes(TAKE_UP),
		)
		.map((one) => one.pid);
}

/**
 * End every take-up still running in `seal`, before the seal goes. It
 * never throws, so the cleanup after it runs: one that stays past the
 * wait is the run's own check's to name (left-behind.ts).
 */
export async function endTakeUps(seal: Seal): Promise<void> {
	for (const pid of takeUpsIn(seal)) {
		try {
			process.kill(pid, "SIGKILL");
		} catch {
			// Ended by itself since it was listed.
		}
	}
	// Looked for by its environment, which a killed process nobody has
	// reaped no longer shows, though its pid still answers a signal.
	const until = Date.now() + GONE_MS;
	while (takeUpsIn(seal).length > 0 && Date.now() < until)
		// A real pause: nothing says when a killed process has gone.
		await new Promise((look) => setTimeout(look, GONE_LOOK_MS));
}

/** What the take-up of `session` wrote in `seal`, or nothing where it kept no log. */
export function takeUpSaid(seal: Seal, session: string): string {
	const state = seal.env.XDG_STATE_HOME ?? "";
	const log = join("take-up", `${session}.log`);
	try {
		const found = readdirSync(state, { recursive: true })
			.map(String)
			.find((name) => name.endsWith(log));
		return found === undefined ? "" : readFileSync(join(state, found), "utf8");
	} catch {
		// A folder that went as it was walked: read as no log.
		return "";
	}
}
