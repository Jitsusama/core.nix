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
 */

import { homedir } from "node:os";
import {
	lastSwitched,
	SWITCH_LINKS,
	whyNoEnginePass,
} from "../../lib/core/session/engine-pass-when.ts";
import { heldSessionStatus } from "../../lib/core/session/roster.ts";
import { busyAmong, presentNow } from "../../lib/core/work/busy-among.ts";
import { armedAct } from "../../lib/core/work/sweep-armed.ts";
import { readMachineWord } from "../../lib/internal/away/machine.ts";
import {
	ageSandboxFolders,
	type SandboxFoldersPassed,
	type SandboxPassAsk,
} from "../../lib/internal/sandbox/folders-pass.ts";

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
}

/** The line of a run that takes no sandbox folder, with why. */
function none(why: string): string {
	return `sandbox folders: none taken this run: ${why}`;
}

/** The ids of the sessions on the mesh now, or nothing where unread. */
async function onTheMesh(): Promise<ReadonlySet<string> | undefined> {
	try {
		const present = await presentNow();
		return new Set(present.map(({ session }) => session.toLowerCase()));
	} catch {
		// The mesh's records can't be read: no session's folder is judged.
		return undefined;
	}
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
		held: (id) => heldSessionStatus(id),
		living: onTheMesh,
		busy: (paths) => busyAmong(paths),
		...asking.pass,
	});
	if (!passed.walked) return none("a pass began within a day");
	return [
		took(passed),
		`left: held by a roster or on the mesh ${passed.held}`,
		`a roster, the mesh, the processes or the folder unread ${passed.unknown}`,
		`changed within seven days ${passed.recent}`,
		`a process in it ${passed.busy}`,
		`not a session's or a process's own folder ${passed.odd}`,
		`wouldn't go ${passed.stuck}${passed.stuckWhy === undefined ? "" : `, the first since ${passed.stuckWhy}`}`,
		// Said where it took through a call it had no way to see.
		...(onCall === undefined
			? ["whether the person is on a call couldn't be asked"]
			: []),
	].join("; ");
}

/** What a pass that walked took, or counted and left. */
function took(passed: SandboxFoldersPassed): string {
	if (passed.first) {
		return `sandbox folders: this machine's first pass takes none: ${passed.listed} may go, holding ${passed.bytes} bytes, and a pass after this one takes them`;
	}
	// Only where the folder they lie in is held by its name alone, which
	// is every folder's or none's on one system.
	if (passed.listed > 0) {
		return `sandbox folders: none taken, since the folder they lie in can't be held open on this system: ${passed.listed} may go, holding ${passed.bytes} bytes`;
	}
	return `sandbox folders: took ${passed.taken}, holding ${passed.bytes} bytes${passed.full ? ", stopped full" : ""}`;
}
