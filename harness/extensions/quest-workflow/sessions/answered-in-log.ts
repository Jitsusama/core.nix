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
 * What is read is that a line of theirs is there, not what it says:
 * the session says it answers the row, as a window's reader says a
 * typed line is a yes. So nothing of theirs ends on a word that is
 * not on the record: the answer and the quest's Journey quote the
 * line taken and say when it was written, which shows a wrong taking
 * and gives a reopen its why. With no such line the call is refused
 * and the row stands. A row they answered by keeping the quest open
 * is their answer, and no line after it is taken for another.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	answeredInLine,
	heldOnRow,
	leftOnItsRow,
	rowRoseAt,
} from "../../../lib/guardian/wanted.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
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
	"Where they answer in a line to this session rather than on the row, say the call again with `answered: true`.";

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
 * Take a line of the person's in `session`'s log as their yes to each
 * row that holds the close `params` asks, where it says they
 * `answered`: nothing for a call that doesn't say so, or where the
 * only rows are ones they answered by keeping the quest open, which
 * the seal answers for. Answers the refusal where no row of the
 * session's holds the close, or where no line of theirs stands in
 * its log since a row rose, and what the close says first where the
 * line was taken: the line and when it was written, which each
 * quest's Journey is told as well.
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
	const written = `${new Date(writtenAt(line.entry) ?? since).toISOString().slice(0, "2026-12-16T22:14".length)}Z`;
	const quoted = `"${cutWhole(oneLine(line.text), MOST_QUOTED)}"`;
	const to = currentSessionId(session, undefined) ?? "unknown";
	for (const { id, key } of rose) {
		if (!answeredInLine(session, key, line.text, Date.now())) continue;
		const folder = folderOf(state, id);
		if (folder === undefined) continue;
		appendJourneyByPath(
			folder,
			`The person's line to session ${to}, written ${written}, was taken as their answer to the row that held its ${action}: ${quoted}.`,
		);
	}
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
