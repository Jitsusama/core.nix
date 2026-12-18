/**
 * A `Blocked:` that stands for its person through a run no line of
 * theirs began, while they are away.
 *
 * An absence makes every run end on one of three words, and a run
 * that only answers a peer reaches for `Waiting:`, which took a
 * `Blocked:` back as saying nothing is left for them. On 18 December
 * 2026 a session stood `Blocked:` on its person from 12:42:22Z. A
 * peer's question began a run there at 13:21:02Z, its last reply
 * ended on `Waiting:` at 13:26:00Z, and the block left their list
 * 4.6 s later. It closed on `Blocked:` again at 13:40:35Z, so for 14
 * minutes a want of theirs was off their list with no word of theirs.
 *
 * So a block is held as a question is with them here (here.ts): it
 * stands through every reply to a peer or to background work. Such a
 * reply may end unmarked, which rests on the block that stands and
 * is not sent back, and its `Done:` or `Waiting:` line takes the
 * block down only where that line says so of the block itself, in
 * the words `no longer blocked`. A line that names another block is
 * the session's own word of what blocks it, and a reply that asks
 * them something is sent back, each as before. So is every reply to
 * a line of theirs, which their words from the launcher begin while
 * the absence stands: it answers them, and what it ends on is its
 * word on the block.
 *
 * The words are read on the reply's last line alone, and nothing else
 * of it: a reading of its prose would guess, and a block wrongly kept
 * costs a row that asks nothing, where one wrongly taken down costs
 * its person the ask. Each run a block stood through is said in the
 * session's log ({@link BLOCK_STOOD_ENTRY}), so the rows kept by a
 * `Done:` or `Waiting:` that said nothing of the block can be counted.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { endingOf, lastLineOf } from "../../lib/internal/session/ending.ts";

/** The log entry that says a block stood through a run: a {@link BlockStood}. */
export const BLOCK_STOOD_ENTRY = "away-block-stood";

/** A block that stood through a run no line of its person's began. */
export interface BlockStood {
	/** The block's line, as it stands on their list. */
	readonly block: string;
	/** How the run's last reply ended. */
	readonly ended: "unmarked" | "done" | "waiting";
}

/** The most of a block's line that is said back to its session. */
const MAX_SAID = 300;

/** What a `Done:` or `Waiting:` line says to take a block down. */
const OVER = /\bno longer blocked\b/i;

/**
 * Whether the reply `text` says of a block that it is over: its last
 * line ends the run `Done:` or `Waiting:` and says `no longer
 * blocked`.
 */
export function saysBlockOver(text: string): boolean {
	const ending = endingOf(text);
	const ends = ending === "done" || ending === "waiting";
	return ends && OVER.test(lastLineOf(text));
}

/**
 * How a run that ended on `text` left `block` standing, the block
 * that stood as a run no line of its person's began settled; nothing
 * where none stood, the reply ends `Blocked:`, which is its own word
 * of what blocks it, or it says the block is over.
 */
export function stoodThrough(
	text: string,
	block: string | undefined,
): BlockStood["ended"] | undefined {
	if (block === undefined) return undefined;
	const ending = endingOf(text);
	if (ending === undefined) return "unmarked";
	if (ending === "blocked" || saysBlockOver(text)) return undefined;
	return ending;
}

/**
 * The block a run their absence judges may leave standing, for the
 * absence it is judged in: the one `wanting` says stands, unless the
 * run `answers` a line of theirs.
 */
export function standingBlock(
	wanting: { standing(kind: "blocked"): { said: string } | undefined },
	answers: boolean,
): { block?: string } {
	const block = answers ? undefined : wanting.standing("blocked")?.said;
	return block === undefined ? {} : { block };
}

/**
 * Whether the run that ended on `text` takes a `Blocked:` back, as
 * one that ends `Done:` or `Waiting:` does. Not where `block` stood
 * through it, which the session's log is told.
 */
export function endsBlock(
	pi: Pick<ExtensionAPI, "appendEntry">,
	text: string,
	{ block }: { block?: string },
): boolean {
	const ended = stoodThrough(text, block);
	if (block !== undefined && ended !== undefined) {
		const stood: BlockStood = { block, ended };
		pi.appendEntry(BLOCK_STOOD_ENTRY, stood);
		return false;
	}
	const ending = endingOf(text);
	return ending === "done" || ending === "waiting";
}

/** How a reply to a peer or to background work is held to a block that stands. */
const HELD =
	"A reply to a peer or to background work is no word on it: such a reply may end unmarked, which leaves the block standing and is not sent back. A `Done:` or `Waiting:` line at its end takes the block down only where that line says `no longer blocked`, with what settled it; write that only once what blocked you is no longer theirs to settle. A reply to a line of theirs ends on one of the three, as before.";

/** What the away tool teaches of a block that stands, in one line. */
export const BLOCK_STANDS_RULE = `While away, a \`Blocked:\` of yours stands on the person's list through every reply to a peer or to background work. ${HELD}`;

/** What a session is told of the block `line` that stands as a run of its absence starts or is sent back. */
export function blockStandsText(line: string): string {
	const said = line.length > MAX_SAID ? `${line.slice(0, MAX_SAID)}…` : line;
	return `A \`Blocked:\` of yours stands on the person's list: "${said}". ${HELD}`;
}
