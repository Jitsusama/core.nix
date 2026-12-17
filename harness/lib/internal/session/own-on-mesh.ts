/**
 * What the mesh holds of a session itself, asked over pi's bus so the
 * asker imports none of the extension that knows: the address the
 * session signs with, who asked each question put to it that it has
 * not answered, how many waits it names, and what asked something of
 * it in the last hour.
 *
 * A session's own reading (lib/mesh/own-reading.ts) counts these beside
 * its quest's record, and the extension that says the reading is not
 * the one that keeps the peer. Whoever keeps the peer fills the ask
 * before `emit` returns. An ask nobody fills names no cell, and a
 * reading with no cell to sign its line is not said.
 */

/** Asked on the bus; the payload is an {@link OwnOnMeshAsk}. */
export const OWN_ON_MESH_ASK = "session:own-on-mesh-ask:v1";

/** What {@link OWN_ON_MESH_ASK} carries, filled by whoever keeps the peer. */
export interface OwnOnMeshAsk {
	/** The session asking about itself. */
	readonly session: string;
	/** The address it signs with. */
	cell?: string;
	/** Who asked each question put to it and unanswered, oldest first. */
	unanswered?: string[];
	/** How many waits it names that have not lapsed. */
	waits?: number;
	/**
	 * The questions and findings put to it by address in the last hour,
	 * and how many cells put them.
	 */
	sought?: { count: number; by: number };
}

/** Whether a payload is an {@link OwnOnMeshAsk}. */
export function isOwnOnMeshAsk(data: unknown): data is OwnOnMeshAsk {
	return (
		typeof data === "object" &&
		data !== null &&
		"session" in data &&
		typeof data.session === "string"
	);
}

/** What the mesh said of a session, whole. */
export interface OwnOnMeshSaid {
	readonly cell: string;
	readonly unanswered: readonly string[];
	readonly waits: number;
	/** Nothing where whoever keeps the peer counted none. */
	readonly sought: { readonly count: number; readonly by: number } | undefined;
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/**
 * Ask the bus what the mesh holds of `session`: nothing where nobody
 * that keeps its peer answered with the address it signs with.
 */
export function askOwnOnMesh(
	bus: Bus,
	session: string,
): OwnOnMeshSaid | undefined {
	const ask: OwnOnMeshAsk = { session };
	bus.emit(OWN_ON_MESH_ASK, ask);
	if (typeof ask.cell !== "string" || ask.cell === "") return undefined;
	const sought: unknown = ask.sought;
	const counted =
		typeof sought === "object" &&
		sought !== null &&
		"count" in sought &&
		"by" in sought &&
		typeof sought.count === "number" &&
		typeof sought.by === "number"
			? { count: sought.count, by: sought.by }
			: undefined;
	return {
		cell: ask.cell,
		unanswered: Array.isArray(ask.unanswered)
			? ask.unanswered.filter((from) => typeof from === "string")
			: [],
		waits: typeof ask.waits === "number" ? ask.waits : 0,
		sought: counted,
	};
}
