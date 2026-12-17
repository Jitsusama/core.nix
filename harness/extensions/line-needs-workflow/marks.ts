/**
 * What a session asks its machine's node of a line: whether the node
 * holds its mark as typed at a pi's own terminal
 * (lib/mesh/typed-mark.ts).
 *
 * The session a line is typed to says it typed first, where its own
 * terminal's input gave it the line and never otherwise, and then asks
 * of it as any reader would, before a model is asked anything: what
 * the node answers is what stands, not that the session said so. The
 * session a carried line reaches asks only where the line was typed on
 * this machine, since a node answers from its own memory and asks no
 * other machine; a line typed elsewhere is kept as that, apart from
 * one the node was asked of and doesn't vouch for.
 *
 * Only the line's sum, its session and a time are said: no word of the
 * line reaches a node. The machine's count is given the line's keyed
 * name in the sum's place (`lib/internal/firings/line-ref.ts`), as
 * the judge's and the need's rows are. Nothing here throws, and
 * nothing waits past the patience a node is given: a node that says
 * nothing doesn't vouch.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import type { Held } from "../../lib/internal/firings/kept.ts";
import { LINE_MARK } from "../../lib/internal/firings/line-need.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { NODE_PATIENCE_MS, nodeSocket } from "../../lib/mesh/node.ts";
import {
	askWasTypedAt,
	findTypedSayer,
	sayTypedAt,
	type TypedAnswer,
	type TypedSayer,
	type Vouch,
	vouchFor,
	type WasTypedAnswer,
} from "../../lib/mesh/typed-mark.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";

/** The machine's node, as a line's road reaches it. */
export interface NodeDoor {
	/** Say a line typed, where this session's own pi may. */
	readonly say: TypedSayer;
	/** Ask whether the node holds a session's mark of a sum. */
	ask(asked: {
		readonly sha: string;
		readonly session: string;
	}): Promise<WasTypedAnswer>;
	/** Say a holding to the machine's count. */
	count(row: Held): void;
	/** This machine, as a carried line names the one it was typed on. */
	readonly machine: string;
	now(): number;
}

/** A line as the session it was typed to read it. */
export interface TypedHere {
	readonly session: string;
	readonly sha: string;
	/** Its name in the machine's count: its keyed sum. */
	readonly ref: string;
	/** When pi read it, in milliseconds since the epoch. */
	readonly at: number;
	/** Whether pi's own terminal's input gave it. */
	readonly terminal: boolean;
}

/**
 * The node's word of `line`, typed to this session: said typed first
 * where its terminal gave it, at the node's time of hearing and so
 * never before the line, then asked of, and counted by its keyed name.
 */
export async function typedVouch(
	line: TypedHere,
	node: NodeDoor,
): Promise<Vouch> {
	const { session, sha } = line;
	const said = line.terminal
		? await node.say({ session, sha, at: node.now() })
		: undefined;
	const answer = await node.ask({ sha, session });
	// Where the node took no `Typed` and so holds no mark, why it took
	// none is the reason worth keeping.
	const refused =
		answer.kind === "unmarked" && said !== undefined && said.kind !== "taken";
	const vouch = vouchFor(refused ? said : answer, line);
	node.count({
		at: new Date(node.now()).toISOString(),
		mechanism: LINE_MARK,
		fired: vouch.kind === "marked" ? 1 : 0,
		session,
		ref: line.ref,
		...(vouch.kind === "unvouched" && { why: vouch.why }),
	});
	return vouch;
}

/** A carried line as its need names it. */
export interface CarriedHere {
	readonly session: string;
	readonly sha: string;
	/** When it was typed, as an ISO time. */
	readonly at: string;
	/** The machine it was typed on. */
	readonly machine: string;
}

/**
 * What is kept of a line typed on another machine than `here`, with no
 * node asked, or nothing where it was typed here.
 */
export function typedElsewhere(
	line: Pick<CarriedHere, "machine">,
	here: string,
): Vouch | undefined {
	return line.machine === here
		? undefined
		: { kind: "elsewhere", machine: line.machine };
}

/**
 * The node's word of `line`, carried to this session by a need: asked
 * only where the line was typed on this machine, and said typed by
 * nobody here.
 */
export async function carriedVouch(
	line: CarriedHere,
	node: Pick<NodeDoor, "ask" | "machine">,
): Promise<Vouch> {
	const elsewhere = typedElsewhere(line, node.machine);
	if (elsewhere !== undefined) return elsewhere;
	const { session, sha } = line;
	return vouchFor(await node.ask({ sha, session }), {
		session,
		at: Date.parse(line.at),
	});
}

/** `asking`, or no node reached once a node's patience has run out. */
function within(asking: Promise<TypedAnswer>): Promise<TypedAnswer> {
	let timer: NodeJS.Timeout | undefined;
	const late = new Promise<TypedAnswer>((resolve) => {
		timer = setTimeout(() => resolve({ kind: "unreached" }), NODE_PATIENCE_MS);
	});
	return Promise.race([asking, late]).finally(() => clearTimeout(timer));
}

/**
 * This machine's node for a session with the environment `env`: where
 * the machine names a worker socket, a line is said typed on the
 * connection the session's worker link holds its presence on, found
 * over `bus`, and asked of at that socket; anywhere else, both at the
 * node's own socket, each on a connection of its own.
 */
export function nodeDoor(
	env: NodeJS.ProcessEnv,
	bus: Pick<EventBus, "emit">,
	count: NodeDoor["count"],
): NodeDoor {
	const worker = workerSocket(env);
	return {
		say: async (said) => {
			if (worker === undefined) return sayTypedAt(nodeSocket(env), said);
			const link = findTypedSayer(bus);
			return link === undefined ? { kind: "unreached" } : within(link(said));
		},
		ask: (asked) => askWasTypedAt(worker ?? nodeSocket(env), asked),
		count,
		machine: thisMachine(env),
		now: Date.now,
	};
}
