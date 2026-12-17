/**
 * On a session with no window, a line of the person's in its log
 * answers the row that holds a close, where the session says so.
 *
 * A yes typed in a session's window takes each act held there
 * (lib/guardian/wanted.ts). A session with no window has no such
 * line, so a close held there went by its row alone. On 16 December
 * the person answered such a session in a line of their own, through
 * the talk line, and the close stayed held: nothing read their line
 * as the row's answer, and the session had no way to say they had
 * spoken. So a close said again with `answered` goes on where a line
 * of theirs stands in the session's log since the row rose, and the
 * row is lowered as their yes on it would lower it.
 *
 * The session says only that they answered: what they said is read
 * here, by the reader a window's typed line goes by
 * (lib/core/review/posting/plain-yes.ts), from the newest such line
 * with the launcher's frame taken off. Nobody answers a row in their
 * name, and a session reading that a line is there as their yes
 * would (DM2UB0, 17 December). A plain yes closes; a plain no is
 * kept as their leaving it open, as Keep It Open on the row is; any
 * other line answers nothing, so the call is refused and the row
 * stands, theirs to answer. The answer and the quest's Journey
 * quote their words taken as a yes and say when they were written,
 * which gives a reopen its why. With no such line the call is
 * refused and the row stands. A row they answered by keeping the
 * quest open is their answer, and no line after it is taken for
 * another.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	saysPlainNo,
	saysPlainYes,
} from "../../../lib/core/review/posting/plain-yes.ts";
import {
	answeredInLine,
	heldOnRow,
	leftOnItsRow,
	rowRoseAt,
} from "../../../lib/guardian/wanted.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { ownLineOf } from "../../../lib/internal/session/own-lines.ts";
import { personsNewestAfter } from "../../../lib/internal/session/person-behind.ts";
import { writtenAt } from "../../../lib/internal/session/word-came-in.ts";
import { sealActKey } from "../../../lib/mesh/looks/awaited.ts";
import { cutWhole, oneLine } from "../../../lib/mesh/one-line.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import {
	currentSessionId,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "../verbs/shared.ts";

/** The most of a line of theirs that is quoted, in characters. */
const MOST_QUOTED = 120;

/** What a held close says last, on a session with no window. */
const HOW =
	"Where they answer in a line to this session rather than on the row, say the call again with `answered: true`. Their newest line is read: a plain yes closes it, a plain no keeps it open, and any other line answers nothing.";

/** What ends the frame a launcher puts over a line of theirs. */
const FRAME_ENDS = "]\n\n";

/**
 * The person's own words in `line`, a line of theirs as its session
 * read it: what follows the launcher's frame where one is over them,
 * and nothing of an answer picked from the look list, which holds no
 * words of theirs.
 */
function theirWords(line: string): string {
	const { how, words } = ownLineOf(line, []);
	if (how === "look") return "";
	if (how !== "outside") return words;
	const ends = words.indexOf(FRAME_ENDS);
	return ends < 0 ? "" : words.slice(ends + FRAME_ENDS.length);
}

/** The quests `params` names to conclude or retire by id. */
function named(params: QuestToolParams): string[] {
	const ids = (params.id ?? "").split(",").map((id) => id.trim());
	return [...new Set(ids)].filter((id) => id.length > 0);
}

/** The acts `params` names to conclude or retire by id, as their rows are kept. */
function actsOf(
	action: "conclude" | "retire",
	params: QuestToolParams,
): string[] {
	return named(params).map((id) => sealActKey(action, id));
}

/** Where the quest `id` is kept: the loaded one's folder, or the one found by its id. */
function folderOf(state: QuestState, id: string): string | undefined {
	if (id === state.questId) return state.questDir ?? undefined;
	return discoverQuests(state.questsRoot).index.quests.get(id)?.dir;
}

/**
 * Take the newest line of the person's in `session`'s log as their
 * answer to each row that holds the close `params` asks, where it
 * says they `answered`: nothing for a call that doesn't say so, or
 * where the only rows are ones they answered by keeping the quest
 * open, their plain no in that line among them, which the seal
 * answers for. Answers the refusal where no row of the session's
 * holds the close, where no line of theirs stands in its log since
 * a row rose, or where that line is neither a plain yes nor a plain
 * no, and what the close says first where their yes was taken:
 * their words and when they were written, which each quest's
 * Journey is told as well.
 */
export function takenInLog(
	state: QuestState,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
): QuestResult | string | undefined {
	if (params.answered !== true) return undefined;
	const acts = actsOf(action, params);
	const rose = named(params).flatMap((id) => {
		const key = sealActKey(action, id);
		const at = rowRoseAt(session, key);
		return at === undefined ? [] : [{ id, key, at }];
	});
	if (rose.length === 0) {
		return acts.some((key) => leftOnItsRow(session, key))
			? undefined
			: refuse(
					`\`answered\` answers a row this session holds for the person's word, and it holds none for this ${action}: say the call without it.`,
				);
	}
	const log = logOf(session);
	const since = Math.max(...rose.map(({ at }) => at));
	const place = log.findIndex((entry) => (writtenAt(entry) ?? 0) >= since);
	const line = place < 0 ? undefined : personsNewestAfter(log, place);
	if (line === undefined) {
		return refuse(
			"No line of the person's stands in this session's log since the row rose, so their answer is read from the row alone: leave it there.",
		);
	}
	const words = theirWords(line.text);
	const yes = saysPlainYes(words);
	if (!yes && !saysPlainNo(words)) {
		return refuse(
			"The person's newest line in this session's log since the row rose is neither a plain yes nor a plain no, so it answers nothing: the row stands, theirs to answer by a press or a plain line.",
		);
	}
	const written = `${new Date(writtenAt(line.entry) ?? since).toISOString().slice(0, "2026-12-16T22:14".length)}Z`;
	const quoted = `"${cutWhole(oneLine(words), MOST_QUOTED)}"`;
	const to = currentSessionId(session, undefined) ?? "unknown";
	for (const { id, key } of rose) {
		if (!answeredInLine(session, key, words, Date.now(), yes)) continue;
		const folder = yes ? folderOf(state, id) : undefined;
		if (folder === undefined) continue;
		appendJourneyByPath(
			folder,
			`The person's line to session ${to}, written ${written}, was taken as their answer to the row that held its ${action}: ${quoted}.`,
		);
	}
	if (!yes) return undefined;
	return `Taken as the person's answer to its row: the line of theirs in this session's log since the row rose, written ${written}: ${quoted}.`;
}

/**
 * The answer `result` of a close `params` asked in `session`, saying
 * first that a line of theirs was `taken` where one was, and saying
 * last, where the close is held on a row in a session with no window,
 * how the session says they answered in a line.
 */
export function saidOfTheirLine(
	result: QuestResult,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	taken: string | undefined,
): QuestResult {
	if (result.ok) {
		return taken === undefined
			? result
			: { ...result, message: `${taken} ${result.message}` };
	}
	const held =
		session.hasUI !== true &&
		actsOf(action, params).some((key) => heldOnRow(session, key));
	return held ? { ...result, guidance: `${result.guidance} ${HOW}` } : result;
}
