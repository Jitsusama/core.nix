/**
 * What the person said at their own machine's node of a post on a
 * pull another machine sent a review for: their bidding on the pull,
 * read first since it names the pull itself, then their arrangement
 * with its author for its repository (lib/mesh/biddings.ts keeps
 * both; ../posting/bidden.ts says what each means for a session's
 * own post).
 *
 * Read narrower here than for a session at that machine. A bidding
 * that says post was pressed on a draft the person was shown by a
 * session there, and no draft from another machine is that draft, so
 * it lets nothing go by this road. A bidding that asks to be shown
 * first, or declines, holds the post, as an arrangement that asks to
 * be shown does; an arrangement that says post lets it go. Nothing is
 * read where no node lists their biddings: an arrangement might then
 * let a post go over a decline that was not heard.
 */

import type {
	Arranged,
	Arrangement,
	BiddingHeard,
} from "../../../mesh/biddings.ts";
import { arrangedBy } from "../posting/bidden.ts";
import type { NodeSaid, PullSaid } from "./judge.ts";

/** How the node is asked, which a test stands in for. */
export interface NodeReads {
	/** What the person bid on the pull at `page`. */
	bidding(page: string): Promise<BiddingHeard>;
	/** What they arranged for an author's requests in a repository. */
	arrangement(of: Arranged): Promise<Arrangement | undefined>;
}

/** The pull a say is read for: where it is, and what its host says of it. */
export interface SaidOf {
	readonly page: string;
	readonly host: string;
	/** Its repository, as `owner/name`. */
	readonly repository: string;
	readonly pull: PullSaid & { readonly account?: string };
}

/**
 * What the person's say at the node means for a post on the pull
 * `of` names, or nothing where they said nothing that decides.
 */
export async function nodeSaid(
	reads: NodeReads,
	of: SaidOf,
): Promise<NodeSaid | undefined> {
	const heard = await reads.bidding(of.page);
	if (!heard.heard) return undefined;
	if (heard.bidding?.mode === "decline") {
		return {
			says: "hold",
			why: `the person declined a post in their name on ${of.page}`,
		};
	}
	if (heard.bidding?.mode === "show") {
		return {
			says: "hold",
			why: `the person bid that a review of ${of.page} is shown to them before it is posted`,
		};
	}
	const arrangement = await reads.arrangement({
		host: of.host,
		author: of.pull.author,
		repository: of.repository,
		...(of.pull.account === undefined ? {} : { account: of.pull.account }),
		numbered: true,
	});
	if (arrangement === undefined) return undefined;
	const arranged = await arrangedBy(arrangement, async () => of.pull.paths());
	if (arranged === undefined) return undefined;
	if (arranged.says === "post") {
		return {
			says: "post",
			on: {
				by: "arrangement",
				surface: arranged.on.surface,
				at: arranged.on.at,
			},
		};
	}
	return {
		says: "hold",
		why: `the person arranged that each review of ${of.pull.author}'s requests in ${of.repository} is shown to them before it is posted`,
	};
}
