/**
 * The one spend bound a cell started for a need can't pass, held where
 * a model can't talk past it: its own tool calls and the start of its
 * runs.
 *
 * Nobody chose to start such a cell (lib/mesh/need-start.ts), so
 * nobody is watching what it spends. Its session is known by the first
 * words its node told it, which no later message can take back, and
 * what it has spent is read from its own log, so the bound needs no
 * file the cell could change. Close to the bound it is left the two
 * tools it says its last words with; at it every tool is refused and
 * each run it is given is stopped as it starts. The bound and whose
 * need it was are written once in its log, as its own record.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { refusalUnder } from "../../../lib/guardian/apply.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { userTextOf } from "../../../lib/internal/session/driven.ts";
import {
	NEED_CELL_LAST_WORDS_SHARE,
	NEED_CELL_SPEND_MOST_USD,
	type NeedCell,
	needCellIn,
	spentIn,
} from "../../../lib/mesh/need-start.ts";

/** The log entry that says a session is a need's cell, and its bound. */
export const NEED_CELL_ENTRY = "need-cell";

/** The tools a cell close to its bound says its last words with. */
const LAST_WORDS: ReadonlySet<string> = new Set(["mesh_send", "quest"]);

/** A tool call refused for what its cell has spent. */
export interface SpendRefusal {
	readonly block: true;
	readonly reason: string;
	/** Set at the bound itself, where the run ends with the refusal. */
	readonly terminate?: true;
}

/** Dollars as a refusal says them. */
const dollars = (amount: number) => `$${amount.toFixed(2)}`;

/**
 * Whether a call of `tool` is refused in the session of `cell`, which
 * has `spent` so many dollars: nothing for a session no need started,
 * or one still under its bound's last share; every tool but its last
 * words' close to the bound; every tool at it.
 */
export function spendRefusal(
	cell: NeedCell | undefined,
	spent: number,
	tool: string,
): SpendRefusal | undefined {
	if (cell === undefined) return undefined;
	const most = NEED_CELL_SPEND_MOST_USD;
	const whose = `This cell was started for a need of ${cell.asker}'s (${cell.need}) with nobody's word, so it may spend at most $${most} in model calls, and its log says it has spent ${dollars(spent)}.`;
	if (spent >= most) {
		return {
			block: true,
			terminate: true,
			reason: `${whose} Nothing more runs here. If the need still stands, ${cell.asker} or the person takes it from this cell's last message and its quest.`,
		};
	}
	if (spent < most * NEED_CELL_LAST_WORDS_SHARE || LAST_WORDS.has(tool)) {
		return undefined;
	}
	return {
		block: true,
		reason: `${whose} Only mesh_send and quest still run: say where the work stands to ${cell.asker} in one message, write it in the quest's Journey, and stop.`,
	};
}

/** What a session's log says of the need that started it. */
interface Known {
	/** The need, or nothing where its first words name none. */
	readonly cell: NeedCell | undefined;
}

/**
 * The need the session of `ctx` was started for, read once from the
 * first words in its log and remembered in `known`; nothing, and
 * nothing remembered, while its log holds no words yet.
 */
function cellOf(
	ctx: Pick<ExtensionContext, "sessionManager">,
	known: Map<string, Known>,
): { cell: NeedCell | undefined; entries: readonly unknown[]; fresh: boolean } {
	const session = ctx.sessionManager.getSessionId();
	const entries: readonly unknown[] = ctx.sessionManager.getEntries();
	const kept = known.get(session);
	if (kept !== undefined) return { cell: kept.cell, entries, fresh: false };
	const first = entries.map(userTextOf).find((text) => text !== undefined);
	if (first === undefined) return { cell: undefined, entries, fresh: false };
	const cell = needCellIn(first);
	known.set(session, { cell });
	return { cell, entries, fresh: cell !== undefined };
}

/** Whether a log already says its session is a need's cell. */
function saidIn(entries: readonly unknown[]): boolean {
	return entries.some(
		(entry) =>
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === NEED_CELL_ENTRY,
	);
}

/**
 * Holds every session a need started to its spend bound: its tool
 * calls refused as {@link spendRefusal} says, under the guard's mode,
 * and each run stopped as it starts once the bound is reached.
 */
export function boundNeedCells(pi: ExtensionAPI): void {
	const known = new Map<string, Known>();
	const read = (ctx: ExtensionContext) => {
		const { cell, entries, fresh } = cellOf(ctx, known);
		if (cell !== undefined && fresh && !saidIn(entries)) {
			try {
				pi.appendEntry(NEED_CELL_ENTRY, {
					...cell,
					spendMostUsd: NEED_CELL_SPEND_MOST_USD,
				});
			} catch {
				// A runtime with no log to write to: its first words still say
				// the bound, and the calls below hold it.
			}
		}
		return { cell, spent: cell === undefined ? 0 : spentIn(entries) };
	};
	pi.on("agent_start", async (_event, ctx) => {
		const { cell, spent } = read(ctx);
		if (cell !== undefined && spent >= NEED_CELL_SPEND_MOST_USD) ctx.abort?.();
	});
	pi.on("tool_call", async (event, ctx) => {
		const { cell, spent } = read(ctx);
		return refusalUnder(
			GUARDS.needCellSpend.name,
			spendRefusal(cell, spent, event.toolName),
			"A need's cell at its spend bound",
			event.toolName,
		);
	});
}
