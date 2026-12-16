/**
 * Take back the links a test run's sockets were named by.
 *
 * A socket whose path passes what a Unix address holds is bound and
 * reached through a link to its folder, kept in a short folder of the
 * harness's own (lib/internal/socket-name.ts). The harness makes one
 * for each long folder that holds a socket, which on a machine is a
 * handful, and leaves them to whatever clears its temp and runtime
 * folders. A test run under a session's temp folder makes one for
 * nearly every folder a test serves a socket in, some thousands, and
 * its root is removed at its end, so each would be left leading
 * nowhere.
 *
 * So the run's end removes the links that lead into its own root, and
 * no others: a link into another run's root, or one the person's own
 * pi made, is some other process's, live for all this one can tell. A
 * run killed outright leaves its links, as it leaves its root; one is
 * taken over when a later folder is given its name, and the rest go
 * with the folder they lie in.
 */

import { lstatSync, readdirSync, readlinkSync, unlinkSync } from "node:fs";
import { join, sep } from "node:path";
import { shortFolders } from "../../lib/internal/socket-name.ts";

/**
 * Remove from each of `folders` the links that lead to `root` or into
 * it, and say how many went. A folder that isn't there, or a link gone
 * meanwhile, is passed by.
 */
export function clearSocketLinks(
	root: string,
	folders: readonly string[] = shortFolders(),
): number {
	let cleared = 0;
	for (const folder of folders) {
		let names: string[];
		try {
			names = readdirSync(folder);
		} catch {
			// Never made, as where no socket's path was long: nothing to clear.
			continue;
		}
		for (const name of names) {
			const link = join(folder, name);
			try {
				if (!lstatSync(link).isSymbolicLink()) continue;
				const target = readlinkSync(link);
				if (target !== root && !target.startsWith(root + sep)) continue;
				unlinkSync(link);
				cleared += 1;
			} catch {
				// Gone since it was listed, taken by another run's end or by
				// the harness giving its name to a folder still there.
			}
		}
	}
	return cleared;
}
