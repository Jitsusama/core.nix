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
import { askShown } from "../../../lib/internal/session/held-review.ts";
import { writtenAt } from "../../../lib/internal/session/person-said-since.ts";
import type { HeldRow } from "../bidden/held-row.ts";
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

/**
 * Write `draft` out as a document, what posting it sends first, and
 * answer its absolute path; nothing where it could not be written.
 */
async function written(draft: ReviewDraft): Promise<string | undefined> {
	const folder = shownFolder();
	try {
		await mkdir(folder, { recursive: true });
		await pruned(folder, Date.now());
		const file = join(folder, `${draft.id}.md`);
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
	const stood = shownIn(ctx.sessionManager.getEntries(), row.change, writtenAt);
	// The same review on a fresh row is not shown twice, unless they
	// pressed to post and it could not be read as the one they pressed
	// on; and then once for that press, not at every try.
	if (
		stood !== undefined &&
		Date.now() - stood.at < SHOWN_STANDS_MS &&
		sameShowing(stood.showing, showing) &&
		(row.pressed === undefined || stood.showing.after === row.pressed)
	) {
		return row.why;
	}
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
		},
		ctx,
		signal,
	);
	if (!shown.laid) return undefined;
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
