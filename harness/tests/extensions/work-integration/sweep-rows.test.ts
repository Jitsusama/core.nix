/**
 * What the sweep outside every fence says of the owner rows it ended:
 * each once in the sweep's log, a line for its journal, and a trouble
 * for an end it found on a row whose process runs.
 */

import { afterEach, expect, it } from "vitest";
import {
	endRowsAndLog,
	ROW_ENDED,
	ROW_ENDED_WRONGLY,
} from "../../../extensions/work-integration/sweep-rows.ts";
import {
	above,
	endedAt,
	heldByRows,
	row,
	said,
} from "../../core/work/support/fenced-rows.ts";
import { disposeAll } from "../../core/work/support/sweep-live.ts";

afterEach(disposeAll);

/** A pass over `records` as the machine's own namespace, and its log. */
function passOver(records: string, running: number[] = []) {
	const logged: Record<string, unknown>[] = [];
	const pass = () =>
		endRowsAndLog({
			dir: records,
			facts: above(running),
			log: (line) => logged.push(line),
		});
	return { logged, pass };
}

it("logs each row it ended once, and says how many in the journal", async () => {
	const { tree, records } = await heldByRows([row(500), row(600)]);
	const { path: _, ...named } = said(tree);
	const { logged, pass } = passOver(records, [600]);

	expect(await pass()).toEqual({
		lines: [
			"ended 1 owner row whose process had gone, on 1 of the records, so a session in a fence is no longer refused those trees; no tree goes by it this run",
		],
	});
	expect(await pass(), "a second run finds the row ended").toEqual({
		lines: [],
	});
	expect(logged).toEqual([{ rowEnded: tree, row: named, why: ROW_ENDED }]);
});

it("says a pass it couldn't make, failing no run", async () => {
	const { records } = await heldByRows();
	const logged: Record<string, unknown>[] = [];

	const said = await endRowsAndLog({
		dir: records,
		facts: {
			...above(),
			pidSpace: () => {
				throw new Error("no /proc here");
			},
		},
		log: (line) => logged.push(line),
	});

	expect(said).toEqual({
		lines: [
			"couldn't read which owner rows had ended: no /proc here; a run after this one asks again",
		],
	});
	expect(logged).toEqual([{ rowsUnread: "no /proc here" }]);
});

it("fails the run that finds an end on a row whose process runs", async () => {
	const { tree, records, forge } = await heldByRows();
	forge([{ ...row(500), ended: endedAt(1) }]);
	const { path: _, ...named } = said(tree);
	const { logged, pass } = passOver(records, [500]);

	const { lines, trouble } = await pass();

	expect(trouble, "its unit fails, so whoever reads it hears the run").toBe(
		"took an end off 1 owner row whose process runs, which no sweep should have written; sweep.log names each as rowEndedWrongly",
	);
	expect(lines).toEqual([trouble]);
	expect(logged).toEqual([
		{ rowEndedWrongly: tree, row: named, why: ROW_ENDED_WRONGLY },
	]);
});
