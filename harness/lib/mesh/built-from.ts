/**
 * What each machine is built from, as a mycelium node says it in its
 * answer to `Machines`: the commit its system was built from, and the
 * moment the machine first ran a system of that commit.
 *
 * Joel, 16 December: «every time i try we make tiny progress and then
 * burn tokens on not delivering anything». A merge is not delivery: a
 * change is his once a machine he works at runs it. A machine whose
 * configuration says the commit it was built from tells its node, and
 * the node tells every machine, so any session can ask which commit
 * that is. Until this was read, a session's own reading counted every
 * landing as «not known as reached» (own-record.ts).
 *
 * Only a machine that says so is listed: a machine made to run
 * sessions says the commit its sessions start under instead, which is
 * no machine the person works at, and most say neither. One that a
 * provider made is left out though it says a build, since «reached»
 * is held against the machines the person works at (FZ9MFJ, 16
 * December): how far the made machines are behind is another count,
 * and no cell can act on it. It is the
 * system's commit and no more: a tool an account installs for itself
 * may be a build of another commit.
 */

import { isMachineName } from "../internal/machine/machine.ts";
import { isRecord } from "../internal/record.ts";
import { askAt, nodeSocket } from "./node.ts";
import { workerSocket } from "./worker-socket.ts";

/** How long a node is waited on for what its machines are built from. */
const BUILT_PATIENCE_MS = 5_000;

/** A commit as a node says one: git's forty or sixty-four of hex. */
const COMMIT = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

/** One commit of the harness that sessions living on a machine run. */
export interface CodeRun {
	/** The commit the code was built from, whole. */
	readonly commit: string;
	/** When the first of them loaded it, in milliseconds. */
	readonly loaded: number;
}

/** A machine that says what it is built from. */
export interface BuiltFrom {
	readonly machine: string;
	/** The commit its system was built from, whole. */
	readonly commit: string;
	/** When it first ran a system of that commit, in milliseconds. */
	readonly since: number;
	/**
	 * The harness code its living sessions run, which no node says and
	 * a reader of presences adds (code-run.ts): missing where none of
	 * them says a commit.
	 */
	readonly code?: readonly CodeRun[];
}

/**
 * The machines in a node's `Machines` answer that say what they are
 * built from, in the order it names them. A machine with no such word,
 * or one whose commit or moment is not shaped as one, is left out: an
 * answer is another machine's word, and nothing here is guessed from
 * half of one.
 */
export function builtFromIn(line: string): BuiltFrom[] {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Not an answer this reader knows: no machine says anything.
		return [];
	}
	const machines =
		isRecord(reply) && isRecord(reply.Ok) ? reply.Ok.Machines : undefined;
	if (!Array.isArray(machines)) return [];
	return machines.flatMap((machine: unknown) => {
		if (!isRecord(machine) || !isMachineName(machine.name)) return [];
		if (machine.made_by !== undefined && machine.made_by !== null) return [];
		const built = machine.built_from;
		if (!isRecord(built)) return [];
		const { commit, since } = built;
		if (typeof commit !== "string" || !COMMIT.test(commit)) return [];
		if (typeof since !== "number" || !Number.isSafeInteger(since)) return [];
		if (since <= 0) return [];
		return [{ machine: machine.name, commit, since: since * 1000 }];
	});
}

/**
 * The socket this machine's node answers `Machines` at: the worker
 * socket where the machine names one, as a machine made to run
 * sessions does, since a session there reaches its node no other way;
 * else the node's own.
 */
export function machinesSocket(
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	return workerSocket(env) ?? nodeSocket(env);
}

/**
 * The machines of the realm that say what they are built from, as the
 * node at `socket` tells them; nothing when no node answers, which is
 * not the same as a node that names none.
 */
export async function builtFromAt(
	socket: string | undefined = machinesSocket(),
	patience: number = BUILT_PATIENCE_MS,
): Promise<BuiltFrom[] | undefined> {
	const line = await askAt(socket, "Machines", patience);
	return line === undefined ? undefined : builtFromIn(line);
}
