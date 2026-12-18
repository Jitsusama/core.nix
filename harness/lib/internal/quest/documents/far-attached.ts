/**
 * The attachments of a hypha another machine keeps, as its node lists
 * them.
 *
 * A hypha's attachments are files under its folder, read by their path
 * on a machine that keeps the hypha. A session on a machine that holds
 * no such folder has no path to read, and `show` read a far hypha's
 * README and documents through the node and nothing it attaches: five
 * sessions on one machine were refused so in a day (4KG38Y's need,
 * pain-6f906da69a). A node lists a hypha's attachments under the name
 * `attachments`, a line a file with its size, the last line counting
 * those it leaves out, and answers each file by the name its list
 * gives. This reads that list, and what a session names beneath a
 * hypha as the name a node is asked by.
 *
 * The list is text another machine wrote: a line that names no file
 * is passed over, and a name is taken as a node's only where it is a
 * plain path beneath `attachments`.
 */

import { isRecord } from "../../record.ts";

/** The name a node lists a hypha's attachments under. */
export const ATTACHMENTS = "attachments";

/** A file beneath a hypha's attachments, by a plain path downward. */
const BENEATH = /^attachments(?:\/[A-Za-z0-9][A-Za-z0-9._-]*)+$/u;

/** The longest name a node is asked by. */
const NAME_MOST = 255;

/** One attachment as a list names it: its path from the hypha's folder. */
export interface AttachedFile {
	readonly name: string;
	readonly bytes: number;
}

/** What a node's list of a hypha's attachments says. */
export interface Attached {
	/** The files it names, in its order; a name may come twice. */
	readonly files: readonly AttachedFile[];
	/** How many more the hypha attaches than the list names. */
	readonly unnamed: number;
}

/**
 * The name a node is asked by for what `below` names beneath a hypha:
 * the list of its attachments, or one of them by the name that list
 * gives. None where it names neither.
 */
export function attachedName(below: string): string | undefined {
	if (below === ATTACHMENTS) return below;
	return below.length <= NAME_MOST && BENEATH.test(below) ? below : undefined;
}

/** A line of a list as the JSON it is; nothing where it is none. */
function entryOf(line: string): unknown {
	try {
		return JSON.parse(line);
	} catch {
		// Another machine's text: a line that is no JSON says nothing.
		return undefined;
	}
}

/** A count a list gives: a whole number above nought, or nought. */
function counted(value: unknown): number {
	return typeof value === "number" && Number.isSafeInteger(value) && value > 0
		? value
		: 0;
}

/**
 * The files `list` names and how many it leaves unnamed, as its last
 * line counts them. A list that doesn't end on its count says of none
 * that it is left out.
 */
export function attachedIn(list: string): Attached {
	const lines = list.trimEnd().split("\n");
	const files = lines.flatMap((line) => {
		const entry = entryOf(line);
		const name = isRecord(entry) ? entry.name : undefined;
		return isRecord(entry) && typeof name === "string"
			? [{ name, bytes: counted(entry.bytes) }]
			: [];
	});
	const last = entryOf(lines.at(-1) ?? "");
	return {
		files,
		unnamed: isRecord(last) ? counted(last.unsaid) + counted(last.past) : 0,
	};
}
