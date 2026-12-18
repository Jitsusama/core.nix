/**
 * The kind of work a summary names where pi's own summariser writes
 * it: the focus that asks for the line, and the line read off what pi
 * hands back.
 *
 * The harness's summariser asks the session's own conversation, and
 * can ask only a model on the Anthropic messages API (summary.ts). A
 * session on any other model has its summary written by pi's
 * summariser, which takes no instruction but a focus, so the ask rides
 * there, after whatever focus the compaction came with.
 *
 * pi writes a summary in one part, or in two where the messages it
 * keeps open in the middle of a turn: one of the history before that
 * turn and one of the turn's opening, each asked with the same focus
 * and so each ending on a line of its own, merged around a mark. The
 * two lines often differ, each naming the work of its own part alone.
 * The line read is the one of the part that summarised more of the
 * stretch's messages, which is the history's but where a long turn
 * is cut late: measured over one week's real compactions it named
 * the move nearly as well as the harness's own summariser does,
 * where the text's last line missed over a third of the building.
 */

import { type KindLineTaken, takeKindLine } from "./summary.ts";

/**
 * What pi puts between the two parts of a summary it merges. pi
 * exports no name for it, so `tests/lib/compaction/pi-kind.test.ts`
 * holds it against what pi's own `compact` writes.
 */
export const SPLIT_TURN_MARK = "\n\n---\n\n**Turn Context (split turn):**\n\n";

/**
 * The focus that has pi's summariser end on the kind line: `focus`,
 * where the compaction came with one, then the ask, worded as it was
 * measured. It asks of the messages the summariser is shown, which
 * are the stretch since the last summary, and sets aside the summary
 * before, which pi shows it too.
 */
export function focusNamingKind(
	focus: string | undefined,
	kinds: string,
): string {
	const asks = `After the summary, on a last line of its own, name the kind the work in the messages above has mostly been, judged by where its steps went and not by what the session was started for or what an earlier summary carries, as \`Kind of work: <kind>\`. The kinds: ${kinds}`;
	return focus === undefined ? asks : `${focus}\n\n${asks}`;
}

/** How pi wrote a summary, as its preparation of the compaction says. */
export interface PiSummaryParts {
	/** Whether it merged a part for the opening of a split turn. */
	readonly split: boolean;
	/** How many messages from before that turn it summarised. */
	readonly history: number;
	/** How many messages of that turn's opening it summarised. */
	readonly opening: number;
}

/**
 * Take the kind lines off a summary pi wrote and say the word the
 * stretch's line named: the line of the part that summarised more
 * messages, the history's where the two summarised as many, and so
 * the opening's where pi summarised no history at all. The lines go
 * from both parts, since each is an answer to the harness and no
 * part of the checkpoint. A summary pi merged is parted at its last
 * mark, since what stands in for an unwritten history part is the
 * summary before, which may hold a mark of its own. Where a part pi
 * wrote was its line alone the summary is given back empty, for its
 * caller to refuse: the stretch that part stood for would be in no
 * checkpoint.
 */
export function takeKindLines(
	text: string,
	parts: PiSummaryParts,
): KindLineTaken {
	const at = parts.split ? text.lastIndexOf(SPLIT_TURN_MARK) : -1;
	if (at < 0) return takeKindLine(text);
	const history = takeKindLine(text.slice(0, at));
	const opening = takeKindLine(text.slice(at + SPLIT_TURN_MARK.length));
	if (!history.summary || !opening.summary) return { summary: "" };
	const summary = `${history.summary}${SPLIT_TURN_MARK}${opening.summary}`;
	const { word } = parts.history >= parts.opening ? history : opening;
	return word === undefined ? { summary } : { summary, word };
}
