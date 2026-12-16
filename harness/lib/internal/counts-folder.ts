/**
 * Where a machine keeps the day's counts a run asked from another
 * machine may read: one folder of pi's state, named here once for
 * the two that must agree on it. The daily measure writes it
 * (`scripts/counts-shared.ts`), and the strict profile lets a command
 * read it and nothing else of pi's state (`sandbox/strict-rules.ts`).
 *
 * It lies in pi's state so that only what runs outside every fence
 * writes it: the agent fence keeps pi's state read-only, and the
 * strict profile grants this folder to read alone.
 */

import { stateDir } from "./paths.ts";

/** The folder, down from a home folder, as the strict profile names it. */
export const COUNTS_IN_HOME = ".local/state/pi/agentic-harness.pi/counts";

/** The folder on this machine, as the measure writes it. */
export function countsDir(): string {
	return stateDir("counts");
}
