/**
 * What the machine's sweep of session folders reads of the machine
 * itself, apart from its records and its node: a folder's bytes,
 * the mounts that lie in one, the records of who holds which tree
 * and whether they can be read, the sessions it keeps a log of, and
 * whether a handover marks a session as carried from it and not
 * come back (`lanes-pass.ts` has the rule, and
 * `extensions/quest-workflow/sessions/lanes-swept.ts` the pass that
 * asks these).
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { loggedSessionIds } from "../../core/session/engine-folders.ts";
import { recordsOff } from "../../core/work/memory.ts";
import { bytesOf, entriesUnder } from "../../core/work/set-aside/folders.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { namesIn } from "../carry/record-reads.ts";
import { carriedAway } from "../carry/went.ts";
import { thisMachineRead } from "../machine/machine.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { treeRecordDir } from "../work-records.ts";
import type { HeldTree } from "./lane-goes.ts";

/** How long one folder's bytes are counted for, and all of them together. */
const FOLDER_SIZED_MS = 20_000;
const ALL_SIZED_MS = 4 * 60_000;

/** Counts each folder's bytes for a while, and all of them for a while longer. */
export function sizing(
	now: () => number = Date.now,
): (
	folder: string,
) => Promise<{ readonly bytes: number; readonly more: boolean }> {
	const until = now() + ALL_SIZED_MS;
	return async (folder) => {
		const stop = Math.min(until, now() + FOLDER_SIZED_MS);
		let bytes = 0;
		try {
			for await (const entry of entriesUnder(folder)) {
				bytes += bytesOf(entry.seen);
				if (now() > stop) return { bytes, more: true };
			}
		} catch {
			// What couldn't be read is there all the same.
			return { bytes, more: true };
		}
		return { bytes, more: false };
	};
}

/**
 * Why a mount lies at or under `path`, by this process's own table of
 * mounts, or why that couldn't be read; nothing where none does. A
 * take would walk into what is mounted and empty it.
 */
export function mountedUnder(
	path: string,
	table: () => string = () => readFileSync("/proc/self/mountinfo", "utf8"),
): string | undefined {
	let text: string;
	try {
		text = table();
	} catch (error) {
		return `this machine's mounts couldn't be read (${oneLine(messageOf(error))}), so whether one lies in it isn't known`;
	}
	for (const line of text.split("\n")) {
		const point = (line.split(" ")[4] ?? "").replace(
			/\\([0-7]{3})/g,
			(_, octal: string) => String.fromCharCode(Number.parseInt(octal, 8)),
		);
		if (point === path || point.startsWith(`${path}/`)) {
			return `a mount lies in it at ${point}, which a take would empty`;
		}
	}
	return undefined;
}

/**
 * Why the records of who holds which tree can't be read now, or
 * nothing. Unread, they would name nobody holding a tree in a folder.
 */
export function heldUnread(dir: string = treeRecordDir()): string | undefined {
	try {
		readdirSync(dir);
		return undefined;
	} catch (error) {
		const gone =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		if (gone) return undefined;
		return `the tree records in ${dir} couldn't be read (${oneLine(messageOf(error))}), so who holds a tree in it isn't known`;
	}
}

/**
 * Every tree the records in `dir` name with who holds it, standing
 * or not, read whole now: none where no such folder is, and a throw
 * where the reading wasn't made, or made fewer trees than the folder
 * lists records, since that reading passes over a record that is
 * half written or that nobody may read, or where the folder lists
 * other records once it was made than before, since a record
 * written meanwhile may be one it passed. The listing a session
 * answers its own asks from answers none where it couldn't be read,
 * which would let a folder go that a session's tree lies in.
 */
export async function heldNow(
	dir: string = treeRecordDir(),
	read: (dir: string) => Promise<{
		readonly trees: readonly { path: string; sessions?: unknown }[];
	}> = recordsOff,
): Promise<readonly HeldTree[]> {
	const unread = heldUnread(dir);
	if (unread !== undefined) throw new Error(unread);
	if (!existsSync(dir)) return [];
	const listed = () =>
		readdirSync(dir)
			.filter((name) => name.endsWith(".json"))
			.sort();
	const records = listed();
	const { trees } = await read(dir);
	if (listed().join("\n") !== records.join("\n")) {
		throw new Error(
			`the tree records in ${dir} changed while they were read, so who holds a tree in it isn't known this pass`,
		);
	}
	if (trees.length < records.length) {
		throw new Error(
			`${records.length - trees.length} of the ${records.length} tree records in ${dir} didn't read, so who holds a tree in it isn't known`,
		);
	}
	return trees.map((tree) => ({
		path: tree.path,
		sessions: Array.isArray(tree.sessions) ? tree.sessions : [],
	}));
}

/**
 * The id of every session this machine keeps a log of, in lower
 * case, as the count of the host engine's folders reads them
 * (`lib/core/session/engine-folders.ts`): in `dir` where one is
 * given, else in the folder pi is told to keep them in and the
 * account's own, both, a log lying there or up to two folders
 * down, where a carried session's does. A throw where no such
 * folder stands or one wasn't read whole: a machine that began a
 * session keeps a folder of logs, so none standing is one not
 * found, and a log not seen is not a log gone.
 */
export async function loggedIds(
	dir?: string,
	env?: Record<string, string | undefined>,
): Promise<string[]> {
	const ids = await loggedSessionIds({
		...(dir === undefined ? {} : { sessions: dir }),
		...(env === undefined ? {} : { env }),
	});
	if (ids === undefined) {
		throw new Error(
			`the session logs ${dir === undefined ? "this machine keeps" : `in ${dir}`} weren't read whole, or no folder of them stands, so which sessions began here isn't known`,
		);
	}
	return [...ids];
}

/** What says whether a session left this machine alive; this machine's own where left out. */
export interface LeftRead {
	/** The folder every hypha's scratch lies in. */
	readonly workspaces?: string;
	/** This machine, as its carries name their handover. */
	readonly here?: string;
	readonly now?: () => number;
}

/**
 * How a handover on this machine marks a session as carried from
 * it and not come back, or nothing where none does
 * (`lib/internal/carry/went.ts`): the node keeps a leaving thirty
 * days and says nothing of one whose start elsewhere wasn't
 * marked, and the done file the carry wrote here stays. The
 * hyphae's scratch folders are listed once, at the first asking,
 * and read strictly: a folder of them, this machine's name or a
 * done file that is there and can't be read throws. No log is
 * read, so a session that has run here since, with no arrival
 * recorded, still reads as away, which keeps.
 */
export function leftHere(
	read: LeftRead = {},
): (id: string) => string | undefined {
	let at:
		| { workspaces: string; here: string; listed: readonly string[] }
		| undefined;
	return (id) => {
		if (at === undefined) {
			const workspaces = read.workspaces ?? questWorkspacesRoot();
			at = {
				workspaces,
				here: read.here ?? thisMachineRead(),
				listed: namesIn(workspaces, true),
			};
		}
		const away = carriedAway({
			...at,
			session: id,
			now: (read.now ?? Date.now)(),
			sure: true,
		});
		return away === undefined
			? undefined
			: `a handover on this machine (${away.quests.join(", ")}) says it was carried from here on ${new Date(away.at).toISOString()} and hasn't come back`;
	};
}
