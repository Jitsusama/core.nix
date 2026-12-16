/**
 * What tells a tree is in use on this machine beyond its record's
 * owners: the sessions on the mesh, those their records say nobody
 * closed, the folders sessions and processes stand in, the machine's
 * boot and the node's word. The sweep, tidy and a release all read a
 * tree's use through these, so a rule for what counts as use is made
 * here once and holds for those three. A quest's sealing reads the
 * session records itself and keeps its own day for a parked one
 * (`extensions/quest-workflow/verbs/tree-stood-in.ts`).
 */

import { readdir, readlink } from "node:fs/promises";
import { join } from "node:path";
import {
	busyAmong,
	LOST_HOLDS_FOR_MS,
	presentNow,
	sessionFolders,
} from "../../lib/core/work/busy-among.ts";
import type { UseSigns } from "../../lib/core/work/in-use.ts";
import { endedByNodes } from "../../lib/core/work/node-frees.ts";
import type { NodeStands } from "../../lib/core/work/node-stands.ts";
import { SWEEP_NUMBERS } from "../../lib/core/work/sweep-numbers.ts";
import {
	type Booted,
	machineBooted,
} from "../../lib/internal/machine/booted.ts";
import { everyRealmsDir } from "../../lib/internal/paths.ts";
import { sealedReader } from "../../lib/internal/quest/discovery/sealed.ts";
import {
	type EndedAsk,
	sessionsNobodyClosed,
} from "../../lib/internal/quest/sessions/loaded.ts";
import type { Presence } from "../../lib/mesh/presence.ts";
import { endedHereSign } from "./ended-here.ts";
import { nodeSigns } from "./node-stands.ts";

/**
 * The parked sessions whose folder counted for nothing in a run, by
 * session, each with the rule that left it out: one the mesh or a
 * host's roster still shows is not among them, as its folder counts
 * through that.
 */
export type ParkedPassed = Map<string, "aged" | "sealed">;

/**
 * The sessions a run stopped counting by their records alone, since
 * the machine's node says each ended: filled as the signs are asked.
 */
export type NodeEnded = Set<string>;

/** What {@link useSigns} is asked beside the boot and the parks. */
export interface SignAsks {
	/** The node's signs; this machine's own unless given. */
	node?: Partial<ReturnType<typeof nodeSigns>>;
	/** Filled with each session the node's word stopped counting. */
	ended?: NodeEnded;
}

/**
 * What a run's line says of the sessions its records alone no longer
 * count, the node having said each ended: how many, and the first few
 * by id, so whoever finds a tree gone can tell whose record stopped
 * keeping it. Nothing where there were none.
 */
export function nodeEndedSaid(ended: NodeEnded): Record<string, unknown> {
	if (ended.size === 0) return {};
	return {
		nodeEnded: {
			sessions: ended.size,
			first: [...ended].sort().slice(0, PARKED_NAMED),
		},
	};
}

/**
 * The sessions the nodes say ended, where their word may free: every
 * node asked answered whole, by the reader and at the socket a word
 * that frees is asked through, and the owner's switch lets it. A
 * reader that fails, a node not read or one the system's own reader
 * was blind to names none, so a record counts as it did without them.
 */
async function endedByWord(
	nodeStands: () => Promise<NodeStands>,
): Promise<ReadonlySet<string>> {
	let said: NodeStands;
	try {
		said = await nodeStands();
	} catch {
		// A word that couldn't be asked for frees nothing.
		return new Set();
	}
	const sound = said.unread === undefined && said.blind === undefined;
	return sound && said.answers !== undefined
		? endedByNodes(said.answers)
		: new Set();
}

/** How many of the sessions left out a run's line names. */
const PARKED_NAMED = 5;

/**
 * What a run's line says of the parked sessions whose folders kept
 * nothing: how many days a park keeps one, how many were past it or on
 * a finished quest, and the first few by id, so whoever finds a tree
 * gone can tell whose folder stopped keeping it. Nothing where there
 * were none.
 */
export function parkedSaid(passed: ParkedPassed): Record<string, unknown> {
	if (passed.size === 0) return {};
	const whys = [...passed.values()];
	return {
		parkedFolders: {
			heldDays: SWEEP_NUMBERS.parkedFolderDays,
			aged: whys.filter((why) => why === "aged").length,
			sealed: whys.filter((why) => why === "sealed").length,
			sessions: [...passed.keys()].sort().slice(0, PARKED_NAMED),
		},
	};
}

/**
 * What tells a tree is in use on this machine beyond its record's
 * owners, for whatever takes trees whose owners have ended. Given
 * `parkedPassed`, it is filled with each parked session whose folder
 * the run left out.
 */
export function useSigns(
	booted: Booted = machineBooted,
	parkedPassed?: ParkedPassed,
	asks: SignAsks = {},
): UseSigns {
	const node = { ...nodeSigns(), ...asks.node };
	// The node's word of who ended, heard once for the run: its reader
	// may take its whole time, and a tree about to go is asked of under
	// its record's lock.
	let heard: Promise<ReadonlySet<string>> | undefined;
	const ended: EndedAsk = {
		by: () => {
			heard ??= endedByWord(node.nodeStands);
			return heard;
		},
		passed: (session) => asks.ended?.add(session),
	};
	// One census for both signs, since each asks every presence again,
	// and one reading of every process's folder for the sweep.
	let present: Promise<readonly Presence[]> | undefined;
	let standing: Promise<string[]> | undefined;
	const onTheMesh = () => {
		present ??= presentNow();
		return present;
	};
	// One reading of each realm's quests for the run, as of the census:
	// the sweep asks the folders again for every tree it is about to
	// take, and each reading signs a realm's whole quest tree.
	const sealed = sealedReader();
	return {
		liveSessions: () => liveSessions(onTheMesh, booted, ended),
		sessionFolders: () =>
			sessionFolders(onTheMesh, {
				sealed,
				passed: (session, why) => parkedPassed?.set(session, why),
				ended,
			}),
		standingIn: () => {
			standing ??= standingIn();
			return standing;
		},
		busyAmong: (paths) => busyAmong(paths, { sealed, ended }),
		...bootedAt(),
		...node,
		...endedHereSign(() => liveSessions(onTheMesh, booted)),
	};
}

/**
 * The sessions that still hold their trees, by session id: those on
 * the mesh now, those nobody closed, which restore brings back, and
 * those parked before the machine `booted`, which a wake brings back.
 * Given `ended`, a session it names counts by the mesh alone, never by
 * its record; it is asked only where a record alone counts one.
 */
async function liveSessions(
	onTheMesh: () => Promise<readonly Presence[]>,
	booted: Booted,
	ended?: EndedAsk,
): Promise<ReadonlySet<string>> {
	const [present, unclosed] = await Promise.all([
		onTheMesh(),
		// A session the machine's shutdown or a closed window took away is
		// one restore brings back, and it comes back to the trees it had;
		// so does one a boot found parked, once it is woken.
		Promise.all(
			everyRealmsDir("state", "quest-workflow").map((dir) =>
				sessionsNobodyClosed(
					join(dir, "sessions"),
					Date.now() - LOST_HOLDS_FOR_MS,
					booted,
				),
			),
		),
	]);
	const shown = new Set(present.map((one) => one.session));
	const recorded = unclosed
		.flatMap((ids) => [...ids])
		.filter((id) => !shown.has(id));
	const gone =
		ended === undefined || recorded.length === 0
			? new Set<string>()
			: await ended.by();
	for (const id of recorded) {
		if (gone.has(id)) ended?.passed?.(id);
		else shown.add(id);
	}
	return shown;
}

/**
 * The working folder of every process the kernel lists, which on a
 * machine without `/proc` is none. Each is read off the event loop,
 * which reading a thousand at once in one step held for 469 ms in a
 * shared host (OSPHT4, 14 November 2026).
 */
async function standingIn(): Promise<string[]> {
	let pids: string[];
	try {
		pids = (await readdir("/proc")).filter((name) => /^\d+$/.test(name));
	} catch {
		// No /proc, as on macOS: the other guards still stand.
		return [];
	}
	const folders = await Promise.all(
		pids.map((pid) =>
			readlink(join("/proc", pid, "cwd")).catch(
				// Ended since the listing, or another user's: nothing to read.
				() => undefined,
			),
		),
	);
	return folders.filter((folder) => folder !== undefined);
}

/**
 * What a run's line says of the boot it judged by: when the machine
 * says it began, or null where it says none, as a Mac whose sysctl
 * gives no answer. A run with none keeps every park marker and every
 * parked session's trees, so the line is where that shows.
 */
export function bootedSaid(
	booted: Booted = machineBooted,
): Record<string, unknown> {
	const at = booted();
	return { booted: at === undefined ? null : new Date(at).toISOString() };
}

/** When this boot began, where the machine will say. */
function bootedAt(): { bootedAt?: number } {
	const at = machineBooted();
	return at === undefined ? {} : { bootedAt: at };
}
