/**
 * What a session sends before and after a restart onto another tree.
 */

import type { PiToRun } from "../reload/load-check.ts";

/** How long one pi may take to load a tree and settle a turn. */
export const RESTART_WAITS_MS = 180_000;

/** What a session sent last before a restart and first after it. */
export interface AcrossRestart {
	readonly before: unknown;
	readonly after: unknown;
}

/** Why a restart could not be read. */
export interface NoRestart {
	readonly problem: string;
}

/** The two requests around a restart from one tree onto another: none read yet. */
export function sentAcrossRestart(
	_pi: PiToRun,
	_trees: { readonly from: string; readonly to: string },
	_waitMs = RESTART_WAITS_MS,
): Promise<AcrossRestart | NoRestart> {
	return Promise.resolve({ problem: "" });
}
