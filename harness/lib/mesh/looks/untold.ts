/**
 * A merge nobody said: the landing the harness says itself for a
 * change a quest's sessions proposed, found on trunk with no word of
 * it.
 *
 * A session merges what it can undo without asking and tells its
 * person after, and `review_offer merge` holds each merge to that
 * telling. A change still reaches trunk by roads that tell nothing: a
 * merge typed in a shell, a queue asked by a comment, a push, the
 * host's own page, a queued change whose session ended before it
 * landed. The person would never hear of those, which is the one
 * failure that would make him take the rule back.
 *
 * The record of what a quest proposed is already read from its hosts
 * with no session's turn (own-landed.ts), so the first read that finds
 * a change on trunk is where a merge by any road is heard. Each such
 * change is judged here once, and how it was left is kept in a file
 * beside the change's own, written once and by one session, so no
 * landing is said twice:
 *
 * - A landing of it is kept on this machine, or its merge commit ends
 *   on the trailer `review_offer merge` writes: somebody said it,
 *   here or on another machine, and nothing more is said. A session
 *   that hears the mesh's note of its landing, said on any machine,
 *   keeps the same judgement before the net reads the change
 *   (extensions/mesh-workflow/peer/landing-heard.ts).
 * - A session that still runs keeps a note of queueing it: that
 *   session says it, with its own line, so it is left for a later
 *   pass.
 * - A session that ended kept such a note: the landing is said with
 *   the line, the kind and the undoing the note kept.
 * - Nobody said anything: the landing is said unmarked, as `untold`,
 *   with what undoes it and a fixed line where the merger's would be.
 *
 * Nothing is said until ten minutes past the merge, since a queue's
 * note settles within five and the true line should not follow a
 * fixed one. Nothing is said of a merge more than a day old either,
 * since a landing is news only while it is new, nor of one found
 * merged by a read that didn't ask what it merged as: the first pass
 * after this is laid would otherwise say every merge of the day
 * before, each with nothing to undo it by.
 *
 * One road that tells nothing is no session's choice: a merge typed
 * in the shell after `review_offer merge` failed of it
 * (lib/internal/session/merge-faults.ts). It is marked beside the
 * change as its command ends clean and said untold `byFault`, so a
 * tool that fails often shows as the tool's to mend.
 *
 * A quest with no session left has nobody to read its changes or to
 * say them, so the machine does both in code (left-quests.ts) and
 * judges each by the same cases; a judgement it kept says so.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { isRecord } from "../../internal/record.ts";
import { undoOf } from "../../internal/session/landing-undo.ts";
import type { sayLanded } from "../../internal/session/landings.ts";
import { isSaidNoticeKind } from "../../internal/session/notice-kind.ts";
import type { Queued } from "../../internal/session/queued-notes.ts";
import { pullOf } from "./github.ts";
import { proposedKey } from "./own-changes.ts";
import type { OwnChange, Stands } from "./own-landed.ts";

/** How long past a merge the net waits before it says anything. */
export const UNTOLD_WAIT_MS = 10 * 60_000;

/** How long past a merge it is still news, and said. */
export const UNTOLD_WITHIN_MS = 24 * 60 * 60_000;

/** What an untold landing says where the merger's line for the person would be. */
export const UNTOLD_LINE =
	"Merged without a word to you, so what it changes for you hasn't been said.";

/**
 * How the net left a change: somebody `said` its landing, the net
 * said it `untold`, said it with the line a session `kept`, or found
 * it too `old` to be news.
 */
export type Judged = "said" | "untold" | "kept" | "old";

/** Every way the net leaves a change. */
const JUDGEMENTS: readonly Judged[] = ["said", "untold", "kept", "old"];

/** Whether `how` is a way the net leaves a change. */
export const isJudged = (how: unknown): how is Judged =>
	JUDGEMENTS.some((one) => one === how);

/** The version of a kept judgement's shape. */
const JUDGED_VERSION = 1;

/** The file that keeps how a change was left, beside the change's own. */
function judgedFile(file: string): string {
	return file.replace(/\.json$/, ".told");
}

/**
 * The changes judged so far, by the file that keeps each: a judgement
 * never changes, and every session reads its quest's record each
 * minute, so each is read from disk once a process.
 */
const JUDGED = new Set<string>();

/** The most judgements remembered before they are read afresh. */
const MOST_REMEMBERED = 2_000;

/** Remember that the change `file` keeps was judged. */
function remember(file: string): void {
	if (JUDGED.size >= MOST_REMEMBERED) JUDGED.clear();
	JUDGED.add(file);
}

/** Whether the change `file` keeps was judged already, by any session. */
function judgedAlready(file: string): boolean {
	if (JUDGED.has(file)) return true;
	if (!existsSync(judgedFile(file))) return false;
	remember(file);
	return true;
}

/**
 * Keep how the change `file` keeps was left, at `now`: true where
 * this call wrote it, and false where another session's did first or
 * it couldn't be written, so only one says the landing and a
 * judgement that can't be kept says none. `left` says the quest had
 * no session left and the machine judged it, so the merges found
 * past their day by that slower read can be counted apart.
 */
export function keepJudged(
	file: string,
	how: Judged,
	now: number,
	left = false,
): boolean {
	try {
		writeFileSync(
			judgedFile(file),
			`${JSON.stringify({
				v: JUDGED_VERSION,
				how,
				at: now,
				...(left ? { left: true } : {}),
			})}\n`,
			{ flag: "wx" },
		);
	} catch {
		// Another session judged it first, or the folder can't be written
		// now: either way this one says nothing of it.
		if (existsSync(judgedFile(file))) remember(file);
		return false;
	}
	remember(file);
	return true;
}

/**
 * How the change `file` keeps was left and when, for a carry to name
 * beside the change (../../internal/carry/proposed-along.ts): nothing
 * where it wasn't judged, or its judgement doesn't read.
 */
export function judgedOf(
	file: string,
): { readonly how: Judged; readonly at: number } | undefined {
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(judgedFile(file), "utf8"));
	} catch {
		// Not judged yet, or torn: nothing is known of how it was left.
		return undefined;
	}
	if (!isRecord(said) || !isJudged(said.how)) return undefined;
	return typeof said.at === "number" && Number.isSafeInteger(said.at)
		? { how: said.how, at: said.at }
		: undefined;
}

/** The file that marks a change as merged by the fault road, beside the change's own. */
function faultFile(file: string): string {
	return file.replace(/\.json$/, ".fault");
}

/**
 * Keep, at `now`, that the one among `changes` at `url` was
 * merged in the shell after the tool's merge of it failed. Nothing
 * where none is at `url` or the mark can't be written: the merge is
 * then said untold without it.
 */
export function keepByFault(
	changes: readonly OwnChange[],
	url: string,
	now: number,
): void {
	const key = proposedKey(url);
	const change = changes.find((one) => proposedKey(one.url) === key);
	if (!change) return;
	try {
		writeFileSync(
			faultFile(change.file),
			`${JSON.stringify({ v: JUDGED_VERSION, at: now })}\n`,
		);
	} catch {
		// Unwritable now: said untold all the same, uncounted as a fault.
	}
}

/** Whether the change `file` keeps was merged by the fault road. */
export function wentByFault(file: string): boolean {
	return existsSync(faultFile(file));
}

/** A change on trunk, with how it stands there. */
export type Landed = OwnChange & { readonly stands: Stands };

/** When a change merged: as its host says, else when it was read as merged. */
function mergedAt(change: Landed): number {
	return change.stands.mergedAt ?? change.stands.readAt;
}

/**
 * Whether `change` is on trunk, found there by a read that asked
 * what it merged as, and not judged yet, however lately it merged.
 */
export function awaitsJudging(change: OwnChange): change is Landed {
	return (
		change.stands?.state === "merged" &&
		change.stands.onTrunk === true &&
		change.stands.mergeRead === true &&
		!judgedAlready(change.file)
	);
}

/**
 * The changes among `changes` the net has yet to judge at `now`: each
 * awaiting it ({@link awaitsJudging}) and merged ten minutes ago or
 * more.
 */
export function toJudge(changes: readonly OwnChange[], now: number): Landed[] {
	return changes.filter(
		(change): change is Landed =>
			awaitsJudging(change) && now - mergedAt(change) >= UNTOLD_WAIT_MS,
	);
}

/** What is known of a change beside how it stands on its host. */
export interface Known {
	/** What its host's tools call it, as `owner/repo#number`, where one claims it. */
	readonly label?: string;
	/** Whether a landing of it is kept on this machine. */
	readonly said: boolean;
	/** Whether it was merged in the shell after the tool's merge of it failed. */
	readonly byFault?: boolean;
	/** The note a session kept of queueing it, and whether that session still runs. */
	readonly note?: { readonly note: Queued; readonly kept: boolean };
}

/** A landing as it is handed to be said. */
export type SaidLanding = Parameters<typeof sayLanded>[1];

/**
 * What the net does of one change: leave it for a later pass, or keep
 * how it was left and, where nobody said its landing, say it.
 */
export type Verdict =
	| { readonly leave: true }
	| { readonly judged: Judged; readonly landing?: SaidLanding };

/**
 * The name a change's landing goes by, as `review_offer merge` says
 * one: `repo#number`, without its owner.
 */
export function refOf(
	change: Pick<OwnChange, "url">,
	label: string | undefined,
): string {
	const pull = pullOf(change.url);
	const named = label?.trim() || (pull ? `${pull.repo}#${pull.number}` : "");
	return named === "" ? change.url : named.slice(named.lastIndexOf("/") + 1);
}

/** The landing of `change`, with what its host said of the merge. */
function landingOf(change: Landed, label: string | undefined): SaidLanding {
	const { stands } = change;
	const ref = refOf(change, label);
	return {
		ref,
		what: stands.title ?? `${ref} merged`,
		url: change.url,
		...(stands.commit ? { commit: stands.commit } : {}),
		...(stands.base ? { onto: stands.base } : {}),
		undo: undoOf({
			commit: stands.commit,
			onto: stands.base,
			...(stands.mergeCommit ? { how: "merge" } : {}),
		}),
	};
}

/**
 * Judge `change` at `now` by what is `known` of it (the header says
 * each case). A landing said with a kept note carries the note's line
 * and kind, and its words for the undoing where it gave some.
 */
export function judge(change: Landed, known: Known, now: number): Verdict {
	if (known.said || change.stands.byTool) return { judged: "said" };
	const old = now - mergedAt(change) > UNTOLD_WITHIN_MS;
	if (known.note?.kept) return old ? { judged: "old" } : { leave: true };
	if (old) return { judged: "old" };
	const landing = landingOf(change, known.label);
	if (known.note === undefined) {
		return {
			judged: "untold",
			landing: {
				...landing,
				person: UNTOLD_LINE,
				untold: true,
				...(known.byFault ? { byFault: true as const } : {}),
			},
		};
	}
	const { person, noticeKind, undo } = known.note.note;
	return {
		judged: "kept",
		landing: {
			...landing,
			...(person ? { person } : {}),
			// The file is whatever was written to it, so a kind is said on
			// only where it is one a session may say.
			...(isSaidNoticeKind(noticeKind) ? { noticeKind } : {}),
			undo: (typeof undo === "string" && undo.trim()) || landing.undo,
		},
	};
}

/** What the session reading the hosts is told of a landing it said untold. */
export function untoldTelling(landing: SaidLanding): string {
	const undone = landing.undo
		? ` What undoes it: ${landing.undo}.`
		: " Its host named no commit, so work out what undoes it from the landed commit.";
	return `${landing.ref}, ${landing.what}, which this quest put up, is merged, and nobody said it landed, so its person was told nothing of it. It is now on their list as a merge that told them nothing. In the reply that ends your next run, tell them what it changes for them, and that you revert it at their word.${undone} Ask them nothing over it.`;
}
