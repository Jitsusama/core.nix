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
 * the mesh (`lib/internal/room/lane.ts`). The node is asked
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
 * A pass that takes holds a lock in the room's work folder, so a
 * second run at once does nothing; one asked only to list holds none
 * and moves nothing, what a pass cut short left included. A folder a
 * mount lies in, and any folder while the records of who holds which
 * tree can't be read, stays.
 *
 * Nothing here runs off a cloud machine: where this machine is no
 * room it says no line.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { userInfo } from "node:os";
import { basename, join, resolve } from "node:path";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { busyAmong } from "../../../lib/core/work/busy-among.ts";
import {
	bytesOf,
	entriesUnder,
} from "../../../lib/core/work/set-aside/folders.ts";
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
import {
	type RecordsRead,
	readRecordsSeen,
} from "../../../lib/internal/quest/sessions/records-seen.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { laneShaped } from "../../../lib/internal/room/lane.ts";
import { laneGoes } from "../../../lib/internal/room/lane-goes.ts";
import type {
	HarnessSaid,
	LaneJudged,
} from "../../../lib/internal/room/lanes-listed.ts";
import {
	asideSettled,
	GOES_MARK,
	type LanesPassAsk,
	lanesLine,
	lanesPass,
	type SessionNamed,
} from "../../../lib/internal/room/lanes-pass.ts";
import { roomLayout, roomWork } from "../../../lib/internal/room/layout.ts";
import { roomShared } from "../../../lib/internal/room/place.ts";
import {
	recordedTrees,
	treeRecordDir,
} from "../../../lib/internal/work-records.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { storesOf, whyQuestsUnread } from "../claims.ts";
import { questsRootNow } from "../config.ts";
import { elseStoodIn, machineHere } from "../verbs/tree-stood-in.ts";
import { type NodeSight, nodeSays, sayTo } from "./lanes-node.ts";

/** The argument that asks the sweeper for this pass alone, in place of a sweep. */
const LANES_FLAG = "--session-folders";

/** The same, asking it only to list. */
const LIST_ONLY = `${LANES_FLAG}=list`;

/** The folder, in the room's work folder, that a folder is moved into before it is taken. */
const ASIDE = ".lanes-ended";

/** The list's file, beside the sweep's log. */
const LIST = "sweep-lanes.txt";

/** The file that keeps which sessions were told of which folders, beside the list. */
const TOLD = "sweep-lanes-told.json";

/** How long one git of a capture may take. */
const GIT_PATIENCE_MS = 120_000;

/** How long one folder's bytes are counted for, and all of them together. */
const FOLDER_SIZED_MS = 20_000;
const ALL_SIZED_MS = 4 * 60_000;

/** The lock one pass holds, in the room's work folder, so two never move the same folder. */
const PASS_LOCK = ".lanes-pass.lock";

/** How a line opens that says a pass failed, for its runner's exit. */
const LANES_FAILED = "session folders: the pass failed";

/** How a session's own record says it stands, the least living first. */
const BY_LIFE: readonly HarnessSaid["record"][] = ["closed", "parked", "open"];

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
}

/** What this machine's records say of sessions and the folders they began in. */
export interface Named {
	/** The sessions that began in each folder asked of. */
	readonly beganIn: Map<string, SessionNamed[]>;
	/** Where each hypha's record is kept, by its id. */
	readonly records: Map<string, string>;
	/** The hyphae that name each session. */
	readonly hyphaeOf: Map<string, { id: string; sealed: boolean }[]>;
}

/** The eight characters a session's id, or a lane's name, ends in. */
const tailOf = (name: string): string =>
	name.replace(/-/g, "").slice(-8).toLowerCase();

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
	const ids = new Map<string, Set<string>>();
	const began = (folder: string | undefined, id: string) => {
		if (folder === undefined || !folders.includes(folder)) return;
		ids.set(folder, (ids.get(folder) ?? new Set()).add(id));
	};
	const named: Named = {
		beganIn: new Map(),
		records: new Map(),
		hyphaeOf: new Map(),
	};
	for (const store of storesOf(questsRoot)) {
		for (const { dir, doc } of discoverQuests(store).index.quests.values()) {
			const { id, status, sessions } = doc.frontMatter;
			named.records.set(id, dir);
			for (const session of sessions) {
				const of = named.hyphaeOf.get(session.id) ?? [];
				of.push({ id, sealed: isSealedStatus(status) });
				named.hyphaeOf.set(session.id, of);
				began(session.cwd, session.id);
			}
		}
	}
	const own = new Map<string, HarnessSaid["record"]>();
	for (const { record } of read.seen) {
		const closed = record.endReason === "parked" ? "parked" : "closed";
		const said = record.closedAt === undefined ? "open" : closed;
		const before = own.get(record.sessionId);
		const livelier = BY_LIFE.indexOf(before) > BY_LIFE.indexOf(said);
		own.set(record.sessionId, livelier ? before : said);
		began(record.cwd, record.sessionId);
		began(record.ranIn, record.sessionId);
	}
	const known = new Set([...named.hyphaeOf.keys(), ...own.keys()]);
	for (const folder of folders) {
		const tail = tailOf(basename(folder));
		for (const id of known) if (tailOf(id) === tail) began(folder, id);
	}
	for (const [folder, of] of ids) {
		named.beganIn.set(
			folder,
			[...of].sort().map((id) => {
				const record = own.get(id);
				const hyphae = named.hyphaeOf.get(id) ?? [];
				return {
					id,
					harness: { hyphae, ...(record === undefined ? {} : { record }) },
				};
			}),
		);
	}
	return named;
}

/** Counts each folder's bytes for a while, and all of them for a while longer. */
function sizing(now: () => number = Date.now): LanesPassAsk["measured"] {
	const until = now() + ALL_SIZED_MS;
	return async (folder) => {
		const stop = Math.min(until, now() + FOLDER_SIZED_MS);
		let bytes = 0;
		try {
			for await (const entry of entriesUnder(folder)) {
				bytes += bytesOf(entry.seen);
				if (now() > stop) return { bytes, more: true };
			}
		} catch {
			// What couldn't be read is there all the same.
			return { bytes, more: true };
		}
		return { bytes, more: false };
	};
}

/**
 * Why a mount lies at or under `path`, by this process's own table of
 * mounts, or why that couldn't be read; nothing where none does. A
 * take would walk into what is mounted and empty it.
 */
export function mountedUnder(
	path: string,
	table: () => string = () => readFileSync("/proc/self/mountinfo", "utf8"),
): string | undefined {
	let text: string;
	try {
		text = table();
	} catch (error) {
		return `this machine's mounts couldn't be read (${oneLine(messageOf(error))}), so whether one lies in it isn't known`;
	}
	for (const line of text.split("\n")) {
		const point = (line.split(" ")[4] ?? "").replace(
			/\\([0-7]{3})/g,
			(_, octal: string) => String.fromCharCode(Number.parseInt(octal, 8)),
		);
		if (point === path || point.startsWith(`${path}/`)) {
			return `a mount lies in it at ${point}, which a take would empty`;
		}
	}
	return undefined;
}

/**
 * Why the records of who holds which tree can't be read now, or
 * nothing. Unread, they would name nobody holding a tree in a folder.
 */
export function heldUnread(dir: string = treeRecordDir()): string | undefined {
	try {
		readdirSync(dir);
		return undefined;
	} catch (error) {
		const gone =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		if (gone) return undefined;
		return `the tree records in ${dir} couldn't be read (${oneLine(messageOf(error))}), so who holds a tree in it isn't known`;
	}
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

/** A pass over `trees` as this machine reads itself. */
function askHere(
	room: NonNullable<ReturnType<typeof roomShared>>,
	aside: string,
	asking: LanesSweptAsking,
): LanesPassAsk {
	const { env } = asking;
	const machine = thisMachine();
	let named: Named | undefined;
	const exec = ownSettingsAsideOnRoom(
		gitInEnglish(
			spawnExec({ env: { LC_ALL: "C" }, timeoutMs: GIT_PATIENCE_MS }),
			spawnExec({ timeoutMs: GIT_PATIENCE_MS }),
		),
		room,
	);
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
		node: (ids) =>
			nodeSays(
				{ env, ...(asking.frees === undefined ? {} : { frees: asking.frees }) },
				ids,
			),
		busy: (folders) => busyAmong(folders),
		standsIn: stoodIn,
		measured: sizing(),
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
		return [...settled, lanesLine(await lanesPass(ask))];
	} finally {
		held.end();
	}
}

/**
 * One pass over the session folders under this machine's trees, and
 * the lines it gives the sweeper's journal: what a pass cut short
 * left, settled, then the pass's own line of counts, naming its list.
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
		const aside = join(work, ASIDE);
		const ask = askHere(room, aside, asking);
		if (asking.listOnly) {
			lines.push(lanesLine(await lanesPass(ask)));
			return lines;
		}
		lines.push(...(await passAlone(work, aside, ask)));
	} catch (error) {
		lines.push(
			`${LANES_FAILED}, and took nothing more (${oneLine(messageOf(error))}); a pass after this one asks afresh`,
		);
	}
	return lines;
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
