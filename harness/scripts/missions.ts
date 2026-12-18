/**
 * The missions' rows, for the daily measure: what each quest spent in
 * seven days against what it landed that is live where the person
 * works, as the `spend` tool's `missions` report gathers and prints it
 * (extensions/spend-workflow/missions.ts), read here with no pi
 * session.
 *
 * Beside the report's section it keeps the day's rows as data, one
 * file a UTC day in the `missions` folder of the package's state
 * directory, so a surface that shows the rows reads a file and
 * gathers nothing, and so one day's count can be held against the
 * next: how many missions spent, how many of their rows this machine
 * could read whole, and what the missions with nothing live spent.
 * Each row says `parent`, the whole id of the one hypha it is under,
 * where its record names one, and a row with rows beneath it says
 * `under`: what they came to at EVERY DEPTH beneath it by `parent`,
 * its own left out, in counts and dollars. The file's top says
 * `unplaced`, how many rows name an asker or a maker no hypha this
 * machine keeps answers to or sit in a loop
 * (extensions/spend-workflow/missions-under.ts, which says what the
 * figures get wrong). Keys were added for it and none moved, so the
 * version stayed.
 *
 * The file is written whole, the newest gathering of a day standing
 * for it: staged beside it and renamed into place, so no reader meets
 * half a file. Every time in it is milliseconds since 1970, and each
 * change carries the name it is said by, so a reader parses no host's
 * address.
 *
 * The gathering is also the day's pass over each quest with spend
 * (lib/mesh/looks/changes-shared.ts): what this machine keeps of a
 * quest's changes goes beside the quest's record for its other
 * machines, and what they wrote there is read into the rows.
 */

import { join } from "node:path";
import {
	type Delivered,
	formatMissions,
	type MissionsInput,
	missionsCounted,
	missionsOrdered,
} from "../extensions/spend-workflow/missions.ts";
import {
	gatherMissions,
	type MissionsQuery,
} from "../extensions/spend-workflow/missions-input.ts";
import { hyphaeSaid } from "../extensions/spend-workflow/reports.ts";
import { spawnExec } from "../lib/core/exec/index.ts";
import { thisMachine } from "../lib/internal/machine/machine.ts";
import { questsDir, stateDir } from "../lib/internal/paths.ts";
import { writeWhole } from "../lib/internal/write-whole.ts";
import { machinesRunAt } from "../lib/mesh/code-run.ts";
import { ownChangesBeside } from "../lib/mesh/looks/own-changes.ts";
import { type RunGh, trunkHeldDir } from "../lib/mesh/looks/trunk-held.ts";
import { refOf } from "../lib/mesh/looks/untold.ts";

/** How long one ask of GitHub may take. */
const GH_TIMEOUT_MS = 30_000;

/**
 * The version of a kept day's shape. The first said when it was read
 * as a date's text and named no change.
 */
const DAY_VERSION = 2;

/** A change as a day keeps it: with the name it is said by, as «widgets#51». */
const named = (changes: readonly Delivered[]) =>
	changes.map((one) => ({ ...one, ref: refOf(one, undefined) }));

/** `gh`, run with no prompt and stopped at its clock. */
const gh: RunGh = async (args) =>
	(await spawnExec({ timeoutMs: GH_TIMEOUT_MS })("gh", [...args])).stdout;

/** The window's missions as this machine's records say them at `now`. */
export async function missionsNow(
	query: MissionsQuery,
	now: number,
	run: RunGh = gh,
): Promise<MissionsInput> {
	return gatherMissions(query, {
		now,
		ownChanges: ownChangesBeside(stateDir("looks")),
		trunkHeld: trunkHeldDir(),
		built: await machinesRunAt(),
		gh: run,
		...hyphaeSaid(),
		shared: { quests: questsDir(), machine: thisMachine() },
	});
}

/** The file of `dir` a gathering is kept in: its UTC day's. */
export function missionsDayFile(dir: string, now: number): string {
	return join(dir, `${new Date(now).toISOString().slice(0, 10)}.json`);
}

/**
 * A gathering as a day's file keeps it: when and where it was read,
 * what it came to, how many rows are unplaced, what «live» was held
 * against, and every row in the order it is read, with the hypha it
 * is under and what the rows beneath it came to.
 */
export function missionsDay(input: MissionsInput, machine: string): string {
	return `${JSON.stringify({
		v: DAY_VERSION,
		at: input.now,
		machine,
		count: missionsCounted(input.rows, input.now),
		unnamed: input.unnamed,
		unplaced: input.unplaced,
		built: input.built ?? null,
		held: input.held,
		reach: input.reach ?? null,
		rows: missionsOrdered(input.rows).map((row) => ({
			...row,
			live: named(row.live),
			merged: named(row.merged),
			unknown: named(row.unknown),
		})),
	})}\n`;
}

/**
 * The measure's section for the window's missions, with the day's rows
 * kept as data. A day that can't be kept is said under the section,
 * since the section is still true without its file.
 */
export async function missionsSection(
	query: MissionsQuery,
	now: number,
	top: number,
	dir: string = stateDir("missions"),
): Promise<string> {
	const input = await missionsNow(query, now);
	const section = `### Missions\n\n${formatMissions(input, top)}`;
	try {
		writeWhole(missionsDayFile(dir, now), missionsDay(input, thisMachine()));
		return section;
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `${section}\n\nThe day's rows could not be kept as data: ${why}`;
	}
}
