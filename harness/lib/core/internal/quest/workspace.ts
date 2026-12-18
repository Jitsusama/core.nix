/**
 * A quest's workspace: where everything a quest makes that is not its
 * record lives, such as clones, raw data, labs, runs and builds.
 *
 * It sits outside the quests folder, under a root the adapter chooses
 * (pi's is its cache directory), in a folder named by the quest's ID, so
 * anything outside pi can find a workspace's quest by name alone. Its
 * `tmp/` takes the ad-hoc writes that would otherwise land in system
 * temp. A conclude removes the whole workspace, since a cache goes with
 * its owner rather than waiting on an age: what is worth keeping moves
 * to the quest's attachments first. The disk guard reclaims one left
 * behind, as when a process still used it.
 *
 * Where the adapter names a root temporary folders lie apart in, as
 * pi's does on a machine whose workspaces another account's group
 * writes (workspace-root.ts), a quest's temporary folder is its folder
 * there and its `tmp/` takes nothing: made the account's alone, kept
 * until its quest is sealed, and removed with the workspace.
 */

import {
	closeSync,
	constants,
	existsSync,
	fchmodSync,
	fstatSync,
	lstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	readlinkSync,
	realpathSync,
} from "node:fs";
import { join, sep } from "node:path";
import {
	removerFolders,
	removeTreeOff,
} from "../../../internal/files/remove-tree.ts";
import { isHyphaId } from "../../../internal/quest/creation/id.ts";
import { conversationsIn } from "../../../internal/session/host-holds.ts";

/** A quest's workspace folder and its temporary folder. */
export interface QuestWorkspace {
	readonly dir: string;
	/** Its `tmp/`, or its folder where temporary folders lie apart. */
	readonly tmp: string;
}

/** The folder in a workspace that is its quest's temporary folder. */
const TMP = "tmp";

/**
 * Where a quest's workspace is, and its temporary folder: its folder
 * under `temps`, where temporary folders lie apart, else its `tmp/`.
 * Refuses anything that is not a quest's ID, since the folder is
 * created and emptied by name and a name like `../x` would reach
 * outside the root.
 */
export function questWorkspace(
	root: string,
	questId: string,
	temps?: string,
): QuestWorkspace {
	if (!isHyphaId(questId)) {
		throw new Error(`"${questId}" is not a hypha ID.`);
	}
	const dir = join(root, questId);
	return { dir, tmp: temps ? join(temps, questId) : join(dir, TMP) };
}

/** The bits of a mode that let a group or any other account write. */
const OTHERS_WRITE = 0o022;

/** The bits of a mode that let a group or any other account in at all. */
const OTHERS = 0o077;

/** A quest's temporary folder as made, and why it isn't the one apart. */
export interface QuestTempMade {
	readonly tmp: string;
	/** Why the folder apart was passed over for the workspace's `tmp/`. */
	readonly passedOver?: string;
}

/**
 * A quest's temporary folder, made on first need, one no group or
 * other account can write. Under `temps` it is the account's alone,
 * and the root with it; where that can't be had (another's folder, or
 * a link or a file, stands at either name) it is the workspace's own
 * `tmp/`, with why. Either is closed to a group's and others' writes
 * where it was found open to them.
 */
export function makeQuestTemp(
	root: string,
	questId: string,
	temps?: string,
): QuestTempMade {
	const own = questWorkspace(root, questId).tmp;
	const passedOver = temps
		? apartUnmade(temps, questWorkspace(root, questId, temps).tmp)
		: undefined;
	if (temps && passedOver === undefined) {
		return { tmp: questWorkspace(root, questId, temps).tmp };
	}
	mkdirSync(own, { recursive: true });
	closedToOthers(own, OTHERS_WRITE);
	return { tmp: own, ...(passedOver ? { passedOver } : {}) };
}

/** A quest's temporary folder, created on first need ({@link makeQuestTemp}). */
export function ensureQuestWorkspaceTmp(
	root: string,
	questId: string,
	temps?: string,
): string {
	return makeQuestTemp(root, questId, temps).tmp;
}

/**
 * Make the root temporary folders lie apart in, `temps`, and a quest's
 * folder `tmp` in it, each the account's alone; why not, where either
 * can't be made so.
 */
function apartUnmade(temps: string, tmp: string): string | undefined {
	try {
		mkdirSync(temps, { recursive: true, mode: 0o700 });
		const root = closedToOthers(temps, OTHERS_WRITE);
		if (root) return `${temps} ${root}`;
		if (!lstatSync(tmp, { throwIfNoEntry: false })) {
			mkdirSync(tmp, { mode: 0o700 });
		}
		const folder = closedToOthers(tmp, OTHERS);
		return folder ? `${tmp} ${folder}` : undefined;
	} catch (error) {
		return error instanceof Error ? error.message : String(error);
	}
}

/**
 * Take from the folder at `folder` whichever of the mode bits `closed`
 * it holds, by the folder opened, never by its name, which could be a
 * link by then; why not, where it is no folder itself or another
 * account's. One that can't be opened or changed is left as it stands.
 */
function closedToOthers(folder: string, closed: number): string | undefined {
	let opened: number;
	try {
		opened = openSync(
			folder,
			constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW,
		);
	} catch {
		return "is no folder itself";
	}
	try {
		const found = fstatSync(opened);
		if (process.getuid && found.uid !== process.getuid()) {
			return "is another account's";
		}
		if (found.mode & closed) fchmodSync(opened, found.mode & 0o7777 & ~closed);
		return undefined;
	} finally {
		closeSync(opened);
	}
}

/** What removing a quest's workspace came to. */
export type WorkspaceRemoval =
	| { readonly removed: true }
	| { readonly removed: false; readonly why: "none" | "in use" }
	| { readonly removed: false; readonly why: "stuck"; readonly error: unknown };

/**
 * Who works in a folder: a process by its pid, a hosted conversation by
 * its session id.
 */
export type WorkspaceUsers = (dir: string) => readonly (number | string)[];

/** What a removal of a quest's workspace finds before it takes anything. */
export interface WorkspaceStands {
	/** Its folders that stand, in the order they go: the temporary one apart first. */
	readonly folders: readonly string[];
	/** Whether something still works in one of them, which keeps them all. */
	readonly inUse: boolean;
}

/**
 * What {@link removeQuestWorkspace} would find of a quest's workspace,
 * taking nothing: the read it makes itself, so a preview of a removal
 * and the removal judge by one rule.
 */
export function workspaceStands(
	root: string,
	questId: string,
	users: WorkspaceUsers = workingIn,
	temps?: string,
): WorkspaceStands {
	const { dir } = questWorkspace(root, questId);
	const apart = temps ? questWorkspace(root, questId, temps).tmp : undefined;
	const folders = [
		...(apart && lstatSync(apart, { throwIfNoEntry: false }) ? [apart] : []),
		...(existsSync(dir) ? [dir] : []),
	];
	return {
		folders,
		inUse: folders.some((folder) => users(folder).length > 0),
	};
}

/**
 * Remove a quest's whole workspace, unless something still works in it:
 * a process whose folder or open file is inside, or a hosted
 * conversation whose folder is, keeps it for the disk guard to take once
 * it is done. One that can't all go is left under its name, for the disk
 * guard to take what is left. Once begun it finishes, though the conclude
 * that asked is called off, since half a cache is worth nothing.
 *
 * Its temporary folder under `temps`, where those lie apart, goes with
 * it by the same rules, and first, so a removal that sticks leaves the
 * workspace under its name; one that stands though the workspace went
 * before it goes alone.
 */
export async function removeQuestWorkspace(
	root: string,
	questId: string,
	users: WorkspaceUsers = workingIn,
	temps?: string,
): Promise<WorkspaceRemoval> {
	const { folders, inUse } = workspaceStands(root, questId, users, temps);
	if (folders.length === 0) return { removed: false, why: "none" };
	if (inUse) return { removed: false, why: "in use" };
	// The system's `rm`, off the thread: a walk on pi's own thread held a
	// host for 7 s on 19 Nov, and one by path follows a link a fenced
	// command swaps in mid-walk (remove-tree.ts). A workspace is scratch,
	// so read-only folders in it, as Go's module cache makes, go too.
	try {
		for (const folder of folders) {
			await removeTreeOff(folder, removerFolders(), { evenReadOnly: true });
		}
	} catch (error) {
		return { removed: false, why: "stuck", error };
	}
	return { removed: true };
}

/**
 * Everything working in `dir`: the processes `/proc` shows there, and the
 * conversations a host keeps there. A host's own process works wherever
 * it was started, so a hosted conversation open on a clone in the
 * workspace shows only on its host's roster.
 */
export function workingIn(dir: string): (number | string)[] {
	return [...processesIn(dir), ...conversationsIn(dir)];
}

/**
 * The processes whose working folder or an open file is inside `dir`,
 * read from `/proc`. None where there is no `/proc`, as on a Mac.
 */
export function processesIn(dir: string): number[] {
	let real: string;
	try {
		real = realpathSync(dir);
	} catch {
		return [];
	}
	const inside = (path: string) => path === real || path.startsWith(real + sep);
	let pids: string[];
	try {
		pids = readdirSync("/proc").filter((name) => /^\d+$/.test(name));
	} catch {
		return [];
	}
	return pids
		.filter((pid) => {
			if (inside(linkOf(`/proc/${pid}/cwd`))) return true;
			let fds: string[];
			try {
				fds = readdirSync(`/proc/${pid}/fd`);
			} catch {
				// Another account's process, or one gone since: not ours to keep.
				return false;
			}
			return fds.some((fd) => inside(linkOf(`/proc/${pid}/fd/${fd}`)));
		})
		.map(Number);
}

/** Where a `/proc` link points, or nothing once it is gone. */
function linkOf(path: string): string {
	try {
		return readlinkSync(path);
	} catch {
		return "";
	}
}
