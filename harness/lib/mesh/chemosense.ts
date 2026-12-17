/**
 * A chemosense: which quests' records say a need's words, asked of this
 * machine's mycelium node and read by shape alone.
 *
 * A session reads the quests its own machine holds as files
 * (recall-records.ts). A quest kept on another machine is no file here,
 * and no document crosses a machine to be searched: the node is asked
 * the words, it asks the machine it hangs from the same, and each node
 * answers of its own records, a passage a quest. What comes back is
 * other cells' notes from another machine, so every field is held to
 * the shape it has and cut to a bound before anything prints it.
 *
 * The words asked are a need's own things (recall.ts `unitsOf`), those
 * a node takes as words and none shaped like a credential: what is
 * typed in a recall's `about` goes to another machine only where it
 * reads as a word of work.
 */

import { isId, prefixOf } from "../internal/quest/creation/id.ts";
import { isRecord } from "../internal/record.ts";
import { looksLikeSecret } from "../internal/secrets/words.ts";
import { hearAt } from "./node.ts";
import { cutWhole, isName, oneLine } from "./one-line.ts";
import { unitsOf } from "./recall.ts";

/**
 * How long the node has to answer. It reads its own records inside
 * twenty seconds and waits forty-five on the machine it hangs from, at
 * the same time, so anything sooner would read a slow link as silence.
 */
export const CHEMOSENSE_PATIENCE_MS = 50_000;

/** The most words a node is asked, and the longest it takes as one. */
const WORDS_MOST = 12;
const WORD_CHARS = 32;

/** The most rows a machine is asked for, one a quest. */
export const ROWS_MOST = 5;

/** How many machines of an answer are read: far more than a node asks. */
const MACHINES_MOST = 8;

/** How much of a passage, a title and a machine's why is said. */
const PASSAGE_CHARS = 360;
const TITLE_CHARS = 200;
const WHY_CHARS = 400;

/** One quest whose record says the words, as its machine's node says it. */
export interface ChemosenseRow {
	readonly quest: string;
	readonly title?: string;
	/** The document that says them, by its path from the quest's folder. */
	readonly document: string;
	/** Where the most of the words stand together, on one line. */
	readonly passage: string;
}

/** What one machine's node said of its own records. */
export interface ChemosenseSaid {
	readonly rows: readonly ChemosenseRow[];
	/** How many more quests there say the words than its rows name. */
	readonly more: number;
	/** How many quests it read. */
	readonly quests: number;
}

/** One machine asked: what its node said, or why it said nothing. */
export type ChemosenseMachine = { readonly machine: string } & (
	| { readonly said: ChemosenseSaid }
	| { readonly silent: string }
);

/** What asking the node came to. */
export type Chemosensed =
	/** Each machine asked, the asking node's own first. */
	| { readonly machines: readonly ChemosenseMachine[] }
	/** No node was asked: none is at the socket, or no word is one to ask. */
	| { readonly none: string }
	/** The node took the ask and what came of it can't be read. */
	| { readonly unanswered: string }
	/** The node refused, in its words on one line. */
	| { readonly refused: string }
	/** The node is one from before the ask, so it has nothing to say. */
	| { readonly older: true };

/** A word as a node takes one: letters, digits, `-` and `_`. */
const WORD = /^[\p{Alphabetic}\p{N}_-]+$/u;
const LETTER_OR_DIGIT = /[\p{Alphabetic}\p{N}]/u;

/** A document's name as a row may give it: a plain path downward. */
const DOCUMENT_NAME =
	/^[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9][A-Za-z0-9._-]*)*$/u;

/** Whether `word` is an id of the quests' own, which is no credential. */
function isAnId(word: string): boolean {
	return isId(word.toUpperCase());
}

/**
 * The words of a need a node is asked: its things, each one a node
 * takes as a word, none shaped like a credential but the quests' own
 * ids, and no more than it takes in one ask.
 */
export function chemosenseWords(words: readonly string[]): string[] {
	return unitsOf(words)
		.filter(
			(word) =>
				[...word].length <= WORD_CHARS &&
				WORD.test(word) &&
				LETTER_OR_DIGIT.test(word) &&
				(isAnId(word) || !looksLikeSecret(word)),
		)
		.slice(0, WORDS_MOST);
}

/** A count a node says, or nought where it says none that can be one. */
function countIn(value: unknown): number {
	return typeof value === "number" && Number.isSafeInteger(value) && value > 0
		? value
		: 0;
}

/** The row `value` is, or nothing where a field of it can't be taken. */
function rowIn(value: unknown): ChemosenseRow | undefined {
	if (!isRecord(value)) return undefined;
	const { quest, title, document, passage } = value;
	if (typeof quest !== "string" || !isId(quest)) return undefined;
	if (prefixOf(quest) !== "QEST") return undefined;
	if (typeof document !== "string" || document.length > 255) return undefined;
	if (!DOCUMENT_NAME.test(document)) return undefined;
	if (typeof passage !== "string") return undefined;
	const said = cutWhole(oneLine(passage), PASSAGE_CHARS);
	if (said === "") return undefined;
	const named =
		typeof title === "string" ? cutWhole(oneLine(title), TITLE_CHARS) : "";
	return {
		quest,
		...(named ? { title: named } : {}),
		document,
		passage: said,
	};
}

/** What a machine's node `value` said: its rows that can be taken, once a quest. */
function saidIn(value: Record<string, unknown>): ChemosenseSaid {
	const rows: ChemosenseRow[] = [];
	const given = Array.isArray(value.rows) ? value.rows : [];
	for (const one of given.slice(0, ROWS_MOST)) {
		const row = rowIn(one);
		if (row && !rows.some((earlier) => earlier.quest === row.quest)) {
			rows.push(row);
		}
	}
	return {
		rows,
		// A row that can't be taken is still a quest that says the words.
		more: countIn(value.more) + given.length - rows.length,
		quests: countIn(value.quests),
	};
}

/**
 * The machine `value` is, or nothing where it names none, or says both
 * what it said and why it was silent, or neither: rows beside a reason
 * for silence are no machine's answer.
 */
function machineIn(value: unknown): ChemosenseMachine | undefined {
	if (!isRecord(value)) return undefined;
	const { machine, said, silent } = value;
	if (typeof machine !== "string" || !isName(machine)) return undefined;
	if (said !== undefined && silent !== undefined) return undefined;
	if (isRecord(said)) return { machine, said: saidIn(said) };
	if (typeof silent !== "string") return undefined;
	const why = cutWhole(oneLine(silent), WHY_CHARS);
	return { machine, silent: why || "it gave no reason" };
}

/**
 * How a node from before the ask refuses it: the worker socket's own
 * sentence for an ask it doesn't know, or a request its parser knows no
 * variant for.
 */
const FROM_BEFORE =
	/^(?:not an ask of the worker socket\b|not a request: unknown variant `Chemosense`)/u;

const UNREAD = "its node's answer wasn't one it could read";

/** What a node's answering `line` says. */
export function chemosenseFrom(line: string): Chemosensed {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		return { unanswered: UNREAD };
	}
	if (!isRecord(answer)) return { unanswered: UNREAD };
	if (typeof answer.Err === "string") {
		if (FROM_BEFORE.test(answer.Err)) return { older: true };
		const why = cutWhole(oneLine(answer.Err), WHY_CHARS);
		return { refused: why || "its node refused, saying nothing of why" };
	}
	const ok = isRecord(answer.Ok) ? answer.Ok.Chemosense : undefined;
	if (!isRecord(ok) || !Array.isArray(ok.machines)) {
		return { unanswered: "its node's answer named no machine" };
	}
	const machines: ChemosenseMachine[] = [];
	for (const one of ok.machines.slice(0, MACHINES_MOST)) {
		const machine = machineIn(one);
		// The first is the asking node's own: one that can't be taken would
		// pass the next machine off as this one.
		if (machine === undefined && machines.length === 0) {
			return { unanswered: UNREAD };
		}
		if (machine !== undefined) machines.push(machine);
	}
	return machines.length > 0
		? { machines }
		: { unanswered: "its node's answer named no machine" };
}

/**
 * Asks the node serving `socket` which quests' records say `words`, at
 * most `most` rows a machine. The words are asked as they are given
 * ({@link chemosenseWords} says which may be), and with none nothing
 * is asked. A `signal` that stops ends the wait and rejects as the stop
 * it is.
 */
export async function askChemosense(
	socket: string | undefined,
	words: readonly string[],
	most: number,
	patience: number = CHEMOSENSE_PATIENCE_MS,
	signal?: AbortSignal,
): Promise<Chemosensed> {
	if (socket === undefined) {
		return { none: "this machine names no node's socket" };
	}
	if (words.length === 0) {
		return { none: "the need holds no word a node is asked" };
	}
	const rows = Math.max(1, Math.min(ROWS_MOST, Math.floor(most) || 1));
	const heard = await hearAt(
		socket,
		{ Chemosense: { words, most: rows } },
		patience,
		signal,
	);
	signal?.throwIfAborted();
	if (heard.kind === "answered") return chemosenseFrom(heard.line);
	if (heard.kind === "unreached") {
		return { none: "no node answers at this machine's socket" };
	}
	return {
		unanswered: heard.hungUp
			? "its node took the ask and hung up without answering"
			: `its node took the ask and said nothing in ${Math.round(patience / 1000)} seconds`,
	};
}
