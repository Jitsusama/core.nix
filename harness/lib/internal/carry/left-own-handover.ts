/**
 * What lies under a scratch's own `handover` folder that no carry
 * takes, for the record a machine keeps of a session that left it
 * (left-record.ts).
 *
 * A scratch's `handover` is the harness's name: a packing passes it
 * over whole and names nothing in it as staying, since what the
 * harness keeps there is read by its own name. A session can still
 * write there. On 17 December one that moved had laid a folder of
 * 337 files and two bundles in it for the cells it helped, read
 * whole by its arrival and by its done file, and found short only
 * by asking the session. So the machine left looks, and names what
 * is there that is no carry's.
 *
 * A carry's own are a machine's folder, known by the done file, or
 * a done file set aside, it holds; an empty folder, which holds
 * nothing to lose; and the folders the node keeps there by name
 * (`outbox`, `gates`, `lends`). Anything else right in it is the
 * session's: a folder counted through, a file by its bytes, a link
 * or anything else as one entry that is never followed.
 *
 * What it doesn't do: look inside a machine's folder for a file no
 * done file names, or read past {@link WALKED_MOST} entries, past
 * which it says so and the count is of what it read.
 */

import { lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { codesShown, cutMiddle } from "../../mesh/one-line.ts";
import { count, verb } from "../../ui/count.ts";
import { HANDOVER } from "./handover.ts";

/** The folders the node keeps right in a handover by name. */
const NODES_OWN = new Set(["outbox", "gates", "lends"]);

/** How a file's name ends where a carry, or its node, wrote it for a session. */
const CARRYS_OWN =
	/\.(done|carry-dropped|carry-opened|carry-failed|arrival|left)\.json$/;

/** The most entries read in all: a look costs a moment, never a walk of millions. */
const WALKED_MOST = 20_000;

/** How many of them are named. */
const NAMED_MOST = 8;

/** The most of one name that is said. */
const NAME_MOST = 120;

/** What a scratch's own `handover` holds that no carry takes. */
export interface OwnHandover {
	/** How many entries, each folder and what is in it counted. */
	readonly entries: number;
	/** The bytes of the plain files among them. */
	readonly bytes: number;
	/** The first of them right in the folder, a folder's name ending `/`. */
	readonly named: readonly string[];
	/** Set where more lay there than were read. */
	readonly past?: true;
}

/** What a walk has counted so far. */
interface Walked {
	entries: number;
	bytes: number;
	past: boolean;
}

/** The names in `folder`, in order; none where it can't be listed. */
function namesIn(folder: string): string[] {
	try {
		return readdirSync(folder).sort();
	} catch {
		// Gone since it was seen, or not to be listed: nothing is counted in it.
		return [];
	}
}

/** Counts the entry at `path` into `walked`, and through it where it is a folder. */
function walk(path: string, walked: Walked): void {
	if (walked.entries >= WALKED_MOST) {
		walked.past = true;
		return;
	}
	let at: ReturnType<typeof lstatSync>;
	try {
		at = lstatSync(path);
	} catch {
		// Gone since it was listed: nothing of it is here to lose.
		return;
	}
	walked.entries += 1;
	if (at.isFile()) walked.bytes += at.size;
	if (!at.isDirectory()) return;
	for (const name of namesIn(path)) walk(join(path, name), walked);
}

/** Whether the folder at `path` is one a carry keeps for a machine, or holds nothing. */
function isCarrys(path: string): boolean {
	const names = namesIn(path);
	return names.length === 0 || names.some((name) => CARRYS_OWN.test(name));
}

/**
 * What the `handover` folder of the scratch at `scratch` holds that
 * no carry takes, or nothing where it is no folder or can't be
 * listed. No link is followed: one right in it is one entry, and
 * the folder itself is read only where it is a folder and no link.
 */
export function ownHandover(scratch: string): OwnHandover | undefined {
	const folder = join(scratch, HANDOVER);
	try {
		if (!lstatSync(folder).isDirectory()) return undefined;
	} catch {
		// No handover here: the session laid nothing in one.
		return undefined;
	}
	const walked: Walked = { entries: 0, bytes: 0, past: false };
	const named: string[] = [];
	for (const name of namesIn(folder)) {
		if (NODES_OWN.has(name) || name === ".writing") continue;
		const path = join(folder, name);
		let isFolder: boolean;
		try {
			isFolder = lstatSync(path).isDirectory();
		} catch {
			// Gone since it was listed.
			continue;
		}
		if (isFolder && isCarrys(path)) continue;
		walk(path, walked);
		if (named.length < NAMED_MOST) {
			const shown = codesShown(cutMiddle(name, NAME_MOST));
			named.push(isFolder ? `${shown}/` : shown);
		}
	}
	return {
		entries: walked.entries,
		bytes: walked.bytes,
		named,
		...(walked.past ? { past: true as const } : {}),
	};
}

/** What a record says of `own`, which holds something. */
export function ownSaid(own: OwnHandover): string {
	const more = own.past ? ", and more than were read" : "";
	return `${count(own.entries, "entry", "entries")} (${count(own.bytes, "byte")}${more}) ${verb(own.entries, "lies", "lie")} under its scratch's own handover, which no carry takes: ${own.named.join(", ")}`;
}
