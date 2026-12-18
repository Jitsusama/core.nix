/**
 * What went wrong with the connection a tool's call rode, read from the
 * failure's codes, and the words a session is given for it.
 *
 * Node's fetch says every network failure as `TypeError: fetch failed`
 * and keeps the reason on a cause beneath it, so a session handed the
 * message alone learned nothing: five calls in a row answered only
 * "fetch failed" while their machine had no connection left to open.
 * The kind is read from a code, never from a message, whose wording is
 * the runtime's to change.
 *
 * Each kind also says whether the call can have reached its server.
 * Where the connection never opened it was never sent, so asking again
 * repeats nothing; where an open connection was lost it may have been,
 * and only a call that reads is safe to ask twice (`asked-again.ts`).
 */

/** How the connection under a tool's call failed. */
export interface ConnectionFault {
	/** What happened to the connection. */
	kind: "timed-out-opening" | "refused" | "unresolved" | "unreachable" | "cut";
	/** The code that said so. */
	code: string;
	/** Whether the call can have reached the server before the fault. */
	sent: "never" | "maybe";
}

type Kind = ConnectionFault["kind"];

/**
 * Codes only a connection that isn't open yet can give, by their kind. A
 * map, as the next is, since a failure's code is whatever text it carries:
 * read from a plain object, one that spelt `constructor` would find the
 * object's own and be taken for a connection that never opened.
 */
const NEVER_OPENED: ReadonlyMap<string, Kind> = new Map([
	["UND_ERR_CONNECT_TIMEOUT", "timed-out-opening"],
	["ECONNREFUSED", "refused"],
	["ENOTFOUND", "unresolved"],
	["EAI_AGAIN", "unresolved"],
]);

/**
 * Codes an opening gives and an open connection gives too: a read on one
 * the far end stopped answering ends on the same code a connect does. So
 * each is never sent only beside proof that the connect itself failed.
 */
const OPENING_OR_OPEN: ReadonlyMap<string, Kind> = new Map([
	["ETIMEDOUT", "timed-out-opening"],
	["ENETUNREACH", "unreachable"],
	["EHOSTUNREACH", "unreachable"],
]);

/** Codes of an open connection lost, which may have carried the call. */
const CUT: ReadonlySet<string> = new Set([
	"ECONNRESET",
	"EPIPE",
	"UND_ERR_SOCKET",
]);

/** The system call a failed connect names. */
const CONNECT = "connect";

/** How far down a failure's causes are read, so a long chain ends. */
const DEEPEST = 8;

/** The failure and each cause beneath it, stopping at a cycle. */
function causes(err: unknown): object[] {
	const chain: object[] = [];
	let link = err;
	while (
		typeof link === "object" &&
		link !== null &&
		chain.length < DEEPEST &&
		!chain.includes(link)
	) {
		chain.push(link);
		link = Reflect.get(link, "cause");
	}
	return chain;
}

/** A link's code, where it is text. */
function textCode(link: object): string | undefined {
	const code: unknown = Reflect.get(link, "code");
	return typeof code === "string" ? code : undefined;
}

/**
 * Whether `link` is a connect that failed: it names the connect itself,
 * or it gathers the failures of every address tried and each names one.
 */
function failedConnecting(link: object): boolean {
	if (Reflect.get(link, "syscall") === CONNECT) return true;
	const tried: unknown = Reflect.get(link, "errors");
	return (
		Array.isArray(tried) &&
		tried.length > 0 &&
		tried.every(
			(each: unknown) =>
				typeof each === "object" &&
				each !== null &&
				Reflect.get(each, "syscall") === CONNECT,
		)
	);
}

/** The fault one link of a failure names, where its code is a known one. */
function faultAt(link: object): ConnectionFault | undefined {
	const code = textCode(link);
	if (code === undefined) return undefined;
	const unopened = NEVER_OPENED.get(code);
	if (unopened !== undefined) return { kind: unopened, code, sent: "never" };
	const opening = OPENING_OR_OPEN.get(code);
	if (opening !== undefined) {
		return failedConnecting(link)
			? { kind: opening, code, sent: "never" }
			: { kind: "cut", code, sent: "maybe" };
	}
	return CUT.has(code) ? { kind: "cut", code, sent: "maybe" } : undefined;
}

/**
 * The connection fault `err` or a cause beneath it names by its code, or
 * nothing: for a server's own answer (an HTTP status, a JSON-RPC error), a
 * call stopped or timed out, and a code this doesn't know.
 */
export function connectionFaultOf(err: unknown): ConnectionFault | undefined {
	for (const link of causes(err)) {
		const fault = faultAt(link);
		if (fault !== undefined) return fault;
	}
	return undefined;
}

/** The first code in text that `err` or a cause beneath it carries. */
export function codeOf(err: unknown): string | undefined {
	for (const link of causes(err)) {
		const code = textCode(link);
		if (code !== undefined) return code;
	}
	return undefined;
}

/** What happened to a connection that never opened, by its kind. */
const NEVER_OPENED_WORDS: Readonly<Record<Kind, string>> = {
	"timed-out-opening": "the connection timed out before it opened",
	refused: "the connection was refused",
	unresolved: "the server's name did not resolve",
	unreachable: "no route led to the server's address",
	cut: "the connection was cut",
};

/** How a session that may ask again is told to go on. */
const ASK_AGAIN =
	"Ask it again; where it still fails this way, tell the person, since the machine's network is not a session's to mend.";

/**
 * What a session reads of a call that `fault` failed: the machine and
 * what happened to its connection, whether the call can have run, and
 * what to do next. `asked` is how many times the call was made, and
 * `onlyReads` whether its tool is said to only read. A call that may
 * write and may have been sent is told no count: asks before the one
 * that was cut never opened a connection, and it is the cut one that
 * matters.
 */
export function faultWords(said: {
	tool: string;
	fault: ConnectionFault;
	asked: number;
	onlyReads?: boolean;
}): string {
	const { tool, fault, asked } = said;
	const times = asked > 1 ? `, each of the ${asked} times it was asked` : "";
	if (fault.sent === "never") {
		return `This machine could not reach ${tool}'s server: ${NEVER_OPENED_WORDS[fault.kind]} (${fault.code})${times}. The call never left this machine, so nothing was run. ${ASK_AGAIN}`;
	}
	const lost = `This machine lost its connection to ${tool}'s server: it was cut before an answer came (${fault.code})`;
	return said.onlyReads === true
		? `${lost}${times}. ${tool} only reads, so asking again repeats nothing. ${ASK_AGAIN}`
		: `${lost}. The call may have reached the server first and ${tool} may write, so it was not asked again. Find out whether it ran before asking it again.`;
}
