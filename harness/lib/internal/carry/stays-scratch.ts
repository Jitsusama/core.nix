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
 * conversation (stays-unsaid.ts). What `tmp` holds is counted: named,
 * its entries would bury the rest. Where the quest's temporary folder
 * lies apart from its scratch, as on a machine that names a store for
 * the scratches (workspace-root.ts), a carry takes none of that
 * either, so what it holds is counted where it lies.
 *
 * Left out, as a carry leaves them out without a word: the handover,
 * what the harness itself keeps in a scratch, a tree the carry takes
 * that lies there, and in `tmp` the cache jiti compiles into. A
 * scratch that is a link isn't walked.
 */

import { lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import {
	questTempsRoot,
	questWorkspacesRoot,
} from "../quest/workspace/workspace-root.ts";
import { messageOf } from "./message.ts";
import { staysOf } from "./scratch-packed.ts";

/** How many of a scratch's entries are named; the rest are counted. */
const NAMED = 8;

/** The quest's temporary folder, in its scratch. */
const TMP = "tmp";

/** The folder in a quest's `tmp` that jiti compiles into, or a link to it. */
const JITI = "jiti";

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
	/**
	 * The quest's temporary folder where it lies apart from the scratch
	 * and holds anything, and how many entries, past what the harness
	 * keeps there; no count where it couldn't be listed.
	 */
	readonly apart?: { readonly folder: string; readonly held?: number };
}

/** A scratch folder that couldn't be listed, and why. */
export interface ScratchUnlisted {
	readonly quest: string;
	readonly folder: string;
	readonly unread: string;
}

/** A quest, its scratch folder, and its temporary folder where that lies apart. */
export interface ScratchOf {
	readonly quest: string;
	readonly folder: string;
	readonly temp?: string;
}

/**
 * The quest `quest`, where its scratch folder is under `workspaces`,
 * and where its temporary folder is under `temps`, on a machine whose
 * temporary folders lie apart from the scratches.
 */
export function scratchOf(
	workspaces: string,
	quest: string,
	temps?: string,
): ScratchOf {
	return {
		quest,
		folder: join(workspaces, quest),
		...(temps ? { temp: join(temps, quest) } : {}),
	};
}

/**
 * The quest `quest` on this machine: its scratch folder where the
 * machine keeps scratches, and its temporary folder where the machine
 * keeps those apart ({@link scratchOf}), so a caller that leaves from
 * here names neither root.
 */
export function scratchHere(quest: string): ScratchOf {
	return scratchOf(questWorkspacesRoot(), quest, questTempsRoot());
}

/**
 * What of the scratch folder at `folder`, of `quest`, stays when a
 * carry of the trees at `taken` packs the rest; nothing where nothing
 * stays, or no scratch is there. `temp` is the quest's temporary folder
 * where it lies apart from the scratch.
 */
export async function scratchIn(
	folder: string,
	quest: string,
	taken: readonly string[],
	temp?: string,
): Promise<ScratchThere | ScratchUnlisted | undefined> {
	try {
		const at = lstatSync(folder, { throwIfNoEntry: false });
		if (at?.isSymbolicLink()) return { quest, folder, unread: A_LINK };
		if (at?.isDirectory() === false) {
			return { quest, folder, unread: NO_FOLDER };
		}
		const stays = (await staysOf(folder, taken)) ?? [];
		const tmp = heldIn(join(folder, TMP));
		const names = stays
			.map((one) => one.path)
			.filter((path) => path !== `${TMP}/` || tmp === undefined)
			.sort();
		const apart = temp === undefined ? undefined : apartAt(temp);
		if (names.length === 0 && (tmp ?? 0) === 0 && apart === undefined) {
			return undefined;
		}
		return {
			quest,
			folder,
			names: names.slice(0, NAMED),
			more: Math.max(0, names.length - NAMED),
			tmp: tmp ?? 0,
			...(apart ? { apart } : {}),
		};
	} catch (error) {
		// It may hold a session's files, so that it wasn't listed is said.
		return { quest, folder, unread: messageOf(error) };
	}
}

/**
 * The temporary folder apart at `folder` and what it holds, where it
 * holds anything or couldn't be listed, since it may then hold a
 * session's files.
 */
function apartAt(folder: string): ScratchThere["apart"] {
	const held = heldIn(folder);
	if (held === undefined) return { folder };
	return held > 0 ? { folder, held } : undefined;
}

/**
 * How many entries the temporary folder at `tmp` holds, less the
 * cache jiti compiles into; none where no folder is there, and
 * undefined where it can't be listed.
 */
function heldIn(tmp: string): number | undefined {
	try {
		if (!lstatSync(tmp, { throwIfNoEntry: false })?.isDirectory()) return 0;
		return readdirSync(tmp).filter((name) => name !== JITI).length;
	} catch {
		// Unlisted, it may hold a session's files, so it is named as staying.
		return undefined;
	}
}
