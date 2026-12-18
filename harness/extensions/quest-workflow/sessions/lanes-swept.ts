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
 * how each stands by its reader, at each realm's socket. A record
 * that can't be read, a realm or a hypha left out, and a node that
 * doesn't answer every session asked of each leave every folder not
 * known for that pass.
 *
 * A folder's capture is kept in the record of the hypha it was named
 * for, else of a hypha that names one of its sessions; with neither
 * kept on this machine the folder stays, said in the list.
 *
 * Nothing here runs off a cloud machine: where this machine is no
 * room it says no line.
 */

import { existsSync, rmSync, writeFileSync } from "node:fs";
import { userInfo } from "node:os";
import { basename, join, resolve } from "node:path";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { busyAmong } from "../../../lib/core/work/busy-among.ts";
import {
	type Standing,
	standingsTogether,
} from "../../../lib/core/work/node-stands.ts";
import {
	bytesOf,
	entriesUnder,
} from "../../../lib/core/work/set-aside/folders.ts";
import { armedAct } from "../../../lib/core/work/sweep-armed.ts";
import { gitInEnglish } from "../../../lib/internal/carry/git-english.ts";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { ownSettingsAsideOnRoom } from "../../../lib/internal/carry/room-git.ts";
import { WORKER_SOCKET_FOLDER } from "../../../lib/internal/fence/fence-worker-socket.ts";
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
import { isRecord } from "../../../lib/internal/record.ts";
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
import { systemProgram } from "../../../lib/internal/sandbox/system-program.ts";
import { recordedTrees } from "../../../lib/internal/work-records.ts";
import { nodeSockets } from "../../../lib/mesh/node.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { storesOf, whyQuestsUnread } from "../claims.ts";
import { questsRootNow } from "../config.ts";
import { elseStoodIn, machineHere } from "../verbs/tree-stood-in.ts";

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

/** The label the node says a line of this pass under. */
const PROGRAM = "tree-sweep";

/** How long one git of a capture may take. */
const GIT_PATIENCE_MS = 120_000;

/** How long the node's reader has to answer or to send. */
const NODE_PATIENCE_MS = 20_000;

/** How many sessions the node's reader is asked of at once, its own most. */
const ASKED_AT_ONCE = 256;

/** How long one folder's bytes are counted for, and all of them together. */
const FOLDER_SIZED_MS = 20_000;
const ALL_SIZED_MS = 4 * 60_000;

/** The words a node says a session stands by. */
const STANDINGS: readonly Standing[] = [
	"runs",
	"parked",
	"carried",
	"ended",
	"unknown",
];

/** What a run's pass is asked with. */
export interface LanesSweptAsking {
	readonly env: NodeJS.ProcessEnv;
	/** Whether the person is on a call now; nothing where it can't be asked. */
	readonly onCall: () => Promise<boolean | undefined>;
	/** That the pass only lists, taking no folder and telling no session. */
	readonly listOnly?: boolean;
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
		own.set(record.sessionId, record.closedAt === undefined ? "open" : closed);
		began(record.cwd, record.sessionId);
		began(record.ranIn, record.sessionId);
	}
	const known = new Set([...named.hyphaeOf.keys(), ...own.keys()]);
	const byTail = new Map(
		folders.map((folder) => [tailOf(basename(folder)), folder]),
	);
	for (const id of known) began(byTail.get(tailOf(id)), id);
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

/** The socket to ask each realm's node this machine runs at: its worker socket, else its own. */
function socketsHere(env: NodeJS.ProcessEnv): string[] {
	return nodeSockets(env).flatMap((own) => {
		const worker = `${basename(own, ".sock")}-worker.sock`;
		return [join(WORKER_SOCKET_FOLDER, worker), own]
			.filter((socket) => existsSync(socket))
			.slice(0, 1);
	});
}

/** The node's reader: the system's own where it holds one, else the search path's. */
const reader = (): string => systemProgram("mycelium") ?? "mycelium";

/** The first line of what a program said as it failed. */
const firstLine = (text: string): string =>
	(text.trim().split("\n")[0] ?? "").slice(0, 160);

/** How one node says each of `ids` stands, or why its answer isn't read. */
async function standsAt(
	socket: string,
	ids: readonly string[],
): Promise<Map<string, Standing> | string> {
	const exec = spawnExec({ timeoutMs: NODE_PATIENCE_MS });
	const stands = new Map<string, Standing>();
	for (let from = 0; from < ids.length; from += ASKED_AT_ONCE) {
		const asked = ids.slice(from, from + ASKED_AT_ONCE);
		const ran = await exec(reader(), [
			"stands",
			"--socket",
			socket,
			"-o",
			"json",
			...asked,
		]);
		if (ran.code !== 0) {
			return `the node at ${socket} didn't say how sessions stand (exit ${ran.code}): ${firstLine(ran.stderr)}`;
		}
		let said: unknown;
		try {
			said = JSON.parse(ran.stdout);
		} catch {
			// Not the reader's answer: nothing of it is read.
			said = undefined;
		}
		if (!isRecord(said)) {
			return `the node at ${socket} answered what isn't read here of how sessions stand`;
		}
		for (const id of asked) {
			const entry = said[id];
			const word = isRecord(entry) ? entry.is : undefined;
			const standing = STANDINGS.find((one) => one === word);
			if (standing === undefined) {
				return `the node at ${socket} says session ${id} stands by no word known here`;
			}
			stands.set(id, standing);
		}
	}
	return stands;
}

/** How every realm's node here says each of `ids` stands, the most said of each, or why not. */
async function nodeSays(
	env: NodeJS.ProcessEnv,
	ids: readonly string[],
): Promise<Map<string, Standing> | string> {
	const sockets = socketsHere(env);
	if (sockets.length === 0) {
		return "no node's socket stands on this machine, so none could be asked how its sessions stand";
	}
	const answers: Map<string, Standing>[] = [];
	for (const socket of sockets) {
		const said = await standsAt(socket, ids);
		if (typeof said === "string") return said;
		answers.push(said);
	}
	return standingsTogether(answers);
}

/** Says `text` to the session at `address` under this pass's label; why it wasn't said, or nothing. */
async function sayTo(
	env: NodeJS.ProcessEnv,
	address: string,
	text: string,
): Promise<string | undefined> {
	const [socket] = socketsHere(env);
	if (socket === undefined) return "no node's socket stands on this machine";
	const ran = await spawnExec({ timeoutMs: NODE_PATIENCE_MS })(reader(), [
		"send",
		"--socket",
		socket,
		"--program",
		PROGRAM,
		"--intent",
		"fyi",
		"--text",
		text,
		`@${address}`,
	]);
	return ran.code === 0
		? undefined
		: `the node didn't take the line (exit ${ran.code}): ${firstLine(ran.stderr)}`;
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

/** Why something stands at `path` by this machine's records and processes, read strictly. */
async function stoodIn(path: string): Promise<string | undefined> {
	return (await elseStoodIn(path, machineHere()))?.why;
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
		node: (ids) => nodeSays(env, ids),
		busy: (folders) => busyAmong(folders),
		standsIn: stoodIn,
		measured: sizing(),
		take: (lane) =>
			laneGoes({
				exec,
				folder: lane.folder,
				session: lane.sessions[0]?.id ?? "",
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
			}),
		// A pass asked only to list says nothing to any session either.
		say: async (address, text) =>
			asking.listOnly ? "it was asked only to list" : sayTo(env, address, text),
		standsDown: async () => {
			if (asking.listOnly) return "it was asked only to list";
			const armed = armedAct(env, Date.now());
			if (armed !== undefined) return `this machine stands down for ${armed}`;
			return (await asking.onCall()) ? "the person is on a call" : undefined;
		},
	};
}

/**
 * One pass over the session folders under this machine's trees, and
 * the lines it gives the sweeper's journal: what a pass cut short
 * left, settled, then the pass's own line of counts, naming its list.
 * No line off a cloud machine, and one saying why it listed none from
 * a run that keeps its state apart from its account's. It never
 * rejects.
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
		const aside = join(roomWork(roomLayout()), ASIDE);
		lines.push(...asideSettled(aside, room.trees));
		lines.push(lanesLine(await lanesPass(askHere(room, aside, asking))));
	} catch (error) {
		lines.push(
			`session folders: the pass failed, and took nothing more (${oneLine(messageOf(error))}); a pass after this one asks afresh`,
		);
	}
	return lines;
}
