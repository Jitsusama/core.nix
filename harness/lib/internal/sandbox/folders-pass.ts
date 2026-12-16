/**
 * The strict sandbox's folders of sessions and processes gone, taken
 * off the disk a bounded pass at a time.
 *
 * Each strict session is given a temporary folder of its own and a
 * folder for gcloud's settings, named by its id, and a process with
 * no session one named by its pid (`sandbox-folders.ts`). Nothing
 * removed one: a session's is kept for the session resumed, and no
 * moment says a session will never be resumed. So age bounds them: a
 * folder goes once nothing in it changed for seven days, no roster
 * holds its session for resume, no session of its name is on the mesh
 * and no process stands in it; a process's own goes only once no
 * process of its number runs where this pass can see one. A folder
 * that goes costs a session
 * resumed after that week the temporary files it left, which a
 * machine's own `/tmp` would not have kept as long; its next strict
 * command makes the folder anew, and gcloud's settings are emptied at
 * each process's first use anyway.
 *
 * What stays is counted, never guessed at. A session's folder stays
 * where a roster holds it or it is on the mesh, and where the rosters
 * or the mesh can't be read whole. Any folder stays where something
 * in it changed within the week, by its date written or its date
 * changed, where part of it can't be read, where a process stands in
 * it or the machine can't say whether one does, and where it is no
 * plain folder of this account's named as a session or a process is.
 *
 * The folders lie under `~/.cache`, which a fenced command may write,
 * so the pass holds the folder it removes from open first and names
 * every look and every removal through that open folder
 * (`../carry/held-folder.ts`): a link swapped in above cannot turn
 * the removal elsewhere. Where the folder can't be held so, as on a
 * system that names no open files, the pass counts what would go and
 * takes none. Its stamp lies in pi's state, which no fenced command
 * writes, so none can say a pass ran that never did.
 *
 * A machine's first pass takes nothing: it counts the folders that
 * may go and the bytes they hold into its stamp, which the work
 * sweep's journal says, and the pass after it takes them. A pass that
 * finds no stamp saying an earlier one ended reads as a first, which
 * fails toward keeping: a stamp that can't be read or written keeps
 * every folder. A pass takes the longest unchanged first and stops
 * once it has taken its most (`../files/pass.ts`).
 *
 * Known wrong: a file read and never written counts as unchanged, so
 * a session open a week that only reads what it left loses it. A
 * folder dated ahead of the clock stays until the clock passes it.
 * And a write that lands between the look and the removal goes with
 * the folder: the folder's own dates are looked at once more just
 * before, and nothing deeper.
 */

import { existsSync, realpathSync, type Stats } from "node:fs";
import * as fs from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { heldFolder, OPEN_FILES } from "../carry/held-folder.ts";
import {
	lastPass,
	onePass,
	type PassBudget,
	passFull,
	passHeldOff,
	stampPass,
} from "../files/pass.ts";
import { removalReason, removeNamedIn } from "../files/remove-tree.ts";
import { stateDir } from "../paths.ts";
import {
	processFolderName,
	sandboxFolders,
	temporaryFolders,
} from "./strict-rules.ts";

/** How long a folder stands after the last change in it. */
export const SANDBOX_FOLDER_KEPT_MS = 7 * 24 * 60 * 60 * 1000;

/** The least time between two passes that ended with nothing left. */
export const SANDBOX_PASS_EVERY_MS = 24 * 60 * 60 * 1000;

/** The most one pass takes: a build's folder holds this many files. */
export const SANDBOX_PASS_MOST: PassBudget = {
	entries: 200_000,
	bytes: 2 * 1024 * 1024 * 1024,
};

/** A session's id as a folder is named by one. */
const SESSION =
	/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** A process's name as `processFolderName` gives it. */
const PROCESS = /^pid-\d{1,10}(-\d{1,10})?$/;

/** Where the last pass is written down, in pi's state. */
function sandboxFoldersStamp(): string {
	return join(stateDir("sandbox-folders"), ".passed.json");
}

/** What a pass asks the machine, and when it runs. */
export interface SandboxPassAsk {
	/** The home folder the sandbox's folders lie under. */
	readonly home: string;
	/** Whether a roster holds the session `id` for resume. */
	held(id: string): Promise<"held" | "unheld" | "unknown">;
	/**
	 * The ids, in lower case, of the sessions on the mesh now, or
	 * nothing where they can't be read whole.
	 */
	living(): Promise<ReadonlySet<string> | undefined>;
	/**
	 * Which of `paths` a process stands in, or nothing where the
	 * machine can't say.
	 */
	busy(paths: readonly string[]): Promise<ReadonlySet<string> | undefined>;
	readonly stamp?: string;
	readonly now?: number;
	readonly keptMs?: number;
	readonly everyMs?: number;
	readonly most?: PassBudget;
	/** Where open files are named; a test stands in (`held-folder.ts`). */
	readonly open?: string | null;
	/**
	 * Whether a process numbered `pid` runs in this process's own pid
	 * namespace; the machine's `/proc` unless a test says.
	 */
	readonly runs?: (pid: number) => boolean;
}

/** What a pass counted; each is a number its stamp holds. */
export interface SandboxFoldersCounted {
	/** Folders removed. */
	taken: number;
	/** Folders a first pass, or one that couldn't hold their folder, left. */
	listed: number;
	/** A session's, held by a roster or on the mesh. */
	held: number;
	/** Left since a roster, the mesh, the processes or the folder was unread. */
	unknown: number;
	/** Changed within the days. */
	recent: number;
	/** A process stands in it. */
	busy: number;
	/** No plain folder of this account's named as one of these is. */
	odd: number;
	/** Wouldn't go. */
	stuck: number;
	/** What the folders taken, or listed, held. */
	bytes: number;
}

/** What a pass did. */
export interface SandboxFoldersPassed extends SandboxFoldersCounted {
	/** Unset where an earlier pass holds this one off. */
	readonly walked: boolean;
	/** Set where this pass could only count, as a machine's first. */
	readonly first?: true;
	/** Set where it stopped at the most a pass takes. */
	readonly full?: true;
	/** Why the first folder that wouldn't go stayed, in pi's words. */
	readonly stuckWhy?: string;
}

/** A folder that may go. */
interface Candidate {
	readonly name: string;
	/** Its place through the open folder it lies in. */
	readonly at: string;
	/** Its place by name, as a process's link says it. */
	readonly real: string;
	readonly held: string;
	readonly own: Stats;
	readonly newest: number;
	readonly entries: number;
	readonly bytes: number;
	/** Set where its folder is held by name alone, so it is only counted. */
	readonly countOnly: boolean;
}

function nothingCounted(): SandboxFoldersCounted {
	return {
		taken: 0,
		listed: 0,
		held: 0,
		unknown: 0,
		recent: 0,
		busy: 0,
		odd: 0,
		stuck: 0,
		bytes: 0,
	};
}

/**
 * Take the strict sandbox's folders nothing changed within `keptMs`
 * and nothing holds, unless a pass began within `everyMs`, or within
 * an hour and stopped full or never said it ended. Never rejects:
 * what can't be read or removed is counted and left.
 */
export function ageSandboxFolders(
	ask: SandboxPassAsk,
): Promise<SandboxFoldersPassed> {
	const stamp = ask.stamp ?? sandboxFoldersStamp();
	return onePass(stamp, () => passed(ask, stamp));
}

async function passed(
	ask: SandboxPassAsk,
	stamp: string,
): Promise<SandboxFoldersPassed> {
	const now = ask.now ?? Date.now();
	const counted = nothingCounted();
	const last = await lastPass(stamp);
	if (passHeldOff(last, now, ask.everyMs ?? SANDBOX_PASS_EVERY_MS)) {
		return { walked: false, ...counted };
	}
	// No pass is known to have ended here, so this one only counts.
	const first = last?.ended === undefined;
	await fs
		.mkdir(dirname(stamp), { recursive: true, mode: 0o700 })
		.catch(() => undefined);
	// A stamp that can't be put holds nothing off, and the next pass
	// reads as a first again.
	await stampPass(stamp, { began: now }).catch(() => undefined);
	const closes: (() => void)[] = [];
	let full = false;
	let whole = true;
	let stuckWhy: string | undefined;
	try {
		const may = await judged(ask, now, counted, closes);
		const took = { entries: 0, bytes: 0 };
		for (const one of may) {
			if (first || one.countOnly) {
				counted.listed += 1;
				counted.bytes += one.bytes;
				continue;
			}
			if (passFull(took, ask.most ?? SANDBOX_PASS_MOST)) {
				full = true;
				break;
			}
			const why = await taken(one);
			if (why === undefined) {
				counted.taken += 1;
				counted.bytes += one.bytes;
				took.entries += one.entries;
				took.bytes += one.bytes;
			} else if (why === "recent") {
				counted.recent += 1;
			} else {
				counted.stuck += 1;
				stuckWhy ??= why.stuck;
			}
		}
	} catch {
		// What the machine was asked failed: what was counted stands,
		// and no stamp says this pass ended, so a first one is made again.
		whole = false;
	} finally {
		for (const close of closes) close();
	}
	// Without it the stamp of its start stands, as a pass cut short.
	if (whole) {
		await stampPass(stamp, {
			began: now,
			ended: Date.now(),
			...counted,
			...(full ? { full: true } : {}),
		}).catch(() => undefined);
	}
	return {
		walked: true,
		...counted,
		...(first ? { first: true as const } : {}),
		...(full ? { full: true as const } : {}),
		...(stuckWhy === undefined ? {} : { stuckWhy }),
	};
}

/**
 * The folders that may go, the longest unchanged first, with what
 * stays counted into `counted`. Each folder held open is closed by
 * one of `closes`, once the taking is done.
 */
async function judged(
	ask: SandboxPassAsk,
	now: number,
	counted: SandboxFoldersCounted,
	closes: (() => void)[],
): Promise<Candidate[]> {
	const before = now - (ask.keptMs ?? SANDBOX_FOLDER_KEPT_MS);
	const uid = process.getuid?.();
	// A name of this process's own kind, less its number: a folder so
	// named is of a process counted where this one is.
	const ours = processFolderName().replace(/\d+$/, "");
	const runs = ask.runs ?? ((pid: number) => existsSync(`/proc/${pid}`));
	let living: ReadonlySet<string> | undefined | "unasked" = "unasked";
	const may: Candidate[] = [];
	for (const named of [
		temporaryFolders(ask.home),
		sandboxFolders(ask.home, {}).gcloud,
	]) {
		const root = underRealCache(named);
		if (root === undefined) continue;
		const held = heldFolder(
			root,
			ask.open === undefined ? OPEN_FILES : ask.open,
		);
		if (held === undefined) {
			// Not there is nothing to take; there and not held is unread.
			if (await stands(root)) counted.unknown += 1;
			continue;
		}
		closes.push(() => held.close());
		let names: string[];
		try {
			names = await fs.readdir(held.at);
		} catch {
			counted.unknown += 1;
			continue;
		}
		for (const name of names) {
			const at = join(held.at, name);
			let own: Stats;
			try {
				own = await fs.lstat(at);
			} catch {
				// Gone since it was listed.
				continue;
			}
			const session = SESSION.test(name);
			if (
				!own.isDirectory() ||
				(uid !== undefined && own.uid !== uid) ||
				!(session || PROCESS.test(name))
			) {
				counted.odd += 1;
				continue;
			}
			if (session) {
				if (living === "unasked") living = await ask.living();
				if (living === undefined) {
					counted.unknown += 1;
					continue;
				}
				const status = living.has(name.toLowerCase())
					? "held"
					: await ask.held(name);
				if (status !== "unheld") {
					counted[status === "held" ? "held" : "unknown"] += 1;
					continue;
				}
			} else if (
				name.startsWith(ours) &&
				/^\d+$/.test(name.slice(ours.length)) &&
				runs(Number(name.slice(ours.length)))
			) {
				// Its process, or a later one of its number, still runs.
				counted.busy += 1;
				continue;
			}
			const weight = { newest: changedAt(own), entries: 1, bytes: 0 };
			const stays =
				weight.newest >= before ? "recent" : await weighed(at, before, weight);
			if (stays !== undefined) {
				counted[stays === "recent" ? "recent" : "unknown"] += 1;
				continue;
			}
			may.push({
				name,
				at,
				real: join(held.lies() ?? root, name),
				held: held.at,
				own,
				...weight,
				countOnly: held.byName === true,
			});
		}
	}
	if (may.length === 0) return may;
	const busy = await ask.busy(may.map((one) => one.real));
	if (busy === undefined) {
		counted.unknown += may.length;
		return [];
	}
	counted.busy += may.filter((one) => busy.has(one.real)).length;
	return may
		.filter((one) => !busy.has(one.real))
		.sort((a, b) => a.newest - b.newest);
}

/**
 * `named`, a folder two below `~/.cache`, spelled from where that
 * folder really lies: the home's own links are the machine's, and
 * only one laid below `~/.cache` is a fenced command's to lay.
 * Nothing where no such folder stands.
 */
function underRealCache(named: string): string | undefined {
	const sandbox = dirname(named);
	try {
		return join(
			realpathSync(dirname(sandbox)),
			basename(sandbox),
			basename(named),
		);
	} catch {
		// No cache folder: no sandbox ever made one here.
		return undefined;
	}
}

/** Whether anything stands at `path`, itself and not what it leads to. */
async function stands(path: string): Promise<boolean> {
	try {
		await fs.lstat(path);
		return true;
	} catch {
		// Gone, or not to be looked at: nothing to count there.
		return false;
	}
}

/** When `own` last changed, by its date written or its date changed. */
function changedAt(own: Stats): number {
	return Math.max(own.mtimeMs, own.ctimeMs);
}

/**
 * Weigh everything under `folder` into `weight`, answering `recent`
 * at the first thing changed since `before` and `unread` where part
 * of it can't be read; nothing where all of it was read and is older.
 */
async function weighed(
	folder: string,
	before: number,
	weight: { newest: number; entries: number; bytes: number },
): Promise<"recent" | "unread" | undefined> {
	try {
		for await (const entry of await fs.opendir(folder)) {
			const at = join(folder, entry.name);
			const own = await fs.lstat(at);
			const changed = changedAt(own);
			if (changed >= before) return "recent";
			weight.newest = Math.max(weight.newest, changed);
			weight.entries += 1;
			if (!own.isDirectory()) {
				weight.bytes += own.size;
				continue;
			}
			const stays = await weighed(at, before, weight);
			if (stays !== undefined) return stays;
		}
	} catch {
		// Unreadable, or gone under the look as something works there.
		return "unread";
	}
	return undefined;
}

/**
 * Remove `one` through the folder held open, answering nothing once
 * it is gone, `recent` where its folder is no longer the one judged
 * or changed since, and why in pi's words where it wouldn't go.
 */
async function taken(
	one: Candidate,
): Promise<undefined | "recent" | { stuck: string | undefined }> {
	try {
		const now = await fs.lstat(one.at);
		if (
			!now.isDirectory() ||
			now.ino !== one.own.ino ||
			now.dev !== one.own.dev ||
			changedAt(now) !== changedAt(one.own)
		) {
			return "recent";
		}
	} catch {
		// Gone since it was judged: somebody else's taking, or a writer's.
		return "recent";
	}
	try {
		removeNamedIn(one.held, one.name);
		return undefined;
	} catch (error) {
		return { stuck: removalReason(error) };
	}
}
