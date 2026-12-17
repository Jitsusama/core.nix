/**
 * Showing a review the posting gate holds for the person's say to
 * them, on a row they answer with a press.
 *
 * Until 16 December a session nobody was behind was told to tell the
 * cell above it what it would post, and one held for a showing was told
 * to show the review itself: either way the person met the review, if
 * they met it, in a session's own words, and had to type to let it go.
 * Joel, 14 December, of a request he did not expect: "i should be
 * prompted before posting". So a publish the gate refuses for want of
 * their say ({@link HeldRow}) writes the draft out as a document and
 * asks the mesh to lay its row (lib/internal/session/held-review.ts),
 * and keeps what it showed in the session's log, which a press to
 * post is held to (lib/core/review/posting/shown.ts).
 *
 * One row stands for a change. The same review is not shown twice
 * while its row is fresh, so a session that tries the publish again
 * raises nothing; a draft that changed is shown again, in the place
 * of the one before; and one they pressed to post that could not be
 * read as the one they pressed on is shown again once for that press.
 * A row that comes back says why ({@link HeldReview.again}): one that
 * read as the first did told them, after a press to post, that
 * nothing they said lets the review go. The same review is laid no
 * row again while its first still stands on their list, which the
 * mesh says, since it keeps the list.
 *
 * A press the session was told of, where their node holds none, is
 * kept as a line of its own (`../bidden/press-unkept.ts`). A row they
 * pressed on is never said to have gone unanswered: after a press to
 * post it comes back as one that could not be matched, and after a
 * press not to post no row is laid for the change's review again,
 * changed or not.
 *
 * The document says first what posting sends, each thread resolved
 * or reopened and each reaction with it, since the press lets all of
 * it go and the review as prose leaves those out. It is written in
 * the harness's own state folder, which a fenced session's commands
 * can't write, so what they read is what the harness wrote: our own
 * council and our security desk, 16 December, of a document in the
 * temporary folder, which those commands can.
 */

import { mkdir, readdir, stat, unlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { ExtensionToolContext } from "@earendil-works/pi-coding-agent";
import { renderSends } from "../../../lib/core/review/draft/render.ts";
import type { ReviewDraft } from "../../../lib/core/review/index.ts";
import type { Posted } from "../../../lib/core/review/posting/posted.ts";
import {
	type KeptShowing,
	SHOWN_ENTRY,
	sameShowing,
	showingMark,
	showingOf,
	shownIn,
	WENT_ENTRY,
	type Went,
} from "../../../lib/core/review/posting/shown.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import {
	askShown,
	type HeldReview,
	LEAVE_IT,
	POST_IT,
} from "../../../lib/internal/session/held-review.ts";
import { writtenAt } from "../../../lib/internal/session/person-said-since.ts";
import type { HeldRow } from "../bidden/held-row.ts";
import { toldPick, UNKEPT_ENTRY, unkeptPress } from "../bidden/press-unkept.ts";
import type { Says } from "./draft-approved.ts";

/**
 * How long a showing stands for its row: a row with choices leaves
 * the person's list a day after they open it unanswered, so past a
 * day the same review is shown again.
 */
export const SHOWN_STANDS_MS = 24 * 60 * 60 * 1000;

/**
 * How long a shown review's document is kept: as long as a bidding
 * stands at their node, past which no press on its row lets it go.
 */
export const SHOWN_KEPT_MS = 30 * 24 * 60 * 60 * 1000;

/** The folder shown reviews' documents are written in. */
export function shownFolder(): string {
	return join(stateDir("review-integration"), "shown");
}

/** Whether `draft` holds anything a publish would send. */
function sends(draft: ReviewDraft["state"]): boolean {
	return (
		draft.items.length > 0 ||
		draft.verdict !== undefined ||
		(draft.summary ?? "") !== ""
	);
}

/** Take the documents in `folder` kept past {@link SHOWN_KEPT_MS} away. */
async function pruned(folder: string, now: number): Promise<void> {
	for (const name of await readdir(folder)) {
		const file = join(folder, name);
		try {
			if (now - (await stat(file)).mtimeMs > SHOWN_KEPT_MS) await unlink(file);
		} catch {
			// One another session took away first is gone, which is the aim.
		}
	}
}

/** Where `draft` is written out as a document: what its row opens. */
function documentOf(draft: ReviewDraft): string {
	return join(shownFolder(), `${draft.id}.md`);
}

/**
 * Write `draft` out as a document, what posting it sends first, and
 * answer its absolute path; nothing where it could not be written.
 */
async function written(draft: ReviewDraft): Promise<string | undefined> {
	const folder = shownFolder();
	try {
		await mkdir(folder, { recursive: true });
		await pruned(folder, Date.now());
		const file = documentOf(draft);
		await writeFile(
			file,
			`${renderSends(draft.state)}\n\n${draft.render().markdown}\n`,
		);
		return file;
	} catch {
		// A folder that can't be written shows nothing: the refusal's own
		// words stand, and the review is held as it was before a row.
		return undefined;
	}
}

/**
 * What a session is told where the person pressed, on the review's
 * row, not to post it, and it tries to publish the review again.
 */
const LEFT_A_DRAFT =
	"The person pressed not to post it on its row, so it is not shown to them again: leave it a draft, and say so in your reply.";

/**
 * Why a row is laid again: for a press to post that could not be
 * matched to the review, whatever was shown before; else, where one
 * was `shown` before, for one that changed, or for a review that is
 * the `same` and whose row has left their list. Of the same review,
 * `picked` says how its row left: by their press to post, which the
 * session was told of and their node holds none of, or unanswered.
 * Nothing for a first.
 */
function backFor(
	row: HeldRow,
	shown: boolean,
	same: boolean,
	picked: string | undefined,
): HeldReview["again"] {
	if (row.pressed !== undefined) return "pressed";
	if (!shown) return undefined;
	if (!same) return "changed";
	return picked === POST_IT ? "pressed" : "unanswered";
}

/**
 * Show `draft`, a review of the change `label` that `row` says waits
 * on the person, on its row, and answer what its refusal then says.
 * Nothing where it could not be shown, or holds nothing to send:
 * the refusal's own words stand.
 */
export async function shownOnRow(
	pi: Says,
	row: HeldRow,
	label: string,
	draft: ReviewDraft,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
): Promise<string | undefined> {
	if (!sends(draft.state)) return undefined;
	const showing = showingOf(row.change, draft.state);
	const branch = ctx.sessionManager.getEntries();
	const stood = shownIn(branch, row.change, writtenAt);
	// Told they pressed to post since it was shown, and held all the
	// same with no such press at their node: a line of its own, once.
	const unkept =
		row.pressed === undefined && stood !== undefined
			? unkeptPress(branch, row.change, documentOf(draft), stood.at, writtenAt)
			: undefined;
	if (unkept !== undefined) pi.appendEntry(UNKEPT_ENTRY, unkept);
	const same = stood !== undefined && sameShowing(stood.showing, showing);
	// What they pressed on its row since, as the session was told it,
	// whether or not their node kept it.
	const picked =
		stood === undefined
			? undefined
			: toldPick(branch, documentOf(draft), stood.at, writtenAt);
	// A review they pressed not to post is theirs alone: no row again,
	// changed or not, as none is where their node kept that press.
	if (picked === LEAVE_IT && row.pressed === undefined) {
		return `${row.why} ${LEFT_A_DRAFT}`;
	}
	// The same review on a fresh row is not shown twice, unless they
	// pressed to post and it could not be read as the one they pressed
	// on; and then once for that press, not at every try.
	if (
		stood !== undefined &&
		Date.now() - stood.at < SHOWN_STANDS_MS &&
		same &&
		(row.pressed === undefined || stood.showing.after === row.pressed)
	) {
		return row.why;
	}
	const again = backFor(row, stood !== undefined, same, picked);
	const file = await written(draft);
	if (file === undefined) return undefined;
	const remarks = draft.state.items.filter(
		(item) => item.kind === "finding" || item.kind === "reply",
	).length;
	const shown = await askShown(
		pi.events,
		{
			change: row.change,
			label,
			author: row.author,
			file,
			...(draft.state.verdict === undefined
				? {}
				: { verdict: draft.state.verdict }),
			remarks,
			held: row.held,
			showing: showingMark(showing),
			...(again === undefined ? {} : { again }),
		},
		ctx,
		signal,
	);
	// Its row may stand on their list yet: the review waits on it as
	// before, and nothing new was shown to keep.
	if (!shown.laid) return shown.stands ? `${row.why} ${shown.why}` : undefined;
	const kept: KeptShowing = {
		...showing,
		...(row.pressed === undefined ? {} : { after: row.pressed }),
	};
	pi.appendEntry(SHOWN_ENTRY, kept);
	return row.why;
}

/**
 * Keep what a publish left of `draft` once it ended, where `post`,
 * what it went on, says their press let it go: the press then lets
 * that remainder go and nothing else, and nothing at all once none
 * is left.
 */
export function spentBy(
	pi: Says,
	post: Pick<Posted, "on" | "url" | "change">,
	draft: ReviewDraft,
): void {
	if (post.on.by !== "bidding") return;
	// Spelled as the bidding spells it: its page, else its label.
	const change = post.url || post.change;
	const went: Went = {
		change,
		pressed: Date.parse(post.on.at),
		left: showingOf(change, draft.state),
	};
	pi.appendEntry(WENT_ENTRY, went);
}
