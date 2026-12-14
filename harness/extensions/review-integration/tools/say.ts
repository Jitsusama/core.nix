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
 * only writes, so every action here asks first.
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
import { keepPosted } from "../../../lib/core/review/posting/posted.ts";
import { sessionCwd } from "../../../lib/core/session/index.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { endWords, toldOfWord, wordsEnded } from "../asked.ts";
import {
	actingFor,
	type PostingHere,
	postedFacts,
	postingFor,
	postRefused,
} from "../posting.ts";
import { noteQueued, queuesMerge } from "../queued.ts";
import { toldOfSeat } from "../seat.ts";
import { toldOfLine } from "../typed.ts";
import { batchRefusal, type OnWord, runBatch, type SayItem } from "./batch.ts";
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

/** Whether an item says the command that queues a change to merge. */
function asksToMerge(item: SayItem): boolean {
	return queuesMerge(item.body ?? "");
}

/** Why nothing more goes on a word a typed line has ended. */
const HELD_BY_A_LINE =
	"the person has since typed a line that holds posts back, so nothing more posts here on their earlier word";

/** Why nothing more goes on a word once a send on it failed. */
const HELD_BY_A_FAILURE =
	"a send before it failed and may have landed, so nothing more posts here on the person's earlier word";

/**
 * The person's word for a review as a batch goes on it: asked again
 * before each send, since they may type a stop while one is under
 * way, and ended by a send that failed, which may have landed.
 */
function wordHeld(ctx: ExtensionToolContext): OnWord {
	const ended = wordsEnded(ctx);
	const sends = { failed: false };
	return {
		held: () => {
			if (sends.failed) return HELD_BY_A_FAILURE;
			return wordsEnded(ctx) === ended ? undefined : HELD_BY_A_LINE;
		},
		failed: () => {
			sends.failed = true;
			endWords(ctx);
		},
	};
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
	// Held outside the try so a failure can say which provider was asked.
	let bound: BoundTarget | undefined;
	try {
		bound = await boundFor(pi, params, sessionCwd(ctx));
		const conversation = bound.conversation;
		const change = hostedChange(bound);
		if (!conversation || !change) {
			return refuse(
				"Nothing hosts this target, so it has no conversation. Compose a review with review_draft and render it as a document.",
			);
		}

		// Before anything is read or gated: on a change the person did not
		// write, by an author not on their list, nothing is said but on a
		// word of theirs: a line typed for it, the ask a session was
		// started on, or their word for a review of it that went from here.
		const posting = await postingFor(bound, ctx, { sends: true });
		if (!posting.may) {
			return postRefused(GUARDS.reviewSay.name, change.label, posting.why);
		}
		// Counted from here, before they are told: a stop typed at the
		// telling holds the whole batch.
		const word = posting.onWord === undefined ? undefined : wordHeld(ctx);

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

		// What queues a merge is no review: it lands the change, which is
		// done on the person's own alone, whatever list they keep for
		// reviews and whatever word of theirs a review went on. The command
		// is read as the queue reads it; the same words spoken of further
		// into a remark are a remark.
		const merging = items.some(asksToMerge);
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
		}
		// What rides beside such a command is told as any remark is; a
		// batch of nothing else was told above, all of it.
		const remarks: PostingHere & { may: true } = items.every(asksToMerge)
			? { may: true }
			: posting;
		if (remarks.onLine !== undefined) {
			toldOfLine(
				ctx,
				GUARDS.reviewSay.name,
				`review_say on ${change.label}`,
				remarks.onLine,
			);
		} else if (remarks.onWord !== undefined) {
			toldOfWord(
				ctx,
				GUARDS.reviewSay.name,
				`review_say on ${change.label}`,
				remarks.onWord,
			);
		} else if (remarks.onSeat !== undefined) {
			toldOfSeat(
				ctx,
				GUARDS.reviewSay.name,
				`review_say on ${change.label}`,
				remarks.onSeat,
			);
		}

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
			word,
			// What lands is written down for the person, whatever let it go.
			(landed) =>
				keepPosted(ctx.sessionManager.getSessionId(), {
					change: change.label,
					what: "remark",
					landed,
					...postedFacts(remarks),
				}),
		);
		// A `/merge` comment sends the change to World's queue, which
		// merges it later, so it is watched until it lands (queued.ts).
		if (!isRefusal(answer.details) && items.some(asksToMerge)) {
			noteQueued(change);
		}
		return answer;
	} catch (error) {
		return refuseFailure(error, bound);
	}
}
