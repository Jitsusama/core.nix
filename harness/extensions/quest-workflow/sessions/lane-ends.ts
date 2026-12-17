/**
 * The two ends at which the folder a spawn made for a session goes,
 * as this machine reads itself for them: the session's own end for
 * good, as it shuts down, and the settle of a carry that took it to
 * another machine (`lib/internal/room/lane-goes.ts` has the rule).
 *
 * A spawn here makes the folder (verbs/spawn-held.ts), so what takes
 * it away lies in this workflow too. Who stands in the folder is asked
 * of the machine as a tree's release asks (verbs/tree-stood-in.ts), the session
 * itself passed over: it stands there as it ends. On a room the
 * machine's processes can't be read from where pi runs, and that
 * alone keeps no folder: a session's records, the hosts' rosters and
 * the mesh were each read whole, and the session whose processes
 * those were has ended.
 *
 * The capture is kept in the record of the hypha the session has
 * loaded as it ends, or else of the hypha the folder was made for,
 * told by its name; at a settle, of the hypha the session was carried
 * for.
 */

import { readdirSync } from "node:fs";
import { basename, join } from "node:path";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { gitInEnglish } from "../../../lib/internal/carry/git-english.ts";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { ownSettingsAsideOnRoom } from "../../../lib/internal/carry/room-git.ts";
import {
	type LaneLeft,
	type SettleLine,
	type Settling,
	settle,
} from "../../../lib/internal/carry/settle.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questsRootHere } from "../../../lib/internal/quest/workspace/record-of.ts";
import { laneMadeFor } from "../../../lib/internal/room/lane.ts";
import {
	type LaneGoing,
	type LaneWent,
	laneGoes,
} from "../../../lib/internal/room/lane-goes.ts";
import { roomLayout } from "../../../lib/internal/room/layout.ts";
import { roomShared } from "../../../lib/internal/room/place.ts";
import { endedForGood } from "../../../lib/internal/session/ended-for-good.ts";
import { recordedTrees } from "../../../lib/internal/work-records.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { elseStoodIn, machineHere } from "../verbs/tree-stood-in.ts";

/** How long one git of a capture may take. */
const GIT_PATIENCE_MS = 120_000;

/** How a carried session's work here ended, as its line says it. */
const CARRIED =
	"it was carried to another machine and its arrival there was confirmed";

/** A session as it shuts down. */
export interface EndingSession {
	readonly session: string;
	/** The folder it began in. */
	readonly cwd: string;
	/** Where this machine keeps the record of the hypha it has loaded, if any. */
	readonly record: string | undefined;
	/** The folder this machine keeps its hyphae's records in. */
	readonly questsRoot: string;
}

/** Why a living session other than `session` stands in `folder`, or nothing. */
async function elseStands(
	folder: string,
	session: string,
): Promise<string | undefined> {
	const stood = await elseStoodIn(folder, machineHere(), undefined, session);
	return stood === undefined || stood.unseen ? undefined : stood.why;
}

/** The going of `session`'s lane as this machine reads itself, but for what `over` says. */
function goingHere(
	asked: Pick<LaneGoing, "session" | "folder" | "record" | "ended">,
	over: Partial<LaneGoing>,
): LaneGoing {
	const room = roomShared();
	const layout = roomLayout();
	const exec = gitInEnglish(
		spawnExec({ env: { LC_ALL: "C" }, timeoutMs: GIT_PATIENCE_MS }),
		spawnExec({ timeoutMs: GIT_PATIENCE_MS }),
	);
	return {
		...asked,
		exec: ownSettingsAsideOnRoom(exec, room),
		trees: room?.trees,
		made: (folder) => laneMadeFor(folder, asked.session, layout),
		machine: thisMachine(),
		standsIn: (folder) => elseStands(folder, asked.session),
		held: () => recordedTrees(),
		...over,
	};
}

/** Where the record of the hypha a lane was made for is kept under `questsRoot`, if it is. */
function recordOfLane(folder: string, questsRoot: string): string | undefined {
	const [hypha] = basename(folder).split("-");
	if (!hypha) return undefined;
	try {
		const named = readdirSync(questsRoot).find((one) =>
			one.toLowerCase().endsWith(`-${hypha}`),
		);
		return named === undefined ? undefined : join(questsRoot, named);
	} catch {
		// No folder of records here: no hypha's record to keep it in.
		return undefined;
	}
}

/** The going, a throw read as the folder staying. */
async function went(going: LaneGoing): Promise<LaneWent> {
	try {
		return await laneGoes(going);
	} catch (error) {
		return { kind: "stays", why: oneLine(messageOf(error)), said: false };
	}
}

/**
 * Takes the folder a spawn made for the session `at`, as it shuts
 * down, where it was asked to end for good; answers what came of it,
 * or nothing where it wasn't, as at a park, a reload or a quit by
 * hand. It never throws. A folder that stays with nowhere to say so
 * is said on standard error, a host's journal.
 */
export async function laneEndsWithSession(
	at: EndingSession,
	over: Partial<LaneGoing> = {},
): Promise<LaneWent | undefined> {
	const ended = endedForGood(at.session);
	if (ended === undefined) return undefined;
	const { session, cwd: folder } = at;
	const record = at.record ?? recordOfLane(folder, at.questsRoot);
	const came = await went(goingHere({ session, folder, record, ended }, over));
	if (came.kind === "stays" && !came.said) {
		process.stderr.write(
			`quest-workflow: the folder ${folder} of session ${session} stays, and no Journey took why: ${came.why}\n`,
		);
	}
	return came;
}

/**
 * What a settle asks of the folder its carried session began in
 * (`lib/internal/carry/settle.ts`): the folder a spawn made for it
 * goes as at its end, its capture in the record of the hypha it was
 * carried for, and the line a settle then says; nothing for a folder
 * no spawn made for it.
 */
export function laneAtSettle(
	questsRoot: () => Promise<string> = questsRootHere,
	over: Partial<LaneGoing> = {},
): (left: LaneLeft) => Promise<SettleLine | undefined> {
	return async ({ folder, session, quest }) => {
		let record: string | undefined;
		try {
			record = join(await questsRoot(), quest);
		} catch {
			// No record to be found: the folder stays, said by its line.
			record = undefined;
		}
		const came = await went(
			goingHere({ session, folder, record, ended: CARRIED }, over),
		);
		if (came.kind === "none") return undefined;
		return came.kind === "went"
			? { kind: "lane", path: folder, did: "let go", capture: came.capture }
			: { kind: "lane", path: folder, did: "stays", why: came.why };
	};
}

/**
 * A carry's settle as this machine runs it: the settle the library
 * has, with the folder a spawn made the carried session going too.
 */
export function settleWithLane(
	settling: Omit<Settling, "lane">,
): Promise<boolean> {
	return settle({ ...settling, lane: laneAtSettle() });
}
