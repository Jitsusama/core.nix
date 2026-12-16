/**
 * What of a quest's scratch folder stays on this machine when a carry
 * takes the rest, for the session to be told of before it goes.
 *
 * A carry packs the scratch's plain files and folders into one
 * archive beside its done file (scratch-goes.ts says what goes), and
 * its done file names what stayed. A cloud machine is turned down
 * once its sessions are carried, so what stayed is then out of reach,
 * and a session reads no done file: so the paths that stay are
 * listed here too, as a walk of the scratch tells them before
 * anything is packed, for the session to be told of in its own
 * conversation (stays-unsaid.ts). For a machine that doesn't lay the
 * quest's temporary folder, what `tmp` holds is counted: named, its
 * entries would bury the rest. For one that does, the folder goes
 * as the rest does, and what stays in it is named with the rest.
 *
 * Left out, as a carry leaves them out without a word: the handover,
 * what the harness itself keeps in a scratch, a tree the carry takes
 * that lies there, and in `tmp` what the harness itself keeps (the
 * cache jiti compiles into among it). A scratch that is a link
 * isn't walked.
 */

import { lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { scratchHiddenSaid, scratchTmpSaid } from "./arrival-takes.ts";
import { messageOf } from "./message.ts";
import { type AlsoGoes, isTmpOwn } from "./scratch-goes.ts";
import { staysOf } from "./scratch-packed.ts";

/** How many of a scratch's entries are named; the rest are counted. */
const NAMED = 8;

/** The quest's temporary folder, in its scratch. */
const TMP = "tmp";

/** Why a scratch that is a link has no listing. */
const A_LINK = "it is a link, which isn't followed";

/** Why a scratch that is a file, or anything else, has no listing. */
const NO_FOLDER = "it isn't a folder";

/** What of one quest's scratch folder stays here when a carry goes. */
export interface ScratchThere {
	readonly quest: string;
	readonly folder: string;
	/** The first paths that stay, by name, a folder's ending `/`. */
	readonly names: readonly string[];
	/** How many there are past those named. */
	readonly more: number;
	/** How many entries its `tmp` holds, past what the harness keeps there. */
	readonly tmp: number;
}

/** A scratch folder that couldn't be listed, and why. */
export interface ScratchUnlisted {
	readonly quest: string;
	readonly folder: string;
	readonly unread: string;
}

/** A quest's scratch folder here, as a carry is told of it. */
export interface ScratchHere extends AlsoGoes {
	readonly quest: string;
	readonly folder: string;
}

/**
 * The quest `quest` and where its scratch folder is under
 * `workspaces`, for a carry to a machine whose own word of what its
 * arrival takes is `takes`, where an order held one.
 */
export function scratchOf(
	workspaces: string,
	quest: string,
	takes?: string,
): ScratchHere {
	return {
		quest,
		folder: join(workspaces, quest),
		tmpGoes: scratchTmpSaid(takes),
		hiddenGoes: scratchHiddenSaid(takes),
	};
}

/**
 * What of the scratch folder at `folder`, of `quest`, stays when a
 * carry of the trees at `taken` packs the rest, with what `lays`
 * says the machine it goes to lays; nothing where nothing stays, or
 * no scratch is there.
 */
export async function scratchIn(
	folder: string,
	quest: string,
	taken: readonly string[],
	lays: AlsoGoes = {},
): Promise<ScratchThere | ScratchUnlisted | undefined> {
	const tmpGoes = lays.tmpGoes === true;
	try {
		const at = lstatSync(folder, { throwIfNoEntry: false });
		if (at?.isSymbolicLink()) return { quest, folder, unread: A_LINK };
		if (at?.isDirectory() === false) {
			return { quest, folder, unread: NO_FOLDER };
		}
		const stays = (await staysOf(folder, taken, lays)) ?? [];
		const tmp = tmpGoes ? 0 : heldIn(join(folder, TMP));
		const names = stays
			.map((one) => one.path)
			// Counted, its name says nothing more; where it goes, it stayed whole.
			.filter((path) => path !== `${TMP}/` || tmp === undefined || tmpGoes)
			.sort();
		if (names.length === 0 && (tmp ?? 0) === 0) return undefined;
		return {
			quest,
			folder,
			names: names.slice(0, NAMED),
			more: Math.max(0, names.length - NAMED),
			tmp: tmp ?? 0,
		};
	} catch (error) {
		// It may hold a session's files, so that it wasn't listed is said.
		return { quest, folder, unread: messageOf(error) };
	}
}

/**
 * How many entries the temporary folder at `tmp` holds, less what
 * the harness itself keeps there; none where no folder is there,
 * and undefined where it can't be listed.
 */
function heldIn(tmp: string): number | undefined {
	try {
		if (!lstatSync(tmp, { throwIfNoEntry: false })?.isDirectory()) return 0;
		const own = (name: string) => isTmpOwn(`${TMP}/${name}`);
		return readdirSync(tmp).filter((name) => !own(name)).length;
	} catch {
		// Unlisted, it may hold a session's files, so it is named as staying.
		return undefined;
	}
}
