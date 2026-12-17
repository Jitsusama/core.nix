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
	shownBesideRecords,
} from "../../lib/core/work/busy-among.ts";
import { resolvedPath, type UseSigns } from "../../lib/core/work/in-use.ts";
import { endedByNodes } from "../../lib/core/work/node-frees.ts";
import type { NodeStands } from "../../lib/core/work/node-stands.ts";
import { SWEEP_NUMBERS } from "../../lib/core/work/sweep-numbers.ts";
import {
	type AgedPark,
	leftTrees,
	type StoodAt,
	stoodAt,
} from "../../lib/core/work/tree-taken.ts";
import {
	type Booted,
	machineBooted,
} from "../../lib/internal/machine/booted.ts";
import { everyRealmsDir } from "../../lib/internal/paths.ts";
import { sealedReader } from "../../lib/internal/quest/discovery/sealed.ts";
import {
	type EndedAsk,
	type EndedWord,
	sessionsNobodyClosed,
} from "../../lib/internal/quest/sessions/loaded.ts";
import type { Presence } from "../../lib/mesh/presence.ts";
import { endedHereSign } from "./ended-here.ts";
import { nodeSigns } from "./node-stands.ts";
import { treeTakenRows } from "./tree-taken.ts";

/** A parked session whose folder counted for nothing in a run. */
export interface ParkLeftOut {
	/** The rule that left it out. */
	why: "aged" | "sealed";
	/**
	 * The folder the mesh showed it parked in, its links resolved while
	 * whatever tree it lay in still stood; none for one left out by its
	 * record alone, which no marker says can still be woken.
	 */
	stoodIn?: string;
	/** Where the checkout that folder lay in stood then. */
	stood?: StoodAt;
}

/**
 * The parked sessions whose folder counted for nothing in a run, by
 * session: one a host's roster still holds, or whose folder a session
 * awake or an open record still counts, is not among them.
 */
export type ParkedPassed = Map<string, ParkLeftOut>;

/**
 * What a run heard of the sessions its records alone count: filled as
 * the signs are asked.
 */
export interface NodeEnded {
	/** Each session a record stopped counting, the node saying it ended. */
	readonly sessions: Set<string>;
	/**
	 * Why the node's word could pass over none, where it was asked for
	 * and couldn't be used.
	 */
	unfreed?: string;
}

/** What {@link useSigns} is asked beside the boot and the parks. */
export interface SignAsks {
	/** The node's signs; this machine's own unless given. */
	node?: Partial<ReturnType<typeof nodeSigns>>;
	/** Filled with what the run heard of the node's word. */
	ended?: NodeEnded;
}

/**
 * What a run's line says of the sessions its records alone no longer
 * count, the node having said each ended: how many, and the first few
 * by id, those a tree that went this run was cut for (`wentFor`) before
 * the rest, so whoever finds a tree gone can tell whose record stopped
 * keeping it. Where some record alone counted a session and the word
 * couldn't be used, it says why in `unfreed`. Nothing where the word
 * was never asked for or named none.
 */
export function nodeEndedSaid(
	ended: NodeEnded,
	wentFor: readonly string[] = [],
): Record<string, unknown> {
	if (ended.sessions.size === 0) {
		return ended.unfreed === undefined
			? {}
			: { nodeEnded: { sessions: 0, unfreed: ended.unfreed } };
	}
	const went = new Set(wentFor);
	const ids = [...ended.sessions].sort();
	return {
		nodeEnded: {
			sessions: ids.length,
			first: [
				...ids.filter((id) => went.has(id)),
				...ids.filter((id) => !went.has(id)),
			].slice(0, SESSIONS_NAMED),
		},
	};
}

/**
 * The nodes' word of which sessions ended, where it may free: every
 * node asked answered whole, by the reader and at the socket a word
 * that frees is asked through, and the owner's switch lets it. A
 * reader that fails, a node not read or one the system's own reader
 * was blind to names none, so a record counts as it did without them,
 * and `told` hears why. A machine that lays no worker socket and is
 * not Linux, as a Mac, is never asked so (`node-word-frees.ts`), and
 * its word passes over nothing.
 */
async function endedByWord(
	nodeStands: () => Promise<NodeStands>,
	told: NodeEnded | undefined,
): Promise<EndedWord> {
	const asked = Date.now();
	const none = (why: string): EndedWord => {
		if (told !== undefined) told.unfreed = why;
		return NOTHING_HEARD;
	};
	let said: NodeStands;
	try {
		said = await nodeStands();
	} catch {
		// A word that couldn't be asked for frees nothing.
		return none("the node's word couldn't be asked for");
	}
	const why =
		said.unfreed ??
		said.unread ??
		(said.blind === undefined
			? undefined
			: "the system's own reader couldn't read a node");
	if (why !== undefined) return none(why);
	if (said.answers === undefined) return none("no node answered whole");
	return {
		sessions: endedByNodes(said.answers),
		since: said.askedAt ?? asked,
	};
}

/** The word where none was heard: it names nobody. */
const NOTHING_HEARD: EndedWord = { sessions: new Set(), since: 0 };

/** How many sessions a run's line names of those it left out. */
const SESSIONS_NAMED = 5;

/**
 * What a run's line says of the parked sessions whose folders kept
 * nothing: how many days a park keeps one, how many were past it or on
 * a finished quest, and the first few by id, so whoever finds a tree
 * gone can tell whose folder stopped keeping it; then how many of them
 * the mesh still showed parked, and the first few of those, where
 * there were any. Nothing where no session was left out.
 */
export function parkedSaid(passed: ParkedPassed): Record<string, unknown> {
	if (passed.size === 0) return {};
	const whys = [...passed.values()].map((one) => one.why);
	const shown = [...passed]
		.filter(([, one]) => one.stoodIn !== undefined)
		.map(([session]) => session)
		.sort();
	return {
		parkedFolders: {
			heldDays: SWEEP_NUMBERS.parkedFolderDays,
			aged: whys.filter((why) => why === "aged").length,
			sealed: whys.filter((why) => why === "sealed").length,
			sessions: [...passed.keys()].sort().slice(0, SESSIONS_NAMED),
			...(shown.length === 0
				? {}
				: {
						shownParked: shown.length,
						shownSessions: shown.slice(0, SESSIONS_NAMED),
					}),
		},
	};
}

/**
 * The parks of `passed` past their days that the mesh showed standing
 * in a folder: those a sweep makes the folder again for, where the
 * tree that folder lay in has gone. A finished quest's park is not
 * among them: sealing a quest wakes each session parked with it, which
 * ends itself while its tree still stands, and reopening the quest
 * starts a session afresh.
 */
export function agedParks(passed: ParkedPassed): AgedPark[] {
	return [...passed].flatMap(([session, { why, stoodIn, stood }]) =>
		why === "aged" && stoodIn !== undefined
			? [{ session, stoodIn, ...(stood === undefined ? {} : { stood }) }]
			: [],
	);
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
	// its record's lock. So each sign may start the hearing only at its
	// own first asking, which a run makes before any lock; a later
	// asking, and every asking for a tree about to go, answers from
	// what was heard, or names nobody where nothing was.
	let heard: Promise<EndedWord> | undefined;
	const word = (mayHear: boolean): Pick<EndedAsk, "by" | "passed"> => ({
		by: () => {
			if (mayHear) heard ??= endedByWord(node.nodeStands, asks.ended);
			return heard ?? Promise.resolve(NOTHING_HEARD);
		},
		passed: (session) => asks.ended?.sessions.add(session),
	});
	const asked = { live: false, folders: false };
	const hearing = (sign: keyof typeof asked) => {
		const first = !asked[sign];
		asked[sign] = true;
		return word(first);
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
		liveSessions: () => liveSessions(onTheMesh, booted, hearing("live")),
		sessionFolders: () =>
			sessionFolders(onTheMesh, {
				sealed,
				passed: (session, why, stoodIn) => {
					// As first heard: a later asking may come once its tree has
					// gone, when neither its links nor its HEAD read as they stood.
					if (parkedPassed === undefined || parkedPassed.has(session)) return;
					const folder =
						stoodIn === undefined ? undefined : resolvedPath(stoodIn);
					const stood = folder === undefined ? undefined : stoodAt(folder);
					parkedPassed.set(session, {
						why,
						...(folder === undefined ? {} : { stoodIn: folder }),
						...(stood === undefined ? {} : { stood }),
					});
				},
				ended: hearing("folders"),
			}),
		leftForParks: () => leftTrees(treeTakenRows()),
		standingIn: () => {
			standing ??= standingIn();
			return standing;
		},
		busyAmong: (paths) => busyAmong(paths, { sealed, ended: word(false) }),
		...bootedAt(),
		...node,
		...endedHereSign(() => liveSessions(onTheMesh, booted)),
	};
}

/**
 * The sessions that still hold their trees, by session id: those on
 * the mesh now, those nobody closed, which restore brings back, and
 * those parked before the machine `booted`, which a wake brings back.
 * Given `ended`, a session its word names counts by the mesh or a
 * host's roster alone, never by its record; the word is asked for only
 * where a record counts a session neither of those shows.
 */
async function liveSessions(
	onTheMesh: () => Promise<readonly Presence[]>,
	booted: Booted,
	ended?: Pick<EndedAsk, "by" | "passed">,
): Promise<ReadonlySet<string>> {
	const mesh = onTheMesh();
	const asked: EndedAsk | undefined = ended && {
		...ended,
		shown: shownBesideRecords(mesh),
	};
	const [present, unclosed] = await Promise.all([
		mesh,
		// A session the machine's shutdown or a closed window took away is
		// one restore brings back, and it comes back to the trees it had;
		// so does one a boot found parked, once it is woken.
		Promise.all(
			everyRealmsDir("state", "quest-workflow").map((dir) =>
				sessionsNobodyClosed(
					join(dir, "sessions"),
					Date.now() - LOST_HOLDS_FOR_MS,
					booted,
					asked,
				),
			),
		),
	]);
	return new Set([
		...present.map((one) => one.session),
		...unclosed.flatMap((ids) => [...ids]),
	]);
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
function bootedSaid(booted: Booted = machineBooted): Record<string, unknown> {
	const at = booted();
	return { booted: at === undefined ? null : new Date(at).toISOString() };
}

/**
 * What a run's line says of the signs it was judged by: the parks whose
 * folders kept nothing, the sessions the node's word ended, those a
 * tree `taken` this run was cut for named first, and the boot. One
 * call over one hearing, so the session's sweep file, at the most
 * lines a file may hold, spends one line on them.
 */
export function signsSaid(
	heard: SignsHeard,
	taken: readonly { sessions?: readonly string[] }[],
): Record<string, unknown> {
	return {
		...parkedSaid(heard.parked),
		...nodeEndedSaid(
			heard.ended,
			taken.flatMap((tree) => tree.sessions ?? []),
		),
		...bootedSaid(),
	};
}

/** What a run hears as its signs are asked, for its line to say. */
export interface SignsHeard {
	/** The parked sessions whose folders counted for nothing. */
	readonly parked: ParkedPassed;
	/** What the node's word ended, or why it couldn't be used. */
	readonly ended: NodeEnded;
}

/** A run's hearing before any sign is asked: nobody left out or ended. */
export function signsHeard(): SignsHeard {
	return { parked: new Map(), ended: { sessions: new Set() } };
}

/** When this boot began, where the machine will say. */
function bootedAt(): { bootedAt?: number } {
	const at = machineBooted();
	return at === undefined ? {} : { bootedAt: at };
}
