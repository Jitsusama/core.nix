/**
 * The node's mark of a line typed at a pi's own terminal, as the
 * harness says one and asks for one. The node's own page of the two
 * requests comes to the protocol's folder with the node's half.
 *
 * A session's own record says a line was typed in it, and any process
 * of the person's account can write that record. So the machine's node
 * keeps a mark of its own, in its memory alone, of each line a pi says
 * its own terminal's input gave it, and whoever would treat words as
 * the person's asks the node whether it holds their mark. A mark is
 * named by the sha256 of the words (`lineSha`, line-need.ts): no word
 * of a line is said here, and none reaches a node.
 *
 * A pi says `{"Typed": {"session", "sha", "at"}}`, answered `"Typed"`,
 * and a reader asks `{"WasTyped": {"sha", "session"}}`, answered the
 * mark (`at`, `session`, `machine`, `joined`, `fenced`) or `null`, each
 * under the socket's own `Ok` and `Err`. At the node's own socket each
 * goes on a connection of its own, as here. At a worker socket `Typed`
 * goes on the connection that holds the session's presence, so the
 * worker link says it (worker-link.ts) and answers whoever asks for
 * that sayer over the session's bus, which imports nothing of the mesh
 * extension; `WasTyped` goes on a connection of its own there too.
 *
 * A node from before marks answers as it does any word it doesn't
 * know, which is told apart from a refusal: nothing is wrong with what
 * was said. `null` is «not marked», which says nothing of whose the
 * words are: a node answers from its memory since it last started, of
 * marks said at its own sockets, and asks no other machine. A reader
 * holds a line to its mark's session and takes a mark made at or after
 * the line as that line's, never one of the sum alone, since the same
 * few words are typed again and to other sessions.
 *
 * A start's first words are no typed line: nothing types them at the
 * session's terminal, and a mark of them is laid before the session is,
 * so `WasTyped`'s reader would refuse it as older than the line. They
 * have a word of their own. A node lays a mark of a start's first text
 * only where it saw the person's own login ask that start at its own
 * socket, by the sha256 of the text whole as the start hands it, before
 * any header a session lays on it, and holds it to the session it
 * started. The session asks `{"WasStarted": {"session", "sha"}}`,
 * answered the mark (`surface`, `at`, `typed`) or `null`, once: at the
 * node's own socket on a connection of its own, at a worker socket on
 * the connection that holds the session's presence. The words are the
 * person's only where the mark says `typed`, that the ask said they
 * typed them there; `null`, silence, a refusal, a node from before the
 * word and a mark that says no `typed` all leave them a start's.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";
import { hearAt, NODE_PATIENCE_MS } from "./node.ts";

/** A line said typed: the session it was typed to, its sum and when. */
export interface TypedSaid {
	readonly session: string;
	/** The sha256 of the words whole, as 64 lowercase hex digits. */
	readonly sha: string;
	/** When, in milliseconds since 1970, within a minute of the node's clock. */
	readonly at: number;
}

/** What a node keeps of a typed line, as it answers for one. */
export interface NodeMark {
	readonly at: number;
	readonly session: string;
	/** The node's own machine. */
	readonly machine: string;
	/** Whether a terminal was joined to the session then; null where it can't count. */
	readonly joined: boolean | null;
	/** Whether what the session runs was fenced away from it. */
	readonly fenced: boolean;
}

/** What a node says that is neither a yes nor a mark. */
type NoWord =
	/** A node from before marks: it knows neither word. */
	| { readonly kind: "older" }
	/** The node's one line, which ends on what its asker does next. */
	| { readonly kind: "refused"; readonly why: string }
	/** No node answered in time, or none is named here. */
	| { readonly kind: "unreached" };

/** What saying a line typed came to. */
export type TypedAnswer = { readonly kind: "taken" } | NoWord;

/** What asking whether a line was typed came to. */
export type WasTypedAnswer =
	| { readonly kind: "marked"; readonly mark: NodeMark }
	/** The node holds no such mark, which says nothing of whose the words are. */
	| { readonly kind: "unmarked" }
	| NoWord;

/**
 * `asking`, or no node reached once a node's patience has run out: an
 * ask on a worker link is answered by its node's next line or its
 * drop, and a node that takes one and says nothing does neither.
 */
export function withinPatience<Answer>(
	asking: Promise<Answer | NoWord>,
): Promise<Answer | NoWord> {
	let timer: NodeJS.Timeout | undefined;
	const late = new Promise<NoWord>((resolve) => {
		timer = setTimeout(() => resolve({ kind: "unreached" }), NODE_PATIENCE_MS);
	});
	return Promise.race([asking, late]).finally(() => clearTimeout(timer));
}

/** How a node from before marks opens its answer, at its own socket and a worker's. */
const FROM_BEFORE = ["not a request", "not an ask of the worker socket"];

/** What stands for an answer that is no reply of a node's. */
const UNREAD = "the node said what this harness can't read";

/** What a reply line holds under `Ok`, or what it says in its place. */
function okIn(line: string | undefined): { readonly ok: unknown } | NoWord {
	if (line === undefined) return { kind: "unreached" };
	let read: unknown;
	try {
		read = JSON.parse(line);
	} catch {
		// No JSON is no node's reply: said as a refusal, below.
		read = undefined;
	}
	if (!isRecord(read)) return { kind: "refused", why: UNREAD };
	const why = read.Err;
	if (typeof why === "string") {
		return FROM_BEFORE.some((opens) => why.startsWith(opens))
			? { kind: "older" }
			: { kind: "refused", why };
	}
	return "Ok" in read ? { ok: read.Ok } : { kind: "refused", why: UNREAD };
}

/** What a node keeps of a start's first words, as it answers for them. */
export interface StartMark {
	/** Which of the person's programs asked the start; null where only their login is proved. */
	readonly surface: string | null;
	/** When the node saw the ask, in milliseconds since 1970, by its clock. */
	readonly at: number;
	/** Whether the ask said the person typed the words there. */
	readonly typed: boolean;
}

/** What asking whether a start's first words were the person's came to. */
export type WasStartedAnswer =
	| { readonly kind: "marked"; readonly mark: StartMark }
	/** The node holds no such mark, or has answered for it already. */
	| { readonly kind: "unmarked" }
	| NoWord;

/** A start as its node is asked of it: its session and its first text's sum. */
export interface StartAsked {
	readonly session: string;
	/** The sha256 of the first text whole, as 64 lowercase hex digits. */
	readonly sha: string;
}

/** Asks a node of a start, wherever the ask goes. */
export type StartedAsker = (asked: StartAsked) => Promise<WasStartedAnswer>;

/** What a node's reply to `WasStarted` says, or `undefined` where none came. */
export function wasStartedAnswered(line: string | undefined): WasStartedAnswer {
	const said = okIn(line);
	if (!("ok" in said)) return said;
	if (!isRecord(said.ok) || !("WasStarted" in said.ok)) {
		return { kind: "refused", why: UNREAD };
	}
	const mark = said.ok.WasStarted;
	if (mark === null) return { kind: "unmarked" };
	if (!isRecord(mark)) return { kind: "refused", why: UNREAD };
	const { surface, at, typed } = mark;
	if (
		(surface !== null && typeof surface !== "string") ||
		typeof at !== "number" ||
		!Number.isSafeInteger(at) ||
		typeof typed !== "boolean"
	) {
		return { kind: "refused", why: UNREAD };
	}
	return { kind: "marked", mark: { surface, at, typed } };
}

/**
 * Ask the node serving `socket`, its own, whether it holds `asked`'s
 * mark of a start's first words, on a connection of its own. A worker
 * socket answers only on the connection that holds the session's
 * presence, where the worker link asks (worker-link.ts).
 */
export async function askWasStartedAt(
	socket: string | undefined,
	asked: StartAsked,
	patience: number = NODE_PATIENCE_MS,
): Promise<WasStartedAnswer> {
	const heard = await hearAt(
		socket,
		{ WasStarted: { session: asked.session, sha: asked.sha } },
		patience,
	);
	return wasStartedAnswered(heard.kind === "answered" ? heard.line : undefined);
}

/**
 * A node's word of a start, asked at most twice: a node answers only
 * the process it proves holds the session, by a presence it has taken,
 * so an ask that came before that is refused, or reaches no node on a
 * link not yet held, and drops no mark. Asked once more after `wait`,
 * and never after a node answered, marked or not: it answers once.
 */
export async function startAsked(
	ask: () => Promise<WasStartedAnswer>,
	wait: () => Promise<void>,
): Promise<WasStartedAnswer> {
	const first = await ask();
	if (first.kind !== "refused" && first.kind !== "unreached") return first;
	await wait();
	return ask();
}

/** The mark that makes a start's first words the person's, or nothing where `answer` is none. */
export function startTheirs(answer: WasStartedAnswer): StartMark | undefined {
	return answer.kind === "marked" && answer.mark.typed
		? answer.mark
		: undefined;
}

/** What a node's reply to `Typed` says, or `undefined` where none came. */
export function typedAnswered(line: string | undefined): TypedAnswer {
	const said = okIn(line);
	if (!("ok" in said)) return said;
	return said.ok === "Typed"
		? { kind: "taken" }
		: { kind: "refused", why: UNREAD };
}

/** The mark `said` is, or nothing where a field is missing or misshapen. */
function markIn(said: unknown): NodeMark | undefined {
	if (!isRecord(said)) return undefined;
	const { at, session, machine, joined, fenced } = said;
	if (typeof at !== "number" || !Number.isSafeInteger(at)) return undefined;
	if (typeof session !== "string" || typeof machine !== "string") {
		return undefined;
	}
	if (typeof fenced !== "boolean") return undefined;
	// Said always, `null` written; one left out is read as `null`.
	if (joined !== undefined && joined !== null && typeof joined !== "boolean") {
		return undefined;
	}
	return { at, session, machine, joined: joined ?? null, fenced };
}

/** What a node's reply to `WasTyped` says, or `undefined` where none came. */
export function wasTypedAnswered(line: string | undefined): WasTypedAnswer {
	const said = okIn(line);
	if (!("ok" in said)) return said;
	if (!isRecord(said.ok) || !("WasTyped" in said.ok)) {
		return { kind: "refused", why: UNREAD };
	}
	if (said.ok.WasTyped === null) return { kind: "unmarked" };
	const mark = markIn(said.ok.WasTyped);
	return mark === undefined
		? { kind: "refused", why: UNREAD }
		: { kind: "marked", mark };
}

/**
 * Say `said` typed to the node serving `socket`, on a connection of its
 * own: never the one a pi says `Present` on, where a node from before
 * marks answers nothing.
 */
export async function sayTypedAt(
	socket: string | undefined,
	said: TypedSaid,
	patience: number = NODE_PATIENCE_MS,
): Promise<TypedAnswer> {
	const heard = await hearAt(
		socket,
		{ Typed: { session: said.session, sha: said.sha, at: said.at } },
		patience,
	);
	return typedAnswered(heard.kind === "answered" ? heard.line : undefined);
}

/**
 * Ask the node serving `socket`, its own or a worker's, whether it
 * holds `session`'s mark of the line with the sum `sha`, on a
 * connection of its own.
 */
export async function askWasTypedAt(
	socket: string | undefined,
	asked: { readonly sha: string; readonly session: string },
	patience: number = NODE_PATIENCE_MS,
): Promise<WasTypedAnswer> {
	const heard = await hearAt(
		socket,
		{ WasTyped: { sha: asked.sha, session: asked.session } },
		patience,
	);
	return wasTypedAnswered(heard.kind === "answered" ? heard.line : undefined);
}

/** What a reader keeps beside a line of what its node said of it. */
export type Vouch =
	/** The node holds the line's own mark. */
	| { readonly kind: "marked"; readonly mark: NodeMark }
	/** The node was asked and doesn't vouch, and why. */
	| { readonly kind: "unvouched"; readonly why: string }
	/** Typed on another machine, whose node this one doesn't ask. */
	| { readonly kind: "elsewhere"; readonly machine: string };

/** Why a node from before marks doesn't vouch, which a session is told of once. */
export const NODE_FROM_BEFORE = "the node is from before it kept marks";

/**
 * What `answer` vouches for the line typed to `line.session` at
 * `line.at`, in milliseconds: a mark is the line's only where it is
 * that session's and was made at or after the line.
 */
export function vouchFor(
	answer: WasTypedAnswer,
	line: { readonly session: string; readonly at: number },
): Vouch {
	const unvouched = (why: string): Vouch => ({ kind: "unvouched", why });
	if (answer.kind === "unmarked") {
		return unvouched("the node holds no mark of it");
	}
	if (answer.kind === "older") return unvouched(NODE_FROM_BEFORE);
	if (answer.kind === "unreached") return unvouched("no node answered");
	if (answer.kind === "refused") {
		return unvouched(`the node refused: ${answer.why}`);
	}
	if (answer.mark.session !== line.session) {
		return unvouched("the node's mark is another session's");
	}
	if (answer.mark.at < line.at) {
		return unvouched("the node's mark is from before the line");
	}
	return { kind: "marked", mark: answer.mark };
}

/** How a kept line opens the word of a node that doesn't vouch. */
const UNVOUCHED = "the node doesn't vouch: ";

/** A mark as a kept line says it. */
const MARKED =
	/^marked at (\d+), session (\S+), machine (\S+), joined (yes|no|unknown), fenced (yes|no)$/;

/** A line typed elsewhere as a kept line says it. */
const ELSEWHERE = /^typed on (\S+), not asked here$/;

/** `vouch` on one line, as it is kept beside a line and said of one. */
export function vouchSaid(vouch: Vouch): string {
	if (vouch.kind === "elsewhere") {
		return `typed on ${vouch.machine}, not asked here`;
	}
	if (vouch.kind === "unvouched") {
		return `${UNVOUCHED}${vouch.why.replace(/\s+/g, " ").trim()}`;
	}
	const { at, session, machine, joined, fenced } = vouch.mark;
	const counted = joined === null ? "unknown" : joined ? "yes" : "no";
	return `marked at ${at}, session ${session}, machine ${machine}, joined ${counted}, fenced ${fenced ? "yes" : "no"}`;
}

/** What {@link vouchSaid} wrote as `said`, or nothing where it wrote none of it. */
export function vouchFrom(said: string): Vouch | undefined {
	if (said.startsWith(UNVOUCHED)) {
		return { kind: "unvouched", why: said.slice(UNVOUCHED.length) };
	}
	const [, elsewhere] = ELSEWHERE.exec(said) ?? [];
	if (elsewhere !== undefined) return { kind: "elsewhere", machine: elsewhere };
	const [, at, session, machine, joined, fenced] = MARKED.exec(said) ?? [];
	if (at === undefined || session === undefined || machine === undefined) {
		return undefined;
	}
	return {
		kind: "marked",
		mark: {
			at: Number(at),
			session,
			machine,
			joined: joined === "unknown" ? null : joined === "yes",
			fenced: fenced === "yes",
		},
	};
}

/** Says a line typed on the connection that holds a session's presence. */
export type TypedSayer = (said: TypedSaid) => Promise<TypedAnswer>;

/** The channel a worker link's sayer is asked for on. */
const TYPED_SAYER_ASK = "agentic-harness.pi/mesh/typed-sayer";

/** The session's worker link's sayer, where it has a link, found now. */
export function findTypedSayer(
	bus: Pick<EventBus, "emit">,
): TypedSayer | undefined {
	let found: TypedSayer | undefined;
	bus.emit(TYPED_SAYER_ASK, (sayer: TypedSayer) => {
		found ??= sayer;
	});
	return found;
}

/**
 * Answer every asker with the sayer `open` gives at that moment, which
 * is none for a session with no worker link. Returns a disposer, which
 * does nothing where the session has no bus to be asked on.
 */
export function announceTypedSayer(
	bus: EventBus | undefined,
	open: () => TypedSayer | undefined,
): () => void {
	if (bus === undefined) return () => undefined;
	return bus.on(TYPED_SAYER_ASK, (answer) => {
		const sayer = open();
		if (sayer !== undefined && typeof answer === "function") answer(sayer);
	});
}
