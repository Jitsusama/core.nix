/**
 * What a tree's files are named in the handover, and the folder a
 * carry names a tree at within the work tool's trees where it names
 * it away from where it stands (start-placed.ts, along-placed.ts).
 */

import { createHash } from "node:crypto";
import { basename } from "node:path";

/**
 * What a tree's files are named in the handover: its folder's name, for
 * a person reading the folder, and a short hash of its whole path and
 * its `owner`, the session or quest whose done file names them. So two
 * trees of one name never share one, and nor do two sessions of one
 * quest carrying one tree: the handover is the quest's, and a carry
 * writing over another session's bundle would leave that session's done
 * file naming bytes it never carried. The hash is 64 bits, since a
 * clash would put one tree's bundle under another's name and nothing
 * checks for one.
 */
export function nameFor(path: string, owner: string): string {
	const readable = basename(path)
		.replace(/[^A-Za-z0-9._-]/g, "-")
		.replace(/^[.-]+/, "");
	const hash = createHash("sha256")
		.update(`${owner}\0${path}`)
		.digest("hex")
		.slice(0, 16);
	return `${readable || "tree"}-${hash}`;
}
