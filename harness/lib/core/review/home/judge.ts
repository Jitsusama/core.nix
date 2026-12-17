/**
 * Whether the person's own machine posts a review another machine
 * sent it, judged there.
 *
 * The session that wrote the review has read a stranger's text and
 * stands on a machine the person does not sit at, so nothing it says
 * of itself lets a post go: not who asked for the review, and not
 * that the person is behind it. The rule is held to what the host
 * says of the pull, with the person's own sign-in, and to what this
 * machine keeps: the list of authors whose changes are posted on
 * (`review.posting.authors`), what the person bid or arranged at
 * this machine's node, and the record of what this road has posted.
 * The person's steward ruled it so on 17 December 2026.
 *
 * A review is posted only where the host says the pull is open and
 * still at the commit the review read; the pull's author is on that
 * list, within the entry's repositories and paths, and, where the
 * entry holds only when the person is asked, the host says they are
 * asked to review it now; or their arrangement with the author says
 * post. A bidding or an arrangement that holds a post holds it here
 * too. One review goes on a pull at a head by this road. And "once we
 * approve, it stays approved, unless they explicitly ask for us to
 * review again" (16 December): where this road approved the pull, an
 * approval or a request for changes is posted again only where the
 * host says the person is asked anew.
 */

import type { Verdict } from "../conversation.ts";
import { type ListedAuthor, postingOn } from "../posting/posting.ts";
import { ENDS, type HomeDraft, type LetBy } from "./wire.ts";

/** What the host says of a pull, read with the person's own sign-in. */
export interface PullSaid {
	/** Whether it is open. */
	readonly open: boolean;
	/** The commit it stands at, by its whole name. */
	readonly head: string;
	/** Who wrote it, as the host names them. */
	readonly author: string;
	/** Who is signed in to the host here. */
	readonly signedIn: string | undefined;
	/** Whether the signed-in account is asked to review it now. */
	readonly asked: boolean;
	/** Its repository's key, such as `github:harbour/world`. */
	readonly repo: string;
	/** The paths it touches, both places of a file it moves. */
	readonly paths: () => Promise<readonly string[]>;
}

/** One review this road posted, as this machine's record keeps it. */
export interface KeptPost {
	/** The pull's page. */
	readonly pull: string;
	readonly head: string;
	readonly verdict: Verdict;
}

/** What the person said of a post on the pull at this machine's node. */
export type NodeSaid =
	| { readonly says: "post"; readonly on: LetBy }
	| { readonly says: "hold"; readonly why: string };

/** What this machine keeps, to judge a post by. */
export interface HomeKeeps {
	/** The list of authors whose changes are posted on. */
	readonly listed: readonly ListedAuthor[];
	/** The accounts beyond the signed-in one that are the person's own. */
	readonly own: readonly string[];
	/** Their bidding or arrangement, where the node holds one that decides. */
	readonly node?: NodeSaid;
	/** Every review this road has posted. */
	readonly kept: readonly KeptPost[];
}

/** Whether a review is posted, and what let it go or why not. */
export type Judged =
	| { readonly posts: true; readonly on: LetBy }
	| { readonly posts: false; readonly ends: number; readonly why: string };

/** A commit as a line says it: its first twelve letters. */
function short(commit: string): string {
	return commit.slice(0, 12);
}

/** What lets a review go on the pull, or why nothing does. */
async function ground(
	pull: PullSaid,
	keeps: HomeKeeps,
): Promise<LetBy | { readonly why: string }> {
	if (keeps.node?.says === "hold") return { why: keeps.node.why };
	if (keeps.node?.says === "post") return keeps.node.on;
	const posting = await postingOn(
		{
			author: pull.author,
			signedIn: pull.signedIn,
			own: keeps.own,
			repo: pull.repo,
			paths: pull.paths,
			asked: async () => pull.asked,
		},
		keeps.listed,
	);
	if (!posting.may) return { why: posting.why };
	if (posting.own) {
		return {
			why: `${pull.author} is the person's own account, and no review of the person's own change is posted for another machine.`,
		};
	}
	return { by: "list" };
}

/**
 * Whether the review `draft` is posted on the pull at `page`, by what
 * the host says of it (`pull`) and what this machine keeps (`keeps`).
 */
export async function judged(
	draft: HomeDraft,
	page: string,
	pull: PullSaid,
	keeps: HomeKeeps,
): Promise<Judged> {
	if (!pull.open) {
		return {
			posts: false,
			ends: ENDS.moved,
			why: `the host says ${page} is not open`,
		};
	}
	if (pull.head !== draft.head) {
		return {
			posts: false,
			ends: ENDS.moved,
			why: `the host says ${page} stands at ${short(pull.head)}, and the review read ${short(draft.head)}`,
		};
	}
	const here = keeps.kept.filter((one) => one.pull === page);
	if (here.some((one) => one.head === draft.head)) {
		return {
			posts: false,
			ends: ENDS.again,
			why: `a review of ${page} at ${short(draft.head)} was posted by this road already`,
		};
	}
	const lets = await ground(pull, keeps);
	if ("why" in lets) return { posts: false, ends: ENDS.held, why: lets.why };
	const stands = here.some((one) => one.verdict === "approve");
	if (stands && draft.verdict !== "comment" && !pull.asked) {
		return {
			posts: false,
			ends: ENDS.approved,
			why: `this road approved ${page}, and the host does not say the person was asked to review it again since`,
		};
	}
	return { posts: true, on: lets };
}
