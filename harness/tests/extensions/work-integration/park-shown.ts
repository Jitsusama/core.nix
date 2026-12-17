/**
 * A session the mesh shows parked, as the sweep's own signs read one:
 * its presence, its park's marker and the log a wake starts it from,
 * under a state folder the test stubbed.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { writeParked } from "../../../lib/internal/session/park.ts";
import { presenceFileName } from "../../../lib/mesh/presence.ts";
import { presence } from "../../support/worker-node.ts";

const DAY_MS = 24 * 60 * 60 * 1000;

/** The session parked, unless a case names another. */
export const PARKED = "01a2-parked";

/** The log a wake starts {@link PARKED} from, under `home`. */
export const parkedLog = (home: string) => join(home, "parked.jsonl");

/**
 * Show a session on the mesh as parked `daysAgo` in `folder`, under
 * the state folder `home` holds, on `quest` where one is given.
 */
export function parkShown(
	home: string,
	folder: string,
	daysAgo: number,
	quest?: string,
): void {
	const shown = join(
		home,
		"state",
		"pi",
		"agentic-harness.pi",
		"mesh-workflow",
		"presence",
	);
	mkdirSync(shown, { recursive: true });
	writeFileSync(
		join(shown, presenceFileName(PARKED)),
		JSON.stringify({ ...presence(PARKED), state: "parked", cwd: folder }),
	);
	writeFileSync(parkedLog(home), "");
	writeParked({
		session: PARKED,
		sessionFile: parkedLog(home),
		cwd: folder,
		addresses: ["W0RK3R"],
		parkedAt: new Date(Date.now() - daysAgo * DAY_MS).toISOString(),
		pid: 1,
		wake: "",
		...(quest === undefined ? {} : { quest }),
	});
}
