/**
 * The machine's sweep over the folders a start made sessions under a
 * room's trees, as this machine reads itself for it
 * (`lib/internal/room/lanes-pass.ts` has the rule).
 *
 * A session's end takes its own folder (`lane-ends.ts`); this is the
 * backstop for the sessions that ended before that rule ran on their
 * machine, run by the sweeper outside every host and every fence
 * (`scripts/pi-sweep.ts`), which reads every process, every realm's
 * records and the node. It lies in this workflow since what it reads
 * is this workflow's: the hyphae's records, the sessions' own, and
 * who stands in a folder (`../verbs/tree-stood-in.ts`).
 *
 * The sessions that began in a folder are those a record names with
 * it: a session's own record in any realm, by the folder it began or
 * ran in, a hypha's README, by the folder it lists the session with,
 * and any session of either whose id ends in the eight characters
 * the folder's name ends in: a start names a folder by the end of the
 * name it starts its session under, which the session's id keeps
 * through a carry or a beginning again, and which is its address on
 * the mesh (`lib/internal/room/lanes-named.ts`). The node is asked
 * how each stands by its reader, at each realm's socket, and its word
 * is held to what `lanes-node.ts` says. Of several records of one
 * session the most living is the one read. A record
 * that can't be read, a realm or a hypha left out, and a node that
 * doesn't answer every session asked of each leave every folder not
 * known for that pass.
 *
 * A folder's capture is kept in the record of the hypha it was named
 * for, else of a hypha that names one of its sessions; with neither
 * kept on this machine the folder stays, said in the list.
 *
 * A folder that holds more than a capture keeps is set aside whole
 * in the room's work folder, beside where folders are moved before
 * their capture, with its note, and goes by that note once its quiet
 * days have passed (`lib/internal/room/lane-aside.ts`). The work its
 * repositories hold that no remote has is kept first, in a third
 * folder beside those two, while the disk has room (`lane-aside-disk.ts`
 * there), each repository held to the door before any git reads it
 * (`lane-aside-door.ts`), its own settings put aside, and a keep
 * past its days is named and later taken (`lanes-kept-go.ts`). A
 * living session gets one back by running the sweeper with
 * `--session-folders-back=NAME` in a command that can write the
 * room's work folder: its `PI_SESSION_ID` says who asks,
 * the node is asked whether that session lives, by the same bar as a
 * word that lets a folder go, and the folder is moved back under the
 * pass's lock. Who asked is kept in a file beside the list and read
 * as a session of the folder from then on, so the folder stays while
 * the asker lives and goes the same road once it has ended. On a
 * cloud room a session's commands run with no fence at all unless
 * the session is a strict one, as a run on one showed on 18 December
 * 2026, so a session there asks by itself, and the note and the mark
 * are proof against accident only, never against a session of that
 * account; a strict session, and one on a machine whose fence keeps
 * the folder read-only, has the ask made outside its fence.
 *
 * A folder not known that no record speaks for is set aside the
 * same way once nothing was written in it for seven days, nothing
 * stands in it, the node answered that pass and, asked of the
 * folder itself, speaks for no session of it
 * (`lib/internal/room/lane-unrecorded.ts`; {@link unrecordedHere}
 * is what this machine reads for it): the first pass that finds it
 * so says that it would be, in a line of its own after the pass's,
 * a pass on a later day sets it aside, and what a pass read and
 * said of each is kept in a file beside the list. A session that asks for such a folder back shows
 * that a record of a living session was missed, so that it asked is
 * kept in another file there and said in a line of every pass while
 * the folder stands again (`lib/internal/room/lane-missed.ts`).
 *
 * A pass that takes holds a lock in the room's work folder, so a
 * second run at once does nothing; one asked only to list holds none
 * and moves nothing, what a pass cut short left included. A folder a
 * mount lies in, and any folder while the records of who holds which
 * tree can't be read, stays.
 *
 * Nothing here runs off a cloud machine: where this machine is no
 * room it says no line.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { userInfo } from "node:os";
import { basename, join, resolve } from "node:path";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { busyAmong } from "../../../lib/core/work/busy-among.ts";
import { armedAct } from "../../../lib/core/work/sweep-armed.ts";
import { removalLock } from "../../../lib/core/work/sweep-lock.ts";
import { gitInEnglish } from "../../../lib/internal/carry/git-english.ts";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { ownSettingsAsideOnRoom } from "../../../lib/internal/carry/room-git.ts";
import { removeNamedIn } from "../../../lib/internal/files/remove-tree.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import {
	everyRealmsDir,
	stateDir,
	whyRealmsUnlisted,
} from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import {
	type RecordsRead,
	readRecordsSeen,
} from "../../../lib/internal/quest/sessions/records-seen.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { laneShaped, tailOf } from "../../../lib/internal/room/lane.ts";
import {
	type AsideKeeping,
	asideGoes,
	asideKept,
	GOES_MARK,
	givenBack,
	QUIET_FOR_MS,
} from "../../../lib/internal/room/lane-aside.ts";
import { noRoomAt } from "../../../lib/internal/room/lane-aside-disk.ts";
import { workKept } from "../../../lib/internal/room/lane-aside-work.ts";
import {
	askedBackAt,
	askedBackKept,
} from "../../../lib/internal/room/lane-asked-back.ts";
import { laneGoes } from "../../../lib/internal/room/lane-goes.ts";
import {
	missedKept,
	missedLines,
} from "../../../lib/internal/room/lane-missed.ts";
import { newestWrite } from "../../../lib/internal/room/lane-unrecorded.ts";
import { nodeSpeaksFor } from "../../../lib/internal/room/lane-unrecorded-node.ts";
import {
	heldNow,
	heldUnread,
	type LeftRead,
	leftHere,
	loggedIds,
	mountedUnder,
	sizing,
} from "../../../lib/internal/room/lanes-here.ts";
import type { LaneJudged } from "../../../lib/internal/room/lanes-listed.ts";
import {
	type Named,
	namedFrom,
} from "../../../lib/internal/room/lanes-named.ts";
import {
	asideSettled,
	type LanesPassAsk,
	lanesLine,
	lanesPass,
} from "../../../lib/internal/room/lanes-pass.ts";
import { wouldLines } from "../../../lib/internal/room/lanes-pass-unrecorded.ts";
import { roomLayout, roomWork } from "../../../lib/internal/room/layout.ts";
import { roomShared } from "../../../lib/internal/room/place.ts";
import { recordedTrees } from "../../../lib/internal/work-records.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { storesOf, whyQuestsUnread } from "../claims.ts";
import { questsRootNow } from "../config.ts";
import { elseStoodIn, machineHere } from "../verbs/tree-stood-in.ts";
import {
	ASIDE,
	ASKED_BACK,
	KEPT,
	keptHere,
	OVER_ASIDE,
} from "./lanes-kept-go.ts";
import {
	type NodeSight,
	nodeAnswers,
	nodeKnows,
	nodeSays,
	sayTo,
} from "./lanes-node.ts";

/** The argument that asks the sweeper for this pass alone, in place of a sweep. */
const LANES_FLAG = "--session-folders";

/** The same, asking it only to list. */
const LIST_ONLY = `${LANES_FLAG}=list`;

/** The argument that asks the sweeper to give a folder set aside back, its name after it. */
const BACK_FLAG = `${LANES_FLAG}-back=`;

/** The list's file, beside the sweep's log. */
const LIST = "sweep-lanes.txt";

/** The file that keeps which sessions were told of which folders, beside the list. */
const TOLD = "sweep-lanes-told.json";

/** The file that keeps what a pass read and said of each folder no record speaks for, beside the list. */
const UNRECORDED = "sweep-lanes-unrecorded.json";

/** The file that keeps each folder set aside as one no record spoke for that a session asked back. */
const MISSED = "sweep-lanes-missed.json";

/** How long one git of a capture may take, and one git of a keep may read and write nothing. */
const GIT_PATIENCE_MS = 120_000;

/** The lock one pass holds, in the room's work folder, so two never move the same folder. */
const PASS_LOCK = ".lanes-pass.lock";

/** How a line opens that says a pass failed, for its runner's exit. */
const LANES_FAILED = "session folders: the pass failed";

/** What a run's pass is asked with. */
export interface LanesSweptAsking {
	readonly env: NodeJS.ProcessEnv;
	/** Whether the person is on a call now; nothing where it can't be asked. */
	readonly onCall: () => Promise<boolean | undefined>;
	/** That the pass only lists, taking no folder and telling no session. */
	readonly listOnly?: boolean;
	/** The tree sweep's check of how a node's word was asked for (`lanes-node.ts`). */
	readonly frees?: NodeSight["frees"];
}

/**
 * Where a run named apart from its account keeps its state, by `env`;
 * nothing where it keeps it in its account's own home. A run that
 * names a home or a state folder of its own (a test, a load check)
 * reads none of the machine's sessions' records, so it would list
 * every folder under the room's trees as nobody's and count the bytes
 * of each: it keeps apart from them.
 */
export function stateApart(
	env: NodeJS.ProcessEnv,
	accountsHome: string = userInfo().homedir,
): string | undefined {
	const home = env.HOME || accountsHome;
	const state = resolve(env.XDG_STATE_HOME || join(home, ".local", "state"));
	return state === join(accountsHome, ".local", "state") ? undefined : state;
}

/**
 * Whether `args` ask the sweeper for this pass alone, and whether only
 * to list; nothing where they ask for a sweep.
 */
export function lanesAsked(
	args: readonly string[],
): { readonly listOnly: boolean } | undefined {
	if (args.includes(LIST_ONLY)) return { listOnly: true };
	return args.includes(LANES_FLAG) ? { listOnly: false } : undefined;
}

/** What the reading of the records reads, this machine's own unless a test says. */
export interface NamedSight {
	/** Why every realm may not be named, or nothing. */
	readonly unlisted?: () => string | undefined;
	/** The session records this machine holds; every realm's by default. */
	readonly records?: () => Promise<RecordsRead> | RecordsRead;
	/** The folder this realm keeps its hyphae's records in. */
	readonly questsRoot?: () => Promise<string>;
	/** The sessions that asked for each folder back, or why they can't be read. */
	readonly askedBack?: () => ReadonlyMap<string, readonly string[]> | string;
}

/**
 * The sessions this machine's records name for `folders`, read whole
 * or not at all: why not, where a realm, a record or a hypha couldn't
 * be read.
 */
export async function sessionsNamed(
	folders: readonly string[],
	sight: NamedSight = {},
): Promise<Named | string> {
	const unlisted = (sight.unlisted ?? (() => whyRealmsUnlisted("state")))();
	if (unlisted !== undefined) {
		return `the realms this machine keeps sessions for couldn't all be named (${unlisted})`;
	}
	const read = await (
		sight.records ??
		(() =>
			readRecordsSeen(
				everyRealmsDir("state", "quest-workflow").map((of) =>
					join(of, "sessions"),
				),
			))
	)();
	if (read.unreadAt !== Number.NEGATIVE_INFINITY) {
		return "a session's record on this machine couldn't be read, and it may name any folder; mending or removing that file lifts this";
	}
	const questsRoot = await (sight.questsRoot ?? questsRootNow)();
	const unseen = whyQuestsUnread(questsRoot);
	if (unseen !== undefined) return unseen;
	const back = (
		sight.askedBack ?? (() => askedBackAt(join(stateDir("work"), ASKED_BACK)))
	)();
	if (typeof back === "string") return back;
	const hyphae = storesOf(questsRoot).flatMap((store) =>
		[...discoverQuests(store).index.quests.values()].map(({ dir, doc }) => ({
			id: doc.frontMatter.id,
			dir,
			sealed: isSealedStatus(doc.frontMatter.status),
			sessions: doc.frontMatter.sessions,
		})),
	);
	const records = read.seen.map(({ record }) => record);
	return namedFrom(folders, { hyphae, records, back });
}

/** Why something stands at `path` by this machine's records, processes and mounts, read strictly. */
async function stoodIn(path: string): Promise<string | undefined> {
	return (await elseStoodIn(path, machineHere()))?.why ?? mountedUnder(path);
}

/**
 * Removes `name` from where it was moved aside, leaving a mark beside
 * it while it goes: a removal cut short is then finished by the next
 * pass, and a folder with no mark is one no line said goes.
 */
function removeMarked(aside: string, name: string): void {
	const mark = join(aside, `${name}${GOES_MARK}`);
	writeFileSync(
		mark,
		"its capture is kept and its hypha's Journey says it goes\n",
	);
	removeNamedIn(aside, name, undefined, { evenReadOnly: true });
	rmSync(mark, { force: true });
}

/** When a folder set aside goes, as the line that it was set aside says it. */
const GOES_ONCE = `once this machine's sweep has counted ${QUIET_FOR_MS / (24 * 60 * 60 * 1000)} days, one a calendar day at most and none while the machine doesn't run, in which a pass of its found nothing standing in it and no living session asked for it back, and has kept whole, on the same disk, what each repository in it holds that no remote has (its commits and stash as a bundle, its uncommitted changes as a patch); it stays aside past them where that can't be kept or read back`;

/** How a living session asks for the folder `name` back, in a sentence. */
const backSaid = (name: string): string =>
	`A living session gets it back whole where it stood by running the sweeper of the harness that machine runs, \`scripts/pi-sweep.ts ${BACK_FLAG}${name}\`, on that machine in a command that can write the room's work folder, its own PI_SESSION_ID saying who asks; the folder then stays while that session lives.`;

/** What {@link unrecordedHere} is given of the pass it reads for. */
export interface UnrecordedHere {
	readonly sight: NodeSight;
	/** The room's folder of trees, and the place folders are set aside in. */
	readonly trees: string;
	readonly place: string;
	readonly machine: string;
	/** The records as this pass read them, or nothing where it read none whole. */
	readonly named: () => Named | undefined;
	/** The record a folder's line is written in. */
	readonly record: (lane: LaneJudged) => string | undefined;
	/** The folder of the work tool's tree records; this machine's own where left out. */
	readonly treeRecords?: string;
	/** The folder pi keeps each session's log in; this account's own where left out. */
	readonly logs?: string;
	/** What says whether a session left this machine alive; this machine's own where left out. */
	readonly left?: LeftRead;
}

/**
 * What a pass reads of this machine to set aside a folder no record
 * speaks for (`lib/internal/room/lane-unrecorded.ts`): the node by
 * its reader, who stands in a folder read strictly, the tree
 * records read whole, and the folder's own writes by a walk. Each
 * reading that wasn't made throws, which keeps the folder. The tree
 * records, the sessions the node lists, those this machine keeps a
 * log of and the hyphae whose handovers say who left it are read
 * once a pass, the same for every folder.
 */
export function unrecordedHere(
	at: UnrecordedHere,
): NonNullable<LanesPassAsk["unrecorded"]> {
	const { sight } = at;
	let known: ReturnType<typeof nodeKnows> | undefined;
	let held: ReturnType<typeof heldNow> | undefined;
	let logged: ReturnType<typeof loggedIds> | undefined;
	const left = leftHere(at.left);
	const read = (): Named => {
		const named = at.named();
		if (named === undefined) {
			throw new Error("this pass read no session's record whole");
		}
		return named;
	};
	return {
		knownAt: join(stateDir("work"), UNRECORDED),
		nodeAnswers: () => nodeAnswers(sight),
		trees: at.trees,
		place: at.place,
		machine: at.machine,
		record: at.record,
		standsIn: stoodIn,
		held: () => {
			held ??= heldNow(at.treeRecords);
			return held;
		},
		spokenUnder: (folder) => read().under.get(folder),
		nodeSpeaks: async (folder, own) => {
			const below = read().below.get(folder) ?? [];
			logged ??= loggedIds(at.logs);
			return nodeSpeaksFor(
				folder,
				{ own, below, logged: await logged, left },
				{
					knows: () => {
						known ??= nodeKnows(sight);
						return known;
					},
					says: (ids) => nodeSays(sight, ids),
				},
			);
		},
		newest: (folder, since, moved) =>
			newestWrite(folder, { since, ...(moved ? { moved } : {}) }),
		journal: appendJourneyByPath,
		goes: GOES_ONCE,
		back: backSaid,
		now: Date.now,
	};
}

/** A pass over `trees` as this machine reads itself, its folders in the room's `work` folder. */
function askHere(
	room: NonNullable<ReturnType<typeof roomShared>>,
	work: string,
	asking: LanesSweptAsking,
): LanesPassAsk {
	const { env } = asking;
	const sight: NodeSight = {
		env,
		...(asking.frees === undefined ? {} : { frees: asking.frees }),
	};
	const machine = thisMachine();
	const aside = join(work, ASIDE);
	const over = join(work, OVER_ASIDE);
	let named: Named | undefined;
	const english = { env: { LC_ALL: "C" }, timeoutMs: GIT_PATIENCE_MS };
	const exec = ownSettingsAsideOnRoom(
		gitInEnglish(spawnExec(english), spawnExec({ timeoutMs: GIT_PATIENCE_MS })),
		room,
	);
	// A keep has no bound on its commits, where a capture's bundle has
	// one, so the clock of a keep's git bounds a stall and not the run.
	const working = { ...english, whileWorking: true };
	const keeping: AsideKeeping = {
		place: over,
		work: (folder, note) =>
			workKept(
				{
					exec: ownSettingsAsideOnRoom(
						gitInEnglish(
							spawnExec(working),
							spawnExec({ timeoutMs: GIT_PATIENCE_MS, whileWorking: true }),
						),
						room,
					),
					// The door's git reads a settings file by its path, in no repository.
					inNone: spawnExec({ ...working, cwd: "/" }),
					kept: join(work, KEPT),
					room: (more) => noRoomAt(join(work, KEPT), more),
				},
				folder,
				note,
			),
		journal: appendJourneyByPath,
		now: Date.now,
	};
	/** The record a folder's capture is kept in: its own hypha's, else one of its sessions'. */
	const recordFor = (lane: LaneJudged): string | undefined => {
		const [tag] = basename(lane.folder).split("-");
		const records = named?.records ?? new Map<string, string>();
		const own = [...records].find(([id]) =>
			id.toLowerCase().endsWith(`-${tag}`),
		);
		if (own !== undefined) return own[1];
		for (const { id } of lane.sessions) {
			for (const hypha of named?.hyphaeOf.get(id) ?? []) {
				const record = records.get(hypha.id);
				if (record !== undefined) return record;
			}
		}
		return undefined;
	};
	return {
		trees: room.trees,
		listAt: join(stateDir("work"), LIST),
		toldAt: join(stateDir("work"), TOLD),
		machine,
		sessions: async (folders) => {
			const read = await sessionsNamed(folders);
			if (typeof read === "string") return read;
			named = read;
			return read.beganIn;
		},
		node: (ids) => nodeSays(sight, ids),
		busy: (folders) => busyAmong(folders),
		standsIn: stoodIn,
		measured: sizing(),
		unrecorded: unrecordedHere({
			sight,
			trees: room.trees,
			place: over,
			machine,
			named: () => named,
			record: recordFor,
		}),
		asides: {
			place: over,
			keeps: (row) => asideKept(keeping, row),
			goes: (row) =>
				asideGoes({ ...keeping, standsIn: stoodIn, remove: removeMarked }, row),
			kept: keptHere(room.trees, work),
		},
		take: async (lane) => {
			const unread = heldUnread();
			if (unread !== undefined) {
				return { kind: "stays", why: unread, said: false };
			}
			const tail = tailOf(basename(lane.folder));
			const madeFor =
				lane.sessions.find((one) => tailOf(one.id) === tail) ??
				lane.sessions[0];
			return laneGoes({
				exec,
				folder: lane.folder,
				session: madeFor?.id ?? "",
				trees: room.trees,
				aside,
				made: (folder) => laneShaped(basename(folder)),
				record: recordFor(lane),
				ended: `this machine's sweep found that every session that began in it ended: ${lane.sessions.map((one) => `${one.id}, since ${one.by}`).join("; ")}`,
				machine,
				standsIn: stoodIn,
				held: () => recordedTrees(),
				remove: removeMarked,
				staysUnsaid: true,
				overAside: {
					place: over,
					goes: GOES_ONCE,
					back: backSaid,
					...(lane.bytes === undefined ? {} : { bytes: lane.bytes }),
					...(lane.more === true ? { more: true } : {}),
				},
			});
		},
		// A pass asked only to list says nothing to any session either.
		say: async (address, text) =>
			asking.listOnly
				? "it was asked only to list"
				: sayTo({ env }, address, text),
		standsDown: async () => {
			if (asking.listOnly) return "it was asked only to list";
			const armed = armedAct(env, Date.now());
			if (armed !== undefined) return `this machine stands down for ${armed}`;
			return (await asking.onCall()) ? "the person is on a call" : undefined;
		},
	};
}

/**
 * A pass that may take, made under the lock in the room's `work`
 * folder, and its lines: what a pass cut short left in `aside`,
 * settled unless this one stands down, then its line of counts. One
 * line, with nothing listed or moved, where another pass holds the
 * lock; a lock whose holder has ended is taken over.
 */
export async function passAlone(
	work: string,
	aside: string,
	ask: LanesPassAsk,
): Promise<string[]> {
	mkdirSync(work, { recursive: true });
	const held = removalLock(join(work, PASS_LOCK));
	if (held === undefined) {
		return [
			`session folders: none listed: another pass over ${ask.trees} runs now, and two never move the same folder; a pass after that one ends lists them`,
		];
	}
	try {
		const down = await ask.standsDown();
		const settled = down === undefined ? asideSettled(aside, ask.trees) : [];
		return [...settled, ...passSaid(await lanesPass(ask))];
	} finally {
		held.end();
	}
}

/**
 * A pass asked only to list, made under no lock, and its lines. Its
 * reading of the folders no record speaks for is told it holds
 * none, so it writes nothing of them beside its list, which a pass
 * that holds the lock may be writing.
 */
export async function passListing(ask: LanesPassAsk): Promise<string[]> {
	const { unrecorded } = ask;
	const unlocked =
		unrecorded === undefined
			? ask
			: { ...ask, unrecorded: { ...unrecorded, unlocked: true as const } };
	return passSaid(await lanesPass(unlocked));
}

/** A pass's own line of counts, then a line for each folder it would set aside and didn't. */
const passSaid = (passed: Awaited<ReturnType<typeof lanesPass>>): string[] => [
	lanesLine(passed),
	...wouldLines(passed),
];

/**
 * One pass over the session folders under this machine's trees, and
 * the lines it gives the sweeper's journal: what a pass cut short
 * left, settled, then the pass's own line of counts, naming its list,
 * a line for each folder no record speaks for that it would set
 * aside and didn't, and one for each such folder a session asked back.
 * A pass asked only to list, and one that stands down, settles
 * nothing; one that would take while another runs says so and does
 * nothing. No line off a cloud machine, and one saying why it listed
 * none from a run that keeps its state apart from its account's. It
 * never rejects; a line opening with `LANES_FAILED` says it failed.
 */
export async function lanesPassLines(
	asking: LanesSweptAsking,
): Promise<string[]> {
	const lines: string[] = [];
	try {
		const room = roomShared();
		if (room === undefined) return [];
		const apart = stateApart(asking.env);
		if (apart !== undefined) {
			return [
				`session folders: none listed: this run keeps its state in ${apart}, not in its account's own home, so it reads no record of the machine's sessions; a run with HOME and XDG_STATE_HOME as the account has them lists them`,
			];
		}
		const work = roomWork(roomLayout());
		const ask = askHere(room, work, asking);
		const missed = () => missedLines(join(stateDir("work"), MISSED));
		if (asking.listOnly) {
			lines.push(...(await passListing(ask)), ...missed());
			return lines;
		}
		lines.push(...(await passAlone(work, join(work, ASIDE), ask)), ...missed());
	} catch (error) {
		lines.push(
			`${LANES_FAILED}, and took nothing more (${oneLine(messageOf(error))}); a pass after this one asks afresh`,
		);
	}
	return lines;
}

/**
 * What a run of the sweeper asked with `args` for something of the
 * session folders alone makes in a sweep's place, answering its
 * exit: a folder given back, the pass, or the pass only listing.
 * Nothing where they ask for a sweep.
 */
export function lanesAlone(
	args: readonly string[],
	asking: (listOnly: boolean) => LanesSweptAsking,
	tell: (line: string) => void,
): Promise<number> | undefined {
	const back = laneBackAsked(args);
	if (back !== undefined) return laneBackTold(asking(false), back, tell);
	const alone = lanesAsked(args);
	return alone === undefined
		? undefined
		: lanesTold(asking(alone.listOnly), tell);
}

/** The name of the folder `args` ask the sweeper to give back, or nothing where they ask for none. */
export function laneBackAsked(args: readonly string[]): string | undefined {
	return args.find((one) => one.startsWith(BACK_FLAG))?.slice(BACK_FLAG.length);
}

/** What giving a folder back reads of its machine. */
export interface LaneBackAsking {
	/** The room's work folder, where the pass's lock and the folders set aside lie. */
	readonly work: string;
	/** The room's folder of trees. */
	readonly trees: string;
	/** The file that keeps which sessions asked for which folders back. */
	readonly backAt: string;
	/** The folder's name, as it stood under the trees. */
	readonly name: string;
	/** The session asking. */
	readonly asker: string;
	/** How the node says the sessions asked of stand, or why its word isn't read. */
	readonly node: LanesPassAsk["node"];
	readonly journal?: (record: string, line: string) => boolean;
	/**
	 * The file that keeps each folder set aside as one no record spoke
	 * for that a session asked back; none is kept where left out.
	 */
	readonly missedAt?: string;
	readonly now?: () => number;
}

/**
 * Gives the folder `name` back to where its note says it stood, for
 * a session the node says runs or is parked, under the lock a pass
 * holds; who asked is kept first, so the next pass reads the asker
 * as the folder's session. Answers whether it was given back and the
 * line that says so, or why not. It never rejects.
 */
export async function laneBack(
	asking: LaneBackAsking,
): Promise<{ readonly given: boolean; readonly line: string }> {
	const { work, trees, backAt, name, asker } = asking;
	const not = (why: string) => ({
		given: false,
		line: `session folders: ${name} wasn't given back: ${why}`,
	});
	let held: ReturnType<typeof removalLock>;
	try {
		mkdirSync(work, { recursive: true });
		held = removalLock(join(work, PASS_LOCK));
	} catch (error) {
		return not(
			`this command can't write ${work} (${oneLine(messageOf(error))}); a command that can write it gives the folder back`,
		);
	}
	if (held === undefined) {
		return not(
			`a pass over ${trees} runs now, and it may be moving that folder; asking again once it ends gives it back`,
		);
	}
	try {
		const stood = join(trees, name);
		const back = await givenBack({
			place: join(work, OVER_ASIDE),
			trees,
			name,
			asker,
			lives: async (session) => {
				if (session === "") return "PI_SESSION_ID names none";
				const said = await asking.node([session]);
				if (typeof said === "string") return said;
				const stands = said.get(session);
				if (stands === "runs" || stands === "parked") return undefined;
				return stands === "ended" || stands === "carried"
					? `the node says it ${stands === "ended" ? "ended here" : "was carried to another machine"}`
					: "the node doesn't say it runs or is parked";
			},
			// A file that doesn't read refuses: it may name other folders' living askers.
			asked: (session) => askedBackKept(backAt, stood, session),
			journal: asking.journal ?? appendJourneyByPath,
		});
		if ("why" in back) return not(back.why);
		const line = `session folders: ${back.back} is given back whole to session ${asker}, from where it was set aside on ${back.note.movedAt}; it stays while that session lives`;
		if (back.note.unrecorded !== true) return { given: true, line };
		const missed =
			asking.missedAt === undefined
				? "its asker named no file for it"
				: missedKept(asking.missedAt, {
						folder: back.back,
						asker,
						movedAt: back.note.movedAt,
						backAt: new Date((asking.now ?? Date.now)()).toISOString(),
					});
		return {
			given: true,
			line: `${line}. It was set aside as a folder no record spoke for, so a record of a living session was missed${missed === undefined ? ", which this machine's sweep says at each pass while the folder stands" : `; that couldn't be kept for the sweep to say (${missed})`}`,
		};
	} catch (error) {
		return not(oneLine(messageOf(error)));
	} finally {
		held.end();
	}
}

/**
 * Gives the folder `name` back on this machine for the session `env`
 * names, telling the line that says what came of it, and answers its
 * runner's exit: 0 where it was given back, else 1.
 */
async function laneBackTold(
	asking: LanesSweptAsking,
	name: string,
	tell: (line: string) => void,
): Promise<number> {
	const { env } = asking;
	const room = roomShared();
	if (room === undefined) {
		tell(
			`session folders: ${name} wasn't given back: this machine is no cloud machine, and no folder is set aside on it`,
		);
		return 1;
	}
	const { given, line } = await laneBack({
		work: roomWork(roomLayout()),
		trees: room.trees,
		backAt: join(stateDir("work"), ASKED_BACK),
		missedAt: join(stateDir("work"), MISSED),
		name,
		asker: env.PI_SESSION_ID ?? "",
		node: (ids) =>
			nodeSays(
				{ env, ...(asking.frees === undefined ? {} : { frees: asking.frees }) },
				ids,
			),
	});
	tell(line);
	return given ? 0 : 1;
}

/**
 * Makes one pass, telling each of its lines as the pass ends, and
 * answers its runner's exit: 1 where a line says it failed, else 0.
 */
export async function lanesTold(
	asking: LanesSweptAsking,
	tell: (line: string) => void,
): Promise<number> {
	const lines = await lanesPassLines(asking);
	for (const line of lines) tell(line);
	return lines.some((line) => line.startsWith(LANES_FAILED)) ? 1 : 0;
}
