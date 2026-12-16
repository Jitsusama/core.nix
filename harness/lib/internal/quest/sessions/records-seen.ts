/**
 * Every session record a machine holds, in each registry given, for a
 * reader that lets something go where no record speaks for it and so
 * must know what it couldn't read.
 *
 * The other readers of the registry pass over a record that won't read,
 * since one torn file shouldn't blind them to the rest
 * (`loaded.ts`, `extensions/quest-workflow/sessions/records.ts`). Here
 * a record passed over is a session read as never having run: the rule
 * that a hypha a week without a living session keeps no clean snapshot
 * (`last-living.ts`) would count its hypha by a README alone. So this
 * reading says when what it couldn't read was last touched. A record's
 * file is written at each opening, leaving and close and touched every
 * minute its session runs, so no session it tells of lived later than
 * its last change; a registry that can't be listed may hold a record
 * touched at any time. The files are read off the thread, as a host
 * shares its one with every conversation.
 */

import { readdir, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import type { RecordSeen } from "./last-living.ts";
import { parseSessionRecord } from "./session-registry.ts";

/** What a reading of the registries found. */
export interface RecordsRead {
	/** The records that read, in no order. */
	readonly seen: readonly RecordSeen[];
	/**
	 * The latest a record that wouldn't read was touched, in milliseconds
	 * since the epoch: before all time where every record read, after all
	 * time where a registry couldn't be listed or a file couldn't be
	 * looked at.
	 */
	readonly unreadAt: number;
}

/** Whether an error says only that nothing is there. */
function isMissing(error: unknown): boolean {
	return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/** One registry's records, and the latest touch of what wouldn't read. */
async function readRegistry(dir: string): Promise<RecordsRead> {
	let names: string[];
	try {
		names = await readdir(dir);
	} catch (error) {
		// A realm where no session has loaded a hypha has no registry. Any
		// other refusal hides whatever records it holds.
		return {
			seen: [],
			unreadAt: isMissing(error)
				? Number.NEGATIVE_INFINITY
				: Number.POSITIVE_INFINITY,
		};
	}
	const seen: RecordSeen[] = [];
	let unreadAt = Number.NEGATIVE_INFINITY;
	await Promise.all(
		names
			.filter((name) => name.endsWith(".json"))
			.map(async (name) => {
				const path = join(dir, name);
				let touched: number;
				try {
					touched = (await stat(path)).mtimeMs;
				} catch {
					// Gone since the listing, or not to be looked at: nothing
					// says when its session last ran.
					unreadAt = Number.POSITIVE_INFINITY;
					return;
				}
				try {
					const record = parseSessionRecord(
						JSON.parse(await readFile(path, "utf8")),
					);
					if (record !== undefined) {
						seen.push({
							record,
							heartbeatAt: new Date(touched).toISOString(),
						});
						return;
					}
				} catch {
					// Half written, or not to be read: counted below.
				}
				unreadAt = Math.max(unreadAt, touched);
			}),
	);
	return { seen, unreadAt };
}

/**
 * The session records in the registries at `dirs`, one a realm, with
 * the latest touch of any that wouldn't read.
 */
export async function readRecordsSeen(
	dirs: readonly string[],
): Promise<RecordsRead> {
	const read = await Promise.all(dirs.map(readRegistry));
	return {
		seen: read.flatMap((one) => one.seen),
		unreadAt: Math.max(
			Number.NEGATIVE_INFINITY,
			...read.map((one) => one.unreadAt),
		),
	};
}
