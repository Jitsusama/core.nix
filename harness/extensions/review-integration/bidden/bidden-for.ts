/**
 * Reading, for a post on a change the person did not write, what
 * they said of it at their node: their bidding on the change, or
 * their arrangement with its author (lib/mesh/biddings.ts), and
 * whether a line they typed since speaks past a hold
 * (lib/core/review/posting/bidden.ts says what each means). The
 * posting rule asks it before the list (../posting.ts); it lies here
 * so that file holds the rule's order and this one the reading of
 * their say.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import type {
	BoundTarget,
	Change,
	ChangeRef,
} from "../../../lib/core/review/index.ts";
import type { Marked } from "../../../lib/core/review/posting/as-shown.ts";
import { postAskedFor } from "../../../lib/core/review/posting/asked-acts.ts";
import {
	arrangedBy,
	type Bidden,
	biddenBy,
	type Held,
} from "../../../lib/core/review/posting/bidden.ts";
import { pressPostedBy } from "../../../lib/core/review/posting/posted.ts";
import {
	pressLetsGo,
	shownIn,
} from "../../../lib/core/review/posting/shown.ts";
import { STRICT, sandboxName } from "../../../lib/internal/sandbox/sandbox.ts";
import type { BehindReads } from "../../../lib/internal/session/person-behind.ts";
import {
	personSaidSince,
	writtenAt,
} from "../../../lib/internal/session/person-said-since.ts";
import {
	type Arranged,
	arrangementAt,
	biddingAt,
	biddingSockets,
} from "../../../lib/mesh/biddings.ts";
import { everyTouchedPath } from "../changed-paths.ts";

/**
 * Whether the person spoke past `held`, a hold on the change spelled
 * `change` and named `of`: a line they typed to the session after
 * it, or the words of a start they asked after it, asks for the post
 * (`postAskedFor`, lib/core/review/posting/asked-acts.ts). One that
 * names the change lifts any hold. One that names none ("post it")
 * lifts a hold that waits on a showing, and only where this change's
 * review is the one the session showed them last and the line came
 * after that showing: said of one review, it lets no other go. It
 * lifts no decline, which they made of the change by name.
 *
 * On 16 December our own council found that any line after a hold
 * lifted it, so the line asking for a review lifted "show me first";
 * and then that a comment's line did, and one "post it" for every
 * change the session was at.
 */
async function spokePast(
	session: ExtensionContext,
	reads: BehindReads,
	held: Held,
	change: string,
	of: { label: string; url?: string },
): Promise<boolean> {
	const named = await personSaidSince(
		session,
		reads,
		held.since,
		(lines) => postAskedFor(lines, of) === "named",
	);
	if (named || held.waits === undefined) return named;
	const last = shownIn(reads.branch, undefined, writtenAt);
	if (last === undefined || last.showing.change !== change) return false;
	return personSaidSince(
		session,
		reads,
		Math.max(held.since, last.at),
		(lines) => postAskedFor(lines, of) !== undefined,
	);
}

/**
 * What the person's own say at their node means for a post on
 * `proposal`, a change they did not write: their bidding on it, read
 * first since it names the change itself, or else their arrangement
 * with its author for its repository. A bidding that says
 * post lets `draft` go where it is the draft they were shown before
 * they bid, or what a publish that press let go left of it
 * (lib/core/review/posting/shown.ts), and is `pressed`, with when,
 * and nothing more where it is not, or where another session of
 * this machine has posted by that press already. No `bidden`
 * where the node holds neither, and where what holds the post is
 * older than a line of theirs to the session that speaks of the
 * change: the rule is then the one it was. Nothing at all where no
 * node lists their biddings, since an arrangement might then let a
 * post go over a decline that was not heard, and no press could come
 * back; nor in the strict sandbox, whose sessions a node refuses to
 * list either to. `unpressable` says the node listens where a
 * command of the session's own account could in its place: a press
 * to post is not read there, so no row asks for one.
 */
export async function biddenFor(
	bound: BoundTarget,
	session: ExtensionContext,
	proposal: Change,
	reads: BehindReads,
	draft: Marked | undefined,
): Promise<
	{ bidden?: Bidden; pressed?: number; unpressable?: true } | undefined
> {
	if (bound.target.kind !== "change" || sandboxName() === STRICT) {
		return undefined;
	}
	const sockets = biddingSockets(sandboxName() !== undefined);
	if (sockets.length === 0) return undefined;
	// Spelled as the row they pressed spelled it: its page, else its label.
	const change = proposal.url || bound.target.change.label;
	const of = spelled(bound.target.change, proposal);
	// Held unless a say of theirs to this session is the newer one.
	const standing = async (one: Bidden | undefined) =>
		one?.says === "hold" && (await spokePast(session, reads, one, change, of))
			? undefined
			: one;
	const heard = await biddingAt(sockets, change);
	if (!heard.heard) return undefined;
	const { bidding } = heard;
	const unpressable = heard.replaceable ? { unpressable: true as const } : {};
	// One press posts one review from one session: where another
	// session of this machine posted by it, this one's draft is held.
	const spent =
		bidding?.mode === "post" &&
		pressPostedBy(change, bidding.at, session.sessionManager.getSessionId());
	const bid =
		bidding === undefined
			? undefined
			: await standing(
					biddenBy(
						bidding,
						draft !== undefined &&
							!spent &&
							pressLetsGo(
								reads.branch,
								change,
								bidding.at,
								draft,
								writtenAt,
								bidding.showing,
							),
					),
				);
	if (bid !== undefined) return { bidden: bid, ...unpressable };
	// A post bid of a draft they were not shown lets nothing go, and a
	// hold they spoke past holds no more: what they arranged is read.
	const pressed = bidding?.mode === "post" ? { pressed: bidding.at } : {};
	const whose = arrangedOf(bound, proposal);
	const arrangement =
		whose === undefined ? undefined : await arrangementAt(sockets, whose);
	if (arrangement === undefined) return { ...pressed, ...unpressable };
	const arranged = await standing(
		await arrangedBy(arrangement, () => everyTouchedPath(bound)),
	);
	return {
		...(arranged === undefined ? {} : { bidden: arranged }),
		...pressed,
		...unpressable,
	};
}

/**
 * The forges that give each account a number of its own beside its
 * login. A login there can be given up and taken by another account,
 * so a change of one that says no number, as one read from a listing
 * does, reads no arrangement for every repository.
 */
const NUMBERED_FORGES = new Set(["github"]);

/**
 * Whose requests in which repository an arrangement for `proposal` is
 * kept by: its host as its page names it, its author as that host
 * names them, and its repository as its key says after its provider's
 * prefix, with the number that host gives the author's account where
 * the change says one, and whether its forge numbers accounts at all.
 * Nothing for a change with no page, since no host is named.
 */
function arrangedOf(
	bound: BoundTarget,
	proposal: Change,
): Arranged | undefined {
	const author = proposal.author.id.trim();
	const key = bound.repo.key;
	const repository = key.slice(key.indexOf(":") + 1);
	if (!proposal.url || author === "" || repository === "") return undefined;
	try {
		const account = proposal.author.account;
		return {
			host: new URL(proposal.url).hostname,
			author,
			repository,
			...(account === undefined ? {} : { account }),
			...(NUMBERED_FORGES.has(proposal.ref.provider) ? { numbered: true } : {}),
		};
	} catch {
		// A page that is no address names no host.
		return undefined;
	}
}

/** A change as a typed line is held to it: its label, and its page where its host gives one. */
export function spelled(
	change: ChangeRef,
	proposal: Change,
): { label: string; url?: string } {
	return {
		label: change.label,
		...(proposal.url === undefined ? {} : { url: proposal.url }),
	};
}
