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
 * A bidding names the change itself, so it is read first: `post` lets
 * the post go, on any author's change and whoever is behind the
 * session; `show` and `decline` hold it. With no bidding, an
 * arrangement that stands for the change's author and repository, and
 * covers every path the change touches, does the same with its `post`
 * and its `show`. Where neither says anything the rule is the one it
 * was (posting.ts).
 *
 * What holds a post gives way to what he says after it: the caller
 * asks whether he has said anything to the session since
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
}

/** What their say means for a post: it goes, or it is held. */
export type Bidden = { readonly says: "post"; readonly on: BiddenOn } | Held;

/** What a session may still do with a review that is held. */
const SHOWN_FIRST =
	"Finish the review whole and show it to them: review_draft's render shows a draft as a document. Say in your reply that it is held for their press. It goes by this same call once they bid it posted, or say so to this session themselves; ask them for no word.";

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

/** What the person's bidding on a change means for a post on it. */
export function biddenBy(bidding: Bidding): Bidden {
	if (bidding.mode === "post") {
		return { says: "post", on: on("bidding", bidding) };
	}
	const why =
		bidding.mode === "show"
			? `The person bid ${made(bidding)} that a review of this change is shown to them before it is posted, and has said nothing to this session since, so nothing is posted here yet. ${SHOWN_FIRST}`
			: `The person declined a post in their name on this change ${made(bidding)}, and has said nothing to this session since, so nothing is posted here: no verdict, finding, reply or reaction. ${DECLINED}`;
	return { says: "hold", why, since: bidding.at };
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
 * one.
 */
export async function arrangedBy(
	arrangement: Arrangement,
	touched: () => Promise<readonly string[]>,
): Promise<Bidden | undefined> {
	const narrowed = arrangement.paths.length > 0;
	if (!covers(arrangement.paths, narrowed ? await touched() : [])) {
		return undefined;
	}
	if (arrangement.mode === "post") {
		return { says: "post", on: on("arrangement", arrangement) };
	}
	return {
		says: "hold",
		why: `What the person arranged ${made(arrangement)} for ${arrangement.author}'s requests in ${arrangement.repository} is that each review is shown to them before it is posted, and they have said nothing to this session since, so nothing is posted here yet. ${SHOWN_FIRST}`,
		since: arrangement.at,
	};
}
