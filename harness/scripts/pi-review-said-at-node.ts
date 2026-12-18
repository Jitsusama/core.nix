/**
 * Print what this machine's node lists of the person's biddings, or
 * of their arrangements, as one line: the reader a fenced act's row
 * runs before its fence, for the program that posts a review in the
 * person's name for another machine (scripts/pi-review-at-home.ts).
 *
 * That program holds a post the person bid to be shown or declined,
 * and lets one go that they arranged. In a fence it is given no
 * socket of the node's, so the act's row names this reader twice, as
 * commands its node runs first, as this account, with none of the
 * asker's words; what each prints is laid inside the fence as a
 * read-only file whose path the program finds in PI_REVIEW_BIDDINGS
 * and PI_REVIEW_ARRANGEMENTS (lib/mesh/biddings-told.ts):
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-review-said-at-node.ts \
 *         bidding|arrangement [--realm NAME]
 *
 * It asks the node's own socket alone, never a worker's. Run with an
 * empty environment, it takes the runtime folder as /run/user/UID
 * and the realm as the one this machine keeps, so a machine that
 * holds more than one realm names it with --realm.
 *
 * It ends 0 with its line; 3 where its words are in no shape; and 1
 * where no node listed the kind, so that a post is never made on a
 * guess of what the person said. Each but 0 says why in one line on
 * stderr.
 */

import { saidForRow } from "../lib/mesh/biddings-told.ts";
import { nodeSocket } from "../lib/mesh/node.ts";

/** The node's socket in `realm`, or in the realm this machine keeps. */
function socket(realm?: string): string | undefined {
	const uid = process.getuid?.();
	return nodeSocket({
		...(uid === undefined ? {} : { XDG_RUNTIME_DIR: `/run/user/${uid}` }),
		...process.env,
		...(realm === undefined ? {} : { MYCELIUM_REALM: realm }),
	});
}

const ended = await saidForRow(process.argv.slice(2), socket);
if ("out" in ended) {
	process.stdout.write(ended.out, () => process.exit(0));
} else {
	process.stderr.write(`pi-review-said-at-node: ${ended.why}\n`, () =>
		process.exit(ended.code),
	);
}
