/**
 * A session that was carried asks the machine it left to let go the
 * trees its carry left there, and reads what that machine says became
 * of each.
 *
 * A carried session's trees stay on the machine it left until that
 * machine's node settles the carry, a day on, and for good where the
 * node kept no word that the session arrived. The session knows its
 * carry is done, and only the machine it left can judge and remove
 * what stands there. So it asks its own machine's node `Settle`,
 * naming that machine and, for one tree, its whole path there; the
 * node asks the other over their link, and that machine judges by its
 * own records alone (mycelium's protocol, A Session Asks the Machine
 * It Left to Settle).
 *
 * The node proves which session asks from the connection, so the ask
 * names none and is the first line of a connection of its own. It is
 * made once: a settling begun runs to its end there whether or not
 * its answer comes, so silence says nothing was learned, never that
 * nothing was let go.
 */

import { isRecord } from "../internal/record.ts";
import { hearAt, nodeSocket } from "./node.ts";
import { NOTHING_SHOWN, shownLines } from "./shown-line.ts";
import { workerSocket } from "./worker-socket.ts";

/**
 * How long this machine's node has to answer: it waits two minutes on
 * the machine asked, which may take that long to remove a large tree,
 * and says so itself where none comes. The half minute over is for
 * that word to arrive, so the node's own account is what is read.
 */
export const SETTLE_PATIENCE_MS = 150_000;

/** The most characters quoted of a refusal, which a node cuts to 480. */
const MOST_REFUSAL = 600;

/** The most characters quoted of an answer this harness can't read. */
const MOST_UNREAD = 200;

/**
 * What a node from before this ask says of it, as of any line it
 * can't read: its own parser's words, from their start, at the worker
 * socket or its own. A refusal another machine wrote opens with that
 * machine, so one that only holds these words is not read as this
 * node's.
 */
const FROM_BEFORE =
	/^(?:not an ask of the worker socket|not a request): unknown variant `Settle`/u;

/** The most characters kept of a row's path, which names one tree. */
const MOST_PATH = 400;

/** The most kept of what a row says was done, a word or two. */
const MOST_DID = 40;

/** The most kept of a row's why, which that machine's node cuts to 240. */
const MOST_WHY = 240;

/** What the session asks: the machine it left, and one tree there or every one. */
export interface SettleThere {
	/** The machine the session was carried from. */
	readonly machine: string;
	/** The one tree to let go, by its whole path there; left out, every tree. */
	readonly tree?: string | undefined;
}

/**
 * What the machine asked says became of one tree or one scratch
 * folder, each word cleaned and cut for quoting: another machine wrote
 * them.
 */
export interface SettledRow {
	readonly path: string;
	/** In that machine's words: `let go`, `gone`, `stays`, `kept`, `listed`. */
	readonly did: string;
	readonly why?: string;
}

/** What asking came to. */
export type SettledThere =
	| {
			readonly kind: "settled";
			readonly trees: readonly SettledRow[];
			readonly scratch: readonly SettledRow[];
			/** How many trees that machine let go, by its own count. */
			readonly let: number;
			/** How many rows it sent that show no path or nothing done. */
			readonly unread: number;
	  }
	/** Refused, in the words of the node or the machine that refused. */
	| { readonly kind: "refused"; readonly why: string }
	/** This machine's node is from before the ask, and asked nobody. */
	| { readonly kind: "before" }
	/** Answered in words this harness can't read, quoted as they show. */
	| { readonly kind: "unread"; readonly text: string }
	/**
	 * The node took the ask and said nothing, in the time given or
	 * hanging up first: the settling may run yet.
	 */
	| { readonly kind: "silent"; readonly hungUp: boolean }
	/** The ask was stopped, after the node took it (`sent`) or before. */
	| { readonly kind: "stopped"; readonly sent: boolean }
	/** No node took the ask, so no machine was asked. */
	| { readonly kind: "unreached" };

/** `said` as it shows on one line, cut to `most`; none where it isn't text. */
function shown(said: unknown, most: number): string {
	return typeof said === "string" ? shownLines(said, most) : "";
}

/**
 * The rows among `said` that show a path and what became of it, and
 * how many show neither: a row left out is counted, so a tree it may
 * have spoken of is never read as no tree.
 */
function rowsIn(said: unknown): { rows: SettledRow[]; unread: number } {
	if (!Array.isArray(said)) return { rows: [], unread: 0 };
	const rows = said.flatMap((row: unknown): SettledRow[] => {
		if (!isRecord(row)) return [];
		const path = shown(row.path, MOST_PATH);
		const did = shown(row.did, MOST_DID);
		if (!path || !did) return [];
		const why = shown(row.why, MOST_WHY);
		return [why ? { path, did, why } : { path, did }];
	});
	return { rows, unread: said.length - rows.length };
}

/** A node's one line in answer to `Settle`, read. */
export function settledFrom(line: string): SettledThere {
	const unread: SettledThere = {
		kind: "unread",
		text: shownLines(line, MOST_UNREAD) || NOTHING_SHOWN,
	};
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Not a line of the node's socket, so it is quoted as it shows.
		return unread;
	}
	if (!isRecord(reply)) return unread;
	if (typeof reply.Err === "string") {
		if (FROM_BEFORE.test(reply.Err)) return { kind: "before" };
		const why = shownLines(reply.Err, MOST_REFUSAL) || NOTHING_SHOWN;
		return { kind: "refused", why };
	}
	const settled = isRecord(reply.Ok) ? reply.Ok.Settled : undefined;
	if (!isRecord(settled) || !Array.isArray(settled.trees)) return unread;
	const let_ = settled.let;
	if (typeof let_ !== "number" || !Number.isSafeInteger(let_) || let_ < 0) {
		return unread;
	}
	const trees = rowsIn(settled.trees);
	const scratch = rowsIn(settled.scratch);
	return {
		kind: "settled",
		trees: trees.rows,
		scratch: scratch.rows,
		let: let_,
		unread: trees.unread + scratch.unread,
	};
}

/**
 * The socket a session asks its machine's node at: the worker socket
 * where the machine names one, since a session there reaches its node
 * no other way; else the node's own.
 */
export function settleSocket(
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	return workerSocket(env) ?? nodeSocket(env);
}

/**
 * Asks the node at `socket` once, and reads what it came to. A
 * `signal` that stops ends the wait at once, said as stopped and
 * never as a node that took too long.
 */
export async function settleAskedAt(
	socket: string | undefined,
	asked: SettleThere,
	patience: number = SETTLE_PATIENCE_MS,
	signal?: AbortSignal,
): Promise<SettledThere> {
	const { machine, tree } = asked;
	const request = {
		Settle: tree === undefined ? { machine } : { machine, tree },
	};
	const heard = await hearAt(socket, request, patience, signal);
	if (heard.kind === "answered") return settledFrom(heard.line);
	const sent = heard.kind === "silent";
	if (signal?.aborted) return { kind: "stopped", sent };
	return sent
		? { kind: "silent", hungUp: heard.hungUp }
		: { kind: "unreached" };
}
