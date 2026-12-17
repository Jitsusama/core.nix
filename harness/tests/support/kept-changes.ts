/**
 * A quest's own change kept in a folder as the record of what each
 * quest proposed keeps it (lib/mesh/looks/own-changes.ts), with how
 * it was last read to stand, and a quest's folder on a made-up
 * machine with another machine's file of the changes it proposed laid
 * beside its record (lib/internal/carry/shared-changes.ts): what a
 * test of anything that reads that record, or shares a quest's
 * changes between machines, starts from.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { sharedChangesPath } from "../../lib/internal/carry/shared-changes.ts";
import { seatSessionsPath } from "../../lib/internal/quest/sessions/seat-sessions.ts";
import { keepProposed } from "../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../lib/mesh/looks/own-landed.ts";

/** Keep `url` in `dir` as `quest`'s change, standing as `stands`. */
export function keepStanding(
	dir: string,
	quest: string,
	url: string,
	stands: Stands,
): void {
	keepProposed(dir, quest, [url]);
	const change = ownChanges(dir, quest).find((one) => one.url === url);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, stands);
}

/** A pull request's page in a made-up repository. */
export function pullOfWidgets(number: number): string {
	return `https://github.com/acme/widgets/pull/${number}`;
}

/**
 * A standing merged onto trunk at `at`, read an hour later, of a change
 * that moved none of the harness's code.
 */
export function mergedOnTrunk(at: number, title?: string): Stands {
	return {
		state: "merged",
		readAt: at + 3_600_000,
		mergedAt: at,
		onTrunk: true,
		base: "main",
		moves: "system",
		...(title === undefined ? {} : { title }),
	};
}

/** Make `quest`'s folder under `quests`, with a README, and answer it. */
export function questHeld(quests: string, quest: string): string {
	const questDir = join(quests, quest);
	mkdirSync(join(questDir, "attachments"), { recursive: true });
	writeFileSync(join(questDir, "README.md"), `# ${quest}\n`);
	return questDir;
}

/** Have `machine` keep sessions of the quest at `questDir` beside its README, as a cloud machine does. */
export function seatKept(questDir: string, machine: string): void {
	writeFileSync(seatSessionsPath(questDir, machine), "{}\n");
}

/** The rows `machine`'s file beside the record at `questDir` holds, as written. */
export function rowsWrittenBy(questDir: string, machine: string): unknown {
	return JSON.parse(readFileSync(sharedChangesPath(questDir, machine), "utf8"))
		.changes;
}

/** What a machine's file says beside its rows. */
export interface FileSays {
	readonly written: number;
	readonly more?: number;
	readonly unkept?: boolean;
	/** The quest and machine the file names, where they differ from its place. */
	readonly names?: { readonly quest?: string; readonly machine?: string };
}

/**
 * Write `machine`'s file of `quest`'s changes beside the record at
 * `questDir`, as that machine's harness would have, and answer its
 * path.
 */
export function fileFrom(
	questDir: string,
	quest: string,
	machine: string,
	changes: readonly { readonly url: string; readonly stands?: Stands }[],
	says: FileSays,
): string {
	const path = sharedChangesPath(questDir, machine);
	mkdirSync(join(questDir, "attachments"), { recursive: true });
	writeFileSync(
		path,
		`${JSON.stringify({
			v: 1,
			quest: says.names?.quest ?? quest,
			machine: says.names?.machine ?? machine,
			written: new Date(says.written).toISOString(),
			more: says.more ?? 0,
			...(says.unkept ? { unkept: true } : {}),
			changes: changes.map((one) => ({ url: one.url, ...one.stands })),
		})}\n`,
	);
	return path;
}
