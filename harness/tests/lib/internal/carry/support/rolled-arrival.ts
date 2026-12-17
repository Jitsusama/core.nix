/**
 * A session carried on a rolled log and arrived at a home of its
 * own, through real git, its whole log held back where a test says
 * until the test lands it: for the tests of what lays that log.
 */

import { realpathSync, renameSync } from "node:fs";
import { dirname, join } from "node:path";
import {
	type ArrivalRecord,
	recordArrival,
} from "../../../../../lib/internal/carry/arrival-record.ts";
import { PARENT } from "../../../../../lib/internal/carry/log-rolled.ts";
import type { ParentCame } from "../../../../../lib/internal/carry/parent-laid.ts";
import { sessionFolderOf } from "../../../../../lib/internal/quest/reopening/carried.ts";
import { arrivals, SESSION, scratchOf } from "./arriving.ts";
import { folder } from "./machines.ts";
import { rolledOf } from "./rolling.ts";

/** The session's log, as its carry names it. */
export const LOG = `2026-11-07_${SESSION}.jsonl`;

/** When the session arrived. */
export const CAME = Date.parse("2026-12-17T12:00:00.000Z");

/** Carrying on a rolled log and arriving, each folder made kept in `made` for removal. */
export function rolledArrivals(made: string[]) {
	const { carried, arriveAt } = arrivals(made);

	/** A session carried with its log rolled, whatever its size. */
	const carriedRolled = () =>
		carried(undefined, {
			rolls: { past: 0, roll: (parent) => rolledOf(parent, ["b"]) },
		});

	/**
	 * The session arrived at a home of its own, its parent taken out of
	 * the handover first where it is `late`; answers what the arrival
	 * said of the parent, where the log was placed, and the arrival's
	 * record written as `pi-carry` writes it.
	 */
	async function arrived(from: string, late: boolean) {
		const parent = join(from, `${LOG}${PARENT}.gz`);
		if (late) renameSync(parent, `${parent}.crossing`);
		let came: ParentCame | undefined;
		const home = folder(made, "arriving");
		const { whole, said, store } = await arriveAt(home, from, undefined, [], {
			parentCame: (one) => {
				came = one;
			},
		});
		const cwd = realpathSync(join(home, "src", "app"));
		const placed = join(sessionFolderOf(store, cwd), LOG);
		const record = {
			at: new Date(CAME).toISOString(),
			from: "kestrel",
			whole,
			said,
			...came,
		} as ArrivalRecord;
		recordArrival(scratchOf(from), SESSION, record);
		const lands = () => renameSync(`${parent}.crossing`, parent);
		return { came, placed, store, lands, workspaces: dirname(scratchOf(from)) };
	}

	return { carriedRolled, arrived };
}
