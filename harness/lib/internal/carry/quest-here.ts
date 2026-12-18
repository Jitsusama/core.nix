/**
 * What a quest has on this machine for `pi-carry` to carry: the sessions
 * nobody closed that no pi runs or holds parked, every session it has
 * had, the trees the work broker cut and who holds each, and the trees
 * its README lists here.
 *
 * A session a pi runs, or holds parked, carries its own work when it is
 * steered to, so only the rest are named here. One closed on purpose is
 * not carried, since nobody would take it up there; the trees it held
 * still are, as the quest's. Nor is one whose log holds nothing after
 * its start: pi rolled a session over into it and its pi died before a
 * turn, so the log is only its parent's history, whose own line of
 * sessions went on (OSPHT4 [2e4aacbc], 15 November). Nor is one a later
 * session continued, whose work that one took up (KP0L6A [9301591f]).
 *
 * Nor is one a host's roster on this machine keeps, whatever its
 * record says: its host takes it up here again when it starts, so
 * carried it would be written in two places. It is named apart, to
 * stay with its trees. Where a roster can't be read, which sessions
 * a host keeps can't be told, and that is said for the carry to
 * leave by it each session that wrote no done file, and its trees.
 *
 * Nor is one whose pi can't be asked after from where the carry is
 * asked: a cloud room's pi counts its pids in a namespace of its own,
 * so another room's pi, or a fenced command, can't see whether it
 * still runs (process-liveness.ts's `probeProcess`). Carried, a
 * running session's log would be copied under it and its done file
 * written, so it is named apart too, to stay with its trees.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import type { QuestFrontMatter } from "../../quest/types.ts";
import { parseQuestDoc } from "../quest/documents/quest-doc.ts";
import {
	countedApart,
	localProcessDeps,
	type ProbeProcessDeps,
	probeProcess,
} from "../quest/sessions/process-liveness.ts";
import { sessionsRead } from "../quest/sessions/seat-sessions.ts";
import { indexSessionFiles } from "../quest/sessions/session-liveness.ts";
import {
	parseSessionRecord,
	type SessionRecord,
	wasLost,
} from "../quest/sessions/session-registry.ts";
import { checkoutFolder, treesHere } from "../quest/workspace/tree-place.ts";
import {
	type RostersRead,
	rosterHolds,
	unreadRostersSaid,
} from "../session/host-holds.ts";
import { type RecordedTree, recordedTrees } from "../work-records.ts";
import { type CarriedAbove, readmesAboveHere, type WhyStays } from "./above.ts";
import { messageOf } from "./message.ts";
import { continuedSessions, neverRan } from "./session-logs.ts";

/** A session of the quest that no pi runs, to be carried by `pi-carry`. */
export interface RestingSession {
	readonly id: string;
	readonly cwd: string;
	readonly title?: string;
	readonly file?: string;
}

/** A session a host's roster on this machine keeps that no pi runs. */
export interface HostedSession {
	readonly id: string;
	/** Its host's key, which its unit is named for. */
	readonly host: string;
	/**
	 * Said where it is on another quest by now: only the trees it
	 * holds stay, and it is said only where it holds one.
	 */
	readonly elsewhere?: true;
}

/** What a quest has on this machine. */
export interface QuestHere {
	readonly quest: string;
	/** Its sessions nobody closed that no pi runs or holds parked. */
	readonly resting: readonly RestingSession[];
	/**
	 * Each session it has had that a host's roster on this machine
	 * keeps and no pi runs or holds parked, whatever its record says
	 * or whether it has one: none can be told to carry itself, and its
	 * host takes it up here again, so it stays with its trees.
	 */
	readonly hosted: readonly HostedSession[];
	/**
	 * Each session of it nobody closed whose pi can't be asked after
	 * from here, its record naming a process counted in a pid namespace
	 * this one can't see into: it may run, so it stays with its trees.
	 */
	readonly unseen: readonly string[];
	/**
	 * Which rosters couldn't be read, said where any couldn't: whether a
	 * host keeps a resting session can't then be told.
	 */
	readonly doubt?: string;
	/** Every session it has had here, whose trees are its own. */
	readonly sessions: ReadonlySet<string>;
	/**
	 * Each tree the work broker cut, with the sessions holding it, as its
	 * record names it: settle asks the broker of a tree by that name, and
	 * the broker names a heavy checkout's tree by its src.
	 */
	readonly held: readonly RecordedTree[];
	/**
	 * The trees its README lists on this machine, each by the folder its
	 * checkout stands in (tree-place.ts's `checkoutFolder`).
	 */
	readonly trees: readonly string[];
	/**
	 * The README of each quest above it that may leave this machine,
	 * the nearest first (above.ts).
	 */
	readonly above: readonly CarriedAbove[];
}

/** Where the stores are read from. */
export interface Stores {
	/** The quest workflow's session records (loaded.ts's sessionRegistryDir). */
	readonly registry: string;
	/** The quest store, a folder per quest. */
	readonly quests: string;
	/** The work broker's records (work-records.ts). */
	readonly treeRecords: string;
	/** pi's session store. */
	readonly sessionStore: string;
	/** The quests' scratches, beside which an earlier carry's copies lie. */
	readonly workspaces: string;
	/**
	 * What is asked of each README above it before it leaves this
	 * machine (above-realm.ts's `aboveStaysHere`), or nothing on a
	 * machine made to work. Said by every caller, so none takes a README
	 * off a machine nothing made for want of having thought of it.
	 */
	readonly aboveStays: WhyStays | undefined;
}

/** How a session's pi is asked after; real processes unless a test says. */
export interface Liveness {
	/** Whether the pi its record names runs now. */
	readonly runs: (record: SessionRecord) => boolean;
	/**
	 * Whether the pi its record names can't be asked after from here,
	 * so it may run though `runs` says it doesn't. Said by every caller,
	 * so none carries a running session for want of having thought of it.
	 */
	readonly unseen: (record: SessionRecord) => boolean;
	/** Whether it is parked for its holder to start again. */
	readonly parked: (session: string) => boolean;
	/** What the hosts' rosters here keep, and which couldn't be read. */
	readonly hosts: () => RostersRead;
}

/** What `quest` has on this machine, read from `stores`. */
export function questHere(
	quest: string,
	stores: Stores,
	liveness: Liveness,
): QuestHere {
	const records = readRecords(stores.registry);
	const readme = readReadme(stores.quests, quest);
	// A room's own sessions lie beside the README (seat-sessions.ts).
	const listed = readme
		? sessionsRead(join(stores.quests, quest), readme.sessions)
		: [];
	const files = indexSessionFiles(stores.sessionStore);
	const titles = new Map(
		listed.flatMap((one) => (one.name ? [[one.id, one.name]] : [])),
	);
	const continued = continuedSessions(files);
	const kept = keptByHosts(liveness.hosts);
	const idle = (record: SessionRecord) =>
		!liveness.runs(record) && !liveness.parked(record.sessionId);
	const left = records
		.filter((record) => record.quest === quest)
		.filter((record) => !kept.holds.has(record.sessionId))
		.filter((record) => !record.closedAt || wasLost(record))
		.filter((record) => !continued.has(record.sessionId))
		.filter((record) => !neverRan(files.get(record.sessionId)))
		// Last: a pack in a fence says each it can't ask after as one
		// that stays (pack-parked-asked.ts), and these alone would go.
		.filter(idle);
	// One that closed is over whatever can be seen of its pi.
	const mayRun = (record: SessionRecord) =>
		!record.closedAt && liveness.unseen(record);
	const unseen = left.filter(mayRun).map((record) => record.sessionId);
	const resting = left
		.filter((record) => !mayRun(record))
		.map((record): RestingSession => {
			const title = titles.get(record.sessionId);
			const file = files.get(record.sessionId);
			return {
				id: record.sessionId,
				cwd: record.cwd,
				...(title ? { title } : {}),
				...(file ? { file } : {}),
			};
		});
	const sessions = new Set([
		...records
			.filter(
				(record) => record.quest === quest || record.previousQuests?.[quest],
			)
			.map((record) => record.sessionId),
		...listed.map((one) => one.id),
	]);
	// From every session whose trees are the quest's to carry, a record
	// or none: one that moved on, or is only listed, is kept the same.
	const hosted = [...sessions].flatMap((id): HostedSession[] => {
		const host = kept.holds.get(id);
		if (host === undefined || liveness.parked(id)) return [];
		const known = records.filter((record) => record.sessionId === id);
		if (known.some((record) => liveness.runs(record))) return [];
		const elsewhere =
			known.length > 0 && known.every((record) => record.quest !== quest);
		return [elsewhere ? { id, host, elsewhere: true } : { id, host }];
	});
	return {
		quest,
		resting,
		hosted,
		unseen,
		...(kept.doubt === undefined ? {} : { doubt: kept.doubt }),
		sessions,
		held: recordedTrees(stores.treeRecords),
		trees: listedHere(readme),
		above: readmesAboveHere(
			stores.quests,
			stores.workspaces,
			quest,
			stores.aboveStays,
		),
	};
}

/**
 * The sessions the hosts' rosters here keep, each by its host, and,
 * where one couldn't be read or reading them threw, what can't be
 * told for want of it and what ends that. A reading that throws
 * keeps nothing, so no session is named as a host's, and the doubt
 * leaves each of the quest's that wrote no done file.
 */
function keptByHosts(hosts: () => RostersRead): {
	readonly holds: ReadonlyMap<string, string>;
	readonly doubt?: string;
} {
	const untold =
		"so whether a host keeps a session of this hypha can't be told until";
	try {
		const { holds, unread } = hosts();
		return unread.length === 0
			? { holds }
			: {
					holds,
					doubt: `${unreadRostersSaid(unread)}, ${untold} each is mended by hand or moved away, which has its host forget what it kept`,
				};
	} catch (error) {
		// A reading that fails leaves the resting sessions, never the carry.
		return {
			holds: new Map(),
			doubt: `the hosts' rosters here couldn't be read, ${untold} they read again: ${oneLine(messageOf(error))}`,
		};
	}
}

/**
 * The trees `quest`'s README under `quests` lists on this machine,
 * each by the folder its checkout stands in; none where it has no
 * README here.
 */
export function treesListedHere(quests: string, quest: string): string[] {
	return listedHere(readReadme(quests, quest));
}

/** The trees `readme` lists on this machine, by each one's checkout folder. */
function listedHere(readme: QuestFrontMatter | undefined): string[] {
	return treesHere(readme?.trees ?? []).map((tree) =>
		checkoutFolder(tree.path),
	);
}

/** Whether a record's pi runs now, asked of this machine's processes. */
export function runsHere(record: SessionRecord): boolean {
	return (
		record.process !== undefined &&
		probeProcess(record.process, localProcessDeps()) === "matching"
	);
}

/**
 * Whether a record's pi can't be asked after from here: it names a
 * process of this machine counted in another pid namespace than the
 * one asked from, which that namespace can't see into. The machine's
 * own sees every process and a room sees the fences it started, so
 * there such a process is found or gone; from a room or a fence,
 * another room's pi is neither, and may run.
 */
export function unseenHere(
	record: SessionRecord,
	deps: ProbeProcessDeps = localProcessDeps(),
): boolean {
	const named = record.process;
	return (
		named !== undefined &&
		named.hostId === deps.localHostId &&
		countedApart(named, deps) &&
		probeProcess(named, deps) === "unknown"
	);
}

/** What this machine can say of whether a session's pi runs now. */
export type Runs = "runs" | "gone" | "unknown";

/**
 * What this machine says of whether `record`'s pi runs now. A session
 * a host's roster keeps runs, whatever process its record names: the
 * plain pi it moved from, or a host that ended and takes it up again.
 * Else its process is asked of this machine: one that matches runs,
 * one that is gone doesn't. A record that names no process, as one
 * whose pi couldn't say its own start, or one this machine can't ask
 * of, is unknown, unless the record says its session closed.
 *
 * What it can't see: a host's roster that can't be read keeps nothing
 * here, so a hosted session whose record names a process since gone
 * reads as gone while that roster is unreadable.
 */
export function runsNow(
	record: SessionRecord,
	kept: () => ReadonlyMap<string, string> = rosterHolds,
): Runs {
	if (kept().has(record.sessionId)) return "runs";
	const probe =
		record.process === undefined
			? "unknown"
			: probeProcess(record.process, localProcessDeps());
	if (probe === "matching") return "runs";
	if (probe === "gone") return "gone";
	return record.closedAt === undefined ? "unknown" : "gone";
}

/**
 * Whether a pi on this machine runs `session`, by its record in the
 * registry at `dir`, asked of `runs`. No record says none does, and
 * `runs` isn't asked, so a roster that keeps a session with no record
 * here counts for nothing. One
 * that can't be read, or reads as no record, or whose pi this machine
 * can't say runs or not, says `unread`: a caller that would move a
 * running session's work has it count as running, and says so by
 * name, since left to a default one that forgot would move it.
 */
export function runsByRecord(
	dir: string,
	session: string,
	unread: boolean,
	runs: (record: SessionRecord) => Runs = runsNow,
): boolean {
	let text: string;
	try {
		text = readFileSync(join(dir, `${session}.json`), "utf8");
	} catch (error) {
		// No record here: no pi here has loaded it. Any other fault
		// leaves whether one has unknown.
		return (error as NodeJS.ErrnoException).code === "ENOENT" ? false : unread;
	}
	try {
		const record = parseSessionRecord(JSON.parse(text));
		if (record === undefined) return unread;
		const now = runs(record);
		return now === "unknown" ? unread : now === "runs";
	} catch {
		// Half written, or what was asked of it threw: what it will say
		// isn't known yet.
		return unread;
	}
}

/**
 * Whether a pi on this machine runs `session` again, as a settle asks
 * before it lets the session's place here go: by the process its
 * record in the registry at `dir` names, and that alone. A record
 * that can't be read, names no process or names one this machine
 * can't ask after counts as none running, and no host's roster is
 * asked, as a settle has read one since before arrivals asked: a
 * settle that took a roster's word would refuse where it never has.
 * A roster drops a hold once a deliberate close commits; no test here
 * shows a carry away's close of a hosted session is one by the time
 * its settle asks.
 */
export function runsAgain(dir: string, session: string): boolean {
	return runsByRecord(dir, session, false, (record) =>
		runsHere(record) ? "runs" : "gone",
	);
}

function readRecords(dir: string): SessionRecord[] {
	let names: string[];
	try {
		names = readdirSync(dir);
	} catch {
		// No registry: no session has loaded a quest on this machine.
		return [];
	}
	return names
		.filter((name) => name.endsWith(".json"))
		.sort()
		.flatMap((name) => {
			try {
				return (
					parseSessionRecord(
						JSON.parse(readFileSync(join(dir, name), "utf8")),
					) ?? []
				);
			} catch {
				// Half written or gone since the listing: no session to trust.
				return [];
			}
		});
}

function readReadme(
	quests: string,
	quest: string,
): QuestFrontMatter | undefined {
	const text = readText(quests, quest);
	return text === undefined ? undefined : parseQuestDoc(text)?.frontMatter;
}

/** The text of `quest`'s README under `quests`, or nothing where it has none. */
function readText(quests: string, quest: string): string | undefined {
	try {
		return readFileSync(join(quests, quest, "README.md"), "utf8");
	} catch {
		// No such quest here: it lists no trees or sessions on this machine.
		return undefined;
	}
}
