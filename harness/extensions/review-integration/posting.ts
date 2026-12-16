/**
 * Asking, of a change the tools are bound to, whether anything may be
 * posted on it in the person's name (lib/core/review/posting/posting.ts). Only
 * this side knows the hosts: who wrote the change, who is signed in
 * there, what it touches, and the list the person keeps in the
 * package config.
 *
 * Asked twice. Where a change is first read, and where a draft opens
 * or takes its first words,
 * {@link saidOnRead} gives the one line that says nothing is posted
 * there, so no review is written toward a publish that will be
 * refused; or, where an ask of the person's may reach the change,
 * the line that says first how its review posts. And each tool that would post asks {@link postingFor} before
 * it reads, gates or sends anything, so the rule holds whatever the
 * model read, and a refusal names the entries of the list that
 * didn't read, so one dropped is heard of where it bites. Nothing is
 * kept between asks: whose change it is and
 * what the list says are read each time, at the cost of the host's
 * two answers, so a list changed or another account signed in holds
 * from the next call.
 *
 * Where the list refuses, one thing is asked: whether the person is
 * behind the session (lib/internal/session/person-behind.ts). Where
 * they are, a review, a remark on a line, a reply and a reaction all
 * go, on any author's change, though no comment under it
 * (tools/say.ts): what they asked for is the session's to read, as
 * it reads everything else they say, and no line of theirs is read
 * here for a phrase. Where nobody is, the session is held to the list
 * and told to say so to its orchestrator; it is never told to have
 * the person type. What goes is written down for them
 * (lib/core/review/posting/posted.ts).
 *
 * Before the list, on a change that isn't their own, their node is
 * asked what they bid of a post on it and what they arranged with its
 * author ({@link biddenFor}): their own press at a surface the node
 * proves, which no session and no peer can make. An arrangement that
 * says post lets it go, whoever is behind the session; a bidding
 * that says show or decline, or an arrangement that says show, holds
 * it, until a line they type to the session after it asks for the
 * post ({@link spokePast}), which is their newer say. A bidding that
 * says post lets go the draft they were shown before they bid, once
 * (lib/core/review/posting/shown.ts), and nothing else
 * (lib/core/review/posting/bidden.ts). A
 * session in the strict sandbox reads strangers' text, so what it
 * would post is not theirs to have bid on, and its node is not asked.
 *
 * A refusal that waits on their say names a row ({@link HeldRow}): a
 * publish shows the review to them on it, with a press to post and a
 * press to decline (tools/draft-shown.ts), rather than send the
 * session to find someone they are behind.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import type {
	BoundTarget,
	Change,
	ChangeRef,
} from "../../lib/core/review/index.ts";
import type { Marked } from "../../lib/core/review/posting/as-shown.ts";
import {
	type Act,
	postAskedFor,
} from "../../lib/core/review/posting/asked-acts.ts";
import {
	arrangedBy,
	type Bidden,
	type BiddenOn,
	biddenBy,
	type Held,
	ON_A_ROW,
	PUBLISH_SHOWS,
} from "../../lib/core/review/posting/bidden.ts";
import {
	takesItsOwnYes,
	yesKey,
} from "../../lib/core/review/posting/plain-yes.ts";
import type { Posted, PostedOn } from "../../lib/core/review/posting/posted.ts";
import {
	actingOn,
	type Posting,
	postingOn,
} from "../../lib/core/review/posting/posting.ts";
import { pressLetsGo, shownIn } from "../../lib/core/review/posting/shown.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import { leftOnItsRow, noteWanted } from "../../lib/guardian/wanted.ts";
import { STRICT, sandboxName } from "../../lib/internal/sandbox/sandbox.ts";
import { takenBackOf } from "../../lib/internal/session/approvals.ts";
import { noPersonHere } from "../../lib/internal/session/no-person.ts";
import {
	type Behind,
	type BehindReads,
	personBehind,
	personSaidSince,
	writtenAt,
} from "../../lib/internal/session/person-behind.ts";
import { wantsShown } from "../../lib/internal/session/wants.ts";
import {
	arrangementAt,
	biddingAt,
	biddingSockets,
	choiceBidFrom,
} from "../../lib/mesh/biddings.ts";
import { everyTouchedPath, touchedPaths } from "./changed-paths.ts";
import { loadReviewConfig } from "./config.ts";
import { type Answer, messageOf, refuse } from "./tools/shared.ts";
import { hasPersonsWindow, typedAsk } from "./typed.ts";

/**
 * The row a review held for the person's say may be shown to them
 * on, where a refusal names one.
 */
export interface HeldRow {
	/** Why it is held: they asked to see it first, or asked for none. */
	readonly held: "asked" | "unexpected";
	/** The change, spelled as a bidding on it is: its page, else its label. */
	readonly change: string;
	/** Who wrote the change, as its host names them. */
	readonly author: string;
	/** What the refusal says once the review is shown on the row. */
	readonly why: string;
	/** What a first read of the change says: that a publish shows it. */
	readonly read: string;
	/**
	 * When they pressed to post, where what would be posted is not what
	 * they were shown before it: the row is said again, once for that
	 * press, though it stands.
	 */
	readonly pressed?: number;
}

/** Whether a session may post on a change here, and what let it. */
export type PostingHere =
	| {
			readonly may: true;
			/** Who wrote the change, where it was read to answer. */
			readonly author?: string;
			/** The change is the person's own, so no list was read for it. */
			readonly own?: true;
			/** Who is behind the session, where only that lets the post go. */
			readonly behind?: Behind;
			/** Their bidding or arrangement, where that lets the post go. */
			readonly bidden?: BiddenOn;
			/** Why the change can't be told from the person's own, where it can't. */
			readonly untold?: string;
			/** The change's page, where its host gave one. */
			readonly page?: string;
	  }
	| {
			readonly may: false;
			readonly why: string;
			/** The row a publish may show the review on, where it waits on their say. */
			readonly row?: HeldRow;
	  };

/** What {@link postingFor} let a post go on, as its record keeps it. */
function postedOn(posting: PostingHere & { may: true }): PostedOn {
	return (
		posting.bidden ?? posting.behind ?? { by: posting.own ? "own" : "list" }
	);
}

/**
 * What the record keeps of a post {@link postingFor} let go: what it
 * went on, whose change it is, and its page.
 */
export function postedFacts(
	posting: PostingHere & { may: true },
): Pick<Posted, "on" | "author" | "url"> {
	return {
		on: postedOn(posting),
		...(posting.author === undefined ? {} : { author: posting.author }),
		...(posting.page === undefined ? {} : { url: posting.page }),
	};
}

/**
 * Refuse a post, counted under `guard`, the guard of the tool that
 * would have posted, whatever that guard's mode: no mode lets it by.
 */
export function postRefused(guard: string, label: string, why: string): Answer {
	reportGuard({
		guard,
		kind: "refused",
		title: `Post on ${label} in the person's name`,
		body: why,
	});
	return refuse(why);
}

/** What a call asks {@link postingFor} for. */
export interface Asking {
	/** The change as the caller already read it, which saves asking again. */
	read?: Change;
	/** The draft it would publish, where it publishes one. */
	draft?: Marked;
}

/**
 * What a refusal ends with in a session nobody is behind: what holds
 * it, and who to tell. Never that the person type something: a word
 * asked of them in a window they don't read is a review that waits
 * for good.
 */
const NOBODY_BEHIND =
	"Nobody is behind this session, by what its log holds and what its node says of its start, so it posts only where the list allows. Ask the person for no word: tell your orchestrator, or the session that started this one, what you would post and where, so a session they are behind posts it, and carry on with what doesn't wait on it. Where the person reads this session themselves, say it in your reply: it posts once they have said anything here.";

/**
 * What a refusal says, in the place of {@link NOBODY_BEHIND}, once
 * the review is shown to the person on a row.
 */
const NOBODY_BID =
	"Nobody is behind this session, by what its log holds and what its node says of its start, and nothing the person bid or arranged lets this post go, so nothing is posted here yet.";

/** How each act is said to the person where it waits on their word. */
const HELD: Record<Act, string> = {
	edit: "an edit of",
	ready: "marking ready",
	unready: "moving back to draft",
	reviewers: "asking reviewers on",
	rerun: "running the checks again on",
	reopen: "reopening",
	retarget: "a move in its stack of",
	merge: "merging",
	close: "closing",
	say: "a comment on",
};

/** What each act's yes is called on the row that holds it for their word. */
const YES_SAYS: Record<Act, string> = {
	edit: "Edit",
	ready: "Mark Ready",
	unready: "Move to Draft",
	reviewers: "Ask Reviewers on",
	rerun: "Rerun the Checks on",
	reopen: "Reopen",
	retarget: "Move in Its Stack",
	merge: "Merge",
	close: "Close",
	say: "Comment on",
};

/**
 * Where a yes shared by the acts that land and post nothing stops. A
 * merge and a close each take a yes of their own. What is said on a
 * change takes none: a comment, and a thread resolved or reopened,
 * which says in the person's name that a remark is settled or is
 * not, go by the posting rule ({@link postingFor}), whatever was
 * answered here.
 */
const SHORT_OF =
	"short of a merge, a close, a comment, or resolving or reopening a thread";

/** What a row's yes covers besides, for an act that lands and posts nothing. */
const ROW_COVERS = `It covers anything else done to the change ${SHORT_OF}.`;

/** What a row's yes is their word for, as a refusal says it to the session. */
const ROW_YES = {
	own: "their yes is their word for this one act",
	shared: `their yes is their word for it, and for anything else done to the change ${SHORT_OF}`,
};

/** What a refusal adds where the act is on a row beside the window's telling. */
const rowToo = (yes: string) =>
	`It stands on a row in their launcher too, where ${yes}: you are told at once, and do it then by the same call.`;

/** What a refusal adds where the session has no window and the row is all. */
const rowDoes = (yes: string) =>
	`The person was told so on a row in their launcher, where ${yes}: you are told at once, and do it then by the same call. Until then carry on with what doesn't wait on it, and don't ask them another way.`;

/** What a refusal adds once the person has left the act on its row. */
const LEFT =
	"The person left it undone on its row, so it stays undone: don't try it again or ask them another way, and carry on with what doesn't wait on it. It is theirs to ask for, in a line of their own.";

/**
 * What a refusal adds once the person's yes, typed here, does the
 * act. A merge and a close are the acts to try first, each held for a
 * yes of its own; no comment is, so none is named.
 */
const YES_DOES =
	"The person was told so in this session's window, and a plain yes typed there as their next line is their word for it; any other line of theirs ends the wait, and the act is then theirs to ask for. Say to them once, in a line, what is held; try first any merge or close you also mean to make of it, so one yes answers for each; and carry on with what doesn't wait on it.";

/**
 * Keep `act` on `change` as held for the person's word (wanted.ts),
 * tell them so in their window the first time, and answer what its
 * refusal adds. Joel, 11 December, typed "you have my word" to a
 * refusal and was refused again. It is a row of the session's own as
 * well, which they answer wherever the session runs; where `session`
 * has no window of theirs a yes can't be typed, so none is promised
 * and the row is all. A session started with no person is laid none,
 * and a row is promised only where something shows the session's
 * rows to them: a pi with no interface and no mesh says its rows to
 * nobody. An act they left on its row is said as left.
 */
function heldForYes(
	session: ExtensionContext,
	act: Act,
	change: { label: string; url?: string },
): string {
	const window = hasPersonsWindow(session);
	const what = `${HELD[act]} ${change.label}`;
	const key = yesKey(act, change.url ?? change.label);
	const own = takesItsOwnYes(act);
	const fresh = noteWanted(session, key, what, Date.now(), {
		yes: `${YES_SAYS[act]} ${change.label}`,
		typed: window,
		...(own ? {} : { more: ROW_COVERS }),
	});
	if (fresh && window) {
		const more = own ? "" : `, and anything else done to it ${SHORT_OF}`;
		session.ui.notify(
			`Held for your word: ${what}. A yes as your next line here does it${more}.`,
			"info",
		);
	}
	if (!fresh && leftOnItsRow(session, key)) return ` ${LEFT}`;
	if (noPersonHere() || !wantsShown()) return window ? ` ${YES_DOES}` : "";
	const yes = own ? ROW_YES.own : ROW_YES.shared;
	return window ? ` ${YES_DOES} ${rowToo(yes)}` : ` ${rowDoes(yes)}`;
}

/** The most of a host's own failure a refusal passes on. */
const UNSAID_MOST = 200;

/** Who is signed in to the change's host, or why the host didn't say. */
export async function signedInTo(
	bound: BoundTarget,
): Promise<{ id?: string; unsaid?: string }> {
	// A proposal is bound to no change yet, so it has no conversation of
	// its own to ask; its host still says who is signed in. Until 8
	// December only the change's was asked, and a proposal in the
	// person's own repository read as another's.
	const viewer =
		bound.conversation?.viewer ?? bound.provider.conversation?.viewer;
	if (viewer === undefined) {
		// Said apart from a host that failed, since asking again won't
		// mend a provider that has no way to answer.
		return {
			unsaid: `the ${bound.provider.id} provider has no way to say who is signed in`,
		};
	}
	try {
		const id = (await viewer(bound.repo))?.id;
		return id === undefined ? {} : { id };
	} catch (error) {
		// A host that won't say is one that can't: the rule then holds as
		// for a change whose author is nobody the person listed, and its
		// reason is passed on, so a passing fault isn't read as the rule.
		const why = messageOf(error).replace(/\s+/g, " ").trim();
		return why === "" ? {} : { unsaid: why.slice(0, UNSAID_MOST) };
	}
}

/**
 * Whether `session` may post on what `bound` names. A target nothing
 * hosts has nowhere to post, so there is nothing to refuse. A change
 * that can't be read is posted on by nobody, whatever was typed.
 */
export async function postingFor(
	bound: BoundTarget,
	session: ExtensionContext,
	asking: Asking = {},
): Promise<PostingHere> {
	if (bound.target.kind !== "change" || !bound.conversation) {
		return { may: true };
	}
	const proposal = asking.read ?? (await bound.proposal());
	if (!proposal) {
		return {
			may: false,
			why: "This change couldn't be read, so who wrote it can't be told, and nothing is posted here.",
		};
	}
	const author = proposal.author.id;
	const page = proposal.url ? { page: proposal.url } : {};
	const said = await byTheList(bound, proposal);
	// Their own change needs no say of theirs, so none is asked for.
	if (said.may && said.own) return { ...said, author, ...page };
	const reads = { branch: session.sessionManager.getEntries() };
	const untold =
		!said.may && said.untold !== undefined ? { untold: said.untold } : {};
	// An approval they took back is theirs to ask for again, however
	// the session was told to go on: a word from away is no line.
	const back =
		asking.draft?.verdict === "approve"
			? takenBackOf(reads.branch, proposal.url || bound.target.change.label)
			: undefined;
	const takenBack = (at: string): PostingHere => ({
		may: false,
		why: `The person took back this session's approval of this change at ${at} and has written nothing here since, so it is not approved again. Say so in your reply, and approve it only once they ask.`,
	});
	// What they bid of this change, or arranged with its author, is
	// read before the list: it is their say of this very post.
	const change = proposal.url || bound.target.change.label;
	const node = await biddenFor(bound, session, proposal, reads, asking.draft);
	const bidden = node?.bidden;
	const pressed = node?.pressed === undefined ? {} : { pressed: node.pressed };
	if (bidden?.says === "hold") {
		return {
			may: false,
			why: bidden.why,
			...(bidden.waits === undefined
				? {}
				: rowFor({
						held: "asked",
						change,
						author,
						why: `${bidden.waits} ${ON_A_ROW}`,
						read: `${bidden.waits} ${PUBLISH_SHOWS}`,
						...pressed,
					})),
		};
	}
	if (bidden !== undefined) {
		if (back !== undefined) return takenBack(back);
		return { may: true, bidden: bidden.on, author, ...page, ...untold };
	}
	if (said.may) return { ...said, author, ...page };
	const listed = said;
	// Past the list, the one question: whether the person is behind
	// this session, by its whole log and its node's word of its start.
	const behind = await personBehind(session, reads);
	if (behind !== undefined) {
		if (back !== undefined) return takenBack(back);
		return { may: true, behind, author, ...page, ...untold };
	}
	return {
		may: false,
		why: `${listed.why} ${NOBODY_BEHIND}`,
		...(node === undefined
			? {}
			: rowFor({
					held: "unexpected",
					change,
					author,
					why: `${listed.why} ${NOBODY_BID} ${ON_A_ROW}`,
					read: `${listed.why} ${NOBODY_BID} ${PUBLISH_SHOWS}`,
					...pressed,
				})),
	};
}

/**
 * `row` as a refusal names it, or nothing where a press on it could
 * bid nothing: a change spelled past what a bidding holds.
 */
function rowFor(row: HeldRow): { row?: HeldRow } {
	return choiceBidFrom({ change: row.change, mode: "post" }) === undefined
		? {}
		: { row };
}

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
 * and nothing more where it is not. No `bidden`
 * where the node holds neither, and where what holds the post is
 * older than a line of theirs to the session that speaks of the
 * change: the rule is then the one it was. Nothing at all where no
 * node lists their biddings, since an arrangement might then let a
 * post go over a decline that was not heard, and no press could come
 * back; nor in the strict sandbox, whose sessions a node refuses to
 * list either to.
 */
async function biddenFor(
	bound: BoundTarget,
	session: ExtensionContext,
	proposal: Change,
	reads: BehindReads,
	draft: Marked | undefined,
): Promise<{ bidden?: Bidden; pressed?: number } | undefined> {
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
	const bid =
		bidding === undefined
			? undefined
			: await standing(
					biddenBy(
						bidding,
						draft !== undefined &&
							pressLetsGo(reads.branch, change, bidding.at, draft, writtenAt),
					),
				);
	if (bid !== undefined) return { bidden: bid };
	// A post bid of a draft they were not shown lets nothing go, and a
	// hold they spoke past holds no more: what they arranged is read.
	const pressed = bidding?.mode === "post" ? { pressed: bidding.at } : {};
	const whose = arrangedOf(bound, proposal);
	const arrangement =
		whose === undefined ? undefined : await arrangementAt(sockets, whose);
	if (arrangement === undefined) return pressed;
	const arranged = await standing(
		await arrangedBy(arrangement, () => everyTouchedPath(bound)),
	);
	return {
		...(arranged === undefined ? {} : { bidden: arranged }),
		...pressed,
	};
}

/**
 * Whose requests in which repository an arrangement for `proposal` is
 * kept by: its host as its page names it, its author as that host
 * names them, and its repository as its key says after its provider's
 * prefix. Nothing for a change with no page, since no host is named.
 */
function arrangedOf(
	bound: BoundTarget,
	proposal: Change,
): { host: string; author: string; repository: string } | undefined {
	const author = proposal.author.id.trim();
	const key = bound.repo.key;
	const repository = key.slice(key.indexOf(":") + 1);
	if (!proposal.url || author === "" || repository === "") return undefined;
	try {
		return { host: new URL(proposal.url).hostname, author, repository };
	} catch {
		// A page that is no address names no host.
		return undefined;
	}
}

/** A change as a typed line is held to it: its label, and its page where its host gives one. */
function spelled(
	change: ChangeRef,
	proposal: Change,
): { label: string; url?: string } {
	return {
		label: change.label,
		...(proposal.url === undefined ? {} : { url: proposal.url }),
	};
}

/** {@link postingFor}'s answer by whose change it is and the list alone. */
async function byTheList(
	bound: BoundTarget,
	proposal: Change,
): Promise<Posting> {
	const [who, loaded] = await Promise.all([
		signedInTo(bound),
		loadReviewConfig(),
	]);
	const posting = await postingOn(
		{
			author: proposal.author.id,
			signedIn: who.id,
			...(who.unsaid === undefined ? {} : { unsaid: who.unsaid }),
			...ownOf(loaded),
			repo: bound.repo.key,
			paths: () => touchedPaths(bound),
		},
		loaded.config.posting ?? [],
	);
	const unread = loaded.problems.filter((problem) =>
		problem.startsWith("review.posting"),
	);
	if (posting.may || unread.length === 0) return posting;
	return {
		...posting,
		why: `${posting.why} The list didn't read whole: ${unread.join(" ")}`,
	};
}

/**
 * What the config says of the person's list of their own accounts
 * where it didn't read: why a change one of them wrote reads as
 * another's, for a refusal that turns on whose the change is.
 */
export async function ownAccountsUnread(): Promise<readonly string[]> {
	const { problems } = await loadReviewConfig();
	return problems.filter((problem) => problem.startsWith("review.posting.own"));
}

/** The accounts the config calls the person's own, as a change's facts carry them. */
function ownOf(loaded: Awaited<ReturnType<typeof loadReviewConfig>>): {
	own?: readonly string[];
} {
	const own = loaded.config.ownAccounts;
	return own === undefined ? {} : { own };
}

/** Whether a session may act on a change, and the typed line that let it where one did. */
export type Acting =
	| {
			readonly may: true;
			/** The line the person typed that asks for it, where only that lets it go. */
			readonly onLine?: string;
	  }
	| { readonly may: false; readonly why: string };

/** What an act is asked of: the session, the act, and who the host and the config say. */
interface ActAsked {
	readonly session: ExtensionContext;
	readonly act: Act;
	readonly who: { id?: string; unsaid?: string };
	readonly loaded: Awaited<ReturnType<typeof loadReviewConfig>>;
}

/**
 * Whether `session` may do `act` to the hosted change `change`, which
 * `bound` names, beyond its conversation, as `review_offer` does:
 * where it is the person's own, the list not asked, or where a line
 * they typed in the session's window asks for the act.
 */
export async function actingFor(
	bound: BoundTarget,
	session: ExtensionContext,
	act: Act,
	change: ChangeRef,
): Promise<Acting> {
	const [proposal, who, loaded] = await Promise.all([
		bound.proposal(),
		signedInTo(bound),
		loadReviewConfig(),
	]);
	return actingAs(change, proposal, { session, act, who, loaded });
}

/** {@link actingFor}'s answer for a change as read. */
function actingAs(
	change: ChangeRef,
	proposal: Change | null | undefined,
	{ session, act, who, loaded }: ActAsked,
): Acting {
	if (!proposal) {
		return {
			may: false,
			why: "This change couldn't be read, so who wrote it can't be told, and nothing is done to it here.",
		};
	}
	const facts = {
		author: proposal.author.id,
		signedIn: who.id,
		...(who.unsaid === undefined ? {} : { unsaid: who.unsaid }),
		...ownOf(loaded),
	};
	// Their own change needs no line, so it uses none up: asked first,
	// a line that spoke of one change would be held to this one.
	const own = actingOn(facts);
	if (own.may) return own;
	const ask = typedAsk(session, spelled(change, proposal), act);
	const acting = actingOn(
		facts,
		ask !== undefined && !("line" in ask) ? ask : undefined,
	);
	if (acting.may) return acting;
	if (ask !== undefined && "line" in ask) {
		return { may: true, onLine: ask.line };
	}
	// A list of their own accounts that didn't read is why one of them
	// reads as another's: said where it bites.
	const unread = loaded.problems.filter((problem) =>
		problem.startsWith("review.posting.own"),
	);
	const why = [acting.why, ...unread].join(" ");
	// Held from here for their yes, which they are told of; but for
	// what their own newest line on it says not to do.
	const held =
		ask !== undefined && "not" in ask
			? ""
			: heldForYes(session, act, spelled(change, proposal));
	return { may: false, why: `${why}${held}` };
}

/**
 * Whether a session may act on each of these changes of `bound`'s
 * host, as retargeting a stack moves several at once. Each is read
 * from the host itself, since a stack's listing may name no author,
 * and the first that is neither the person's own nor asked for by a
 * line they typed refuses them all, named by its label.
 */
export async function actingForEach(
	bound: BoundTarget,
	session: ExtensionContext,
	refs: readonly ChangeRef[],
): Promise<Acting> {
	const [who, loaded] = await Promise.all([
		signedInTo(bound),
		loadReviewConfig(),
	]);
	let onLine: string | undefined;
	let refused: string | undefined;
	for (const ref of refs) {
		// One that can't be read names no author, and is refused as such.
		const proposal = await bound.provider.changes
			?.fetch(ref)
			.catch(() => undefined);
		const acting = actingAs(ref, proposal, {
			session,
			act: "retarget",
			who,
			loaded,
		});
		// Each one refused is held for their yes, so one yes moves them all.
		if (!acting.may) refused ??= `${ref.label}: ${acting.why}`;
		else onLine ??= acting.onLine;
	}
	if (refused !== undefined) return { may: false, why: refused };
	return { may: true, ...(onLine === undefined ? {} : { onLine }) };
}

/**
 * The line a first read of a change, or a draft opening on it, says
 * where nothing may be posted there, and nothing where posting is
 * allowed. Where a review of it waits on the person's say, the line
 * says to finish and publish it, since the publish is what shows it
 * to them. A read never fails for it: where it can't be judged at all
 * the read says what it always said, and the tools that post still ask.
 */
export async function saidOnRead(
	bound: BoundTarget | undefined,
	session: ExtensionContext,
	read?: Change,
): Promise<string | undefined> {
	if (!bound) return undefined;
	try {
		const posting = await postingFor(bound, session, read ? { read } : {});
		return posting.may ? undefined : (posting.row?.read ?? posting.why);
	} catch {
		// Unjudged, the read says what it always said.
		return undefined;
	}
}
