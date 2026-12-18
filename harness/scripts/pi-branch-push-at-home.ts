/**
 * Push commits to the branch of one of the person's own open pull
 * requests, for a session on a machine the branch's host refuses, as
 * the act a home machine declares runs it: the commit the host now
 * holds, the pull and whether it held the commit already, one JSON
 * object, on stdout.
 *
 * A machine made for the work has an address of its own, which an
 * owner that lists the addresses its repositories answer refuses, so
 * a push there asks its node for the act `branch-push` on the machine
 * that made it (lib/core/review/posting/home/push.ts). That machine's
 * configuration declares the act as the words of one command, to
 * which its node adds the one page asked, the branch's, and what the
 * asker fed is this program's standard input:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-branch-push-at-home.ts \
 *         --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE < fed
 *
 * A row that names repositories, each as OWNER/NAME or OWNER/* for
 * every one of an owner's, holds the push to them; one that names
 * none lets it go to any repository on a listed host.
 *
 * The sign-in never crosses. What is fed is one line of JSON, naming
 * the commit pushed, the head the asker last read and whether the
 * push replaces, and after it a thin bundle of git's, at most
 * 16,777,216 bytes together. Whether it is pushed is judged here,
 * from what the host says: one open pull of the account signed in on
 * this machine has that branch of that repository as its head, the
 * branch is not the default one, and the pull is neither set to
 * merge itself nor standing in a merge queue
 * (lib/core/review/posting/home/push-at-home.ts).
 *
 * It needs of the fence an act runs in: `git` and `gh` on its path
 * with this machine's sign-in to the host, the host's API and its
 * git address in reach; a temporary folder, where the bundle is
 * unpacked and which is removed; and the folder `for-machines` in
 * the review state folder, to write, where every pass and refusal is
 * a line. It writes nothing else there.
 *
 * It ends 0 with its answer; 3 where its words, the page, the line or
 * the bundle are in no shape it reads; 4 where the host holds another
 * head than the push names, or commits it would drop; 5 where the
 * host names no one such pull, the branch is the default one or the
 * pull is to merge with nobody reading it; and
 * 1 where the host could not be read or took no push. Each but 0
 * says why in one line on stderr.
 */

import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnExec } from "../lib/core/exec/index.ts";
import { type ActEnded, endAs } from "../lib/core/review/posting/home/acted.ts";
import { PUSH_MOST_BYTES } from "../lib/core/review/posting/home/push.ts";
import { pushAtHome } from "../lib/core/review/posting/home/push-at-home.ts";
import { ENDS } from "../lib/core/review/posting/home/wire.ts";
import {
	recordedIn,
	writtenForMachinesFile,
} from "../lib/core/review/posting/posted.ts";
import { tidyTree } from "../lib/internal/files/remove-tree.ts";

/** What was fed, or nothing where it is past its bound. */
async function fed(): Promise<Buffer | undefined> {
	const pieces: Buffer[] = [];
	let bytes = 0;
	for await (const piece of process.stdin) {
		const held = Buffer.isBuffer(piece) ? piece : Buffer.from(String(piece));
		bytes += held.length;
		if (bytes > PUSH_MOST_BYTES) return undefined;
		pieces.push(held);
	}
	return Buffer.concat(pieces);
}

const input = await fed();
const folder = await mkdtemp(join(tmpdir(), "pi-branch-push-at-home-"));
let ended: ActEnded;
try {
	ended =
		input === undefined
			? {
					code: ENDS.shape,
					why: `what was fed is more than ${PUSH_MOST_BYTES} bytes`,
				}
			: await pushAtHome(
					{
						exec: spawnExec(),
						record: recordedIn(writtenForMachinesFile()),
						folder,
					},
					process.argv.slice(2),
					input,
				);
} finally {
	// A store left behind is the temporary folder's to lose: how the
	// push ended is said either way.
	tidyTree(folder);
}
endAs("pi-branch-push-at-home", ended);
