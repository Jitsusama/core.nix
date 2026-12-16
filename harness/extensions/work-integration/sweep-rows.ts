/**
 * What the sweep outside every fence says of the owner rows it ended:
 * each row once in the sweep's log, and a line for its runner's
 * journal, worded to follow the runner's own name.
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
 * unit fails and whoever reads the unit hears the same run.
 */

import { createTreeMemory } from "../../lib/core/work/memory.ts";
import {
	endRowsSeenGone,
	type RowSaid,
	type RowsEnded,
	type RowsEndedBy,
} from "../../lib/core/work/rows-ended.ts";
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
	/** Set where an end was found on a row whose process runs. */
	readonly trouble?: string;
}

/** Where the rows are read and where each is logged. */
export interface RowsSaidBy extends RowsEndedBy {
	/** The records' folder; this machine's by default. */
	readonly dir?: string;
	/** Writes one line to the sweep's log. */
	readonly log?: (line: Record<string, unknown>) => void;
}

/** One row as its log line names it. */
const logged = ({ path: _, ...row }: RowSaid) => row;

/**
 * End the rows whose process is gone, log each, and give the journal's
 * lines and the run's trouble, if any. A pass that couldn't be made
 * says so in a line and fails no run: the sweep before it is whole,
 * and a run after this one asks again.
 */
export async function endRowsAndLog(by: RowsSaidBy = {}): Promise<RowsSaid> {
	const dir = by.dir ?? treeRecordDir();
	const log = by.log ?? logSweep;
	let pass: RowsEnded;
	try {
		pass = await endRowsSeenGone(dir, createTreeMemory(dir), by);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		log({ rowsUnread: why });
		return {
			lines: [
				`couldn't read which owner rows had ended: ${why}; a run after this one asks again`,
			],
		};
	}
	const { ended, wrongly, unwritten } = pass;
	for (const row of ended) {
		log({ rowEnded: row.path, row: logged(row), why: ROW_ENDED });
	}
	for (const row of wrongly) {
		log({
			rowEndedWrongly: row.path,
			row: logged(row),
			why: ROW_ENDED_WRONGLY,
		});
	}
	const lines: string[] = [];
	if (ended.length > 0) {
		const records = new Set(ended.map((row) => row.path)).size;
		lines.push(
			`ended ${count(ended.length, "owner row")} whose process had gone, on ${records} of the records, so a session in a fence is no longer refused those trees; no tree goes by it this run`,
		);
	}
	if (unwritten.length > 0) {
		lines.push(
			`couldn't end rows on ${unwritten.length} of the records, the first ${unwritten[0]}; a run after this one asks again`,
		);
	}
	if (wrongly.length === 0) return { lines };
	const trouble = `took an end off ${count(wrongly.length, "owner row")} whose process runs, which no sweep should have written; sweep.log names each as rowEndedWrongly`;
	return { lines: [...lines, trouble], trouble };
}
