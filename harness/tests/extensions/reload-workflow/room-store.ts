/**
 * The store a stand-in room's seat is sat on: a folder of its own
 * holding three harnesses, `was`, `now` and `next`, each with what a
 * room's launcher needs of one. The cases of a room's seat lay their
 * node's link to one or another of them.
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

/** What a room's launcher needs of a harness before it starts on one. */
const NEEDED = [
	"extensions/sandbox-file-interceptor/index.ts",
	"extensions/shell-workflow/index.ts",
	"extensions/secret-scrub-interceptor/index.ts",
];

/**
 * Makes such a store in a folder named from `prefix`, and says where.
 * Each harness named in `short` is left an empty folder, less than a
 * launcher needs. The folder is its caller's to remove.
 */
export function roomStore(
	prefix: string,
	short: readonly string[] = [],
): string {
	const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
	for (const name of ["was", "now", "next"]) {
		mkdirSync(join(root, name));
		if (short.includes(name)) continue;
		for (const file of NEEDED) {
			mkdirSync(dirname(join(root, name, file)), { recursive: true });
			writeFileSync(join(root, name, file), "");
		}
	}
	return root;
}
