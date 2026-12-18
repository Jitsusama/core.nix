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
 * conversation (stays-unsaid.ts), walked by the word the packing
 * goes by of what the machine it goes to lays (arrival-takes.ts), so
 * the note names nothing its archive takes. What `tmp` holds is
 * counted and its first entries named: a session that kept a result
 * there has to read what it left, and all of them named would bury
 * the rest. Where the quest's temporary folder lies apart from its
 * scratch, as on a machine that names a store for the scratches
 * (workspace-root.ts), a carry takes none of that either, so what it
 * holds is counted and named where it lies.
 *
 * The walk is made on one archive's bounds, before the carry knows
 * whether its scratch goes in parts (scratch-parts-packed.ts): what
 * stays only for its size goes where it does, so those paths are
 * named apart, and the session is told they go or stay by how the
 * scratch is sent. Named with the rest, a session read that its
 * largest files stayed behind when every one of them had come.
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
import { CARRY_STAGING } from "../sandbox/quest-folders.ts";
import { scratchHiddenNamesSaid } from "./arrival-takes.ts";
import { messageOf } from "./message.ts";
import { type AlsoGoes, BOUNDS, WHY } from "./scratch-goes.ts";
import { staysOf } from "./scratch-packed.ts";

/** How many of a scratch's entries are named; the rest are counted. */
const NAMED = 8;

/** The quest's temporary folder, in its scratch. */
const TMP = "tmp";

/** The folder in a quest's `tmp` that jiti compiles into, or a link to it. */
const JITI = "jiti";

/** Why a path stays for its size alone, which a carry in parts takes. */
const FOR_SIZE: readonly string[] = [
	WHY.large(BOUNDS),
	WHY.pastBytes(BOUNDS),
	WHY.pastEntries(BOUNDS),
];

/** The first {@link NAMED} of `paths` in order, and how many more there are. */
const firstOf = (paths: readonly string[]) => ({
	names: [...paths].sort().slice(0, NAMED),
	more: Math.max(0, paths.length - NAMED),
});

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
	/**
	 * Those that stay only for their size, where the scratch goes in
	 * one archive, and go where it goes in parts: the first by name,
	 * and how many more.
	 */
	readonly sized?: {
		readonly names: readonly string[];
		readonly more: number;
	};
	/** How many entries its `tmp` holds, past what the harness keeps there. */
	readonly tmp: number;
	/** The first of them by name, a folder's ending `/`. */
	readonly tmpNamed?: readonly string[];
	/**
	 * The quest's temporary folder where it lies apart from the scratch
	 * and holds anything, how many entries, past what the harness
	 * keeps there, and the first of them by name; no count where it
	 * couldn't be listed.
	 */
	readonly apart?: {
		readonly folder: string;
		readonly held?: number;
		readonly named?: readonly string[];
	};
}

/** A scratch folder that couldn't be listed, and why. */
export interface ScratchUnlisted {
	readonly quest: string;
	readonly folder: string;
	readonly unread: string;
}

/**
 * A quest, its scratch folder, its temporary folder where that lies
 * apart, and what the machine its carry goes to lays of a scratch.
 */
export interface ScratchOf extends AlsoGoes {
	readonly quest: string;
	readonly folder: string;
	readonly temp?: string;
}

/**
 * The quest `quest`, where its scratch folder is under `workspaces`,
 * and where its temporary folder is under `temps`, on a machine whose
 * temporary folders lie apart from the scratches. `takes` is the word
 * of the machine its carry goes to, where its order held one.
 */
export function scratchOf(
	workspaces: string,
	quest: string,
	temps?: string,
	takes?: string,
): ScratchOf {
	return {
		quest,
		folder: join(workspaces, quest),
		...(temps ? { temp: join(temps, quest) } : {}),
		...(scratchHiddenNamesSaid(takes) ? { hiddenGoes: true } : {}),
	};
}

/**
 * The quest `quest` on this machine: its scratch folder where the
 * machine keeps scratches, and its temporary folder where the machine
 * keeps those apart ({@link scratchOf}), so a caller that leaves from
 * here names neither root; `takes` is the word of the machine it goes
 * to.
 */
export function scratchHere(quest: string, takes?: string): ScratchOf {
	return scratchOf(questWorkspacesRoot(), quest, questTempsRoot(), takes);
}

/**
 * What of the scratch folder at `folder`, of `quest`, stays when a
 * carry of the trees at `taken` packs the rest; nothing where nothing
 * stays, or no scratch is there. `temp` is the quest's temporary folder
 * where it lies apart from the scratch, and `lays` what the machine
 * the carry goes to lays.
 */
export async function scratchIn(
	folder: string,
	quest: string,
	taken: readonly string[],
	temp?: string,
	lays: AlsoGoes = {},
): Promise<ScratchThere | ScratchUnlisted | undefined> {
	try {
		const at = lstatSync(folder, { throwIfNoEntry: false });
		if (at?.isSymbolicLink()) return { quest, folder, unread: A_LINK };
		if (at?.isDirectory() === false) {
			return { quest, folder, unread: NO_FOLDER };
		}
		const { hiddenGoes } = lays;
		const stays = (await staysOf(folder, taken, { hiddenGoes })) ?? [];
		const tmp = heldIn(join(folder, TMP));
		const named = stays.filter(
			(one) => one.path !== `${TMP}/` || tmp === undefined,
		);
		const forSize = (one: { why: string }) => FOR_SIZE.includes(one.why);
		const sized = named.filter(forSize).map((one) => one.path);
		const names = named.filter((one) => !forSize(one)).map((one) => one.path);
		const apart = temp === undefined ? undefined : apartAt(temp);
		const none = names.length === 0 && sized.length === 0;
		if (none && !tmp?.held && apart === undefined) return undefined;
		return {
			quest,
			folder,
			...firstOf(names),
			...(sized.length > 0 ? { sized: firstOf(sized) } : {}),
			tmp: tmp?.held ?? 0,
			...(tmp?.held ? { tmpNamed: tmp.named } : {}),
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
	return held.held > 0 ? { folder, ...held } : undefined;
}

/** A temporary folder's entries: how many, and the first by name. */
interface Held {
	readonly held: number;
	readonly named: readonly string[];
}

/**
 * How many entries the temporary folder at `tmp` holds, less the
 * cache jiti compiles into and what a pack in the hypha's fence
 * stages there (stage.ts), and the first {@link NAMED} by name, a
 * folder's ending `/`; none where no folder is there, and undefined
 * where it can't be listed.
 */
function heldIn(tmp: string): Held | undefined {
	try {
		if (!lstatSync(tmp, { throwIfNoEntry: false })?.isDirectory()) {
			return { held: 0, named: [] };
		}
		const entries = readdirSync(tmp, { withFileTypes: true })
			.filter((entry) => entry.name !== JITI && entry.name !== CARRY_STAGING)
			.map((entry) => (entry.isDirectory() ? `${entry.name}/` : entry.name));
		return { held: entries.length, named: firstOf(entries).names };
	} catch {
		// Unlisted, it may hold a session's files, so it is named as staying.
		return undefined;
	}
}
