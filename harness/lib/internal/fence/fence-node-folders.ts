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
 * They are named as the system names the account's folders, whatever
 * the environment says: a session finds its node by variables a
 * command can set, and the folders the fence keeps must be the ones
 * the rule trusts (`extensions/work-integration/node-word-frees.ts`),
 * so both ask here. A pi that fences its own commands lays the profile
 * from the code it loaded, so one started before this still lays
 * nothing over them, until the install that carries this restarts it.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { join } from "node:path";

/** The node's own folder in each of the account's. */
const NODE_FOLDER = "mycelium";

/** The account's folders a node serves in, as getconf names them. */
const ACCOUNT_FOLDERS = [
	"DARWIN_USER_CACHE_DIR",
	"DARWIN_USER_TEMP_DIR",
] as const;

/** How long getconf may take to name a folder; it answers in milliseconds. */
const GETCONF_MS = 2000;

/** What getconf named each folder, kept once it has: an account's don't move. */
const named = new Map<string, string>();

/**
 * A Mac account's folder as the system names it, by Apple's own
 * getconf, or nothing where it won't say; asked again then, since a
 * busy machine's getconf may not start.
 */
function accountFolder(name: string): string | undefined {
	const kept = named.get(name);
	if (kept !== undefined) return kept;
	try {
		const folder = execFileSync("/usr/bin/getconf", [name], {
			encoding: "utf8",
			timeout: GETCONF_MS,
			stdio: ["ignore", "pipe", "ignore"],
		}).trim();
		if (folder) named.set(name, folder);
		return folder || undefined;
	} catch {
		// No getconf, or one that won't name it: no folder is known.
		return undefined;
	}
}

/**
 * The folders a node serves its sockets in on a Mac, each past its
 * links, as a profile's rule and a socket's real place name it: the
 * node's folder of each of `folders`, the account's cache and temporary
 * folders unless given. One the system won't name, or that isn't there
 * to resolve, is left out; none off a Mac.
 */
export function macNodeFolders(
	platform: NodeJS.Platform = process.platform,
	folders: () => readonly (string | undefined)[] = () =>
		ACCOUNT_FOLDERS.map(accountFolder),
): readonly string[] {
	if (platform !== "darwin") return [];
	const held: string[] = [];
	for (const folder of folders()) {
		if (!folder) continue;
		let own: string;
		try {
			own = realpathSync(folder);
		} catch {
			// Not there, so no node serves in it and no rule can name it.
			continue;
		}
		const nodes = join(own, NODE_FOLDER);
		if (!held.includes(nodes)) held.push(nodes);
	}
	return held;
}

/**
 * Make each of `folders` that isn't there, for this account alone, as a
 * node would. The Mac's fence names a folder by its path and the Mac's
 * disk ignores case, so one not yet there could be made in another case
 * by a command, and a node would then serve in the command's folder; one
 * already there is held whatever case names it. A link or file there is
 * left: the profile keeps its name from being removed, and the rule
 * frees nothing by a socket behind it.
 */
export function makeNodeFoldersFirst(folders: readonly string[]): void {
	for (const folder of folders) {
		try {
			mkdirSync(folder, { mode: 0o700 });
		} catch {
			// There already, or its folder can't take it.
		}
	}
}
