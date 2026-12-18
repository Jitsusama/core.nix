/**
 * What a test of the own-council gate stands on: commands really run,
 * and a finished council written into a ledger.
 */

import { execFile } from "node:child_process";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import {
	type ChangeRef,
	createRunStore,
} from "../../../../../lib/core/review/index.ts";

/** Run `command` for real, as the gate's git reads want it. */
export const exec: Exec = async (command, args) =>
	new Promise((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code: error ? Number(error.code ?? 1) : 0,
				stdout: String(stdout),
				stderr: String(stderr),
			}),
		),
	);

/** A range of `repo` no host holds yet, as a council is held on one. */
export function rangeOf(repo: string, ends: string): ChangeRef {
	return {
		provider: "local-range",
		repo: { key: repo },
		id: ends,
		label: ends,
	};
}

/** Write a finished council on `change` into `ledger`, having read `witness`. */
export async function councilHeld(
	ledger: string,
	change: ChangeRef,
	witness: string,
): Promise<void> {
	await createRunStore(ledger).record(change, {
		id: `council-${change.id}`,
		round: "council",
		startedAt: new Date().toISOString(),
		participants: [{ id: "hawk", role: "reviewer" }],
		outcomes: [{ participantId: "hawk", findingIds: [] }],
		witness,
	});
}
