/**
 * The node's word for a steer: whether this machine's node laid a
 * steer that claims the person, on proof that one of his surfaces
 * asked it.
 *
 * A steer's file says whom it claims, never who wrote it: anything
 * running as the person's account can lay one signed as him, and the
 * `asked` and `typed` the node lays on a line it proved (mycelium's
 * `src/steer/asked.rs`) lie in that same file. So his talk, his
 * answer, a close and a carry are his only where the node says so at
 * a socket (KP0L6A, 16 December 2026): as a session takes such a
 * file it asks its node `WasSteered {address, name, sha}`, the file's
 * name and the sha256 of its bytes and none of its words, and the node
 * answers what it laid, once, or nothing.
 *
 * Nothing is a no: the words go to the session under the harness's
 * header, as a writer's the node doesn't vouch for, and the act is not
 * taken. A node from before the word refuses the word itself, and its
 * session reads the file's `from` as it did before, so this can land
 * ahead of the node. So does a session no node answers: one that
 * says nothing can't be told older from newer, and a node restarts at
 * each update, so reading silence as a no would turn his words away
 * on machines where no node holds the word yet. That ends with the
 * fall back, once every node of his holds it. A stop, a park, a pause, a bare resume, a fill
 * and a move ask nothing: a stop and a park are undone by a line or a
 * window, a cell may hold and wake a session anyway, and nothing that
 * can't be undone rests on the other two.
 */

import { createHash } from "node:crypto";
import type { Steer } from "./steer.ts";
import { isFromPerson } from "./steer-who.ts";

/** Whom a steer that claimed the person is from where no node vouched for it. */
export const FROM_UNVOUCHED = "unvouched";

/** What the node laid on a steer it proved the person asked. */
export interface SteerVouch {
	/**
	 * Which of the person's surfaces asked it, as the node proved; none
	 * where it proved his own login asked and no surface, as from his
	 * own terminal.
	 */
	readonly surface?: string;
	/** When the node proved it, on its own clock, in milliseconds. */
	readonly at: number;
	/** Whether the node saw the person type its words themselves. */
	readonly typed: boolean;
}

/** What a session asks its node of a steer: where it lay, its name and its bytes' sha. */
export interface AskedOfNode {
	/** The address whose inbox it lay in, in upper case. */
	readonly address: string;
	/** The file's name, as the node gave it. */
	readonly name: string;
	/** The sha256 of the file's bytes, in hex (`steerSha`). */
	readonly sha: string;
}

/**
 * What asking the node came to: its vouch; nothing, from a node that
 * knows the word and holds no mark; a node from before the word; or no
 * node answering. On the last two a steer is read by the name its
 * file claims.
 */
export type Vouching =
	| { readonly kind: "vouched"; readonly vouch: SteerVouch }
	| { readonly kind: "nothing" }
	| { readonly kind: "older" }
	| { readonly kind: "unreached" };

/** Asks this machine's node whether it laid a steer. */
export type AsksSteered = (asked: AskedOfNode) => Promise<Vouching>;

/** Why a steer a node that knows the word said nothing of isn't the person's. */
export const NOT_LAID = "this machine's node says it laid no such steer";

/** The sha256 of a steer file's bytes, in hex, as the node marks it. */
export function steerSha(raw: string): string {
	return createHash("sha256").update(raw, "utf8").digest("hex");
}

/**
 * Whether `steer` is one the node is asked about: it claims the person
 * and is a talk, a resume with words, an answer, a close or a carry.
 */
export function asksVouch(steer: Steer): boolean {
	if (steer.ordered !== undefined || !isFromPerson(steer.from)) return false;
	if (steer.act === "answer" || steer.act === "close" || steer.act === "carry")
		return true;
	return (
		(steer.act === undefined || steer.act === "resume") && steer.text !== ""
	);
}

/** What a session is told of an act it didn't take, in place of words. */
function untaken(steer: Steer): string {
	const asked =
		steer.act === "answer"
			? "An answer to what this session asked of its person"
			: steer.act === "carry"
				? `A steer asking to carry this session to ${steer.to}`
				: `A steer asking to ${steer.act} this session`;
	return `${asked} lay in its steer inbox under the person's name. It was not taken.`;
}

/**
 * `steer`, which claimed the person, as a writer's no node vouched
 * for, and `why`: its words kept, under a name that isn't his, and its
 * act not taken, said in words instead. A talk keeps its id, so an
 * answer still reaches whoever opened it.
 */
function unvouched(steer: Steer, why: string): Steer {
	const words = steer.act === undefined || steer.act === "resume";
	return {
		text: words ? steer.text : untaken(steer),
		...(steer.at === undefined ? {} : { at: steer.at }),
		from: FROM_UNVOUCHED,
		...(steer.id === undefined ? {} : { id: steer.id }),
		...(steer.re === undefined ? {} : { re: steer.re }),
		unvouched: why,
		file: steer.file,
	};
}

/**
 * `steer`, one that asks the node's word, as the node's answer leaves
 * it: his, with what the node laid; a writer's no node vouched for,
 * where a node that knows the word says nothing; and read by its
 * name where the node is from before the word or none answered.
 */
export function steerJudged(steer: Steer, vouching: Vouching): Steer {
	if (vouching.kind === "vouched") return { ...steer, asked: vouching.vouch };
	return vouching.kind === "nothing" ? unvouched(steer, NOT_LAID) : steer;
}

/** How an older node refuses a request it doesn't know, at its own socket. */
const NOT_A_REQUEST = "not a request";

/** How an older node refuses one at a worker socket (mycelium's `wire::NO_SUCH_ASK`). */
const NO_SUCH_ASK = "not an ask of the worker socket";

/** What serde says of a request's name it lacks, after either opening. */
const UNKNOWN_NAME = "unknown variant";

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Whether `why` is a node refusing the word itself as one it doesn't
 * know. A request it knows with a field of the wrong shape opens the
 * same way, so the name it lacks is read for too.
 */
function refusesTheWord(why: unknown): boolean {
	return (
		typeof why === "string" &&
		(why.startsWith(NOT_A_REQUEST) || why.startsWith(NO_SUCH_ASK)) &&
		why.includes(UNKNOWN_NAME)
	);
}

/**
 * What a node's one line answering `WasSteered` reads as: its vouch
 * where it holds a time and a surface or none, an older node where it refuses
 * the word as unknown, and nothing for all else, another refusal and
 * a line that is no answer among them.
 */
export function vouchingFrom(line: string): Vouching {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// No answer this reader knows, so the node vouched for nothing.
		return { kind: "nothing" };
	}
	if (!isRecord(answer)) return { kind: "nothing" };
	if (refusesTheWord(answer.Err)) return { kind: "older" };
	const laid = isRecord(answer.Ok) ? answer.Ok.WasSteered : undefined;
	if (!isRecord(laid) || typeof laid.at !== "number")
		return { kind: "nothing" };
	const { surface } = laid;
	if (typeof surface !== "string" && surface !== null)
		return { kind: "nothing" };
	return {
		kind: "vouched",
		vouch: {
			...(surface === null ? {} : { surface }),
			at: laid.at,
			typed: laid.typed === true,
		},
	};
}
