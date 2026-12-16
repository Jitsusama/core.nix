/**
 * A quest's folder on a made-up machine, and another machine's file of
 * the changes it proposed laid beside its record
 * (lib/internal/carry/shared-changes.ts): what a test of anything that
 * shares a quest's changes between machines starts from.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { sharedChangesPath } from "../../lib/internal/carry/shared-changes.ts";
import { seatSessionsPath } from "../../lib/internal/quest/sessions/seat-sessions.ts";
import type { Stands } from "../../lib/mesh/looks/own-landed.ts";

/** A pull request's page in a made-up repository. */
export function pullOfWidgets(number: number): string {
	return `https://github.com/acme/widgets/pull/${number}`;
}

/** A standing merged onto trunk at `at`, read an hour later. */
export function mergedOnTrunk(at: number, title?: string): Stands {
	return {
		state: "merged",
		readAt: at + 3_600_000,
		mergedAt: at,
		onTrunk: true,
		base: "main",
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
