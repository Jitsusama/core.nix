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
 * and told to say so to the cell that asked for its work; it is never told to have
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
 * post (`spokePast`, bidden/bidden-for.ts), which is their newer say. A bidding that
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
import type { Act } from "../../lib/core/review/posting/asked-acts.ts";
import {
	type BiddenOn,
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
import { behindTold, heldBehind } from "../../lib/guardian/held-behind.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import {
	afterTheirYes,
	heldRefused,
	heldTold,
	NO_YES_READ,
	yesOver,
	yesSaid,
} from "../../lib/guardian/typed-yes.ts";
import {
	dropWanted,
	leftOnItsRow,
	noteWanted,
	takeBackDoor,
} from "../../lib/guardian/wanted.ts";
import { takenBackOf } from "../../lib/internal/session/approvals.ts";
import { noPersonHere } from "../../lib/internal/session/no-person.ts";
import {
	type Behind,
	type NoneBehind,
	noneBehindSaid,
	personBehind,
} from "../../lib/internal/session/person-behind.ts";
import { wantsShown } from "../../lib/internal/session/wants.ts";
import { biddenFor, spelled } from "./bidden/bidden-for.ts";
import { type HeldRow, NOBODY_BID, rowFor } from "./bidden/held-row.ts";
import { touchedPaths } from "./changed-paths.ts";
import { loadReviewConfig } from "./config.ts";
import { type Answer, messageOf, refuse } from "./tools/shared.ts";
import { hasPersonsWindow, typedAsk } from "./typed.ts";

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
			/**
			 * Nothing was judged: the session's node has not yet said who
			 * asked its start, so the same call is made again. It is no
			 * refusal of a post and is counted as none.
			 */
			readonly again?: true;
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

/**
 * Answer a post {@link postingFor} did not let go, in the words `why`:
 * refused and counted under `guard` as {@link postRefused} counts
 * one, but where the call is only to be made again, said and counted
 * as nothing. A post the person asked for is not dropped on a node
 * that has yet to answer.
 */
export function notPosted(
	guard: string,
	label: string,
	posting: PostingHere & { may: false },
	why: string = posting.why,
): Answer {
	return posting.again ? refuse(why) : postRefused(guard, label, why);
}

/** What a call asks {@link postingFor} for. */
export interface Asking {
	/** The change as the caller already read it, which saves asking again. */
	read?: Change;
	/** The draft it would publish, where it publishes one. */
	draft?: Marked;
}

/**
 * What a refusal says to do in a session nothing says a person is
 * behind: who to tell. Never that the person type something: a word
 * asked of them in a window they don't read is a review that waits
 * for good.
 */
const TELL_ABOVE =
	"So it posts only where the list allows. Ask the person for no word: tell the cell that asked for this work, or the session that started this one, what you would post and where, so a session they are behind posts it, and carry on with what doesn't wait on it.";

/** What it adds where a line of the person's would let the post go. */
const ONCE_THEY_SPEAK =
	" Where the person reads this session themselves, say it in your reply: it posts once they have said anything here.";

/**
 * What a post is answered with where the session's node says its
 * start is still going, `read` saying so: nothing is refused, so
 * nothing is held, told above or put aside on it, and the same call
 * is made again. It opens on that and not on what the list said,
 * which reads as a refusal to write for the person alone.
 */
const callAgain = (read: string): string =>
	`Not posted yet, and nothing is refused. The list doesn't let this session post on this change, so it is posted on only where a person is behind the session. ${read} Make the same call again now, and neither hold this post, put it aside nor tell anybody of it on this answer. Ask the person for no word.`;

/**
 * What a post not let go ends with, by why nobody is read as behind
 * the session: which of the three it is ({@link noneBehindSaid}), and
 * what to do. A session that runs for another, or whose start has no
 * person, posts by the list whatever is said in it, so it is told of
 * no line that would let it.
 */
function nobodyBehind(none: NoneBehind): string {
	const read = noneBehindSaid(none);
	if (none.node === "no-answer") {
		return `${read} The same call made later may read otherwise. ${TELL_ABOVE}${ONCE_THEY_SPEAK}`;
	}
	const speaks =
		none.node === "said-none" ? !none.unattended : none.why !== "another's";
	return `${read} ${TELL_ABOVE}${speaks ? ONCE_THEY_SPEAK : ""}`;
}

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

/**
 * What a refusal adds where the act is on a row beside the window's
 * telling: one that stands, or one held behind `ahead` others.
 */
const rowToo = (yes: string, ahead: number) =>
	`${ahead > 0 ? behindTold(ahead) : "It stands on a row in their launcher too"}, where ${yes}: you are told at once, and do it then by the same call.`;

/**
 * What a refusal adds where the session has no window and the row is
 * all: one that stands, or one held behind `ahead` others.
 */
const rowDoes = (yes: string, ahead: number) =>
	`${ahead > 0 ? behindTold(ahead) : "The person was told so on a row in their launcher"}, where ${yes}: you are told at once, and do it then by the same call. Until then carry on with what doesn't wait on it, and don't ask them another way.`;

/** What a refusal adds once the person has left the act on its row. */
const LEFT =
	"The person left it undone on its row, so it stays undone: don't try it again or ask them another way, and carry on with what doesn't wait on it. It is theirs to ask for, in a line of their own.";

/**
 * Keep `act` on `change` as held for the person's word (wanted.ts),
 * tell them so in their window the first time, and answer what its
 * refusal adds. Joel, 11 December, typed "you have my word" to a
 * refusal and was refused again. It is a row of the session's own as
 * well, which they answer wherever the session runs; where `session`
 * has no window of theirs a yes can't be typed, so none is promised,
 * the row is all and the refusal says typing is no road. What it
 * says of a typed yes is read where a typed yes is taken
 * (typed-yes.ts): that one typed now takes this act, or the act
 * held before it. One a typed yes has met and that is refused still
 * is held no more anew: its refusal says what became of the yes,
 * and the road. A session started with no person is laid none,
 * and a row is promised only where something shows the session's
 * rows to them: a pi with no interface and no mesh says its rows to
 * nobody. An act they left on its row is said as left. Any other
 * that is said as held names the door by which its session takes it
 * back once it no longer wants it (wanted.ts). One held while
 * another act of the session waits on them stands behind that one,
 * and is said so, with how many it waits behind (held-behind.ts).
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
	const after = afterTheirYes(session, key);
	if (after !== undefined) return ` ${after}`;
	const fresh = noteWanted(session, key, what, Date.now(), {
		yes: `${YES_SAYS[act]} ${change.label}`,
		typed: window,
		...(own ? {} : { more: ROW_COVERS }),
	});
	heldRefused(session, key);
	const typed = yesSaid(session, key);
	if (fresh && window) {
		const more = own ? "" : `, and anything else done to it ${SHORT_OF}`;
		session.ui.notify(heldTold(session, key, what, more), "info");
	}
	if (!fresh && leftOnItsRow(session, key)) return ` ${LEFT}`;
	const door = takeBackDoor(key);
	if (noPersonHere() || !wantsShown()) {
		return window ? ` ${typed} ${door}` : "";
	}
	const yes = own ? ROW_YES.own : ROW_YES.shared;
	const ahead = heldBehind(session, key);
	return window
		? ` ${typed} ${rowToo(yes, ahead)} ${door}`
		: ` ${rowDoes(yes, ahead)} ${NO_YES_READ} ${door}`;
}

/** The most of a host's own failure a refusal passes on. */
const UNSAID_MOST = 200;

/**
 * Who a change's host says is signed in, or why it didn't say; and
 * where it didn't because asking it `failed`, which its next answer
 * may mend.
 */
export interface SignedIn {
	readonly id?: string;
	readonly unsaid?: string;
	readonly failed?: true;
}

/**
 * Who is signed in to the change's host, or why the host didn't say.
 * A host whose answer fails is asked once more: on 16 December one
 * answered 503 to a session's edit of a change it had put up itself,
 * and said who a moment later.
 */
export async function signedInTo(bound: BoundTarget): Promise<SignedIn> {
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
	const asked = async (): Promise<SignedIn> => {
		const id = (await viewer(bound.repo))?.id;
		return id === undefined ? {} : { id };
	};
	try {
		return await asked().catch(asked);
	} catch (error) {
		// A host that won't say is one that can't: the rule then holds as
		// for a change whose author is nobody the person listed, and its
		// reason is passed on, so a passing fault isn't read as the rule.
		const why = messageOf(error).replace(/\s+/g, " ").trim();
		return {
			failed: true,
			...(why === "" ? {} : { unsaid: why.slice(0, UNSAID_MOST) }),
		};
	}
}

/**
 * What an act is told where its host failed to say who is signed in
 * and no line of the person's asks for it: nothing is held for their
 * word. Their yes would answer a fault of the host's, and stand on
 * their list after the host had mended and the act was done.
 */
const HOST_FAILED =
	"That is the host's failure and no question for the person, so nothing is held for their word: make the same call again in a minute, and say it to them, in a line, only once it has failed this way three times.";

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
	// A row asks for a press, so none where no press to post is read.
	const rows = node !== undefined && !node.unpressable;
	if (bidden?.says === "hold") {
		return {
			may: false,
			why: bidden.why,
			...(bidden.waits === undefined || !rows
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
	const read = await personBehind(session, reads);
	const { behind } = read;
	if (behind !== undefined) {
		if (back !== undefined) return takenBack(back);
		return { may: true, behind, author, ...page, ...untold };
	}
	const { none } = read;
	if (none.node === "no-answer" && none.going) {
		return { may: false, why: callAgain(noneBehindSaid(none)), again: true };
	}
	return {
		may: false,
		why: `${listed.why} ${nobodyBehind(none)}`,
		...(!rows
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

/** Whose a change is: the person's own, or who wrote it or why that can't be told. */
export type WhoseChange =
	| { readonly own: true }
	| {
			readonly own: false;
			/** Who wrote it, where its host said. */
			readonly author?: string;
			/** Why it can't be told from the person's own, where it can't. */
			readonly untold?: string;
			/**
			 * What the config says of the person's list of their own
			 * accounts where it didn't read, which is why one of theirs
			 * reads as another's.
			 */
			readonly unread: readonly string[];
	  };

/**
 * Whose the change `bound` names is, by who wrote it, who is signed
 * in to its host and the accounts the person calls their own: what a
 * post from outside the tools is held to (shell-posts.ts), where no
 * list of authors and no word of the person's widens it.
 */
export async function whoseChange(bound: BoundTarget): Promise<WhoseChange> {
	const proposal = await bound.proposal();
	if (!proposal) {
		return {
			own: false,
			untold:
				"This change couldn't be read, so who wrote it can't be told from the person's own",
			unread: [],
		};
	}
	const [who, loaded] = await Promise.all([
		signedInTo(bound),
		loadReviewConfig(),
	]);
	// No list is read for it, so only whose the change is answers.
	const posting = await postingOn(
		{
			author: proposal.author.id,
			signedIn: who.id,
			...(who.unsaid === undefined ? {} : { unsaid: who.unsaid }),
			...ownOf(loaded),
			repo: bound.repo.key,
			paths: async () => [],
		},
		[],
	);
	if (posting.may) return { own: true };
	return {
		own: false,
		author: proposal.author.id,
		...(posting.untold === undefined ? {} : { untold: posting.untold }),
		unread: loaded.problems.filter((problem) =>
			problem.startsWith("review.posting.own"),
		),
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
	readonly who: SignedIn;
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

/**
 * {@link actingFor}'s answer for a change as read. An act let through
 * takes down the row that held it: on 16 December an edit held for
 * the person's word went through an hour later as their own, and its
 * row stood on, asking their yes for an act done. The row goes as the
 * rule lets the act through, whether or not the act then lands: their
 * word is no longer what holds it. Only the row of that very act
 * goes: the acts that share a yes share a key, and the row under it
 * asks for the one first refused, which a line that lets another
 * through does not ask for. An act they left on its row stays left.
 */
function actingAs(
	change: ChangeRef,
	proposal: Change | null | undefined,
	asked: ActAsked,
): Acting {
	const acting = heldOrLet(change, proposal, asked);
	if (acting.may && proposal) {
		const { label, url } = spelled(change, proposal);
		const key = yesKey(asked.act, url ?? label);
		dropWanted(asked.session, key, `${HELD[asked.act]} ${label}`);
		// Their yes is spent on it: no refusal after speaks of it.
		yesOver(asked.session, key);
	}
	return acting;
}

/** Whether the act asked may be done to the change as read, held for their yes where not. */
function heldOrLet(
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
	// A host that failed to say is asked again by the same call, and
	// holds nothing for their yes.
	if (who.failed) return { may: false, why: `${why} ${HOST_FAILED}` };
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
		// Each one refused is held for their yes, on a yes of its own.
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
		// A node yet to answer has judged nothing, so a read says nothing
		// of it: the tools that post ask again.
		return posting.may || posting.again
			? undefined
			: (posting.row?.read ?? posting.why);
	} catch {
		// Unjudged, the read says what it always said.
		return undefined;
	}
}
