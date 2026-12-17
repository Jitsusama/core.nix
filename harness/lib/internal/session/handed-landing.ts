/**
 * A landing's line left for whoever merges the change: how its writer
 * leaves it in the change's description, and how it is read back from
 * the merge commit a keeper's loop made.
 *
 * A change that passes its gate is often merged by another: a keeper's
 * loop takes each green head in turn and merges it the second it may,
 * since a writer told to merge loses its turn to the next landing. The
 * writer's `review_offer merge` then never runs, so its line for the
 * person is never given, and the net under a merge nobody said
 * (lib/mesh/looks/untold.ts) rightly says the landing told them
 * nothing. Keeping the line cures that where quieting the net would
 * hide it.
 *
 * The writer leaves its line as a quoted block under the description's
 * TL;DR ({@link handedBlock}), the one place a loop on another machine
 * can read. The loop copies the block's lines into the merge commit's
 * message, each with its quote mark taken off and otherwise letter for
 * letter, composing none: the change's title, a blank line, the lines
 * one under another, then its mark ({@link LOOP_MARK}) on the very
 * next line. Whichever machine then finds the change merged reads both
 * from the commit ({@link mergedByLoop}), with no file of the writer's
 * machine in hand.
 *
 * What is read back is whatever somebody who may merge there wrote, so
 * a reader shows the line only of a change the person's own account
 * wrote in a repository of its own (lib/mesh/looks/own-landed.ts),
 * and each part is bound again at the read. The line leaves the
 * machine for its host's page and history, so a credential in it is
 * taken out as it is written, as one is from anything a session says
 * to its peers.
 */

import { scrubSecrets } from "../secrets/secrets.ts";
import { isSaidNoticeKind, type SaidNoticeKind } from "./notice-kind.ts";
import { oneLine, SAID_CHARS } from "./wants.ts";

/** A landing's line as its writer leaves it for whoever merges the change. */
export interface HandedLine {
	/** What the change means to the session's person, in one line. */
	readonly person?: string;
	/** Which of their kinds of notice its landing is. */
	readonly noticeKind?: SaidNoticeKind;
	/** What undoes it, where a revert is not the whole of it. */
	readonly undo?: string;
}

/** What opens each line of the block, in the order they are written. */
const OPENS = {
	person: "Landing line: ",
	noticeKind: "Landing kind: ",
	undo: "Landing undo: ",
} as const;

/**
 * The last line of a merge commit a keeper's loop made: the loop's
 * keeper and the change's writer, by their addresses.
 */
export const LOOP_MARK = /^Merged-By-Loop: [A-Za-z0-9]+ for [A-Za-z0-9]+$/;

/** The ellipsis character, as its writer gave it or as a cut line ends on it. */
const ELLIPSIS = "\u2026";

/**
 * One part as a single bounded line with no credential in it, or none
 * where it says nothing. It holds three plain dots wherever an
 * ellipsis character would stand, a cut's own included: the block is
 * written into a description, whose judge refuses that character of
 * whoever edits a section of it next.
 */
function part(value: unknown): string | undefined {
	if (typeof value !== "string") return undefined;
	const line = oneLine(scrubSecrets(value).text.replaceAll(ELLIPSIS, "..."));
	if (!line.endsWith(ELLIPSIS)) return line || undefined;
	return `${line.slice(0, SAID_CHARS - 3).trimEnd()}...`;
}

/** A line bound as it is written and as it is read: one line each, a kind a session may say. */
export function handedLine(said: {
	readonly person?: unknown;
	readonly noticeKind?: unknown;
	readonly undo?: unknown;
}): HandedLine {
	const person = part(said.person);
	const undo = part(said.undo);
	return {
		...(person === undefined ? {} : { person }),
		...(isSaidNoticeKind(said.noticeKind)
			? { noticeKind: said.noticeKind }
			: {}),
		...(undo === undefined ? {} : { undo }),
	};
}

/**
 * The quoted block a description carries `line` in: a quoted line for
 * each part given, a bare quoted line between them so a page draws
 * each on its own.
 */
export function handedBlock(line: HandedLine): string {
	const said = handedLine(line);
	return (["person", "noticeKind", "undo"] as const)
		.filter((name) => said[name] !== undefined)
		.map((name) => `> ${OPENS[name]}${said[name]}`)
		.join("\n>\n");
}

/** Whether a paragraph of a description is such a block. */
export function isHandedBlock(paragraph: string): boolean {
	return paragraph.trimStart().startsWith(`> ${OPENS.person}`);
}

/** What follows `opens` on the first of `lines` that opens with it. */
function after(lines: readonly string[], opens: string): string | undefined {
	return lines.find((line) => line.startsWith(opens))?.slice(opens.length);
}

/** The quote mark a copied line may still bear. */
const QUOTED = /^>\s?/;

/**
 * The lines a loop copied: the unbroken run of the block's lines
 * standing directly above its mark. A line of the kind anywhere else,
 * as a change's title that opens like one, is not the loop's copy.
 */
function copiedAbove(lines: readonly string[]): string[] {
	const opening = Object.values(OPENS);
	let from = lines.length;
	while (from > 0) {
		const plain = (lines[from - 1] ?? "").replace(QUOTED, "");
		if (!opening.some((opens) => plain.startsWith(opens))) break;
		from -= 1;
	}
	return lines.slice(from).map((line) => line.replace(QUOTED, ""));
}

/**
 * What a merge commit's `message` says a keeper's loop left in it:
 * the writer's line where the loop copied one directly above its mark,
 * nothing in it where the loop found none, and none at all where the
 * message doesn't end on the loop's mark. A caller reads it of a merge
 * commit alone, as it reads the tool's own trailer.
 */
export function mergedByLoop(message: string): HandedLine | undefined {
	const lines = message
		.trimEnd()
		.split("\n")
		.map((line) => line.trimEnd());
	if (!LOOP_MARK.test(lines.at(-1) ?? "")) return undefined;
	const above = copiedAbove(lines.slice(0, -1));
	return handedLine({
		person: after(above, OPENS.person),
		noticeKind: after(above, OPENS.noticeKind),
		undo: after(above, OPENS.undo),
	});
}
