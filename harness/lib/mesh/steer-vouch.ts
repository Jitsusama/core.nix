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
 * answers what it laid, once, or nothing. At a worker socket the node
 * answers only on the connection that holds the session's presence,
 * so the worker link asks there (worker-link.ts).
 *
 * Nothing is a no: the words go to the session under the harness's
 * header, as a writer's the node doesn't vouch for, and the act is not
 * taken. A node from before the word refuses the word itself, and its
 * session reads the file's `from` as it did before, so this can land
 * ahead of the node. So does a session no node answers: one that
 * says nothing can't be told older from newer, and a node restarts at
 * each update, so reading silence as a no would turn his words away
 * on machines where no node holds the word yet. That ends with the
 * fall back, once every node of his holds it. A worker's link is held
 * closer: once a node that knows the word has answered on it, a steer
 * it says nothing of is asked again, and one still unanswered is a no
 * (extensions/mesh-workflow/peer/steer-vouched.ts), an answer among
 * them turned back under its talk, so his list says it still waits.
 * A stop, a park, a pause, a bare resume, a fill
 * and a move ask nothing: a stop and a park are undone by a line or a
 * window, a cell may hold and wake a session anyway, and nothing that
 * can't be undone rests on the other two.
 *
 * One move does ask: a move to plain pi of a session with no screen of
 * pi's. The window that shows such a session is not pi's, and the move
 * takes the session out of it and onto pi's screen in its hold, so it
 * is its person's alone, steered through the node as a typed steer is.
 *
 * A page is the one surface that proves no key of the person's, only
 * the program that takes a page's words. A steer it said is still
 * his words to the session, marked `page` so that nothing is done in
 * his name on it alone (lib/internal/session/person-behind.ts). That
 * word only takes away, so where no node vouches and a steer is read
 * by its name, the `asked` its own file bears is believed for it and
 * for nothing else: a writer who lays it gains nothing by it.
 */

import { createHash } from "node:crypto";
import { isRecord } from "../internal/record.ts";
import type { Steer } from "./steer.ts";
import { isFromPerson } from "./steer-who.ts";
import { wantId } from "./want.ts";

/** Whom a steer that claimed the person is from where no node vouched for it. */
export const FROM_UNVOUCHED = "unvouched";

/** The surface a page's words come from, as a node says it. */
const PAGE = "page";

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

/**
 * What a seat lays on a steer a page said as it gives the steer back
 * to its inbox (extensions/mesh-workflow/peer/steer-handed.ts), so a
 * take that reads the file by its name still knows it for a page's:
 * the `asked` a file bears is believed for that word alone, which
 * only takes away. It says no time a node proved it at and no typing.
 */
export const SAID_BY_A_PAGE: SteerVouch = {
	surface: PAGE,
	at: 0,
	typed: false,
};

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
 * knows the word and holds no mark; unanswered, by a node that knew
 * the word for an earlier steer and, asked again, said nothing of this
 * one; no talk, where a worker's node left an answer that names none
 * unvouched (`answerAsked`); a node from before the word; or no node
 * answering. On the last three a steer is read by the name its file
 * claims.
 */
export type Vouching =
	| { readonly kind: "vouched"; readonly vouch: SteerVouch }
	| { readonly kind: "nothing" }
	| { readonly kind: "unanswered" }
	| { readonly kind: "no-talk" }
	| { readonly kind: "older" }
	| { readonly kind: "unreached" };

/**
 * What a session says of an answer it asks its node of: the talk it
 * names, where it names one, and the approval it was given to, by its
 * id, where it was given to one.
 */
export interface AnswerAsked {
	readonly talk?: string;
	readonly approval?: string;
}

/** How the id of a want that is an approval opens. */
const APPROVAL = wantId("approval", "");

/** Asks this machine's node whether it laid a steer, `answer` given where the steer is one. */
export type AsksSteered = (
	asked: AskedOfNode,
	answer?: AnswerAsked,
) => Promise<Vouching>;

/**
 * Asks a worker's node whether it laid a steer, on the link that holds
 * the session's presence: nothing where the link holds none, so the
 * ask was never said, dropped no mark and may be said again.
 */
export type AsksOnLink = (asked: AskedOfNode) => Promise<Vouching | undefined>;

/** Why a steer a node that knows the word said nothing of isn't the person's. */
export const NOT_LAID = "this machine's node says it laid no such steer";

/** Why one such a node left unanswered isn't, though it may be his. */
export const NOT_ANSWERED =
	"this machine's node, asked again, didn't say whether it laid such a steer";

/**
 * Why his list says an answer no node vouched for failed: it may be
 * his own pick, so it is turned back, never dropped unsaid.
 */
export const ANSWER_UNVOUCHED =
	"this session's machine could not tell that this answer was yours, so nothing took the answer: it still waits, so answer it again";

/** The sha256 of a steer file's bytes, in hex, as the node marks it. */
export function steerSha(raw: string): string {
	return createHash("sha256").update(raw, "utf8").digest("hex");
}

/** What a session asks its node of the file `name` in `address`'s inbox, its bytes `raw`. */
export const askedOf = (
	address: string,
	name: string,
	raw: string,
): AskedOfNode => ({ address, name, sha: steerSha(raw) });

/**
 * What the asking is told of `steer` where it is an answer: the talk
 * it names, so one taken on the node's vouch is said in the log by
 * its talk and never by what it answered, and the approval it was
 * given to, so the log says which gate an answer came for whether
 * the node vouched it or not. One that names no talk, as
 * a to-do he marks done is steered, has none to be turned back under
 * unvouched, and dropped it would be an answer of his untaken and
 * unsaid. So on a worker it is read by the name its file claims, as
 * before a worker's node was asked, until every answer of his names
 * a talk.
 */
export const answerAsked = (steer: Steer): AnswerAsked | undefined => {
	if (steer.act !== "answer") return undefined;
	const { id, want } = steer;
	return {
		...(id === undefined ? {} : { talk: id }),
		...(want?.startsWith(APPROVAL) ? { approval: want } : {}),
	};
};

/**
 * Whether `steer` is one the node is asked about: it claims the person
 * and is a talk, a resume with words, an answer, a close or a carry,
 * or, of a session with no screen of pi's (`noScreen`), a move to
 * plain pi.
 */
export function asksVouch(steer: Steer, noScreen = false): boolean {
	if (steer.ordered !== undefined || !isFromPerson(steer.from)) return false;
	if (steer.act === "answer" || steer.act === "close" || steer.act === "carry")
		return true;
	if (steer.act === "move") return noScreen && steer.to === "pi";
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
 * act not taken, said in words instead. A talk keeps its id, so a
 * reply still reaches whoever opened it. An answer is turned back:
 * it gives its id up as the talk his list reads that under, so no
 * reply of the session's is said there as the answer taken.
 */
function unvouched(steer: Steer, why: string): Steer {
	const words = steer.act === undefined || steer.act === "resume";
	const talk = steer.act === "answer" ? steer.id : undefined;
	return {
		text: words ? steer.text : untaken(steer),
		...(steer.at === undefined ? {} : { at: steer.at }),
		from: FROM_UNVOUCHED,
		...(steer.id === undefined || talk !== undefined ? {} : { id: steer.id }),
		...(steer.re === undefined ? {} : { re: steer.re }),
		unvouched: why,
		...(talk === undefined
			? {}
			: { turnedBack: { talk, why: ANSWER_UNVOUCHED } }),
		file: steer.file,
	};
}

/**
 * Whether the steer file `raw` says of itself that a page asked it,
 * in the `asked` a node lays on a line it proved.
 */
function saysPage(raw: string | undefined): boolean {
	if (raw === undefined) return false;
	try {
		const said: unknown = JSON.parse(raw);
		return (
			isRecord(said) && isRecord(said.asked) && said.asked.surface === PAGE
		);
	} catch {
		// No line a node laid anything on, so it says nothing of a page.
		return false;
	}
}

/**
 * `steer`, one that asks the node's word, as the node's answer leaves
 * it: his, with what the node laid; a writer's no node vouched for,
 * where a node that knows the word says nothing or leaves it
 * unanswered, an answer among them turned back; and read by its
 * name where the node is from before the word or none answered, or
 * where it is a worker's answer that names no talk. It
 * is a page's where the node vouched that surface, or, read by its
 * name, where `raw`, its file's bytes, says so.
 */
export function steerJudged(
	steer: Steer,
	vouching: Vouching,
	raw?: string,
): Steer {
	if (vouching.kind === "nothing") return unvouched(steer, NOT_LAID);
	if (vouching.kind === "unanswered") return unvouched(steer, NOT_ANSWERED);
	const page =
		vouching.kind === "vouched"
			? vouching.vouch.surface === PAGE
			: saysPage(raw);
	return {
		...steer,
		...(vouching.kind === "vouched" ? { asked: vouching.vouch } : {}),
		...(page ? { page } : {}),
	};
}

/** How an older node refuses a request it doesn't know, at its own socket. */
const NOT_A_REQUEST = "not a request";

/** How an older node refuses one at a worker socket (mycelium's `wire::NO_SUCH_ASK`). */
const NO_SUCH_ASK = "not an ask of the worker socket";

/**
 * What serde says of this request's name where a node lacks it, after
 * either opening: the word itself, since a refusal may say back a
 * file's name, which its writer chose.
 */
const UNKNOWN_NAME = "unknown variant `WasSteered`";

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
