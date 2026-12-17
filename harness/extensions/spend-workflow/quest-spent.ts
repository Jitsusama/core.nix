/**
 * What one quest's sessions spent since a moment, answered to whoever
 * asks over pi's bus (lib/internal/session/quest-spent.ts): its
 * dollars in this machine's own logs, and its dollars as sessions on
 * other machines said them.
 *
 * Joel, 12 November: «is every dollar giving me value.» A session is
 * told what its quest landed (lib/mesh/own-reading.ts), and one that
 * reads its landings without its spend can't set one against the
 * other. The ledger is read as its last pass left it, through a
 * connection that can't write: an ask at a landing indexes nothing,
 * so a figure trails the logs by as much as a pass does. A ledger
 * that isn't there yet, or one whose shape a pass has not made,
 * answers nothing, and the asker then says nothing of spend.
 *
 * Nor does a ledger that holds no turn of the quest in this machine's
 * own logs since the moment asked from. Whoever asks is a session of
 * the quest on this machine, and has made turns, so such a ledger has
 * not read its log: the session began since the last pass, or a carry
 * brought it here with its log. On 17 December a session carried with
 * $2639.29 spent in seven days was told $0.00 minutes later, its log
 * of 442 MB lying unread beside a ledger that named its quest
 * nowhere. Nought was the sum of no rows, not what the quest spent.
 * The next pass reads the log that came, each turn under the time it
 * was made, and the figure is then said whole. What that leaves: a
 * quest another of its sessions spent on here is said without the
 * turns of a log not yet read, as any figure trails by a pass.
 */

import { sqlFile } from "../../lib/core/internal/sqlite/sql-file.ts";
import type { LedgerReader } from "../../lib/core/observability/index.ts";
import {
	isQuestSpentAsk,
	QUEST_SPENT_ASK,
	type QuestSpent,
} from "../../lib/internal/session/quest-spent.ts";

/** Answers one read-only query against the ledger. */
export type SpentQuery = LedgerReader["query"];

/** A query's file as one statement: without the comment that opens it. */
function statementIn(file: string, from: number): string {
	return sqlFile(new URL(file, import.meta.url), { from }).replace(
		/^(?:--.*\n)+/u,
		"",
	);
}

/** The dollars the rows of one side say of `quest`, or nothing where none names it. */
async function sideOf(
	query: SpentQuery,
	file: string,
	quest: string,
	from: number,
): Promise<number | undefined> {
	const { rows } = await query(statementIn(file, from));
	const named = rows.filter((row) => row.quest === quest);
	if (named.length === 0) return undefined;
	return named.reduce(
		(sum, { cost }) =>
			typeof cost === "number" && Number.isFinite(cost) ? sum + cost : sum,
		0,
	);
}

/**
 * What `quest` spent since `from`, a moment in milliseconds, as the
 * ledger behind `query` holds it: here, and as said from other
 * machines. Nothing where it holds no turn of the quest here since
 * then, which is a log not yet read and never nought spent. A moment
 * that is no finite time is refused, as a query the ledger can't
 * answer is.
 */
export async function questSpentSince(
	query: SpentQuery,
	quest: string,
	from: number,
): Promise<QuestSpent | undefined> {
	const [here, said] = await Promise.all([
		sideOf(query, "./quest-spent-here.sql", quest, from),
		sideOf(query, "./quest-spent-elsewhere.sql", quest, from),
	]);
	return here === undefined ? undefined : { here, said: said ?? 0 };
}

/** The part of pi's bus answering needs. */
interface Bus {
	on(channel: string, handler: (data: unknown) => void): unknown;
}

/**
 * Answer every ask on `bus` of what a quest spent, from the ledger
 * `reader` opens. The answer is handed over as a promise before the
 * ask returns; one that fails is the asker's to read as no answer.
 */
export function answerQuestSpent(
	bus: Bus,
	reader: () => Promise<LedgerReader>,
): void {
	bus.on(QUEST_SPENT_ASK, (data: unknown) => {
		if (!isQuestSpentAsk(data)) return;
		const { quest, since } = data;
		data.spent = reader().then((ledger) =>
			questSpentSince((sql) => ledger.query(sql), quest, since),
		);
		// Whoever asked reads a failure as no answer; where nobody waits
		// on it, it is nobody's to hear.
		data.spent.catch(() => undefined);
	});
}
