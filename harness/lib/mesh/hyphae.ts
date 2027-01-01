/**
 * A quest read through a room's node: mycelium's hyphae ask.
 *
 * A room holds the quests it was given, as files its node shares with
 * every lane. Any other quest is kept by the machine the room hangs
 * from, and a session on the room couldn't read it at all: `quest show`
 * said no quest went by the id. The node's worker socket answers one
 * quest's record, and one document's text beside it, and where its own
 * index holds none it asks that machine (mycelium #939 and
 * #1060, before it moved here; FCF1K1's shapes of 5 December). This is that ask and the
 * reading of its answer.
 *
 * A machine whose node serves no worker socket, as a person's laptop,
 * keeps only the hyphae it was given too, and a session there asks its
 * node's own socket the same thing under the word that socket reads
 * ({@link askHyphaOfNode}); the node asks the machines its links reach,
 * and its answer is read as the worker socket's is.
 *
 * A quest is asked for by its long id, or by its tag standing alone,
 * which a node answers where one quest it knows of ends in it; its
 * record then says the long id (Jitsusama/core.nix #14188).
 *
 * A hypha given a new id where it is kept answers there to that id
 * alone, and what cites it elsewhere still says the id it had. So a
 * long id the node knows no hypha by is asked for once more as the
 * hypha's other id, and a record under either id is the one asked for.
 *
 * The answer is text another machine wrote, so it is taken by shape
 * alone: a record is the quest that was asked for or it is no answer,
 * each field is the kind of word it should be or is left out, and a
 * refusal is said on one line of bounded length. A document's text is
 * handed on whole up to {@link SAID_MOST}, for the caller to frame as
 * what it is.
 */

import { isTag, tagOf } from "../core/quest/said.ts";
import {
	isHyphaId,
	isId,
	sameHypha,
	twinOf,
} from "../internal/quest/creation/id.ts";
import { isRecord } from "../internal/record.ts";
import { hearAt } from "./node.ts";
import { cutWhole, isName, oneLine } from "./one-line.ts";

/**
 * How long the node has to answer. It waits up to ten seconds for a
 * turn and up to ninety on the machine it hangs from (FCF1K1 ff8f1fc4),
 * so anything sooner would read a slow link as silence.
 */
export const HYPHA_PATIENCE_MS = 105_000;

/** How much of a refusal's words is said. */
const REFUSAL_CHARS = 400;

/** How much of a quest's title is said. */
const TITLE_CHARS = 200;

/**
 * How many of a record's documents are read. Those past it, and those
 * whose name is none to take, are counted with the ones the node didn't
 * name.
 */
const DOCUMENTS_MOST = 2_048;

/**
 * The longest text taken of one document, in characters: the node sends
 * a megabyte at most, and one that sent more is read as too long.
 */
export const SAID_MOST = 1_048_576;

/** A time as a node says one; its `unknown` and anything else is none. */
const TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,9})?Z$/u;

/** A document a quest's record names: its path from the quest's folder. */
export interface HyphaDocument {
	readonly name: string;
	readonly size: number;
}

/** What a node holds of one quest. */
export interface HyphaRecord {
	readonly id: string;
	readonly title?: string;
	readonly status?: string;
	readonly priority?: string;
	readonly parent?: string;
	readonly documents: readonly HyphaDocument[];
	/** How many more documents the quest has than are named. */
	readonly more: number;
}

/**
 * A document as the node answered it: its whole text, or the word for
 * why it stays where it is kept (`Home`, `Token`, `Long`, or one this
 * version doesn't know, read as kept all the same).
 */
export type HyphaText = { readonly said: string } | { readonly kept: string };

/** What asking a node for a quest comes to. */
export type Hypha =
	| {
			readonly record: HyphaRecord;
			readonly document?: HyphaText;
			/** The machine whose record it is; none where it is the node's own. */
			readonly from?: string;
			/** The machine asked first that said nothing, `from` holding a copy. */
			readonly asked?: string;
			/** When the newest of that copy changed on `from`, where it says. */
			readonly asOf?: string;
	  }
	/** The node's own words for why not, on one line. */
	| { readonly refused: string }
	/** No node answered, or what answered can't be read. */
	| { readonly unanswered: string }
	/** The node is one from before the ask, so it has nothing to say. */
	| { readonly older: true };

/** Whether `id` is shaped as a quest's id, which is all a node is asked. */
export function isQuestId(id: string): boolean {
	return isHyphaId(id);
}

/** A document's name as a record may give it: a plain path downward. */
const DOCUMENT_NAME =
	/^[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9][A-Za-z0-9._-]*)*$/u;

/** A status or a priority: one lower-case word. */
const WORD = /^[a-z][a-z-]{0,23}$/u;

/** The documents `value` names that can be taken, and how many it has. */
function documentsIn(value: unknown): {
	readonly documents: HyphaDocument[];
	readonly given: number;
} {
	if (!Array.isArray(value)) return { documents: [], given: 0 };
	const documents: HyphaDocument[] = [];
	for (const one of value.slice(0, DOCUMENTS_MOST)) {
		if (!isRecord(one)) continue;
		const { name, size } = one;
		if (typeof name !== "string" || !DOCUMENT_NAME.test(name)) continue;
		if (name.length > 255) continue;
		documents.push({
			name,
			size:
				typeof size === "number" && Number.isSafeInteger(size) && size > 0
					? size
					: 0,
		});
	}
	return { documents, given: value.length };
}

/**
 * Whether `id` is the id of the quest asked for as `quest`: `quest`
 * itself or the same hypha's other id, for a tag a quest's long id
 * ending in it, or for a document's id a quest's long id whose record
 * `names` that document.
 */
function answers(id: unknown, quest: string, names: boolean): id is string {
	if (typeof id !== "string") return false;
	if (sameHypha(id, quest)) return !isTag(quest);
	if (!isQuestId(id)) return false;
	return isTag(quest) ? tagOf(id) === quest : names;
}

/** Whether `documents` name one whose id is `asked`, a document's id. */
function listed(documents: readonly HyphaDocument[], asked: string): boolean {
	return (
		isId(asked) &&
		!isQuestId(asked) &&
		documents.some(({ name }) => name.endsWith(`/${asked}.md`))
	);
}

function recordIn(value: unknown, quest: string): HyphaRecord | undefined {
	if (!isRecord(value)) return undefined;
	const { id, title, status, priority, parent, more } = value;
	const { documents, given } = documentsIn(value.documents);
	if (!answers(id, quest, listed(documents, quest))) return undefined;
	const said =
		typeof title === "string" ? cutWhole(oneLine(title), TITLE_CHARS) : "";
	const unnamed =
		typeof more === "number" && Number.isSafeInteger(more) && more > 0
			? more
			: 0;
	return {
		id,
		...(said ? { title: said } : {}),
		...(typeof status === "string" && WORD.test(status) ? { status } : {}),
		...(typeof priority === "string" && WORD.test(priority)
			? { priority }
			: {}),
		...(typeof parent === "string" && isQuestId(parent) ? { parent } : {}),
		documents,
		more: unnamed + given - documents.length,
	};
}

function textIn(value: unknown): HyphaText | undefined {
	if (!isRecord(value)) return undefined;
	if (typeof value.Said === "string") {
		return value.Said.length > SAID_MOST
			? { kept: "Long" }
			: { said: value.Said };
	}
	if ("Kept" in value) {
		const why = value.Kept;
		return {
			kept:
				typeof why === "string" && /^[A-Za-z]{1,24}$/u.test(why) ? why : "kept",
		};
	}
	return undefined;
}

/**
 * How a node from before the ask refuses it: the worker socket's own
 * sentence for an ask it doesn't know (as `worker-leases.ts` reads it
 * for Leases), or a request its parser knows no variant for, under the
 * word either socket is asked by.
 */
const FROM_BEFORE =
	/^(?:not an ask of the worker socket\b|not a request: unknown variant `Hyphae?`)/u;

/** What a node's answering `line` says of `quest`. */
export function hyphaFrom(line: string, quest: string): Hypha {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		return { unanswered: "its node's answer wasn't one it could read" };
	}
	if (!isRecord(answer)) {
		return { unanswered: "its node's answer wasn't one it could read" };
	}
	if (typeof answer.Err === "string") {
		if (FROM_BEFORE.test(answer.Err)) return { older: true };
		const why = cutWhole(oneLine(answer.Err), REFUSAL_CHARS);
		return { refused: why || "its node refused, saying nothing of why" };
	}
	const ok = isRecord(answer.Ok) ? answer.Ok.Hypha : undefined;
	const record = isRecord(ok) ? recordIn(ok.record, quest) : undefined;
	if (!isRecord(ok) || record === undefined) {
		return { unanswered: `its node's answer held no record of ${quest}` };
	}
	const document = textIn(ok.document);
	const { from, asked, asOf } = ok;
	return {
		record,
		...(document ? { document } : {}),
		...(typeof from === "string" && isName(from) ? { from } : {}),
		...(typeof asked === "string" && isName(asked) ? { asked } : {}),
		...(typeof asOf === "string" && TIME.test(asOf) ? { asOf } : {}),
	};
}

/** The quest and the document an ask names, as either socket reads them. */
function named(quest: string, document: string | undefined) {
	return { quest, ...(document === undefined ? {} : { document }) };
}

/**
 * What `request`, an ask for `quest`, comes to at the node serving
 * `socket`, which a refusal names as this machine's `where`. A `signal`
 * that stops ends the wait and rejects as the stop it is.
 */
async function heardAt(
	{ socket, where }: { readonly socket: string; readonly where: string },
	request: unknown,
	quest: string,
	patience: number,
	signal?: AbortSignal,
): Promise<Hypha> {
	// A stop, before the ask or during it, ends the wait as no answer.
	const heard = await hearAt(socket, request, patience, signal);
	signal?.throwIfAborted();
	if (heard.kind === "answered") return hyphaFrom(heard.line, quest);
	if (heard.kind === "unreached") {
		return { unanswered: `no node answers at this machine's ${where}` };
	}
	return {
		unanswered: heard.hungUp
			? "its node took the ask and hung up without answering"
			: `its node took the ask and said nothing in ${Math.round(patience / 1000)} seconds`,
	};
}

/**
 * What the node at `at` says of `quest`, asked under `word`, the word
 * its socket reads. Where it refuses, and `quest` is a hypha's long
 * id, the hypha's other id is asked for the same way, and its record
 * is the answer; where that holds none either, the first refusal is.
 */
async function byEitherId(
	at: { readonly socket: string; readonly where: string },
	word: "Hyphae" | "Hypha",
	asked: { readonly quest: string; readonly document: string | undefined },
	patience: number,
	signal?: AbortSignal,
): Promise<Hypha> {
	const ask = (id: string) =>
		heardAt(at, { [word]: named(id, asked.document) }, id, patience, signal);
	const heard = await ask(asked.quest);
	const twin = twinOf(asked.quest);
	if (!("refused" in heard) || twin === undefined) return heard;
	const other = await ask(twin);
	return "record" in other ? other : heard;
}

/**
 * Asks the node serving the worker socket `socket` for `quest`'s record,
 * and for the text of its `document` where one is named. A `signal`
 * that stops ends the wait and rejects as the stop it is.
 */
export async function askHypha(
	socket: string | undefined,
	quest: string,
	document?: string,
	patience: number = HYPHA_PATIENCE_MS,
	signal?: AbortSignal,
): Promise<Hypha> {
	if (socket === undefined) {
		return { unanswered: "this machine names no node's worker socket" };
	}
	return await byEitherId(
		{ socket, where: "worker socket" },
		"Hyphae",
		{ quest, document },
		patience,
		signal,
	);
}

/**
 * Asks the node serving its own socket `socket` for `quest`'s record,
 * and for the text of its `document` where one is named, as
 * {@link askHypha} asks a worker socket: the same answer, asked under
 * the word a node's own socket reads. A round of the machines its links
 * reach ends within the same patience.
 */
export async function askHyphaOfNode(
	socket: string | undefined,
	quest: string,
	document?: string,
	patience: number = HYPHA_PATIENCE_MS,
	signal?: AbortSignal,
): Promise<Hypha> {
	if (socket === undefined) {
		return { unanswered: "this machine names no realm whose node to ask" };
	}
	return await byEitherId(
		{ socket, where: "node socket" },
		"Hypha",
		{ quest, document },
		patience,
		signal,
	);
}
