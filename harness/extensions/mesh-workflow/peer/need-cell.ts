/**
 * The one spend bound a cell started for a need can't pass, held where
 * a model can't talk past it: its own tool calls and the start of its
 * runs.
 *
 * Nobody chose to start such a cell (lib/mesh/need-start.ts), so
 * nobody is watching what it spends. Its session is known by the first
 * words its node told it, which no later message can take back, and
 * from then by the record written once in its log, which a rolled-over
 * log carries when those words stay behind in its parent. What it has
 * spent is read from the same log, as the session's own spend line
 * reads it, so the bound needs no file the cell could change. Close to
 * the bound it is left the two tools it says its last words with, and
 * no way to start a session with them; at it every tool is refused and
 * its run is stopped, then and whenever it is given another.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	HYPHA_TOOL,
	isHyphaTool,
	keptAction,
} from "../../../lib/core/quest/said.ts";
import { refusalUnder } from "../../../lib/guardian/apply.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { userTextOf } from "../../../lib/internal/session/driven.ts";
import { stopRunAs } from "../../../lib/internal/session/run-stopper.ts";
import { spentOnBranch } from "../../../lib/internal/spend/session-spend.ts";
import {
	NEED_CELL_ENTRY,
	NEED_CELL_LAST_WORDS_SHARE,
	NEED_CELL_SPEND_MOST_USD,
	type NeedCell,
	needCellOf,
} from "../../../lib/mesh/need-start.ts";

/**
 * Whether `tool` is one a cell close to its bound says its last words
 * with: mesh_send, and the hypha tool under its name or the one it had.
 */
const saysLastWords = (tool: string) =>
	tool === "mesh_send" || isHyphaTool(tool);

/**
 * The hypha tool's actions that start a session, in the words the
 * workflow keeps, which are no last words: a session so started
 * carries no bound of this cell's. The tool rewords a call before this
 * reads it, so the action is read by the word kept for it.
 */
const HYPHA_STARTS = /^(?:spawn|reopen-sessions)/u;

/** Why a cell at its bound has its run stopped, as a queued line's leaving says it. */
const AT_ITS_BOUND = "a need's cell reached its spend bound";

/** A tool call refused for what its cell has spent. */
export interface SpendRefusal {
	readonly block: true;
	readonly reason: string;
}

/** Dollars as a refusal says them. */
const dollars = (amount: number) => `$${amount.toFixed(2)}`;

/**
 * Whether a call of `tool` is refused in the session of `cell`, which
 * has `spent` so many dollars: nothing for a session no need started,
 * or one still under its bound's last share; every tool but its last
 * words' close to the bound, and of those the hypha tool's `action`
 * that starts a session; every tool at it.
 */
export function spendRefusal(
	cell: NeedCell | undefined,
	spent: number,
	tool: string,
	action?: string,
): SpendRefusal | undefined {
	if (cell === undefined) return undefined;
	const most = NEED_CELL_SPEND_MOST_USD;
	const whose = `This cell was started for a need of ${cell.asker}'s (${cell.need}) with nobody's word, so it may spend at most $${most} in model calls, and its log says it has spent ${dollars(spent)}.`;
	if (spent >= most) {
		return {
			block: true,
			reason: `${whose} Nothing more runs here. If the need still stands, ${cell.asker} or the person takes it from this cell's last message and its hypha.`,
		};
	}
	if (spent < most * NEED_CELL_LAST_WORDS_SHARE) return undefined;
	const starts =
		isHyphaTool(tool) && HYPHA_STARTS.test(keptAction(action ?? ""));
	if (saysLastWords(tool) && !starts) return undefined;
	return {
		block: true,
		reason: `${whose} Only mesh_send and ${HYPHA_TOOL} still run, and ${HYPHA_TOOL} starts no session: say where the work stands to ${cell.asker} in one message, write it in the hypha's Journey, and stop.`,
	};
}

/** A need's cell and the log its spend is read from. */
interface Read {
	readonly cell: NeedCell;
	readonly entries: readonly unknown[];
	/** Whether this read is the one that learned whose cell it is. */
	readonly fresh: boolean;
}

/**
 * The need the session of `ctx` was started for and its log, or
 * nothing where no need started it. Whether one did is read once and
 * remembered in `known`, `null` for none, so every other session's
 * tool calls ask for no log at all; nothing is remembered while a log
 * holds no words yet.
 */
function cellOf(
	ctx: Pick<ExtensionContext, "sessionManager">,
	known: Map<string, NeedCell | null>,
): Read | undefined {
	const session = ctx.sessionManager.getSessionId();
	const kept = known.get(session);
	if (kept === null) return undefined;
	const entries: readonly unknown[] = ctx.sessionManager.getEntries();
	if (kept !== undefined) return { cell: kept, entries, fresh: false };
	const cell = needCellOf(entries);
	if (cell === undefined) {
		const worded = entries.some((entry) => userTextOf(entry) !== undefined);
		if (worded) known.set(session, null);
		return undefined;
	}
	known.set(session, cell);
	return { cell, entries, fresh: true };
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
 * calls refused as {@link spendRefusal} says, under a guard no mode
 * loosens, and its run stopped once the bound is reached: at the call
 * that finds it there, since a refusal alone hands the model another
 * turn to spend on, and as each later run starts.
 */
export function boundNeedCells(pi: ExtensionAPI): void {
	const known = new Map<string, NeedCell | null>();
	const read = (ctx: ExtensionContext) => {
		const found = cellOf(ctx, known);
		if (found === undefined) return undefined;
		if (found.fresh && !saidIn(found.entries)) {
			try {
				pi.appendEntry(NEED_CELL_ENTRY, {
					...found.cell,
					spendMostUsd: NEED_CELL_SPEND_MOST_USD,
				});
			} catch {
				// A runtime with no log to write to: its first words still say
				// the bound, and the calls below hold it.
			}
		}
		return { cell: found.cell, spent: spentOnBranch(found.entries) };
	};
	pi.on("agent_start", async (_event, ctx) => {
		const cell = read(ctx);
		if (cell !== undefined && cell.spent >= NEED_CELL_SPEND_MOST_USD) {
			stopRunAs(ctx, "mesh-workflow", AT_ITS_BOUND);
		}
	});
	pi.on("tool_call", async (event, ctx) => {
		const cell = read(ctx);
		if (cell === undefined) return undefined;
		const input: unknown = event.input;
		const action = isRecord(input) ? input.action : undefined;
		const refused = refusalUnder(
			GUARDS.needCellSpend.name,
			spendRefusal(
				cell.cell,
				cell.spent,
				event.toolName,
				typeof action === "string" ? action : undefined,
			),
			"A need's cell at its spend bound",
			event.toolName,
		);
		if (cell.spent >= NEED_CELL_SPEND_MOST_USD) {
			stopRunAs(ctx, "mesh-workflow", AT_ITS_BOUND);
		}
		return refused;
	});
}
