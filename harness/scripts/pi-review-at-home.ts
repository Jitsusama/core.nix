/**
 * Post one review in the person's name on a pull request, for a
 * session on a machine the pull's host refuses, as the act a home
 * machine declares runs it: what it posted, one JSON object, on
 * stdout.
 *
 * A machine made for the work has an address of its own, which an
 * owner that lists the addresses its repositories answer refuses, so
 * a review written there asks its node for the act `review-post` on
 * the machine that made it (lib/core/review/posting/home/asked.ts). That
 * machine's configuration declares the act as the words of one
 * command, to which its node adds the one page asked, and the draft
 * is this program's standard input:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-review-at-home.ts \
 *         --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE < draft
 *
 * A row that names repositories, each as OWNER/NAME or OWNER/* for
 * every one of an owner's, holds the post to them; one that names
 * none lets it go to any repository on a listed host.
 *
 * The sign-in never crosses. The draft is one JSON object of the
 * commit the review read, its verdict, its summary and its line
 * remarks, read whole or not at all and never as a word of a command
 * (lib/core/review/posting/home/wire.ts). Whether it is posted is judged here,
 * from what the host says of the pull and what this machine keeps,
 * and from nothing the asker says of itself
 * (lib/core/review/posting/home/judge.ts).
 *
 * It needs of the fence an act runs in: `gh` on its path with this
 * machine's sign-in to the host, and the host's API in reach; the
 * package config, to read; the folder `for-machines` in the review
 * state folder and nothing else of it, to read and write, where it
 * keeps what this road posted; and, where the
 * person's biddings are to hold a post or their arrangement to let
 * one go, the node's socket; or, where the fence gives none, the two
 * files its row's reader laid, named in PI_REVIEW_BIDDINGS and
 * PI_REVIEW_ARRANGEMENTS (scripts/pi-review-said-at-node.ts), which
 * are then read in the sockets' place. One named without the other,
 * or a file that doesn't read, ends 3 and posts nothing.
 *
 * The person's say is asked again as the last step before the post,
 * so a decline or a bid to be shown the review, made while the host
 * was read, holds it. A socket answers what stands then. The files
 * are read again, and each says when its reader asked the node: one
 * read more than ten seconds from that step ends 9 and posts
 * nothing, and the act asked again has its readers read anew. It
 * ends 9 too where a node listed their biddings at the first ask
 * and none does at the last. So in
 * a fence that lays the files once, the longest between the read
 * and the post is ten seconds, held by that step, and a decline
 * made inside them is not seen; where the files are laid again as
 * they are read, or a socket answers, it is.
 *
 * It ends 0 with what it posted; 3 where its words, the page or the
 * draft are in no shape it reads; 4 where the pull is closed or its
 * head is not the commit the review read; 5 where nothing lets a
 * review be posted there; 6 where a body is one no post in the
 * person's name may carry; 7 where this road posted a review of the
 * pull at this head already; 8 where this road's approval of the pull
 * stands; 9 where their say was not read fresh as the post would
 * leave, which asking the act again mends;
 * and 1 where the host could not be read or took no review. Each but
 * 0 says why in one line on stderr.
 */

import { loadReviewConfig } from "../extensions/review-integration/config.ts";
import {
	cellAddresses,
	workingsComplaint,
} from "../extensions/review-integration/in-his-name.ts";
import { spawnExec } from "../lib/core/exec/index.ts";
import { postAtHome } from "../lib/core/review/posting/home/at-home.ts";
import { sayAsker } from "../lib/core/review/posting/home/node-said.ts";
import {
	DRAFT_MOST_BYTES,
	ENDS,
} from "../lib/core/review/posting/home/wire.ts";
import { postedForMachinesFile } from "../lib/core/review/posting/posted.ts";
import { claimGitHubReference } from "../lib/core/review/providers/github/claims.ts";
import { createGitHubProvider } from "../lib/core/review/providers/github/index.ts";
import {
	arrangementAt,
	biddingAt,
	biddingSockets,
} from "../lib/mesh/biddings.ts";
import { toldReads } from "../lib/mesh/biddings-told.ts";

/** The draft on standard input, or nothing where it is past its bound. */
async function draftRead(): Promise<string | undefined> {
	const pieces: Buffer[] = [];
	let bytes = 0;
	for await (const piece of process.stdin) {
		const held = Buffer.isBuffer(piece) ? piece : Buffer.from(String(piece));
		bytes += held.length;
		if (bytes > DRAFT_MOST_BYTES) return undefined;
		pieces.push(held);
	}
	return Buffer.concat(pieces).toString("utf8");
}

const input = await draftRead();
const exec = spawnExec();
// Both sockets: a hold is read from either, and a post only from the
// one a command of this account could not listen at in the node's place.
const sockets = biddingSockets(false);
// In a fence that gives no socket, what the node lists was read before
// it and laid as two files, which are then read in the sockets' place,
// anew at each ask.
const told = toldReads();

/**
 * How the program ends before it asks the host anything, where the
 * files laid don't read or were read too long before to post by.
 */
function unlaid(): { code: number; why: string } | undefined {
	const laid = told?.();
	if (laid === undefined || "reads" in laid) return undefined;
	return "why" in laid
		? { code: ENDS.shape, why: laid.why }
		: { code: ENDS.old, why: laid.old };
}

const ended =
	input === undefined
		? {
				code: ENDS.shape,
				why: `the draft is more than ${DRAFT_MOST_BYTES} bytes`,
			}
		: (unlaid() ??
			(await postAtHome(
				{
					exec,
					provider: createGitHubProvider({ exec }),
					change: (page) => claimGitHubReference(page),
					config: async () => {
						const { config } = await loadReviewConfig();
						return {
							listed: config.posting ?? [],
							own: config.ownAccounts ?? [],
						};
					},
					// Asked once to judge and again as the post would leave.
					node: sayAsker(
						told,
						sockets.length === 0
							? undefined
							: {
									bidding: (page) => biddingAt(sockets, page),
									arrangement: (whose) => arrangementAt(sockets, whose),
								},
					),
					workings: (bodies) => workingsComplaint(bodies, cellAddresses()),
					record: postedForMachinesFile(),
				},
				process.argv.slice(2),
				input,
			)));

if ("out" in ended) {
	process.stdout.write(ended.out, () => process.exit(0));
} else {
	const why = ended.why.replace(/\s+/g, " ").trim();
	process.stderr.write(`pi-review-at-home: ${why}\n`, () =>
		process.exit(ended.code),
	);
}
