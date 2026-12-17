/**
 * A review held for the person's say, shown to them on a row of their
 * look list, asked over the bus.
 *
 * Joel, 14 December: "we have someone else request my review randomly,
 * i will want for us to internally review it but then i should be
 * prompted before posting", and of one he asked for: "if i say it
 * should give me an overview before posting, it should wait on me".
 * The review integration knows the review and why it is held; the
 * mesh keeps the look list and raises a look where no launcher reads
 * it. Neither imports the other, so the review integration asks here
 * and the mesh answers.
 *
 * The row is the harness's own: its words and its two choices are
 * written by the mesh from the facts asked with, never by the session,
 * and each choice carries what a press on it bids of the change
 * (lib/mesh/biddings.ts), which the person's surface asks of their
 * node before it tells the session of the pick.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";

/** Asked on the bus, with a held review and somewhere to answer. */
export const REVIEW_HELD_SHOW = "session:review-held-show:v1";

/**
 * How long an answerer that took the ask is waited for: a row is kept
 * in files and raised through a node, which a loaded machine slows.
 */
const SHOWN_WAIT_MS = 20_000;

/** What the row's choice that bids a post is labelled. */
export const POST_IT = "Post It";

/** The label of the press that leaves it a draft for them alone. */
export const LEAVE_IT = "Don't Post It";

/** What is answered where nothing on the bus lays rows. */
const NOBODY_LAYS = "nothing keeps a look list here";

/** A review held for the person's say, as its row says it. */
export interface HeldReview {
	/** The change, spelled as a bidding on it is: its page, else its label. */
	readonly change: string;
	/** The change as the person names it, such as `wren/oars#12`. */
	readonly label: string;
	/** Who wrote the change, as its host names them. */
	readonly author: string;
	/** The review as a document, by its absolute path: what the row opens. */
	readonly file: string;
	/** What the review says of the change as a whole, where it says so. */
	readonly verdict?: "comment" | "request-changes" | "approve";
	/** How many remarks it makes. */
	readonly remarks: number;
	/** Why it is held: they asked to see it first, or asked for none. */
	readonly held: "asked" | "unexpected";
	/** The mark of what the row shows, which a press on it carries. */
	readonly showing: string;
	/**
	 * Why it is shown again, where a row for this change was laid
	 * before: a press of theirs to post could not be matched to it, it
	 * changed since it was shown, or its row left their list unanswered.
	 */
	readonly again?: "pressed" | "changed" | "unanswered";
}

/**
 * What became of the row: laid, or why not. Where it was not laid
 * because the row for this very review may still stand on their
 * list, `stands` says so: the review waits on that row as before.
 */
export type Shown =
	| { readonly laid: true }
	| {
			readonly laid: false;
			readonly why: string;
			readonly stands?: true;
	  };

/**
 * What an answerer is given: the review, its session, a call that
 * says it took the ask, and a call to answer once.
 */
interface ShowAsk {
	readonly review: HeldReview;
	readonly ctx: ExtensionContext;
	readonly signal?: AbortSignal;
	readonly taken: () => void;
	readonly answer: (shown: Shown) => void;
}

/**
 * Ask on `bus` that `review` be shown to the person on a row, for the
 * session of `ctx`; the first answer counts. Not laid, at once, where
 * nothing on the bus takes the ask or the bus can't be said on, and
 * where what took it doesn't answer in time.
 */
export function askShown(
	bus: Pick<EventBus, "emit">,
	review: HeldReview,
	ctx: ExtensionContext,
	signal?: AbortSignal,
	waitMs: number = SHOWN_WAIT_MS,
): Promise<Shown> {
	return new Promise((settle) => {
		let settled = false;
		const once = (shown: Shown): void => {
			if (settled) return;
			settled = true;
			clearTimeout(timer);
			settle(shown);
		};
		const timer = setTimeout(
			() => once({ laid: false, why: "the row was not laid in time" }),
			waitMs,
		);
		let taken = false;
		const ask: ShowAsk = {
			review,
			ctx,
			...(signal === undefined ? {} : { signal }),
			taken: () => {
				taken = true;
			},
			answer: once,
		};
		try {
			bus.emit(REVIEW_HELD_SHOW, ask);
		} catch {
			// A bus nobody can say on, after a reload: nothing can answer.
		}
		// The bus hands an ask to each listener before it returns.
		if (!taken) once({ laid: false, why: NOBODY_LAYS });
	});
}

/**
 * Answer every ask on `bus` with what `lay` says of its review. A lay
 * that throws answers not laid, saying why. Returns a disposer.
 */
export function answerShown(
	bus: EventBus,
	lay: (
		review: HeldReview,
		ctx: ExtensionContext,
		signal?: AbortSignal,
	) => Promise<Shown>,
): () => void {
	return bus.on(REVIEW_HELD_SHOW, (data) => {
		if (!isShowAsk(data)) return;
		data.taken();
		lay(data.review, data.ctx, data.signal).then(
			data.answer,
			(error: unknown) =>
				data.answer({
					laid: false,
					why: error instanceof Error ? error.message : String(error),
				}),
		);
	});
}

/** Whether `data` is an ask: a review, its session and a call to answer. */
function isShowAsk(data: unknown): data is ShowAsk {
	return (
		isRecord(data) &&
		isRecord(data.review) &&
		isRecord(data.ctx) &&
		typeof data.taken === "function" &&
		typeof data.answer === "function"
	);
}
