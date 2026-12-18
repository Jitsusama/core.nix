/**
 * The `review_say` tool: saying something, now.
 *
 * This is the flow an author lives in on their own change, and
 * it is deliberately ceremony-free: reply, resolve, react. The
 * ceremony belongs to `review_draft`, which composes a whole
 * review rather than answering one remark, and the overlap
 * between the two is kept on purpose: answering one comment and
 * composing a review that happens to answer it are different
 * acts, and forcing the first through a draft would be ceremony
 * for its own sake.
 *
 * Reading the conversation belongs to `review_see`. This tool
 * only writes, so every action here goes through the gate, which
 * asks where its guard blocks.
 *
 * What a call does, loaded on its first call; the registration is
 * `say-tool.ts`. What each action does, and what its gate shows,
 * lives in `batch.ts`, because the singular parameters are read as a
 * batch of one and both go down the same road.
 */

import type {
	ExtensionAPI,
	ExtensionToolContext,
} from "@earendil-works/pi-coding-agent";
import type { BoundTarget } from "../../../lib/core/review/index.ts";
import { queuesMerge } from "../../../lib/core/review/posting/merge-command.ts";
import {
	keepPosted,
	type Posted,
} from "../../../lib/core/review/posting/posted.ts";
import { sessionCwd } from "../../../lib/core/session/index.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import {
	actingFor,
	notPosted,
	ownAccountsUnread,
	type PostingHere,
	postedFacts,
	postingFor,
	postRefused,
} from "../posting.ts";
import { noteQueued, onlyQueuesMerge } from "../queued.ts";
import { toldOfLine } from "../typed.ts";
import {
	batchRefusal,
	runBatch,
	type SayItem,
	saysUnderTheChange,
} from "./batch.ts";
import { sayPosted } from "./posted-said.ts";
import type { SayParams } from "./say-tool.ts";
import {
	type Answer,
	boundFor,
	hostedChange,
	refuse,
	refuseFailure,
	threadsOf,
} from "./shared.ts";
import { isRefusal } from "./view.ts";

/** A post {@link postingFor} let go, with what let it. */
type Going = PostingHere & { may: true };

/** Whether an item says the command that queues a change to merge. */
function asksToMerge(item: SayItem): boolean {
	return queuesMerge(item.body ?? "");
}

/**
 * What a top-level comment on a change the person did not write is
 * answered with. Joel, 14 December, of findings a session had posted
 * under a colleague's two changes as comments, in his name: "we never
 * post loose comments". What a session says of another's change goes
 * as a review, and the refusal names how, so no session asks the
 * person what to do with its words.
 */
const NO_LOOSE_COMMENT =
	"No top-level comment is posted on a change the person did not write: what a session of theirs says of another's change goes as a review.";

/** The same where the change couldn't be told from the person's own. */
const ONLY_ON_THEIR_OWN =
	"and a top-level comment is posted only on a change known to be theirs: where it is theirs, call again once that can be told; said of another's, the words go as a review.";

/** Said too of a comment that opens with the merge's command and goes on. */
const COMMAND_ALONE =
	"The command that queues a merge goes alone in its comment, with nothing after it but its options, each opening with a hyphen.";

/** The way either refusal names, and that nobody is waited on. */
const AS_A_REVIEW =
	"Put these words in a review with review_draft (action verdict with verdict comment and the words as its body, an answer to a top-level message among them; a remark on a line is action finding), then plan and publish it. A verdict replaces the one its draft holds, so where a draft is open, say its verdict again with these words added to its body. An answer in a thread that is there ([T#]) is review_say reply. Nothing was sent, and nothing here waits on the person.";

/**
 * What a loose comment is refused with, by what was read of whose the
 * change is: `untold` where it couldn't be told from the person's
 * own, and `unread`, their list of their own accounts where it didn't
 * read, which is why one of theirs reads as another's.
 */
function looseRefused(
	untold: string | undefined,
	unread: readonly string[],
	command: boolean,
): string {
	const why =
		untold === undefined ? NO_LOOSE_COMMENT : `${untold}, ${ONLY_ON_THEIR_OWN}`;
	return [
		why,
		...unread,
		...(command ? [COMMAND_ALONE] : []),
		AS_A_REVIEW,
	].join(" ");
}

/**
 * Whether an item is a comment under the change that is more than the
 * merge's command alone: lines or words after the command would go
 * out under the change with it, as the comment this refuses.
 */
function isLooseComment(item: SayItem): boolean {
	return saysUnderTheChange(item) && !onlyQueuesMerge(item.body ?? "");
}

/**
 * Do what a `review_say` call asks: read the singular parameters as
 * a batch of one and send the batch down the one road (`batch.ts`).
 */
export async function saySomething(
	pi: ExtensionAPI,
	params: SayParams,
	ctx: ExtensionToolContext,
): Promise<Answer> {
	let bound: BoundTarget;
	try {
		bound = await boundFor(pi, params, sessionCwd(ctx));
	} catch (error) {
		return refuseFailure(error, undefined);
	}
	return sayOn(pi, bound, params, ctx);
}

/**
 * Say on `bound`'s change what `params` asks, under every hold a
 * remark is under: the one road for a remark another tool says in a
 * call of its own, as marking ready says a change's why, so no remark
 * goes out past them. `went` hears how many landed.
 */
export async function sayOn(
	pi: ExtensionAPI,
	bound: BoundTarget,
	params: SayParams,
	ctx: ExtensionToolContext,
	went: (landed: number) => void = () => {},
): Promise<Answer> {
	try {
		const conversation = bound.conversation;
		const change = hostedChange(bound);
		if (!conversation || !change) {
			return refuse(
				"Nothing hosts this target, so it has no conversation. Compose a review with review_draft and render it as a document.",
			);
		}

		// Before anything is read or gated: on a change the person did not
		// write, by an author not on their list, nothing is said but
		// where they are behind this session.
		const posting = await postingFor(bound, ctx);
		if (!posting.may) {
			return notPosted(GUARDS.reviewSay.name, change.label, posting);
		}

		const cannot = batchRefusal(params as Record<string, unknown>);
		if (cannot) return refuse(cannot);
		if (!params.action && !params.items) {
			return refuse("Say what to do: an action, or a batch of items.");
		}

		// The singular parameters are read as a batch of one, so there is
		// one road through this tool rather than two that agree today.
		const items = (params.items as SayItem[] | undefined) ?? [
			params as SayItem,
		];

		// A comment under another's change is refused whole, before any
		// of the batch is sent and before a merge beside it is weighed,
		// which may lay a row for the person's yes: a batch that can't go
		// as written asks nothing of them, and a reply posted beside a
		// comment that was not would be half of what was meant.
		const loose = posting.own === true ? [] : items.filter(isLooseComment);
		if (loose.length > 0) {
			return postRefused(
				GUARDS.reviewSay.name,
				change.label,
				looseRefused(
					posting.untold,
					await ownAccountsUnread(),
					loose.some(asksToMerge),
				),
			);
		}
		// What queues a merge is no review: it lands the change, which is
		// done on the person's own alone, whatever list they keep for
		// reviews and whatever word of theirs a review went on. The command
		// is read as the queue reads it; the same words spoken of further
		// into a remark are a remark.
		const merging = items.some(asksToMerge);
		// What let the command go, where the call holds nothing else.
		let merge: Pick<Going, "own" | "behind"> | undefined;
		if (merging) {
			const acting = await actingFor(bound, ctx, "merge", change);
			if (!acting.may) return refuse(acting.why);
			if (acting.onLine !== undefined) {
				toldOfLine(
					ctx,
					GUARDS.reviewSay.name,
					`a comment that queues a merge of ${change.label}`,
					acting.onLine,
				);
			}
			// Their own change asks no line; another's goes on the line.
			merge =
				acting.onLine === undefined
					? { own: true }
					: { behind: { by: "line" } };
		}
		// What rides beside such a command is recorded as any remark is;
		// the command alone, as going on what let the merge go.
		const { own: _own, behind: _behind, ...read } = posting;
		const remarks: Going =
			merge !== undefined && items.every(asksToMerge)
				? { ...read, ...merge }
				: posting;
		// One read of the conversation for the whole call, so [T26] cannot
		// mean two different threads inside one gate. Skipped entirely
		// when nothing in the batch refers to a thread.
		const threads = items.some((one) => one.thread !== undefined)
			? await threadsOf(bound)
			: [];

		const answer = await runBatch(
			ctx,
			bound,
			conversation,
			change,
			threads,
			items,
			// What lands is written down for the person, whatever let it go.
			(landed) => {
				const post: Posted = {
					change: change.label,
					what: "remark",
					landed,
					...postedFacts(remarks),
				};
				keepPosted(ctx.sessionManager.getSessionId(), post);
				sayPosted(pi, ctx.sessionManager.getEntries(), post);
				went(landed);
			},
		);
		// A `/merge` comment sends the change to a heavy checkout's queue, which
		// merges it later, so it is watched until it lands (queued.ts).
		if (!isRefusal(answer.details) && items.some(asksToMerge)) {
			noteQueued(change);
		}
		return answer;
	} catch (error) {
		return refuseFailure(error, bound);
	}
}
