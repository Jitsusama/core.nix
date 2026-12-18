/**
 * A need that goes on past a cell that says it is no work of its own.
 *
 * A need reaches a cell by words its title, repository and subjects
 * share with what the need is about, and one shared word is enough.
 * On 16 December five needs one cell put to the network in half an
 * hour each reached a live cell that answered «not mine», four of
 * them by a single word, harness and portal among them. Each cost its
 * asker a second send, to a name it had to learn first, and one had
 * no holder at all, so its asker started a cell by hand.
 *
 * So a need's message says what it is in its `omni` (omni.ts), the
 * one field of a harness's own a node carries: the need's id, the
 * words it is about, the words it was found by and which cells
 * already said it is none of theirs. The cell it reached answers with
 * one word of mesh_send, `notMine`, naming the cell that holds it
 * where it knows one, and that answer carries the need's id back. Its
 * asker's harness then sends the need on with no turn of its own: to
 * the cell named, else past every cell that said so to the next that
 * works on it, and after `MOST_NOT_MINE` of them to a cell of its own
 * (need-start.ts), since three live cells' word is the network's. A
 * need walks at most one cell by one word alone: once such a cell has
 * turned it away, its message names that cell and the word, and it
 * goes on only to a cell that works on two words of it or more
 * (need-one-word.ts).
 *
 * Everything here is read from a message another process wrote, so
 * each field is held to a shape and a size before it is taken, and a
 * record out of shape is no record: its message is then read as any
 * other.
 */

import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import type { Message } from "./message.ts";
import type { Omni } from "./omni.ts";

/** What names a need's record, so a later shape is told from this one. */
export const NEED_SCHEMA = "omni.need/1";

/**
 * The most cells that may say a need is none of theirs before it is
 * sent to no more: a fourth asked would cost a fourth cell a turn for
 * a need three already read and turned away.
 */
export const MOST_NOT_MINE = 3;

/** The most words a record says a need is about, as routing keeps them. */
const MOST_WORDS = 12;

/** The longest word a record says, as routing keeps them. */
const LONGEST_WORD = 32;

/** The longest need's id: an address, a stamp and a tail, with room. */
const LONGEST_ID = 64;

/** What a holder is named as where its taker knows none. */
const UNKNOWN = "unknown";

/** The address of a need's asker, which its id opens with. */
export function needAsker(id: string): string {
	return id.slice(0, Math.max(0, id.indexOf("/")));
}

/** The cell a need reached by one word alone that said it is none of its own. */
export interface ReachedAlone {
	readonly cell: string;
	/** The one word of the need that cell was found by. */
	readonly word: string;
}

/** A need as its message carries it to the cell it was found for. */
export interface NeedPut {
	/** The need's id, the same wherever it goes on to. */
	readonly id: string;
	/** The words it is about, as its asker said them. */
	readonly about: readonly string[];
	/** The words the cell it reached was found by; none when named. */
	readonly by: readonly string[];
	/** The cells that said it is none of theirs, first to last. */
	readonly passed: readonly string[];
	/** The first of those it reached by one word alone, where one was. */
	readonly alone?: ReachedAlone;
}

/** A cell's word that a need it was sent is no work of its own. */
export interface NeedNotMine {
	/** The need's id, as the message it answers carried it. */
	readonly id: string;
	/** The cell that holds it, where the one answering knows. */
	readonly holder?: string;
}

/** `put` as the `omni` a need's message carries. */
export function needPutOmni(put: NeedPut): Omni {
	return {
		need: {
			schema: NEED_SCHEMA,
			id: put.id,
			about: put.about.slice(0, MOST_WORDS),
			by: put.by.slice(0, MOST_WORDS),
			...(put.passed.length > 0
				? { passed: put.passed.slice(0, MOST_NOT_MINE) }
				: {}),
			...(put.alone === undefined
				? {}
				: { alone: { cell: put.alone.cell, word: put.alone.word } }),
		},
	};
}

/** `said` as the `omni` of the answer that says a need is not its own. */
export function notMineOmni(said: NeedNotMine): Omni {
	return {
		need: {
			schema: NEED_SCHEMA,
			id: said.id,
			notMine: true,
			...(said.holder === undefined ? {} : { holder: said.holder }),
		},
	};
}

/** A need's id as a record may say it, or nothing. */
function idOf(value: unknown): string | undefined {
	return typeof value === "string" &&
		value.length > 0 &&
		value.length <= LONGEST_ID &&
		!/\s/u.test(value)
		? value
		: undefined;
}

/** A record's list of words, each one word of a size routing keeps. */
function wordsOf(value: unknown): string[] | undefined {
	if (value === undefined) return [];
	if (!Array.isArray(value) || value.length > MOST_WORDS) return undefined;
	const words = value.filter(
		(one): one is string =>
			typeof one === "string" &&
			one.length > 0 &&
			one.length <= LONGEST_WORD &&
			!/\s/u.test(one),
	);
	return words.length === value.length ? words : undefined;
}

/** A record's list of cells, each an address. */
function cellsOf(value: unknown): string[] | undefined {
	if (value === undefined) return [];
	if (!Array.isArray(value) || value.length > MOST_NOT_MINE) return undefined;
	const cells = value.filter(
		(one): one is string => typeof one === "string" && isAddress(one),
	);
	return cells.length === value.length ? cells : undefined;
}

/**
 * A record's cell reached by one word alone: nothing where it names
 * none, and `false` where what it names is out of shape.
 */
function aloneOf(value: unknown): ReachedAlone | undefined | false {
	if (value === undefined) return undefined;
	if (!isRecord(value)) return false;
	const { cell } = value;
	const [word] = wordsOf([value.word]) ?? [];
	if (typeof cell !== "string" || !isAddress(cell)) return false;
	return word === undefined ? false : { cell, word };
}

/** The need's record a message carries, of this schema, or nothing. */
function recordIn(
	message: Pick<Message, "omni">,
): Record<string, unknown> | undefined {
	const said = message.omni?.need;
	return isRecord(said) && said.schema === NEED_SCHEMA ? said : undefined;
}

/**
 * The need a message carries to the cell it was found for, or nothing
 * where it carries none, or one out of shape. An answer that says not
 * mine carries the need's id too and is never read as the need.
 */
export function needPutIn(message: Pick<Message, "omni">): NeedPut | undefined {
	const said = recordIn(message);
	if (said === undefined || said.notMine !== undefined) return undefined;
	const id = idOf(said.id);
	const about = wordsOf(said.about);
	const by = wordsOf(said.by);
	const passed = cellsOf(said.passed);
	if (id === undefined || about === undefined || about.length === 0) {
		return undefined;
	}
	const alone = aloneOf(said.alone);
	if (by === undefined || passed === undefined) return undefined;
	if (alone === false) return undefined;
	return { id, about, by, passed, ...(alone === undefined ? {} : { alone }) };
}

/**
 * A cell's word, carried on a message, that the need it answers is no
 * work of its own, or nothing. A holder said out of an address's shape
 * is left out, the word itself still standing.
 */
export function notMineIn(
	message: Pick<Message, "omni">,
): NeedNotMine | undefined {
	const said = recordIn(message);
	if (said === undefined || said.notMine !== true) return undefined;
	const id = idOf(said.id);
	if (id === undefined) return undefined;
	const holder =
		typeof said.holder === "string" && isAddress(said.holder)
			? said.holder.toUpperCase()
			: undefined;
	return { id, ...(holder === undefined ? {} : { holder }) };
}

/** Who a `notMine` names as holding a need, or why it names nobody. */
export type HolderNamed =
	| { readonly holder?: string }
	| { readonly unfit: string };

/**
 * Who `written`, mesh_send's `notMine`, names as the cell that holds
 * a need: one address, or nobody where it says `unknown`.
 */
export function holderNamed(written: string): HolderNamed {
	const said = written.trim().replace(/^@/u, "");
	if (said.toLowerCase() === UNKNOWN) return {};
	if (isAddress(said)) return { holder: said.toUpperCase() };
	return {
		unfit: `notMine names the one cell that holds the need, by its address, or says ${UNKNOWN}, and "${said.slice(0, 40)}" is neither`,
	};
}

/**
 * What a need's message asks of the cell it reached, beside what its
 * intent asks: said after its words, so that cell knows it came by
 * shared words and not by its name, and how to send it on.
 *
 * Most needs a first cell turns away come to rest with a cell it
 * named, whose title and subjects say no word of the need, so no route
 * by words finds that cell first. Only the cell itself knows what it
 * takes, so one a need reaches by another's naming is told how to say
 * it, where a like need can then find it: in plain words, since a
 * subject with a colon, dot or slash counts by its last part alone.
 */
export function needAsks(put: NeedPut, id: string): string {
	// An asker that passed itself over turned nothing away: it only says
	// the need is to go past it, and is not named as having said no.
	const turned = put.passed.filter((one) => one !== needAsker(put.id));
	const found =
		put.by.length > 0
			? `found for you by ${put.by.join(", ")} alone`
			: "sent to you as the cell said to hold it";
	const before =
		turned.length > 0
			? ` ${turned.join(", ")} already said it is none of theirs.`
			: "";
	const takes =
		put.by.length === 0 && turned.length > 0
			? " A need finds a cell by the words of its hypha's title and subjects, and those led this one to another cell, which named you. Where work of this kind is yours, add it in a few plain words to your hypha's subjects (hypha config, ref subjects= naming those it has and the new one), and the next need like it reaches you on its first way."
			: "";
	return `[${id}] reached you as a need about ${put.about.join(" ")}, ${found}, not by your name.${before} If no part of it is your work, don't answer it in its asker's place: send mesh_send with re set to its id and notMine naming the cell that holds it, or ${UNKNOWN}, and it goes on from there, to that cell, the next that works on it or a cell of its own.${takes}`;
}
