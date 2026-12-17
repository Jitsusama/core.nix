/**
 * What the mesh holds of a session's flow, asked over pi's bus so the
 * asker imports none of the extension that knows: the address the
 * session signs with, the cells live on its mission, those on its own
 * hypha, whether its asker ended, who answered remains it put, how
 * many questions are open either way, how many waits it names and
 * whether it is paused.
 *
 * A session's flow reading (lib/mesh/own-flow.ts) is counted by the
 * extension that keeps its strip, and the cells on its mission are
 * known to the one that keeps its peer. Whoever keeps the peer fills
 * the ask before `emit` returns. An ask nobody fills names no cell,
 * and a reading with no cell to sign its line is not said.
 */

/** Asked on the bus; the payload is an {@link OwnFlowAsk}. */
export const OWN_FLOW_ASK = "session:own-fallow-ask:v1";

/** What {@link OWN_FLOW_ASK} carries, filled by whoever keeps the peer. */
export interface OwnFlowAsk {
	/** The session asking about itself. */
	readonly session: string;
	/** The cell its quest's record names as asker, where it names one. */
	readonly asker?: string;
	/** Remains it put and to whom, where it asks who answered them. */
	readonly remains?: OwnRemains;
	/** The cells live on its own hypha, by address. */
	twins?: string[];
	/** Whether the asker named has ended, as its presence says. */
	askerEnded?: boolean;
	/** The cell among those the remains were put to that answered them. */
	taken?: string;
	/** The address it signs with. */
	cell?: string;
	/** The cells live on its mission, by address, nearest first. */
	web?: string[];
	/** How many questions put to it are unanswered. */
	questions?: number;
	/** How many questions it put that nobody has answered. */
	asked?: number;
	/** How many waits it names that have not lapsed. */
	waits?: number;
	/** Whether it is paused, by its person or a cell's steer. */
	paused?: boolean;
}

/** Remains a session put: their message's id and the cells put to. */
export interface OwnRemains {
	readonly id: string;
	readonly to: readonly string[];
}

/** Whether a payload is an {@link OwnFlowAsk}. */
export function isOwnFlowAsk(data: unknown): data is OwnFlowAsk {
	return (
		typeof data === "object" &&
		data !== null &&
		"session" in data &&
		typeof data.session === "string"
	);
}

/** What the mesh said of a session's flow, whole. */
export interface OwnFlowSaid {
	readonly cell: string;
	readonly web: readonly string[];
	readonly twins: readonly string[];
	readonly askerEnded: boolean;
	/** Who answered the remains asked of, where a cell did. */
	readonly taken?: string;
	readonly questions: number;
	readonly asked: number;
	readonly waits: number;
	readonly paused: boolean;
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A count as it was filled in, or none where it is no count. */
const counted = (value: unknown): number =>
	typeof value === "number" && Number.isSafeInteger(value) && value > 0
		? value
		: 0;

/**
 * Ask the bus what the mesh holds of the flow of `session`, whose
 * record names `asker` and which put `remains`: nothing where nobody
 * that keeps its peer answered with the address it signs with.
 */
export function askOwnFlow(
	bus: Bus,
	session: string,
	asker?: string,
	remains?: OwnRemains,
): OwnFlowSaid | undefined {
	const ask: OwnFlowAsk = {
		session,
		...(asker === undefined ? {} : { asker }),
		...(remains === undefined ? {} : { remains }),
	};
	const addresses = (value: unknown): string[] =>
		Array.isArray(value)
			? value.filter((address) => typeof address === "string")
			: [];
	bus.emit(OWN_FLOW_ASK, ask);
	if (typeof ask.cell !== "string" || ask.cell === "") return undefined;
	return {
		cell: ask.cell,
		web: addresses(ask.web),
		twins: addresses(ask.twins),
		askerEnded: ask.askerEnded === true,
		...(typeof ask.taken === "string" && ask.taken !== ""
			? { taken: ask.taken }
			: {}),
		questions: counted(ask.questions),
		asked: counted(ask.asked),
		waits: counted(ask.waits),
		paused: ask.paused === true,
	};
}
