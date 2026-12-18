/**
 * The hourly sweeper's pass over the strict sandbox's folders, and
 * the line it gives the journal.
 *
 * No session can age those folders: a session knows only its own,
 * and none knows another will never be resumed. The sweeper runs
 * outside every host and every fence, reads the rosters, the mesh
 * and the machine's processes whole, and has a journal, so the pass
 * rides here beside the one over the engine's folders, at the same
 * moments: a removal of a build's files is as heavy as that one's
 * (`lib/internal/sandbox/folders-pass.ts`,
 * `lib/core/session/engine-pass-when.ts`).
 *
 * What it reads of the mesh and the rosters fails toward keeping. A
 * session's folder is judged only where the mesh was read whole, and
 * a presence that stands and can't be read as one holds its session
 * as a living one would. The line says a pass whose asking failed,
 * one that only counted since it couldn't stamp its start, and the
 * first folder that wouldn't go by its name.
 */

import { lstatSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import {
	lastSwitched,
	SWITCH_LINKS,
	whyNoEnginePass,
} from "../../lib/core/session/engine-pass-when.ts";
import { heldSessionStatus } from "../../lib/core/session/roster.ts";
import { busyAmong, presentNow } from "../../lib/core/work/busy-among.ts";
import { armedAct } from "../../lib/core/work/sweep-armed.ts";
import { readMachineWord } from "../../lib/internal/away/machine.ts";
import { everyRealmsDir, whyRealmsUnlisted } from "../../lib/internal/paths.ts";
import {
	ageSandboxFolders,
	type SandboxFoldersPassed,
	type SandboxPassAsk,
} from "../../lib/internal/sandbox/folders-pass.ts";
import { createPresences, type Presence } from "../../lib/mesh/presence.ts";
import { heldNow, heldReason } from "./sweep-held.ts";

/** What a run's pass over the sandbox's folders is asked with. */
export interface SandboxPassAsking {
	/** When the sweep this run made began. */
	readonly began: number;
	readonly env: NodeJS.ProcessEnv;
	/**
	 * Whether the person is on a call now, as the run can ask it;
	 * nothing where it can't be asked.
	 */
	readonly onCall: () => Promise<boolean | undefined>;
	/** What the pass asks the machine; this machine's unless a test says. */
	readonly pass?: Partial<SandboxPassAsk>;
	/** Whether the person's word says they are away; read here unless given. */
	readonly away?: boolean;
	/** The links a switch or an install moves; the machine's unless given. */
	readonly links?: readonly string[];
	/** The work state folder, where the whole sweep's hold lies; the machine's unless given. */
	readonly state?: string;
}

/** The line of a run that takes no sandbox folder, with why. */
function none(why: string): string {
	return `sandbox folders: none taken this run: ${why}`;
}

/** What reads the mesh for a pass; this machine's unless a test says. */
export interface MeshRead {
	/** Why every realm may not be named, or nothing. */
	readonly realmsUnlisted?: () => string | undefined;
	/** Each realm's folder of presences. */
	readonly folders?: () => readonly string[];
	/** The sessions on the mesh now. */
	readonly present?: () => Promise<readonly Pick<Presence, "session">[]>;
}

/**
 * The ids of the sessions the mesh may hold now, or nothing where it
 * can't be read whole: those on it, and those whose presence stands
 * and can't be read as one, since a presence this reader can't parse,
 * as another version's, may be a living session's. Nothing where a
 * realm may be left out or a folder of presences can't be listed:
 * what reads the mesh elsewhere takes each of those as nobody there.
 */
export async function sessionsOnTheMesh(
	read: MeshRead = {},
): Promise<ReadonlySet<string> | undefined> {
	try {
		const unlisted = (
			read.realmsUnlisted ?? (() => whyRealmsUnlisted("state"))
		)();
		if (unlisted !== undefined) return undefined;
		const present = await (read.present ?? presentNow)();
		const ids = new Set(present.map(({ session }) => session.toLowerCase()));
		const folders =
			read.folders?.() ??
			everyRealmsDir("state", "mesh-workflow").map((dir) =>
				join(dir, "presence"),
			);
		for (const folder of folders) {
			if (lstatSync(folder, { throwIfNoEntry: false }) === undefined) continue;
			const read = new Set(
				createPresences(folder)
					.all()
					.map(({ session }) => session.toLowerCase()),
			);
			for (const name of readdirSync(folder)) {
				if (!name.endsWith(".json")) continue;
				const id = name.slice(0, -".json".length).toLowerCase();
				if (!read.has(id)) ids.add(id);
			}
		}
		return ids;
	} catch {
		// The mesh's records can't be read: no session's folder is judged.
		return undefined;
	}
}

/**
 * Whether a roster holds the session `id`, where a host keeps one
 * here. A machine no host ever kept a roster on holds no session by
 * one, and its sessions' folders stand by the mesh alone: the roster's
 * own reader takes no roster as doubt, which there would keep every
 * session's folder for good.
 */
export async function heldByARoster(
	id: string,
	rosters: readonly string[] = everyRealmsDir("state", "host-rosters"),
): Promise<"held" | "unheld" | "unknown"> {
	try {
		const none = rosters.every(
			(dir) => lstatSync(dir, { throwIfNoEntry: false }) === undefined,
		);
		if (none) return "unheld";
	} catch {
		// A roster's folder that can't be looked at is doubt.
		return "unknown";
	}
	return heldSessionStatus(id);
}

/**
 * Take the strict sandbox's folders that may go, where this moment
 * may carry a pass, and give one line for the journal: the folders
 * taken and the bytes they held, what a first pass counted, what
 * stayed and why, or why none was taken. Never rejects.
 */
export async function sandboxPassLine(
	asking: SandboxPassAsking,
): Promise<string> {
	try {
		return await sandboxPassSaid(asking);
	} catch (error) {
		// What asks about a call is the caller's, and may fail.
		const why = error instanceof Error ? error.message : String(error);
		return none(`the pass failed (${why})`);
	}
}

async function sandboxPassSaid(asking: SandboxPassAsking): Promise<string> {
	// Under the hold on the whole sweep no pass begins, so none counts
	// what a pass after it would take by. Read as the pass begins
	// alone: one laid under a pass leaves that pass its bounded take.
	const sweep = heldNow(asking.state);
	if (sweep !== undefined) return none(heldReason(sweep));
	const why = whyNoEnginePass({
		began: asking.began,
		now: Date.now(),
		away: asking.away ?? readMachineWord()?.away !== undefined,
		armed: armedAct(asking.env, Date.now()),
		switched: lastSwitched(asking.links ?? SWITCH_LINKS),
	});
	if (why !== undefined) return none(why);
	const onCall = await asking.onCall();
	if (onCall) return none("the person is on a call");
	const passed = await ageSandboxFolders({
		home: homedir(),
		held: (id) => heldByARoster(id),
		living: () => sessionsOnTheMesh(),
		busy: (paths) => busyAmong(paths),
		...asking.pass,
	});
	if (!passed.walked) return none("a pass began within a day");
	if (passed.failed !== undefined) {
		return none(`the pass failed (${passed.failed})`);
	}
	const stuck =
		passed.stuckName === undefined
			? ""
			: `, the first ${passed.stuckName}${passed.stuckWhy === undefined ? "" : ` since ${passed.stuckWhy}`}`;
	return [
		took(passed),
		`left: held by a roster or on the mesh ${passed.held}`,
		`a roster or the mesh unread ${passed.unknown}`,
		`the processes or the folder unread ${passed.unread}`,
		`changed within seven days ${passed.recent}`,
		`a process in it ${passed.busy}`,
		`not a session's or a process's own folder ${passed.odd}`,
		`couldn't be removed ${passed.stuck}${stuck}`,
		// Said where a pass that took may take again within the day.
		...(passed.unstamped !== undefined && !passed.countedOnly
			? [
					`its end couldn't be stamped (${passed.unstamped}), so a pass may run again within the day`,
				]
			: []),
		// Said where it took through a call it had no way to see.
		...(onCall === undefined
			? ["whether the person is on a call couldn't be asked"]
			: []),
	].join("; ");
}

/** What a pass that walked took, or counted and left. */
function took(passed: SandboxFoldersPassed): string {
	if (passed.countedOnly) {
		return `sandbox folders: none taken, since the pass's start couldn't be stamped (${passed.unstamped}): ${passed.listed} may go, holding ${passed.bytes} bytes`;
	}
	if (passed.first) {
		const after =
			passed.listed > 0
				? `${passed.listed} may go, holding ${passed.bytes} bytes, and a pass after this one takes them`
				: "none may go yet";
		return `sandbox folders: no pass here has counted one that may go, so this one takes none: ${after}`;
	}
	// Only where the folder they lie in is held by its name alone, which
	// is every folder's or none's on one system.
	if (passed.listed > 0) {
		return `sandbox folders: none taken, since the folder they lie in can't be held open on this system: ${passed.listed} may go, holding ${passed.bytes} bytes`;
	}
	return `sandbox folders: took ${passed.taken}, holding ${passed.bytes} bytes${passed.full ? ", and stopped at the most one pass takes, so a pass after this one takes the rest" : ""}`;
}
