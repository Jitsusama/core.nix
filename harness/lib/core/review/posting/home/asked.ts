/**
 * A review posted from the person's own machine, asked of it by a
 * machine the change's host refuses.
 *
 * A machine made for the work has an address of its own, and an owner
 * that lists the addresses its repositories answer refuses it, so a
 * review written there could not be posted from it: on 17 December
 * two the person had asked for by hand came home to be posted by
 * another session's hand. The person, that day: "how many times do I
 * need to say that cloud machines need the same level of access?!"
 * So the machine asks its own node for an act the machine that made
 * it declares, `mycelium act review-post --on HOME -- PAGE`, with the
 * draft on its standard input, and that machine posts the review with
 * the person's own sign-in. Whether it posts is judged there, from
 * what the host says of the pull and what that machine keeps
 * (`judge.ts`), and never from anything this side says of itself.
 *
 * It goes by the road a page read at home takes
 * (`lib/core/web/at-home.ts`), which says how this machine's node is
 * asked and how it ends. Each refusal here says the machine, the
 * cause, and a way on that a session can take by itself.
 */

import { setTimeout as waited } from "node:timers/promises";
import {
	ASK_AGAIN_MS,
	ASKS_MOST,
	type HomeRoad,
	type Ran,
} from "../../../web/at-home.ts";
import type { Anchor } from "../../anchor.ts";
import type { Posted, WireReview } from "../../conversation.ts";
import type { BoundTarget } from "../../engine.ts";
import type { ConversationFacet } from "../../provider.ts";
import {
	draftWritten,
	ENDS,
	HOME_ACT,
	type HomeDraft,
	type HomePosted,
	type HomeRemark,
	linesAlone,
	postedFrom,
} from "./wire.ts";

/** How `mycelium act` ends where no act ran, its reason in one line. */
const ENDS_REFUSED = 255;

/** How an answer ends that was cut short on its way. */
const ENDS_CUT = 75;

/** How an act ends that its machine stopped at the seconds its row gives. */
const ENDS_TIMED = 124;

/**
 * Whether a run ended where the review may stand on the pull with no
 * word of it: it ended well and its answer did not read, its answer
 * was cut, or it was stopped while it ran, by its machine's clock or,
 * with no code to say, by this one's.
 */
function unknown(ran: Ran): boolean {
	return (
		ran.code === 0 ||
		ran.code === null ||
		ran.code === ENDS_CUT ||
		ran.code === ENDS_TIMED
	);
}

/** What a refusal mended by asking again says, in the node's words. */
const ASK_AGAIN = "ask it again";

/** What the node's and the program's own lines open with. */
const OPENS = /^(?:mycelium(?: act)?|pi-review-at-home): /;

/** The most of another machine's line a refusal quotes. */
const QUOTE_MOST = 400;

/** Why no review was posted from the person's own machine. */
export type HomePostRefusal =
	/** This session is fenced strict, and a strict session asks no act. */
	| "strict"
	/** No machine made this one, so it has no such road. */
	| "no-road"
	/** The page or the draft was in no shape that machine reads. */
	| "shape"
	/** The pull is closed, or has moved on from the commit the review read. */
	| "moved"
	/** Nothing the host or that machine says lets a post go there. */
	| "held"
	/** A body is one the gates of a post in the person's name refuse. */
	| "gate"
	/** This road posted a review of the pull at this head already. */
	| "again"
	/** This road's approval of the pull stands. */
	| "approved"
	/** What that machine read of the person's say was too old to post by. */
	| "old"
	/** That machine was posting for others each time it was asked. */
	| "busy"
	/** The node began no post: home not reached, or no such act taken. */
	| "node"
	/** The answer was cut short, so whether it posted is not known. */
	| "cut"
	/** That machine could not post the review. */
	| "failed";

/** A review the person's own machine did not post, said in words. */
export class HomePostRefused extends Error {
	readonly kind: HomePostRefusal;

	constructor(kind: HomePostRefusal, said: string) {
		super(said);
		this.name = "HomePostRefused";
		this.kind = kind;
	}
}

/**
 * Has the person's own machine post `draft` on the pull at `page`:
 * what it posted, or a {@link HomePostRefused} where it posted
 * nothing.
 */
export type PostsHome = (
	page: string,
	draft: HomeDraft,
	signal?: AbortSignal,
) => Promise<HomePosted>;

/**
 * Where a review goes that this road does not post: to the person's
 * steward, whole, and never to the person as a word to give.
 */
const TO_THE_STEWARD =
	"Send the person's steward the pull, the verdict and the review word for word (mesh_send to: person; review_draft render writes it out), so it is posted from a machine the host answers. Ask the person for no word and lay no row for it.";

/** One line of another machine's words, short enough to quote. */
function quoted(said: string): string {
	const line = said.replace(OPENS, "").replace(/\s+/g, " ").trim();
	return line.length <= QUOTE_MOST
		? line
		: `${line.slice(0, QUOTE_MOST - 3)}...`;
}

/** What a strict session is told, which asks nothing of its node. */
export function strictRefusal(page: string): HomePostRefused {
	return new HomePostRefused(
		"strict",
		`The host refuses this machine by its address, so a review of ${page} is posted from the person's own machine, and this session is fenced strict, which asks its node for no act. Nothing was posted. Hand the review to the session that asked for this work, fenced looser, word for word with its verdict and the commit it read (review_draft render writes it out): it publishes it from its own draft.`,
	);
}

/** What each ending says: the machine, the cause, then a way on. */
function refused(page: string, ran: Ran, asks: number): HomePostRefused {
	const line = quoted(ran.stderr);
	const none = "Nothing was posted.";
	if (ran.code === ENDS.shape) {
		return new HomePostRefused(
			"shape",
			`The person's own machine took no review for ${page}: "${line}". ${none} Where that line names a part of the draft, say that part again and publish; where it names the page or that machine's list of hosts, this road posts nothing there. ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS.moved) {
		return new HomePostRefused(
			"moved",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} A review is posted only of the commit the pull stands at, on a pull that is open. Read what changed since the commit the review read, bring the review to the pull's head, and publish with head set to that commit.`,
		);
	}
	if (ran.code === ENDS.held) {
		return new HomePostRefused(
			"held",
			`The person's own machine posts no review on ${page}: "${line}". ${none} That is judged there from what the host says of the pull and what that machine keeps, and nothing a session says of who asked changes it. ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS.gate) {
		return new HomePostRefused(
			"gate",
			`The person's own machine refused the words of the review for ${page}: "${line}". ${none} Write the part it names again, as the person would say it to a colleague, and publish.`,
		);
	}
	if (ran.code === ENDS.again) {
		return new HomePostRefused(
			"again",
			`The person's own machine posted nothing more on ${page}: "${line}". One review goes on a pull at a head by this road, so the draft stays as it is. What it still holds is posted once the pull has moved, as a review of its new head.`,
		);
	}
	if (ran.code === ENDS.approved) {
		return new HomePostRefused(
			"approved",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} An approval stays as it was given until the person is asked to review again, so leave it standing. Where the author must hear something of the new commits, set the verdict to comment and publish.`,
		);
	}
	if (ran.code === ENDS.old) {
		return new HomePostRefused(
			"old",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} It reads what the person bid of a post before it reads the host, and posts by no read more than a few seconds old, since they may have declined since. Publish again: each ask has that machine read the person's say anew, and the draft is kept. Where it ends so again, that machine reads the host slower than it lets a read stand: ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN)) {
		return new HomePostRefused(
			"busy",
			`The person's own machine posts one review at a time for other machines and was posting for others each of the ${asks} times this machine asked, so the review of ${page} was not posted: "${line}". Publish again in a few minutes; the draft is kept.`,
		);
	}
	if (ran.code === ENDS_REFUSED) {
		return new HomePostRefused(
			"node",
			`This machine asked its node to have the review of ${page} posted from the person's own machine, and no post began there: "${line}". ${none} Where that line says an ask works, publish again. Where it says no such act is declared or taken, this road is not laid yet. ${TO_THE_STEWARD}`,
		);
	}
	if (unknown(ran)) {
		return new HomePostRefused(
			"cut",
			`The person's own machine was asked to post the review of ${page}, and its answer did not arrive whole, so whether it posted is not known. Do not publish again before the pull's reviews are read: tell the session that asked for this work that the review may stand on the pull already, and keep the draft until it says.`,
		);
	}
	return new HomePostRefused(
		"failed",
		`The person's own machine could not post the review of ${page}: "${line}". ${none} Publish again; where it fails the same way, the draft is kept. ${TO_THE_STEWARD}`,
	);
}

/** The asker of the person's own machine that goes by `road`. */
export function postingHome(road: HomeRoad): PostsHome {
	const pause =
		road.pause ?? ((ms, signal) => waited(ms, undefined, { signal }));
	return async (page, draft, signal) => {
		const home = await road.home(signal);
		if (home === undefined) {
			throw new HomePostRefused(
				"no-road",
				`The host refuses this machine by its address, and no machine made this one, so it has no machine of the person's to post the review of ${page} from. Nothing was posted. Publish it from a machine the host answers: where this is the person's own machine, that is this machine once it is on a network the host lists.`,
			);
		}
		const words = ["act", HOME_ACT, "--on", home, "--input", "--", page];
		const input = draftWritten(draft);
		let old = false;
		for (let asks = 0; ; ) {
			const ran = await road.acts(words, signal, input);
			const posted = ran.code === 0 ? postedFrom(ran.stdout) : undefined;
			if (posted !== undefined) return posted;
			// That machine reads the person's say anew at each ask, so one
			// read too old to post by is asked once more, at once.
			if (ran.code === ENDS.old && !old) {
				old = true;
				continue;
			}
			asks += 1;
			const busy = ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN);
			if (!busy || asks >= ASKS_MOST) throw refused(page, ran, asks);
			await pause(ASK_AGAIN_MS, signal);
		}
	};
}

/** The remark an anchored comment is, or nothing where it names no line. */
function remarkOf(anchor: Anchor, body: string): HomeRemark | undefined {
	if (anchor.subject !== "line") return undefined;
	return {
		path: anchor.path,
		line: anchor.line,
		...(anchor.startLine === undefined ? {} : { startLine: anchor.startLine }),
		side: anchor.blob,
		body,
	};
}

/**
 * `review`, a review as a plan sends it, as the draft that crosses,
 * read at the commit `head`.
 */
export function draftOf(review: WireReview, head: string): HomeDraft {
	const remarks = review.comments.map((one) => {
		const remark = remarkOf(one.anchor, one.body);
		if (remark === undefined) {
			// The plan is compiled for a host that anchors to lines alone
			// (`postedFromHome`), so this is a planner's fault, said as one.
			throw new Error(
				"a remark on a whole file was planned into a review the person's own machine posts, which carries remarks on lines alone",
			);
		}
		return remark;
	});
	return { head, verdict: review.verdict, body: review.body, remarks };
}

/**
 * `bound`, a change on a host that refuses this machine, as a target
 * whose review `posts` sends from the person's own machine. Only a
 * review goes so, as one request: a remark on a whole file goes into
 * its summary, since the plan is compiled for a host that takes none,
 * and every other act on the change still asks the host from here and
 * is refused as it was. Its diff is not read: the host answers this
 * machine none, and a diff made from a checkout here instead could be
 * of another head, so each line is left to the person's own machine
 * to hold to the diff it reads.
 */
export function postedFromHome(
	bound: BoundTarget,
	posts: (review: WireReview) => Promise<Posted>,
): BoundTarget {
	const here = bound.provider.conversation;
	if (here === undefined) return bound;
	const conversation: ConversationFacet = {
		...here,
		postReview: (_change, review) => posts(review),
	};
	const unread = async (): Promise<never> => {
		throw new Error(
			"the change's host refuses this machine, so its diff is not read here",
		);
	};
	return {
		...bound,
		capabilities: linesAlone(bound.capabilities),
		provider: { ...bound.provider, conversation },
		conversation,
		diff: unread,
		diffModel: unread,
	};
}
