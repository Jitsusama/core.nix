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
 *
 * One act of a name runs on a machine at a time, so an ask met by
 * another's post is asked again a few times. Only that is: on 18
 * December a node refused a review for what its ask carried, in a
 * sentence that ended by saying how to ask it again, and each of
 * three publishes asked it six times, twenty seconds apart, for
 * eight minutes before the session put the review to the steward.
 * So a post under way is told by the one sentence a node says of it
 * ({@link UNDER_WAY}), and a refusal that names any other reason
 * ends at the first ask and is asked once at a later publish of the
 * same draft. Each ask is a line in a record (`asks-kept.ts`).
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
import { type AsksKept, asksKept, draftDigest } from "./asks-kept.ts";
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

/**
 * What a node says of an act of this name under way on its machine,
 * for whoever asked that one: a cell by its address, the person, or
 * an agent no session was proved for. A node says to ask again of
 * much else, as an ask that carries what it doesn't take or an act
 * held apart from its last run, and none of that is mended by the
 * same ask made again, so nothing looser than this is read as busy.
 */
const UNDER_WAY = new RegExp(
	`\\S+ runs ${HOME_ACT} now, asked by [^:\\n]+: nothing is queued, so ask it again once that one ends\\b`,
);

/**
 * What `mycelium` says where it ends as for no act run though one
 * may have: its node hung up before the act ended, or the node's
 * answer was lost once it was asked. Neither is a refusal.
 */
const MAY_HAVE_RUN =
	/\bthe node hung up before the run ended\b|\bso the act may have run\b/;

/** How an ask ended where no review was posted, but for one never made. */
type Ended = Exclude<HomePostRefusal, "strict" | "no-road">;

/** How the ask that ran as `ran` ended, which posted no review. */
function endedAs(ran: Ran): Ended {
	const named = (
		["shape", "moved", "held", "gate", "again", "approved", "old"] as const
	).find((one) => ran.code === ENDS[one]);
	if (named !== undefined) return named;
	if (ran.code === ENDS_REFUSED && !MAY_HAVE_RUN.test(ran.stderr)) {
		return UNDER_WAY.test(ran.stderr) ? "busy" : "node";
	}
	return ran.code === ENDS_REFUSED || unknown(ran) ? "cut" : "failed";
}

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
	/** That machine was posting for another each time it was asked. */
	| "busy"
	/** The node refused the ask for a reason it names, and began no post. */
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

/** A review asked for, as a refusal speaks of it. */
interface Asked {
	/** The pull's page. */
	readonly page: string;
	/** The commit the review read. */
	readonly head: string;
	/** How many times its publish asked a machine that was busy. */
	readonly asks: number;
}

/** What each ending says: the machine, the cause, then a way on. */
function refused(
	ended: Ended,
	ran: Ran,
	{ page, head, asks }: Asked,
): HomePostRefused {
	const line = quoted(ran.stderr);
	const none = "Nothing was posted.";
	if (ended === "shape") {
		return new HomePostRefused(
			"shape",
			`The person's own machine took no review for ${page}: "${line}". ${none} Where that line names a part of the draft, say that part again and publish; where it names the page or that machine's list of hosts, this road posts nothing there. ${TO_THE_STEWARD}`,
		);
	}
	if (ended === "moved") {
		return new HomePostRefused(
			"moved",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} A review is posted only of the commit the pull stands at, on a pull that is open. Read what changed since the commit the review read, bring the review to the pull's head, and publish with head set to that commit.`,
		);
	}
	if (ended === "held") {
		return new HomePostRefused(
			"held",
			`The person's own machine posts no review on ${page}: "${line}". ${none} That is judged there from what the host says of the pull and what that machine keeps, and nothing a session says of who asked changes it. ${TO_THE_STEWARD}`,
		);
	}
	if (ended === "gate") {
		return new HomePostRefused(
			"gate",
			`The person's own machine refused the words of the review for ${page}: "${line}". ${none} Write the part it names again, as the person would say it to a colleague, and publish.`,
		);
	}
	if (ended === "again") {
		return new HomePostRefused(
			"again",
			`The person's own machine posted nothing more on ${page}: "${line}". One review goes on a pull at a head by this road, so the draft stays as it is. What it still holds is posted once the pull has moved, as a review of its new head.`,
		);
	}
	if (ended === "approved") {
		return new HomePostRefused(
			"approved",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} An approval stays as it was given until the person is asked to review again, so leave it standing. Where the author must hear something of the new commits, set the verdict to comment and publish.`,
		);
	}
	if (ended === "old") {
		return new HomePostRefused(
			"old",
			`The person's own machine posted nothing on ${page}: "${line}". ${none} It reads what the person bid of a post before it reads the host, and posts by no read more than a few seconds old, since they may have declined since. Publish again: each ask has that machine read the person's say anew, and the draft is kept. Where it ends so again, that machine reads the host slower than it lets a read stand: ${TO_THE_STEWARD}`,
		);
	}
	if (ended === "busy") {
		const times = asks === 1 ? "the one time" : `each of the ${asks} times`;
		return new HomePostRefused(
			"busy",
			`The person's own machine posts one review at a time for other machines and was posting for others ${times} this machine asked, so the review of ${page} was not posted: "${line}". Publish again in a few minutes; the draft is kept.`,
		);
	}
	if (ended === "node") {
		return new HomePostRefused(
			"node",
			`This machine asked its node to have the review of ${page} posted from the person's own machine, and the node refused the ask before any post began: "${line}". Nothing was posted, and the draft is kept. Publish no more for this cause: a refusal that names its reason is given again at every ask until what it names is mended, and each ask is counted against that machine. Instead, put the act, the pull, its head ${head} and the time of the person's line to the person's steward as a question (mesh_send to person), with the verdict and the review word for word (review_draft render writes it out), so it is posted from a machine the host answers. Ask the person for no word, lay no row and ring nothing for it.`,
		);
	}
	if (ended === "cut") {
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
export function postingHome(
	road: HomeRoad,
	kept: AsksKept = asksKept(),
): PostsHome {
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
		const digest = draftDigest(input);
		// The node refused this draft for a reason before. What it named
		// may be mended since, so it is asked, and once however that ends.
		const once = kept.ended(page, digest).includes("node");
		const keep = (ask: number, code: number | null, ended: string) =>
			kept.wrote({ page, head: draft.head, draft: digest, ask, code, ended });
		let old = false;
		for (let made = 1, asks = 0; ; made++) {
			const ran = await road.acts(words, signal, input).catch((stopped) => {
				keep(made, null, "stopped");
				throw stopped;
			});
			const posted = ran.code === 0 ? postedFrom(ran.stdout) : undefined;
			if (posted !== undefined) {
				keep(made, ran.code, "posted");
				return posted;
			}
			const ended = endedAs(ran);
			keep(made, ran.code, ended);
			// That machine reads the person's say anew at each ask, so one
			// read too old to post by is asked once more, at once.
			if (ended === "old" && !old && !once) {
				old = true;
				continue;
			}
			asks += 1;
			if (ended !== "busy" || once || asks >= ASKS_MOST) {
				throw refused(ended, ran, { page, head: draft.head, asks });
			}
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
