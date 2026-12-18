/**
 * What a sweep's log says of the trees set aside whole and of the
 * folders beside them the harness never wrote, and the lines its
 * runner's journal hears of them, each worded to follow the runner's
 * own "sweep".
 *
 * The counting and the taking are the library's
 * (`lib/core/work/set-aside/`); here they are given this machine's
 * folders and signs. Every run that had its turn and kept it counts,
 * to a bound, and its own line says the count. One that paces its
 * removals (the sweeper outside every host, and a host's own where
 * none starts) and stood down for nothing then takes, last of all: after
 * its line is written, its holders are told and its keeps are filed,
 * pausing before each tree as it does between its other removals, and
 * saying what it took in a line of its own. A take reads and hashes a
 * whole tree, and a run stopped in one has by then said everything
 * else it did.
 *
 * What a tree held that was no checkout's is moved out beside the
 * trees set aside, on their volume: on a room the state folder is the
 * lane's home, which goes with the lane.
 */

import { dirname, join } from "node:path";
import {
	KEPT_OUT,
	type UnknownFolder,
	unknownFolders,
} from "../../lib/core/work/set-aside/folders.ts";
import {
	type SetAsideSaid,
	sweepSetAside,
} from "../../lib/core/work/set-aside/taken.ts";
import { oneLine, strandedDir } from "../../lib/core/work/stranded.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";
import { count } from "../../lib/ui/count.ts";
import { heldOr } from "./sweep-held.ts";
import { useSigns } from "./use-signs.ts";

/** What of a sweep's asks the count and the take go by. */
export interface SetAsideRun {
	/** Given by a runner that paces its removals, the only one that takes. */
	betweenIdleTakes?: () => Promise<void>;
	/**
	 * Why the run should take nothing more now; the machine's armed act
	 * by default. The hold on the whole sweep is asked before either.
	 */
	standsDownFor?: () => string | undefined;
	/** The runner's journal. */
	told?: (line: string) => void;
}

/** What one run says of them: for its line in the log, and for a journal. */
export interface AsideSaid {
	line: Record<string, unknown>;
	told: string[];
}

/** A count of files and megabytes, as a journal reads it: `more than` where the walk stopped at its bound. */
function sized(held: { files: number; mb: number; more?: true }): string {
	return held.more
		? `more than ${count(held.files, "file")} in more than ${held.mb} MiB`
		: `${count(held.files, "file")} in ${held.mb} MiB`;
}

/** What a journal hears of what stands moved out of trees that went. */
function keptOutSaid(said: SetAsideSaid): string[] {
	return said.keptOut === undefined
		? []
		: [
				`what was moved out of trees that went stands in ${count(said.keptOut.folders, "folder")}, ${sized(said.keptOut)}, the oldest ${count(said.keptOut.oldestDays, "day")} old`,
			];
}

/** The line a journal hears of the trees set aside as a run found them, or nothing where none stands. */
function countLine(said: SetAsideSaid): string | undefined {
	if (said.folders === 0 && said.keptOut === undefined) return undefined;
	const stand = `counted ${count(said.folders, "tree")} set aside whole, ${sized(said)}`;
	return [stand, ...keptOutSaid(said)].join(": ");
}

/** The line a journal hears of what a run took of them. */
function tookLine(said: SetAsideSaid): string {
	const did = [
		`took ${said.took?.length ?? "none"} of ${count(said.folders, "tree")} set aside whole`,
		...(said.kept === undefined
			? []
			: [
					`kept ${said.kept.length + (said.keptMore ?? 0)} (${said.kept[0]?.why ?? ""})`,
				]),
		...(said.waiting === undefined
			? []
			: [`${said.waiting} under ${count(said.days, "day")}`]),
		...(said.left === undefined ? [] : [`left ${said.left} for a later run`]),
		...(said.stoodDownFor === undefined
			? []
			: [`stood down for ${said.stoodDownFor}`]),
		...keptOutSaid(said),
	];
	return did.join(", ");
}

/** The line a journal hears of folders the harness never wrote, or nothing where there are none. */
function unknownLine(unknown: readonly UnknownFolder[]): string | undefined {
	if (unknown.length === 0) return undefined;
	// A hand named each, and a journal's line is one line.
	const each = unknown.map(
		(one) =>
			`${oneLine(one.name)} (${one.more ? `more than ${count(one.files, "file")}, more than ${one.mb} MiB` : `${count(one.files, "file")}, ${one.mb} MiB`})`,
	);
	return `found ${count(unknown.length, "folder")} in the work state folder that the harness never wrote, and takes nothing of ${unknown.length === 1 ? "it" : "them"}: ${each.join(", ")}`;
}

/** The folders the count and the take go by on this machine. */
function places(): { dir: string; keptOut: string; beside: string } {
	const trees = cutTreeDir();
	const beside = dirname(trees);
	return { dir: strandedDir(trees), keptOut: join(beside, KEPT_OUT), beside };
}

/** What a thrown thing says, on one line. */
function failedWith(error: unknown): string {
	return oneLine(error instanceof Error ? error.message : String(error));
}

/**
 * Count the trees set aside whole, and name the folders beside them
 * that the harness never wrote, for a sweep's own line and journal.
 * Never throws: a count that fails is said as failed in the line.
 * Counted, to a bound, by every run that had its turn and kept it: one
 * that was skipped or stood down, as `ran` says, counts nothing.
 */
export async function setAsideCounted(ran: {
	readonly skipped?: unknown;
	readonly stoodDownFor?: unknown;
}): Promise<AsideSaid> {
	if (ran.skipped || ran.stoodDownFor) return { line: {}, told: [] };
	try {
		const at = places();
		const said = await sweepSetAside({ ...at, takes: false });
		const unknown = await unknownFolders([stateDir("work"), at.beside]);
		return {
			line: {
				setAside: said,
				...(unknown.length === 0 ? {} : { unknownFolders: unknown }),
			},
			told: [countLine(said), unknownLine(unknown)].filter(
				(one) => one !== undefined,
			),
		};
	} catch (error) {
		const failed = failedWith(error);
		return {
			line: { setAside: { failed } },
			told: [`couldn't count the trees set aside whole: ${failed}`],
		};
	}
}

/**
 * Take back the trees set aside whole that are past their days, where
 * `run` paces its removals, and say what it took: with `log` as a line
 * of its own, timed, and to the run's journal. Nothing is written
 * where no tree stands. Never throws.
 */
export async function logSetAsideTaken(
	run: SetAsideRun,
	log: (line: Record<string, unknown>) => void,
): Promise<void> {
	if (run.betweenIdleTakes === undefined) return;
	const started = Date.now();
	let line: Record<string, unknown>;
	let told: string;
	try {
		const busyAmong = useSigns().busyAmong;
		const said = await sweepSetAside({
			...places(),
			takes: true,
			between: run.betweenIdleTakes,
			// The hold on the whole sweep first, read before each take.
			standsDownFor: heldOr(run.standsDownFor),
			...(busyAmong === undefined ? {} : { busyAmong }),
		});
		if (said.folders === 0) return;
		line = { setAside: said };
		told = tookLine(said);
	} catch (error) {
		const failed = failedWith(error);
		line = { setAside: { failed } };
		told = `couldn't take back the trees set aside whole: ${failed}`;
	}
	log({ ms: Math.max(0, Date.now() - started), ...line });
	try {
		run.told?.(told);
	} catch {
		// A journal that takes no line: the log holds it.
	}
}
