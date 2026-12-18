/**
 * How this machine's nodes say sessions stand, for the sweep's pass
 * over session folders (`lanes-swept.ts`) and its pass over the trees
 * of hyphae nobody will come back to (`trees/ended-trees-swept.ts`), and the
 * line the first says to a living session.
 *
 * A node's `ended` lets a folder go, and its answering at all lets a
 * hypha's tree go, so its word is held to what the tree
 * sweep holds a word that frees a tree to
 * (`extensions/work-integration/node-word-frees.ts`):
 *
 * - It is said by the reader the system's own profile holds. One found
 *   on the search path isn't run for it: a folder on that path may be
 *   a session's to write, and the sweeper runs outside every fence.
 * - It is asked at sockets a node alone serves, every worker socket
 *   the machine laid among them, found though the environment names
 *   no realm, as a sweep the machine's timer runs has none
 *   (`lib/mesh/nodes-asked.ts`). The runner hands that check in as
 *   `frees`, since extensions don't import each other; with none
 *   handed in no word lets anything go.
 * - An end counts only by the rules its node noted it by: all of
 *   `own`, `seen` and `leaving`, or, where sessions run as another
 *   account, both `seat` and `spoke`. An end by fewer, or by none, as
 *   a node older than the rules notes one, reads as `unknown`, and the
 *   harness's own records decide.
 *
 * A folder no record speaks for is set aside only on a pass whose
 * node answered (`lib/internal/room/lane-unrecorded.ts`). Where the
 * records name no session to ask it of, it is asked of an id no
 * session bears ({@link nodeAnswers}), by the same reader at the
 * same sockets under the same check, so an answer says the node
 * was read and nothing else. And since such a folder's own session
 * is one no record names, the node is asked for every session it
 * knows ({@link nodeKnows}), so the pass can ask it how those whose
 * ids end as the folder's name does stand.
 *
 * A session asked of is named by an id of a session's shape, and the
 * ids follow `--`, so a record can't hand the reader an option. An
 * answer is taken whole or not at all; every failure is said in words
 * for the list, and leaves every folder not known.
 */

import { type Exec, spawnExec } from "../../../lib/core/exec/index.ts";
import {
	type Standing,
	standingsTogether,
} from "../../../lib/core/work/node-stands.ts";
import { WORKER_SOCKET_FOLDER } from "../../../lib/internal/fence/fence-worker-socket.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import type { NodeKnown } from "../../../lib/internal/room/lane-unrecorded-node.ts";
import { nodeSockets } from "../../../lib/mesh/node.ts";
import { realmSaid, socketsToAsk } from "../../../lib/mesh/nodes-asked.ts";
import {
	nodesMycelium,
	systemsMycelium,
} from "../../../lib/mesh/nodes-program.ts";

/** The label the node says a line of this pass under. */
const PROGRAM = "tree-sweep";

/** How long the node's reader has to answer or to send. */
const NODE_PATIENCE_MS = 20_000;

/** How many sessions the node's reader is asked of at once, its own most. */
const ASKED_AT_ONCE = 256;

/** The words a node says a session stands by. */
const STANDINGS: readonly Standing[] = [
	"runs",
	"parked",
	"carried",
	"ended",
	"unknown",
];

/** The rules a node that watched a session leave notes its end by. */
const WATCHED_LEAVING: readonly string[] = ["own", "seen", "leaving"];

/** The same, of a session run as another account. */
const SEATED_LEAVING: readonly string[] = ["seat", "spoke"];

/** A session's id, as a start gives one. */
const SESSION_ID =
	/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Whether `id` is of a session's id's shape, so a node may be asked of it. */
export const isSessionId = (id: string): boolean => SESSION_ID.test(id);

/** An id of a session's shape that no session bears: a start makes none in its first millisecond. */
const NO_SESSION = "00000000-0000-7000-8000-000000000000";

/** How a node's word was asked for, as the check handed in reads it. */
export interface WordAskedOf {
	readonly reader: string | undefined;
	readonly sockets: readonly string[];
	readonly own: readonly string[];
}

/** What the asking reads of the machine; each left out is the machine's own. */
export interface NodeSight {
	readonly env: NodeJS.ProcessEnv;
	/**
	 * Why a word asked so lets nothing go, or nothing where it may: the
	 * tree sweep's own check. Left out, no word lets anything go.
	 */
	readonly frees?: (asked: WordAskedOf) => string | undefined;
	/** The system's own reader, or nothing where its profile holds none. */
	readonly reader?: () => string | undefined;
	/** The folder the machine lays worker sockets in. */
	readonly workers?: string;
	readonly exec?: Exec;
}

/** The first line of what a program said as it failed. */
const firstLine = (text: string): string =>
	(text.trim().split("\n")[0] ?? "").slice(0, 160);

/**
 * The socket to ask each realm's node this machine runs at: its worker
 * socket, else its own, and each worker socket the machine laid
 * besides.
 */
export function socketsHere(
	sight: Pick<NodeSight, "env" | "workers">,
): string[] {
	return socketsToAsk(
		nodeSockets(sight.env),
		sight.workers ?? WORKER_SOCKET_FOLDER,
	);
}

/** Whether `by` holds every rule of one of the two ways a node watches a session leave. */
function endedByRules(by: unknown): boolean {
	if (!Array.isArray(by)) return false;
	return [WATCHED_LEAVING, SEATED_LEAVING].some((rules) =>
		rules.every((rule) => by.includes(rule)),
	);
}

/**
 * How a node's entry says a session stands: its word, an end its node
 * noted by fewer rules than a purge needs read as `unknown`. Nothing
 * where it stands by no word known here.
 */
export function standingSaid(entry: unknown): Standing | undefined {
	const word = isRecord(entry) ? entry.is : undefined;
	const standing = STANDINGS.find((one) => one === word);
	if (standing !== "ended") return standing;
	return isRecord(entry) && endedByRules(entry.by) ? "ended" : "unknown";
}

/**
 * How one node says each of `ids` stands, or why its answer isn't
 * read; `realm` is the words that tell the reader the socket's realm.
 */
async function standsAt(
	exec: Exec,
	reader: string,
	socket: string,
	realm: readonly string[],
	ids: readonly string[],
): Promise<Map<string, Standing> | string> {
	const stands = new Map<string, Standing>();
	for (let from = 0; from < ids.length; from += ASKED_AT_ONCE) {
		const asked = ids.slice(from, from + ASKED_AT_ONCE);
		const ran = await exec(reader, [
			"stands",
			"--socket",
			socket,
			...realm,
			"-o",
			"json",
			"--",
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
			const standing = standingSaid(said[id]);
			if (standing === undefined) {
				return `the node at ${socket} says session ${id} stands by no word known here`;
			}
			stands.set(id, standing);
		}
	}
	return stands;
}

/**
 * How every realm's node here says each of `ids` stands, the most said
 * of each, or why no word of theirs is read.
 */
export async function nodeSays(
	sight: NodeSight,
	ids: readonly string[],
): Promise<Map<string, Standing> | string> {
	const odd = ids.find((id) => !SESSION_ID.test(id));
	if (odd !== undefined) {
		return `a record names a session by ${JSON.stringify(odd.slice(0, 60))}, which is no session's id, so the node was asked of none; mending that record lifts this`;
	}
	const reader = (sight.reader ?? systemsMycelium)();
	if (reader === undefined) {
		return "the system's own profile holds no node's reader this account may run, and one on the search path isn't asked whether a session ended";
	}
	const sockets = socketsHere(sight);
	if (sockets.length === 0) {
		return "no node's socket stands on this machine, so none could be asked how its sessions stand";
	}
	const frees =
		sight.frees ??
		(() => "its runner handed in no check of how the node is asked");
	const unsound = frees({ reader, sockets, own: nodeSockets(sight.env) });
	if (unsound !== undefined) {
		return `the node's word lets nothing go here: ${unsound}`;
	}
	const exec = sight.exec ?? spawnExec({ timeoutMs: NODE_PATIENCE_MS });
	const answers: Map<string, Standing>[] = [];
	const workers = sight.workers ?? WORKER_SOCKET_FOLDER;
	for (const socket of sockets) {
		const realm = realmSaid(sight.env, socket, workers);
		const said = await standsAt(exec, reader, socket, realm, ids);
		if (typeof said === "string") return said;
		answers.push(said);
	}
	return standingsTogether(answers);
}

/**
 * Why this machine's nodes didn't each answer an ask just now, or
 * nothing where every one did: each is asked how a session nobody
 * bears stands, as {@link nodeSays} asks of any, and an answer that
 * says nothing of it is no answer.
 */
export async function nodeAnswers(
	sight: NodeSight,
): Promise<string | undefined> {
	const said = await nodeSays(sight, [NO_SESSION]);
	return typeof said === "string" ? said : undefined;
}

/**
 * The sessions of a session's shape that a node's answer lists,
 * each with whether it lists it as ended, or nothing where it lists
 * none readably. Only the state `ended` is one, and never where the
 * session's presence says parked: the node holds a session parked
 * between turns, its process gone, as ended too, on whatever
 * machine, and that one lives (`lib/mesh/liveness.ts`). Any other
 * state, or none, is a session it doesn't say ended.
 */
function sessionsListed(stdout: string): NodeKnown[] | undefined {
	let said: unknown;
	try {
		said = JSON.parse(stdout);
	} catch {
		// Not the reader's answer: nothing of it is read.
		return undefined;
	}
	const ok = isRecord(said) ? said.Ok : undefined;
	const sessions = isRecord(ok) ? ok.Sessions : undefined;
	if (!Array.isArray(sessions)) return undefined;
	const listed: NodeKnown[] = [];
	for (const one of sessions) {
		const id = isRecord(one) ? one.id : undefined;
		if (!isRecord(one) || typeof id !== "string") return undefined;
		// One of another shape is no session a start made a folder for.
		if (SESSION_ID.test(id)) {
			const presence = isRecord(one.presence) ? one.presence.state : undefined;
			listed.push({
				id,
				ended: one.state === "ended" && presence !== "parked",
			});
		}
	}
	return listed;
}

/**
 * Every session this machine's nodes know of, on whatever machine,
 * as ended only where every node that lists it lists it so, or why
 * they couldn't all be read: asked by the reader
 * {@link nodeSays} asks, at the same sockets, under the same check
 * of its runner's. A list that left a session out would leave it
 * unasked of, so it is held to what a word that lets a folder go
 * is: a pass reads it to find the sessions no record here names,
 * and asks how each stands by {@link nodeSays}.
 */
export async function nodeKnows(
	sight: NodeSight,
): Promise<NodeKnown[] | string> {
	const reader = (sight.reader ?? systemsMycelium)();
	if (reader === undefined) {
		return "the system's own profile holds no node's reader this account may run, so the node wasn't asked which sessions it knows";
	}
	const sockets = socketsHere(sight);
	if (sockets.length === 0) {
		return "no node's socket stands on this machine, so none could be asked which sessions it knows";
	}
	const frees =
		sight.frees ??
		(() => "its runner handed in no check of how the node is asked");
	const unsound = frees({ reader, sockets, own: nodeSockets(sight.env) });
	if (unsound !== undefined) {
		return `the node's list of sessions lets no folder go here: ${unsound}`;
	}
	const exec = sight.exec ?? spawnExec({ timeoutMs: NODE_PATIENCE_MS });
	const workers = sight.workers ?? WORKER_SOCKET_FOLDER;
	const known = new Map<string, boolean>();
	for (const socket of sockets) {
		const realm = realmSaid(sight.env, socket, workers);
		const ran = await exec(reader, [
			"sessions",
			"--socket",
			socket,
			...realm,
			"-o",
			"json",
		]);
		if (ran.code !== 0) {
			return `the node at ${socket} didn't say which sessions it knows (exit ${ran.code}): ${firstLine(ran.stderr)}`;
		}
		const listed = sessionsListed(ran.stdout);
		if (listed === undefined) {
			return `the node at ${socket} answered what isn't read here of which sessions it knows`;
		}
		for (const { id, ended } of listed) {
			known.set(id, ended && (known.get(id) ?? true));
		}
	}
	return [...known].map(([id, ended]) => ({ id, ended }));
}

/**
 * Says `text` to the session at `address` under this pass's label; why
 * it wasn't said, or nothing. A line only tells, so the search path's
 * reader may say it where the system's profile holds none.
 */
export async function sayTo(
	sight: NodeSight,
	address: string,
	text: string,
): Promise<string | undefined> {
	const [socket] = socketsHere(sight);
	if (socket === undefined) return "no node's socket stands on this machine";
	const reader =
		(sight.reader ?? systemsMycelium)() ?? nodesMycelium(sight.env);
	const exec = sight.exec ?? spawnExec({ timeoutMs: NODE_PATIENCE_MS });
	const ran = await exec(reader, [
		"send",
		"--socket",
		socket,
		...realmSaid(sight.env, socket, sight.workers ?? WORKER_SOCKET_FOLDER),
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
