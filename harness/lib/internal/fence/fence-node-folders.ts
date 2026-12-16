/**
 * The folders a Mac's node serves its sockets in, named once for the
 * fence that keeps them and the rule that trusts them.
 *
 * A Mac lays no worker socket (`fence-worker-socket.ts`): its node
 * serves `<realm>.sock` in its own folder of the account's cache
 * folder, and for a release the same socket in its folder of the
 * account's temporary folder, where it served before. Both are the
 * account's, so the account's own commands could write them, and a
 * Mac's fence laid nothing over either: on 16 December a command run by
 * `pi-fence --kind fence` bound a new name beside the node's socket
 * there. Whatever can bind a name there can unlink the node's and bind
 * that, and answer in its place.
 *
 * So the Mac's fence keeps both (`fence-run.ts`): each is made first,
 * since a rule on a name not there is walked round by making it in
 * another case, read and never written, and held from the root, so
 * neither it nor a folder above it is renamed or removed and another
 * put in its place. A profile so laid refused, on that Mac that day, a
 * bind of a new name in such a folder, the same under another case, the
 * socket's removal and rename, a link made there, and the rename of the
 * folder and of the one above it. No fenced command there reaches a
 * unix socket but Nix's and the system's name lookup, so none loses a
 * node it had.
 *
 * A run whose fence can't keep them doesn't start, since the sweep,
 * which runs later and elsewhere, can't see a run that went unkept and
 * would trust what it left: where the system won't name an account's
 * folder; where that folder's own name is a link, which nothing held
 * and a command could have left to swing later; and where what stands
 * at a node folder's name is no folder, or is spelled otherwise on the
 * disk, so that the profile's rule would name wherever a link leads (a
 * read of it laid after the fence's hides) or a name the disk doesn't
 * hold. The folders above an account's are the system's to change.
 *
 * They are named as the system names the account's folders, whatever
 * the environment says: a session finds its node by variables a
 * command can set, and the folders the fence keeps must be the ones
 * the rule trusts (`extensions/work-integration/node-word-frees.ts`),
 * so both ask here. A pi that fences its own commands lays the profile
 * from the code it loaded, so one started before this still lays
 * nothing over them, until the install that carries this restarts it,
 * and a socket such a command bound there before then stays.
 */

import { lstatSync, mkdirSync, realpathSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { GETCONF_AGAIN_MS, macAccountFolder } from "../paths.ts";

/** The node's own folder in each of the account's. */
const NODE_FOLDER = "mycelium";

/** The account's folders a node serves in, as getconf names them and as a line says them. */
const ACCOUNT_FOLDERS = [
	{ name: "DARWIN_USER_CACHE_DIR", said: "cache" },
	{ name: "DARWIN_USER_TEMP_DIR", said: "temporary" },
] as const;

/** The folders a Mac's node serves in, or why they can't be named. */
export type NodeFolders = readonly string[] | { readonly unnamed: string };

/** What is read of the disk at a node folder's name. */
export interface NodeFolderDisk {
	/** What stands at a path, a link not followed, or nothing where nothing does. */
	kind(path: string): "folder" | "link" | "file" | undefined;
	/** A path as its volume spells it, or nothing where it isn't there. */
	spelled(path: string): string | undefined;
}

/** The disk as it is. */
const NODE_FOLDER_DISK: NodeFolderDisk = {
	kind(path) {
		const stat = lstatSync(path, { throwIfNoEntry: false });
		if (stat === undefined) return undefined;
		if (stat.isSymbolicLink()) return "link";
		return stat.isDirectory() ? "folder" : "file";
	},
	spelled: spelledOnDisk,
};

/**
 * `path` as its volume spells it, its links followed, or nothing where
 * it isn't there: a Mac's disk opens a name in any case, and its fence
 * judges by the one spelling the disk holds.
 */
function spelledOnDisk(path: string): string | undefined {
	try {
		return realpathSync.native(path);
	} catch {
		// Not there, so the disk spells it no way.
		return undefined;
	}
}

/**
 * An account's folder past the system's links above it and as the disk
 * spells it, or why no rule can name it: its own name must be a folder
 * and no link, since the account can change what stands there and the
 * fence holds only the names from the root to where it resolved.
 */
function accountsOwn(
	given: string,
	disk: NodeFolderDisk,
): string | { readonly why: string } {
	// getconf ends a folder with a slash, which resolve drops.
	const named = resolve(given);
	const above = disk.spelled(dirname(named));
	const at = above === undefined ? named : join(above, basename(named));
	const kind = disk.kind(at);
	if (above === undefined || kind === undefined) {
		return { why: `${named} isn't there` };
	}
	if (kind !== "folder") return { why: `${named} is a ${kind}, not a folder` };
	return disk.spelled(at) ?? at;
}

/**
 * The folders a node serves its sockets in on a Mac, as a profile's
 * rule and a socket's real place name them: the node's folder of the
 * account's cache folder and of its temporary one, each as `named`
 * names it, the system's getconf unless given. Why not where the system
 * won't name one or one's own name is no folder, since a fence that
 * kept one of the two alone would leave a node's socket in the other
 * to a command; none off a Mac.
 */
export function macNodeFolders(
	platform: NodeJS.Platform = process.platform,
	named: (name: string) => string | undefined = macAccountFolder,
	disk: NodeFolderDisk = NODE_FOLDER_DISK,
): NodeFolders {
	if (platform !== "darwin") return [];
	const held: string[] = [];
	for (const { name, said } of ACCOUNT_FOLDERS) {
		const given = named(name);
		if (!given) {
			return {
				unnamed: `the system didn't name the account's ${said} folder (getconf ${name}), and is asked again ${GETCONF_AGAIN_MS / 1000} seconds on`,
			};
		}
		const own = accountsOwn(given, disk);
		if (typeof own !== "string") {
			return { unnamed: `the account's ${said} folder, ${own.why}` };
		}
		const nodes = join(own, NODE_FOLDER);
		if (!held.includes(nodes)) held.push(nodes);
	}
	return held;
}

/**
 * Why a rule on `folder`, one of {@link macNodeFolders}, would keep no
 * node's sockets, or nothing where it would: what stands at its name
 * must be a folder, spelled on the disk as the rule spells it. A link
 * there would have the rule name where it leads, and a folder in
 * another case is one no rule names.
 */
export function unkeptNodeFolder(
	folder: string,
	disk: NodeFolderDisk = NODE_FOLDER_DISK,
): string | undefined {
	const kind = disk.kind(folder);
	if (kind === undefined) return `${folder} isn't there`;
	if (kind !== "folder") return `${folder} is a ${kind}, not a folder`;
	const spelled = disk.spelled(folder);
	return spelled === folder
		? undefined
		: `${folder} is spelled ${spelled ?? "no way"} on the disk`;
}

/**
 * Make each of `folders` that isn't there, for this account alone, as a
 * node would. The Mac's fence names a folder by its path and the Mac's
 * disk ignores case, so one not yet there could be made in another case
 * by a command, and a node would then serve in the command's folder. A
 * link or file there is left, and {@link nodeFoldersToKeep} refuses the
 * run over it.
 */
function makeNodeFoldersFirst(folders: readonly string[]): void {
	for (const folder of folders) {
		try {
			mkdirSync(folder, { mode: 0o700 });
		} catch {
			// There already, or its folder can't take it, which refuses the run.
		}
	}
}

/**
 * The folders the Mac's fence keeps for a run, each made first where
 * it wasn't there, or why the run doesn't start: `named` couldn't name
 * them, or one of them still isn't a folder spelled as its rule spells
 * it. Nothing there is moved aside as a planted code cache is
 * (`fence-temp-caches.ts`): a node may be serving behind it, and what
 * left it there is to be looked at first. The refusal is read by a
 * session in a fence, which can do neither, so it names who can: a
 * session outside one on the machine, and never the person.
 */
export function nodeFoldersToKeep(
	named: NodeFolders,
	disk: NodeFolderDisk = NODE_FOLDER_DISK,
): readonly string[] | { readonly refused: string } {
	const refusing = (why: string) => ({
		refused:
			`the fence won't start: ${why}, so the folders a node serves its sockets in ` +
			"can't be kept from this command. Where something stands there that " +
			"shouldn't, it may have been left to serve a socket in a node's place. " +
			"That is for a session outside a fence on this machine, never the " +
			"person: reach one by a need about the Mac's node folders, to look at " +
			"what it is before moving it away and to restart the node once it is gone.",
	});
	if ("unnamed" in named) return refusing(named.unnamed);
	makeNodeFoldersFirst(named);
	for (const folder of named) {
		const why = unkeptNodeFolder(folder, disk);
		if (why !== undefined) return refusing(why);
	}
	return named;
}
