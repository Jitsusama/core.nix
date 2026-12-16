/**
 * What a sweep's line says of the trees set aside whole and of the
 * folders beside them the harness never wrote, and the lines its
 * runner's journal hears of them, each worded to follow the runner's
 * own "sweep".
 *
 * The counting and the taking are the library's
 * (`lib/core/work/set-aside/`); here they are given this machine's
 * folders. What a tree held that was no checkout's is moved out into
 * the state folder, which the fence lays read-only, and never into the
 * folder a room keeps its trees in, where a fenced command could put a
 * link in the way.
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
import { strandedDir } from "../../lib/core/work/stranded.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";
import { count } from "../../lib/ui/count.ts";
import { useSigns } from "./use-signs.ts";

/** What one run says of them: for its line in the log, and for a journal. */
export interface AsideSaid {
	line: Record<string, unknown>;
	told: string[];
}

/** The line a journal hears of the trees set aside, or nothing where none stands. */
function asideLine(said: SetAsideSaid, takes: boolean): string | undefined {
	if (said.folders === 0 && said.keptOut === undefined) return undefined;
	const did = [
		...(takes ? [`took ${said.took?.length ?? "none"}`] : []),
		...(said.kept === undefined
			? []
			: [`kept ${said.kept.length} (${said.kept[0]?.why ?? ""})`]),
		...(said.waiting === undefined
			? []
			: [`${said.waiting} under ${count(said.days, "day")}`]),
		...(said.stoodDownFor === undefined
			? []
			: [`stood down for ${said.stoodDownFor}`]),
		...(said.keptOut === undefined
			? []
			: [
					`what was moved out of trees that went holds ${count(said.keptOut.files, "file")} in ${said.keptOut.mb} MiB`,
				]),
	];
	const stand = `counted ${count(said.folders, "tree")} set aside whole, ${count(said.files, "file")} in ${said.mb} MiB`;
	return did.length === 0 ? stand : `${stand}: ${did.join(", ")}`;
}

/** The line a journal hears of folders the harness never wrote, or nothing where there are none. */
function unknownLine(unknown: readonly UnknownFolder[]): string | undefined {
	if (unknown.length === 0) return undefined;
	const each = unknown.map((one) =>
		one.more
			? `${one.name} (more than ${count(one.files, "file")}, more than ${one.mb} MiB)`
			: `${one.name} (${count(one.files, "file")}, ${one.mb} MiB)`,
	);
	return `found ${count(unknown.length, "folder")} in the work state folder that the harness never wrote, and takes nothing of ${unknown.length === 1 ? "it" : "them"}: ${each.join(", ")}`;
}

/**
 * Count the trees set aside whole and, where the run `takes`, take
 * back those past their days; name the folders beside them that the
 * harness never wrote. Never throws: a count that fails is said as
 * failed in the line.
 */
export async function setAsideSaid(
	takes: boolean,
	standsDownFor?: () => string | undefined,
): Promise<AsideSaid> {
	try {
		const trees = cutTreeDir();
		const busyAmong = useSigns().busyAmong;
		const said = await sweepSetAside({
			dir: strandedDir(trees),
			keptOut: join(stateDir("work"), KEPT_OUT),
			takes,
			...(busyAmong === undefined ? {} : { busyAmong }),
			...(standsDownFor === undefined ? {} : { standsDownFor }),
		});
		const unknown = await unknownFolders([stateDir("work"), dirname(trees)]);
		return {
			line: {
				setAside: said,
				...(unknown.length === 0 ? {} : { unknownFolders: unknown }),
			},
			told: [asideLine(said, takes), unknownLine(unknown)].filter(
				(one) => one !== undefined,
			),
		};
	} catch (error) {
		const failed = error instanceof Error ? error.message : String(error);
		return {
			line: { setAside: { failed } },
			told: [`couldn't count the trees set aside whole: ${failed}`],
		};
	}
}
