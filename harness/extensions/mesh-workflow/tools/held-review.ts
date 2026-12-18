/**
 * The row a held review is shown to the person on: its words and its
 * two choices, written here from the review's facts and never by the
 * session that wrote the review (lib/internal/session/held-review.ts).
 *
 * A session's own look says what the session chooses, so a choice of
 * one can't be trusted to say what a press on it does. This row's
 * choices each carry what a press bids of the change, post or
 * decline, and the person's surface draws such a choice in its own
 * words. One row stands for a change: a later showing takes the
 * earlier one's place, folded by the change.
 *
 * A look is laid here for that row and for `show_person` alike
 * ({@link layLook}): kept in the list, said in presence, told to the
 * person's steward and, where no launcher reads the list, raised as
 * a want.
 */

import { readdirSync } from "node:fs";
import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	answerShown,
	type HeldReview,
	LEAVE_IT,
	POST_IT,
} from "../../../lib/internal/session/held-review.ts";
import {
	NO_PERSON,
	noPersonHere,
} from "../../../lib/internal/session/no-person.ts";
import {
	REHEARSAL,
	rehearsalHere,
} from "../../../lib/internal/session/rehearsal.ts";
import {
	type Look,
	looksToWithdraw,
	type Pointing,
	pointAt,
	refusalOf,
} from "../../../lib/mesh/looks/looks.ts";
import { cutWhole, oneLine } from "../../../lib/mesh/one-line.ts";
import { crossingRefusal, listedSaid, looksCross } from "../look-want.ts";
import { sayLookCopy, sayLooks } from "../looks-clock.ts";
import { lookTold, type Told } from "./ask.ts";
import type { Local } from "./local.ts";
import { raisedShared } from "./shared-look.ts";

/** The most of an author's name a row's sentence holds. */
const AUTHOR_MOST = 24;

/** What a review says of its change as a whole, in the row's words. */
const SAYS: Record<NonNullable<HeldReview["verdict"]>, string> = {
	approve: "approves the change",
	"request-changes": "asks for changes",
	comment: "comments on the change",
};

/** Why nothing is posted yet, by why the review is held. */
const HELD: Record<HeldReview["held"], string> = {
	asked: "You asked to see it before it is posted.",
	unexpected: "Nothing you said or arranged lets it be posted in your name.",
};

/** Their press to post, which nothing was posted by. */
const UNMATCHED =
	"Your press to post it could not be matched to this review, so nothing was posted.";

/** Why a row is back with nothing pressed, ahead of why it is held. */
const BACK: Record<"changed" | "unanswered", string> = {
	changed: "It changed since it was shown to you.",
	unanswered: "It was shown to you before and went unanswered.",
};

/**
 * Why nothing is posted yet, and why the row is back where it is
 * shown again. A row that came back reading as the first did told
 * them, after they pressed to post, that nothing they said lets it be
 * posted; so a press that could not be matched is said in that
 * sentence's place, and the other two before it.
 */
function waits(review: HeldReview): string {
	if (review.again === "pressed") return UNMATCHED;
	const held = HELD[review.held];
	return review.again === undefined ? held : `${BACK[review.again]} ${held}`;
}

/** What the review does, in one sentence: its verdict and its remarks. */
function does(review: HeldReview): string {
	const says = SAYS[review.verdict ?? "comment"];
	if (review.remarks <= 0) return `It ${says}.`;
	return `It ${says} with ${review.remarks} ${review.remarks === 1 ? "remark" : "remarks"}.`;
}

/**
 * The look `review` is shown on: the review as a document, what it
 * does and why it waits, and the two presses, each with what it bids.
 */
export function heldReviewLook(review: HeldReview): Pointing {
	const author = cutWhole(oneLine(review.author), AUTHOR_MOST);
	return {
		kind: "file",
		target: review.file,
		title: `Review of ${oneLine(review.label)}`,
		why: "",
		ask: "",
		happened: `A review of ${author}'s change is written and waits on you before it is posted.`,
		matters: `${waits(review)} ${does(review)}`,
		act: "Read the Review",
		choices: [POST_IT, LEAVE_IT],
		follows: [
			"It is posted in your name as it stands.",
			"Nothing is posted, and it stays a draft for you alone.",
		],
		bids: [
			{ change: review.change, mode: "post", showing: review.showing },
			{ change: review.change, mode: "decline", showing: review.showing },
		],
		thread: `review of ${oneLine(review.label)}`,
	};
}

/**
 * Keep `pointing` as a look in `dir` for the session `at` speaks for,
 * say it in presence, tell the person's steward and, where no
 * launcher reads the list, raise it as a want whose pick `tellPick`
 * tells the session. Answers the look, what the steward was told and
 * where it stands.
 */
export async function layLook(
	at: Local,
	dir: string,
	pointing: Pointing,
	tellPick: (text: string) => void,
	ctx: ExtensionContext | undefined,
	signal: AbortSignal | undefined,
): Promise<{ look: Look; told: Told; where: string }> {
	const now = new Date();
	const quest = at.presences.of(at.peer.session)?.quest;
	const pointer = {
		session: at.peer.session,
		address: at.peer.signature,
		...(quest ? { quest } : {}),
	};
	// One that stood before this pointing is said again, not opened.
	const stood = looksToWithdraw(dir, pointer, pointing.kind, pointing.target);
	const look = pointAt(dir, pointing, pointer, now);
	sayLooks(at.peer, dir, pointer);
	const again = stood.some((one) => one.id === look.id);
	const told = await lookTold(at, look, again, now);
	// A look to read can wait beneath what the session asks of him.
	const where = looksCross()
		? await raisedShared(look, tellPick, ctx, quest, signal, (copy) =>
				sayLookCopy(at.peer, dir, pointer, look, copy),
			)
		: listedSaid(look);
	return { look, told, where };
}

/** What is answered for a review whose row stands on their list. */
const STANDS = "Its row still stands on their list, so it is not laid again.";

/** What is answered where their list can't be read, so the row may stand. */
const UNREAD =
	"Their list couldn't be read here, so its row, which may still stand, is not laid again.";

/**
 * Why no row is laid for `review`, the same one shown before, or
 * nothing where one may be: its row still stands in the list `dir`
 * for `session`, or the list can't be read and so it may. A row
 * leaves their list a day after they open it, while the same review
 * may be shown again a day after it was shown; laid again between
 * the two, the row took the standing one's place and told their
 * steward once more of a row they had not opened.
 */
function standsYet(
	dir: string,
	session: string,
	review: HeldReview,
): string | undefined {
	try {
		readdirSync(dir);
	} catch (error) {
		// No folder yet holds no row; any other failure may hide one.
		return (error as NodeJS.ErrnoException).code === "ENOENT"
			? undefined
			: UNREAD;
	}
	return looksToWithdraw(dir, { session }, "file", review.file).length > 0
		? STANDS
		: undefined;
}

/**
 * Answer each ask on `bus` to show a held review: lay its row for the
 * session `local` speaks for, or say why not, as where the session
 * was started with no person or as a rehearsal, this pi keeps no
 * look list, the row's words can't cross to the person's machine,
 * or the row for the same review still stands on their list.
 * Returns a disposer.
 */
export function showHeldReviews(
	bus: EventBus,
	local: () => Local | undefined,
	tellPick: (text: string) => void,
): () => void {
	return answerShown(bus, async (review, ctx, signal) => {
		if (noPersonHere()) return { laid: false, why: NO_PERSON };
		if (rehearsalHere()) return { laid: false, why: REHEARSAL };
		const at = local();
		if (!at?.looks) return { laid: false, why: "this pi keeps no look list" };
		at.peer.refresh();
		const pointing = heldReviewLook(review);
		const refused =
			refusalOf(pointing) ??
			(looksCross() ? crossingRefusal(pointing, at.peer.session) : undefined);
		if (refused) return { laid: false, why: refused };
		const stands =
			review.again === "unanswered"
				? standsYet(at.looks, at.peer.session, review)
				: undefined;
		if (stands !== undefined) return { laid: false, why: stands, stands: true };
		await layLook(at, at.looks, pointing, tellPick, ctx, signal);
		return { laid: true };
	});
}
