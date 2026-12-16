/**
 * What the person's own say, kept by their machines' nodes, means for a
 * post in their name on a change they did not write.
 *
 * Joel, 14 December: "if i just say review it should auto post, if i
 * say it should give me an overview before posting, it should wait on
 * me". He says it at a surface of his, by a press: a bidding on one
 * change, or an arrangement with one author for one repository
 * (lib/mesh/biddings.ts). A node keeps either only of a surface it
 * proves, so neither is a session's word or a peer's, and a session on
 * a machine made for agents reads at its own node what he pressed at
 * his desk: "cloud machines and non cloud machines need to be treated
 * the same" (10 December).
 *
 * A bidding names the change itself, so it is read first: `show` and
 * `decline` hold every post on it. One that says `post` lets go the
 * review he was shown before he pressed, once, and no other: the
 * draft as the row the harness laid for him showed it, item for
 * item, with its verdict and summary (shown.ts), and nothing said
 * outside a draft. A press made before anything was shown lets
 * nothing go by itself, since a start he asked at a surface already
 * puts him behind that session, which is the road "if i just say
 * review it should auto post" takes today. With no bidding that
 * decides, an arrangement that stands for the change's author and
 * repository, and covers every path the change touches, lets a post
 * go where it says `post` and holds it where it says `show`. Where
 * neither says anything the rule is the one it was (posting.ts).
 *
 * A review held for his say is shown to him on a row, which he
 * answers by a press (lib/internal/session/held-review.ts): one he
 * asked to see first, and one nothing he said or arranged lets go
 * (14 December: "i should be prompted before posting as I was not
 * expecting it"). A change he declined is shown him no more.
 *
 * What holds a post gives way to what he says after it: the caller
 * asks whether he has asked the session for the post since
 * ({@link Held.since}), and where he has, the rule is again the one it
 * was. He is never left with one road only.
 */

import type { Arrangement, Bidding } from "../../../mesh/biddings.ts";
import { within } from "./posting.ts";

/** Which say of the person's let a post go, as its record keeps it. */
export interface BiddenOn {
	readonly by: "bidding" | "arrangement";
	/** The surface of theirs it was made at, as a node proved. */
	readonly surface: string;
	/** When they made it, as an ISO time. */
	readonly at: string;
}

/** A post their say holds back, until they say otherwise. */
export interface Held {
	readonly says: "hold";
	/** Why nothing is posted, said to the session that would post. */
	readonly why: string;
	/** When they said it, in milliseconds: a later say of theirs outlives it. */
	readonly since: number;
	/**
	 * Why nothing is posted, in a sentence, where the review is theirs
	 * to be shown on a row; none where it is shown them no more, as on
	 * a change they declined.
	 */
	readonly waits?: string;
}

/** What their say means for a post: it goes, or it is held. */
export type Bidden = { readonly says: "post"; readonly on: BiddenOn } | Held;

/** What a session may still do with a review that is held. */
const SHOWN_FIRST =
	"Finish the review whole and show it to them: review_draft's render shows a draft as a document. Say in your reply that it is held for them. It goes by this same call once they say so to this session themselves; ask them for no word.";

/**
 * What a session is told of a review shown to the person on a row,
 * in the place of what it may do with one that is not.
 */
export const ON_A_ROW =
	'The review is shown to them as it stands, on a row of their list with a press to post it and a press to decline. It goes by this same call once they press to post it, or type "post it" to this session themselves. Change the draft and it is shown again. Where you are told they pressed to post it and this call still holds it, their machines did not keep the press: say so once in your reply, and no more. Carry on with what doesn\'t wait on it, and ask them for no word.';

/**
 * What a session is told where it first reads a change whose review
 * waits on the person's say: that publishing it is what shows it.
 */
export const PUBLISH_SHOWS =
	"Finish the review whole and publish it with review_draft: while it waits on them the publish posts nothing, and shows the review to them on a row of their list with a press to post it and a press to decline. It goes by that same call once they press to post it. Lay no look of your own for it, and ask them for no word.";

/** What a session may still do on a change they declined a post on. */
const DECLINED =
	"Read it, and write for the person alone: review_draft's render shows a draft as a document. It is theirs to bid again; ask them for no word.";

/** Where and when a say was made, as a refusal says it. */
function made(said: { surface: string; at: number }): string {
	return `at their ${said.surface} on ${new Date(said.at).toISOString()}`;
}

/** Which say `said` is, as a post's record keeps it. */
function on(
	by: BiddenOn["by"],
	said: { surface: string; at: number },
): BiddenOn {
	return { by, surface: said.surface, at: new Date(said.at).toISOString() };
}

/**
 * What the person's bidding on a change means for a post on it.
 * `shown` says whether what would be posted is a draft they were
 * shown before they bid: one that says `post` lets that go, and is
 * nothing said of anything else.
 */
export function biddenBy(bidding: Bidding, shown: boolean): Bidden | undefined {
	if (bidding.mode === "post") {
		return shown ? { says: "post", on: on("bidding", bidding) } : undefined;
	}
	if (bidding.mode === "decline") {
		return {
			says: "hold",
			why: `The person declined a post in their name on this change ${made(bidding)}, and has not asked this session since, naming the change, to post on it, so nothing is posted here: no verdict, finding, reply or reaction. ${DECLINED}`,
			since: bidding.at,
		};
	}
	const held = `The person bid ${made(bidding)} that a review of this change is shown to them before it is posted, and has not asked this session to post it since, so nothing is posted here yet.`;
	return {
		says: "hold",
		why: `${held} ${SHOWN_FIRST}`,
		since: bidding.at,
		waits: held,
	};
}

/**
 * Whether an arrangement narrowed to `paths` covers a change that
 * touches `touched`: every path it touches lies in or under one of
 * them, by whole steps. One narrowed to none covers the whole
 * repository, and a change that shows no paths can't be judged to
 * stay inside a narrowed one.
 */
function covers(paths: readonly string[], touched: readonly string[]): boolean {
	if (paths.length === 0) return true;
	return (
		touched.length > 0 &&
		touched.every((path) => paths.some((folder) => within(path, folder)))
	);
}

/**
 * What the person's arrangement with a change's author means for a
 * post on it, or nothing where the change strays outside the paths the
 * arrangement is narrowed to. `touched` is read only for a narrowed
 * one, and says nothing where the change's paths can't be vouched
 * for whole: a file left out may lie outside them, so such a change
 * is covered by no narrowed arrangement.
 */
export async function arrangedBy(
	arrangement: Arrangement,
	touched: () => Promise<readonly string[] | undefined>,
): Promise<Bidden | undefined> {
	const narrowed = arrangement.paths.length > 0;
	if (!covers(arrangement.paths, narrowed ? ((await touched()) ?? []) : [])) {
		return undefined;
	}
	if (arrangement.mode === "post") {
		return { says: "post", on: on("arrangement", arrangement) };
	}
	const held = `What the person arranged ${made(arrangement)} for ${arrangement.author}'s requests in ${arrangement.repository} is that each review is shown to them before it is posted, and they have not asked this session to post this one since, so nothing is posted here yet.`;
	return {
		says: "hold",
		why: `${held} ${SHOWN_FIRST}`,
		since: arrangement.at,
		waits: held,
	};
}
