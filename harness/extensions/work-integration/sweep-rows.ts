/**
 * What the sweep outside every fence says of the owner rows it ended:
 * each row once in the sweep's log, as its record is written, and a
 * line for its runner's journal, worded to follow the runner's own
 * name.
 *
 * The ending is the library's (`lib/core/work/rows-ended.ts`); here it
 * is given this machine's records and log. It runs last in a run that
 * had its turn, once every take is made, so no tree goes by a row
 * ended that run: the next run reads the row as this one did, gone,
 * and judges its tree by the rules that stood. Only that sweeper runs
 * it, since only the machine's own pid namespace writes an end.
 *
 * An end found on a row whose process runs is one no sweep wrote, or
 * one written wrongly. It is taken off and logged as
 * `rowEndedWrongly`, and the run is given a trouble for it, so its
 * unit fails and whoever reads the unit hears the same run. One it
 * couldn't take off, its record unwritten, is a trouble too.
 */

import { createTreeMemory } from "../../lib/core/work/memory.ts";
import {
	endRowsSeenGone,
	type RecordUnwritten,
	type RowSaid,
	type RowsEndedBy,
} from "../../lib/core/work/rows-ended.ts";
import { onOneLine } from "../../lib/core/work/sweep-light.ts";
import { treeRecordDir } from "../../lib/internal/work-records.ts";
import { count } from "../../lib/ui/count.ts";
import { logSweep } from "./sweep.ts";

/** Why a row was ended, as the log says it of each. */
export const ROW_ENDED =
	"the machine's own pid namespace saw every process, later than the record, and none was that pid at those start ticks, so its row says it ended and a fence that can't see it reads it so; no tree goes by it this run";

/** Why a row's end was taken off. */
export const ROW_ENDED_WRONGLY =
	"its row said a sweep saw it ended, and the machine's own pid namespace sees that pid at those start ticks running, so the end was taken off";

/** What ending the rows left to say. */
export interface RowsSaid {
	/** Lines for the runner's journal, none where nothing changed. */
	readonly lines: readonly string[];
	/**
	 * Set where an end was found on a row whose process runs, taken off
	 * or not.
	 */
	readonly trouble?: string;
}

/** Where the rows are read and where each is logged. */
export interface RowsSaidBy extends Omit<RowsEndedBy, "said"> {
	/** The records' folder; this machine's by default. */
	readonly dir?: string;
	/** Writes one line to the sweep's log. */
	readonly log?: (line: Record<string, unknown>) => void;
}

/** What the journal says of the records a pass couldn't rewrite. */
function unwrittenLine(unwritten: readonly RecordUnwritten[]): string {
	const [first] = unwritten;
	const stopped = unwritten.some((one) => one.held)
		? "; a lock held past its wait ended the pass there"
		: "";
	// A record's path and a lock's are whatever was written to disk.
	return `couldn't rewrite ${count(unwritten.length, "record")} to end rows on, the first ${onOneLine(`${first?.path}: ${first?.why}`)}${stopped}; a run after this one asks again`;
}

/**
 * End the rows whose process is gone, log each, and give the journal's
 * lines and the run's trouble, if any. A pass that failed says so in a
 * line and, of itself, fails no run: the sweep before it is whole, and
 * a run after this one asks again. What it wrote before it failed is
 * logged and counted all the same.
 */
export async function endRowsAndLog(by: RowsSaidBy = {}): Promise<RowsSaid> {
	const dir = by.dir ?? treeRecordDir();
	const log = by.log ?? logSweep;
	const ended: RowSaid[] = [];
	let wrongly = 0;
	const said = (what: "ended" | "wrongly", { path, ...row }: RowSaid) => {
		if (what === "ended") {
			ended.push({ path, ...row });
			log({ rowEnded: path, row, why: ROW_ENDED });
			return;
		}
		wrongly += 1;
		log({ rowEndedWrongly: path, row, why: ROW_ENDED_WRONGLY });
	};
	const lines: string[] = [];
	let unwritten: readonly RecordUnwritten[] = [];
	let unread: string | undefined;
	try {
		const pass = await endRowsSeenGone(dir, createTreeMemory(dir), {
			...by,
			said,
		});
		unwritten = pass.unwritten;
	} catch (error) {
		unread = error instanceof Error ? error.message : String(error);
		log({ rowsUnread: unread });
	}
	if (ended.length > 0) {
		const records = new Set(ended.map((row) => row.path)).size;
		lines.push(
			`ended ${count(ended.length, "owner row")} whose process had gone, on ${records} of the records, so a session in a fence is no longer refused those trees; no tree goes by it this run`,
		);
	}
	if (unread !== undefined) {
		lines.push(
			`couldn't read which owner rows had ended: ${onOneLine(unread)}; a run after this one asks again`,
		);
	}
	for (const { path, why } of unwritten) log({ rowsUnwritten: path, why });
	if (unwritten.length > 0) lines.push(unwrittenLine(unwritten));
	const left = unwritten.reduce((sum, one) => sum + one.running, 0);
	const troubles = [
		...(wrongly > 0
			? [
					`took an end off ${count(wrongly, "owner row")} whose process runs, which no sweep should have written; sweep.log names each as rowEndedWrongly`,
				]
			: []),
		...(left > 0
			? [
					`couldn't take an end off ${count(left, "owner row")} whose process runs, on a record it couldn't rewrite; a fence reads each as gone until a run can`,
				]
			: []),
	];
	if (troubles.length === 0) return { lines };
	return { lines: [...lines, ...troubles], trouble: troubles.join("; ") };
}
