/**
 * A quest this room wasn't given, read through its node.
 *
 * A room's quests are the files its node shares with every lane: the
 * quests the room was given. A session there that named any other (its
 * orchestrator's, a peer's, the plan a message cites) was told no
 * quest or document had the id, though the machine the room hangs from
 * keeps it. So where this machine's own files hold nothing by an id
 * and it names a node's worker socket, `show` asks the node for that
 * one quest (lib/mesh/hyphae.ts), and the node asks that machine.
 *
 * What comes back is read and never written: nothing is laid on the
 * room's disk, no verb that edits takes such an id, and `load` says
 * where to read it, asking nothing. The ask may wait a minute and
 * three quarters on a slow link, so it is made after the quest tool's
 * shared turn, where it holds no other conversation's calls, and a
 * stopped call ends it. A document is asked by its quest and its name, and a
 * document's id alone names no quest, so the documents of each quest
 * shown this way are remembered for the session, and `show` of one of
 * their ids then finds it. Words searched in such a quest's README are
 * searched in its Journey too, asked for file by file
 * (lib/internal/quest/documents/far-journey.ts).
 *
 * A session that held a document's id and its hypha's still paid two
 * calls, and could read nothing a far hypha attaches, which no id
 * names (4KG38Y's need, pain-6f906da69a). So `show` takes a hypha
 * with what is read beneath it after a slash: a document's id, which
 * is asked for at once; `attachments`, which lists what the hypha
 * attaches; or one of those by the name the list gives
 * (lib/internal/quest/documents/far-attached.ts). An attachment is
 * said whole where it is short and outlined as a document is where it
 * is long. A hypha this machine's own files hold is refused that way
 * with where its files are.
 *
 * The tool names a hypha by its tag, which says nothing of the day
 * the long id holds. On 17 December a session on a room showed ten
 * hyphae by the tags its peers go by and was told of nine that no
 * hypha had the id, each kept by the machine the room hangs from
 * (CWDIDP's need, pain-68dff3c773). So a tag no folder here ends in
 * is given its long id from what the session holds, asking nothing:
 * a hypha it was shown this way, the leading hypha such a record
 * named, and the hypha a cell the mesh shows extends. Where exactly
 * one ends in the tag it is read as its long id is, and where
 * several do the refusal names them. Where none does the node is
 * asked by the tag itself, which it answers where one hypha it knows
 * of ends in it, the record saying the long id (Jitsusama/core.nix
 * #14188); its no is said with the long id to give instead, as a
 * node from before that ask refuses a tag as an id it doesn't hold.
 *
 * A machine whose node serves no worker socket, as a person's laptop,
 * holds only the hyphae it was given too, and the realm bounds what a
 * session there may read, not the machine (the person's word of 16
 * December). So where it names no worker socket and its realm has a
 * node, that node's own socket is asked the same thing, and the node
 * asks the machines its links reach. What is said then names this
 * machine and not a room, and where the node says which machine's
 * copy it read, that machine is named.
 *
 * The other verbs that take a hypha's id and write nothing answered
 * from this machine's files alone, so `sessions`, `expand` and
 * `ancestors` said no hypha had the id, and `locate` that no hypha
 * owned it, of a hypha that stands on another machine of the realm:
 * on 16 December `sessions` was refused so five times in four
 * sessions (VTE40Q's need, pain-68dff3c773), and nothing in the words
 * said the hypha was anywhere at all. So each asks the node for the
 * hypha's record alone, with no document, and says what the record
 * gives. `locate` answers the hypha with where it is kept.
 * `ancestors` answers the hypha the record names above it, and the
 * chain above that where this machine's files hold it. `sessions`
 * answers the cells the mesh shows extending the hypha, each by its
 * address (cells.ts). `expand` reads what only the keeping machine's
 * files say, the hyphae whose records name it above them, so it is
 * refused in words that say which machine keeps the hypha, where its
 * node named one, and the call that reads it. A
 * record's title is said inside marks, as that machine's word. Of
 * the verbs that write only a close asks, to say where the hypha is
 * kept (close.ts); each other keeps its own refusal.
 *
 * On a machine that names neither nothing is asked: its own files are
 * every quest it has.
 */

import { join } from "node:path";
import { isTag, tagOf } from "../../../../lib/core/quest/said.ts";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { isId } from "../../../../lib/internal/quest/creation/id.ts";
import { holding } from "../../../../lib/internal/quest/documents/document-search.ts";
import {
	ATTACHMENTS,
	attachedIn,
	attachedName,
} from "../../../../lib/internal/quest/documents/far-attached.ts";
import {
	farJourney,
	keptWhy,
} from "../../../../lib/internal/quest/documents/far-journey.ts";
import {
	askHypha,
	askHyphaOfNode,
	type Hypha,
	type HyphaRecord,
	isQuestId,
} from "../../../../lib/mesh/hyphae.ts";
import { nodeSocket } from "../../../../lib/mesh/node.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import { count } from "../../../../lib/ui/count.ts";
import { displayPath } from "../../../../lib/ui/path.ts";
import { ancestorsOf, getQuestEntry } from "../../lookup.ts";
import type { QuestState } from "../../state.ts";
import { addressOf } from "../address.ts";
import { readText, wordsSought } from "../document.ts";
import { subdirForDocumentId } from "../queries.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "../shared.ts";
import { type CellSeen, extending, farSessions } from "./cells.ts";

/** Asks a node for a quest's record, and one document's text beside it. */
export type FarAsk = (
	quest: string,
	document?: string,
	signal?: AbortSignal,
) => Promise<Hypha>;

/**
 * Asks this machine's node: at the worker socket where the machine
 * names one, and else at the socket its realm's node serves itself.
 */
export const askNode: FarAsk = (quest, document, signal) => {
	const worker = workerSocket();
	return worker === undefined
		? askHyphaOfNode(nodeSocket(), quest, document, undefined, signal)
		: askHypha(worker, quest, document, undefined, signal);
};

/**
 * What this machine is called where its node is spoken of: a machine
 * where it names no worker socket and its realm's node serves its own,
 * which a laptop or a desktop does and no room; and else a room, as
 * these words were written for. Where it names neither, no call here
 * asks anything.
 */
export function placeSaid(): "room" | "machine" {
	return workerSocket() === undefined && nodeSocket() !== undefined
		? "machine"
		: "room";
}

/** Reads the mesh's cells: the hypha each says it extends, and how it is reached. */
export type FarPresent = () => Promise<readonly CellSeen[]>;

/** The realm's mesh as this machine holds it, read off the thread. */
export const onMesh: FarPresent = () =>
	createPresences(join(stateDir("mesh-workflow"), "presence")).listed();

/** `here`, the machine's own refusal, with `more` said after it. */
function saidAfter(here: QuestResult, more: string): QuestResult {
	return here.ok ? here : { ok: false, guidance: `${here.guidance} ${more}` };
}

/** The quest a document shown through the node belongs to, and its name. */
interface Named {
	readonly quest: string;
	readonly name: string;
}

/** How many documents are remembered; the oldest go first. */
const SEEN_MOST = 4_096;

/** How many hyphae's tags are remembered; the oldest go first. */
const TAGS_MOST = 1_024;

/** How many of a quest's documents a showing lists. */
const DOCUMENTS_LISTED = 60;

/**
 * Where a hypha read this way is kept: on `from`, the machine its node
 * says answered, or on another machine where the node named none.
 */
export function keptOn(from: string | undefined): string {
	return `kept on ${from ?? "another machine"}`;
}

/**
 * Where an outline says a document read this way is kept, or whose
 * copy it was read from where the machine asked first gave no answer:
 * a copy is as old as its keeping, so it is never said as the hypha.
 */
function keptElsewhere({ from, asked, asOf }: Read): string {
	return from !== undefined && asked !== undefined
		? `read from ${from}'s copy of it (newest change there: ${asOf ?? "unknown"}), since ${asked} gave no answer`
		: `${keptOn(from)} and read through this ${placeSaid()}'s node`;
}

function seen(state: QuestState): Map<string, Named> {
	state.shownElsewhere ??= new Map();
	return state.shownElsewhere;
}

/** The id a document's name gives it, where it is named as one. */
function documentId(name: string): string | undefined {
	const id = /^[a-z]+\/([A-Z]{4}-\d{8}-[0-9A-Z]{6})\.md$/u.exec(name)?.[1];
	return id !== undefined &&
		isId(id) &&
		name === `${subdirForDocumentId(id)}/${id}.md`
		? id
		: undefined;
}

function tagged(state: QuestState): Map<string, string> {
	state.taggedElsewhere ??= new Map();
	return state.taggedElsewhere;
}

/** Keeps the long id of `record`'s hypha and of its leading one, by tag. */
function rememberTags(state: QuestState, record: HyphaRecord): void {
	const known = tagged(state);
	for (const id of [record.parent, record.id]) {
		const tag = id === undefined ? undefined : tagOf(id);
		if (id === undefined || tag === undefined) continue;
		known.delete(tag);
		known.set(tag, id);
	}
	for (const tag of known.keys()) {
		if (known.size <= TAGS_MOST) break;
		known.delete(tag);
	}
}

/**
 * The long ids ending in `tag` that this session holds: the one it was
 * shown through the node, or else each a cell on the mesh says it
 * extends, once each and in order. The mesh's word is another
 * machine's writing, so only one shaped as a hypha's id is taken.
 */
async function endingIn(
	state: QuestState,
	tag: string,
	present: FarPresent,
): Promise<string[]> {
	const shown = tagged(state).get(tag);
	if (shown !== undefined) return [shown];
	const extended = (await present()).flatMap(({ quest: id }) =>
		id !== undefined && isQuestId(id) && tagOf(id) === tag ? [id] : [],
	);
	return [...new Set(extended)].sort();
}

/** Ids said as one phrase: one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/**
 * What is said of a tag the session holds no long id for, once the
 * node asked by it gave `heard`, which is no record of such a hypha.
 */
function noneByTag(tag: string, heard: Hypha): string {
	const node = `This ${placeSaid()}'s node`;
	const ending = `a hypha whose id ends in ${tag}`;
	const give = `If ${tag} is the tag of a hypha another machine keeps, show it by its long id, as mesh_recall names a record: QEST-YYYYMMDD-${tag}, with the day it germinated.`;
	if ("refused" in heard) {
		return `${node} was asked for ${ending} and says: ${heard.refused.replace(/\.$/u, "")}. ${give}`;
	}
	if ("unanswered" in heard) {
		return `${node} couldn't be asked for ${ending}: ${heard.unanswered}. ${give}`;
	}
	return `${node}, asked for ${ending}, named none, and nothing this session was shown, and no cell the mesh shows, names one. ${give}`;
}

/** Keeps `record`'s tags and its documents' ids for the session. */
export function remember(state: QuestState, record: HyphaRecord): void {
	rememberTags(state, record);
	const known = seen(state);
	for (const { name } of record.documents) {
		const id = documentId(name);
		if (id === undefined) continue;
		known.delete(id);
		known.set(id, { quest: record.id, name });
	}
	for (const id of known.keys()) {
		if (known.size <= SEEN_MOST) break;
		known.delete(id);
	}
}

/**
 * Whether `id` is one to ask this machine's node for: it names nothing
 * in this machine's own files, and the machine names a worker socket
 * or a realm whose node serves a socket of its own.
 */
export function asksNode(state: QuestState, id: string | undefined): boolean {
	const named = id?.trim();
	if (!named) return false;
	if (workerSocket() === undefined && nodeSocket() === undefined) return false;
	return "refusal" in addressOf(state, named, { focused: false });
}

/** What a node's no comes to; nothing for a node from before the ask. */
function failed(id: string, heard: Hypha): QuestResult | undefined {
	const here = placeSaid() === "room" ? "This room's" : "This machine's";
	if ("unanswered" in heard) {
		return refuse(
			`${here} files hold no ${id}, and its node couldn't be asked for it: ${heard.unanswered}.`,
		);
	}
	if ("refused" in heard) {
		return refuse(
			`${here} files hold no ${id}, and its node says: ${heard.refused}`,
		);
	}
	return undefined;
}

function recordLines(record: HyphaRecord, heard: Read): string[] {
	const standing = [
		record.status ? `status ${record.status}` : undefined,
		record.priority ? `priority ${record.priority}` : undefined,
		record.parent ? `under ${record.parent}` : undefined,
	].filter(Boolean);
	const listed = record.documents.slice(0, DOCUMENTS_LISTED);
	const unlisted =
		record.documents.length - listed.length + Math.max(0, record.more);
	return [
		`${record.id}: ${record.title ?? "(untitled)"}`,
		`  ${[...standing, keptElsewhere(heard)].join(", ")}. It is read here, never written or loaded.`,
		"",
		`${count(record.documents.length + Math.max(0, record.more), "document")}, with their sizes in bytes:`,
		...listed.map((one) => {
			const id = documentId(one.name);
			return `- ${one.name} (${one.size.toLocaleString("en-CA")})${id ? `: show it with id ${id}` : ""}`;
		}),
		...(unlisted > 0 ? [`- and ${unlisted} more, not named here.`] : []),
		"",
		`What it attaches is listed by \`show\` with id ${record.id}/${ATTACHMENTS}.`,
	];
}

/** How a tag is given its long id: the node's ask, the mesh's cells and a stop. */
interface Finding {
	readonly ask: FarAsk;
	readonly present: FarPresent;
	readonly signal: AbortSignal | undefined;
}

/**
 * The id `given` names to a node: itself, or for a tag the one long id
 * ending in it that the session holds, `present` giving those the
 * mesh's cells extend, or else the one the node's record says when
 * asked by the tag. Where the session holds several, or the node
 * names none, `here` with what to give instead said after it.
 */
async function longIdOf(
	state: QuestState,
	given: string,
	here: QuestResult,
	{ ask, present, signal }: Finding,
): Promise<string | QuestResult> {
	if (!isTag(given)) return given;
	const ending = await endingIn(state, given, present);
	signal?.throwIfAborted();
	const [only] = ending;
	if (only !== undefined) {
		return ending.length === 1
			? only
			: saidAfter(
					here,
					`${ending.length} hyphae the mesh shows cells on end in ${given}, ${SAID_TOGETHER.format(ending)}: show the one meant by its long id.`,
				);
	}
	const heard = await ask(given, undefined, signal);
	// The record is another machine's writing: its id is taken only
	// where it is a hypha's and ends in the tag asked by.
	if (
		"record" in heard &&
		isQuestId(heard.record.id) &&
		tagOf(heard.record.id) === given
	) {
		remember(state, heard.record);
		return heard.record.id;
	}
	return saidAfter(here, noneByTag(given, heard));
}

/** What a verb reads of another machine's hypha with: the long `id` asked for, and its call. */
interface Far {
	readonly state: QuestState;
	readonly params: QuestToolParams;
	readonly here: QuestResult;
	readonly ask: FarAsk;
	readonly present: FarPresent;
	readonly signal: AbortSignal | undefined;
	readonly id: string;
	/** What the call named beneath the hypha `id`, after a slash. */
	readonly below?: string;
}

/**
 * The hypha `given` names and what it names beneath it, where it is
 * written as the one, a slash and the other. None for anything else.
 */
function beneath(
	given: string,
): { readonly hypha: string; readonly below: string } | undefined {
	const at = given.indexOf("/");
	const hypha = given.slice(0, Math.max(at, 0));
	const below = given.slice(at + 1);
	return below && (isTag(hypha) || isQuestId(hypha))
		? { hypha, below }
		: undefined;
}

/**
 * A verb's reading of what `params.id` names on another machine, where
 * `here` is this machine's own refusal of it. A tag is read as the one
 * long id ending in it that the session holds, `present` giving those
 * the mesh's cells extend, or that the node names when asked by the
 * tag, and is refused with what to give instead where neither names
 * one; `read` is given the long id. It answers `here` where no id is
 * named. A verb that `reads` beneath a hypha is given what the id
 * names after a slash apart from the hypha before it.
 */
const ofLongId =
	(read: (far: Far) => Promise<QuestResult>, reads?: "beneath") =>
	async (
		state: QuestState,
		params: QuestToolParams,
		here: QuestResult,
		ask: FarAsk = askNode,
		signal?: AbortSignal,
		present: FarPresent = onMesh,
	): Promise<QuestResult> => {
		const given = params.id?.trim();
		if (!given) return here;
		const finding = { ask, present, signal };
		const cut = reads === undefined ? undefined : beneath(given);
		const id = await longIdOf(state, cut?.hypha ?? given, here, finding);
		if (typeof id !== "string") return id;
		const far = { state, params, here, ask, present, signal, id };
		return read(cut === undefined ? far : { ...far, below: cut.below });
	};

/** The longest attachment said whole, in bytes; a longer one is outlined. */
const WHOLE_MOST = 24_000;

/** What `show` reads beneath a hypha another machine keeps. */
const READ_BENEATH = `a document by its id, \`${ATTACHMENTS}\` for the list of what it attaches, or one of those by the name the list gives`;

/**
 * What a hypha this machine's files hold is told of a call that named
 * something beneath it: nothing is asked of a node for it.
 */
function heldHere(id: string, folder: string): QuestResult {
	return refuse(
		`${id} is kept on this machine, so nothing beneath it is asked of a node: show a document of it by the document's id alone, and read what it attaches as files under ${displayPath(join(folder, ATTACHMENTS))}.`,
	);
}

/**
 * Show what `below` names of the attachments of `far`'s hypha: their
 * list, or one of them, whole where it is short and a call names no
 * part of it, and else as a document is read.
 */
async function attached(far: Far, below: string): Promise<QuestResult> {
	const { state, params, here, ask, signal, id } = far;
	const name = attachedName(below);
	if (name === undefined) {
		return saidAfter(
			here,
			`Beneath a hypha another machine keeps, \`show\` reads ${READ_BENEATH}.`,
		);
	}
	const heard = await ask(id, name, signal);
	if (!("record" in heard)) return failed(`${id}/${name}`, heard) ?? here;
	const { record, document } = heard;
	remember(state, record);
	const kept = keptElsewhere(heard);
	if (document === undefined || "kept" in document) {
		return refuse(
			document
				? `${name} of ${id} stays on the machine that keeps it: ${keptWhy(document.kept)}. Its node answers only that it is there.`
				: `This ${placeSaid()}'s node answered for ${id} with no text of ${name}. \`show\` with id ${id}/${ATTACHMENTS} lists what it attaches.`,
		);
	}
	const details = { far: id, readOnly: true };
	if (name === ATTACHMENTS) {
		const { files, unnamed } = attachedIn(document.said);
		const named = files.filter((one) => attachedName(one.name) !== undefined);
		const unlisted = unnamed + files.length - named.length;
		return ok(
			[
				`${id} attaches ${count(named.length + unlisted, "file")}, ${kept}, with their sizes in bytes:`,
				...named.map(
					(one) =>
						`- ${one.name} (${one.bytes.toLocaleString("en-CA")}): show it with id ${id}/${one.name}`,
				),
				...(unlisted > 0 ? [`- and ${unlisted} more, not named here.`] : []),
			].join("\n"),
			{ ...details, attached: named },
		);
	}
	const { said } = document;
	const part = Boolean(params.title?.trim() || params.query?.trim());
	const bytes = Buffer.byteLength(said);
	if (!part && bytes <= WHOLE_MOST) {
		return ok(
			[
				`${name} of ${id}, ${bytes.toLocaleString("en-CA")} bytes, ${kept}:`,
				"",
				said,
			].join("\n"),
			{ ...details, document: name, text: said },
		);
	}
	const text = readText(
		{
			name: `${id}/${name}`,
			where: kept,
			text: said,
			readOnly: true,
			hypha: id,
		},
		params,
	);
	return text.ok ? ok(text.message, { ...text.details, ...details }) : text;
}

/**
 * Show the quest or document `params.id` names by asking this
 * machine's node, where `here` is the machine's own refusal of it. It
 * answers `here` where the id is none a node is asked for or the node
 * is one from before the ask.
 */
export const showFar = ofLongId(async (far) => {
	const { state, here, id, below } = far;
	if (below !== undefined) {
		const held = getQuestEntry(state, id);
		if (held) return heldHere(id, held.dir);
		const folder = isId(below) ? subdirForDocumentId(below) : undefined;
		return folder
			? shown(far, below, { quest: id, name: `${folder}/${below}.md` })
			: attached(far, below);
	}
	const named: Named | undefined = isQuestId(id)
		? { quest: id, name: "README.md" }
		: seen(state).get(id);
	if (named === undefined) {
		const folder = isId(id) ? subdirForDocumentId(id) : undefined;
		if (!folder) return here;
		// A document's id alone names its hypha to a node that reads
		// one. The record answered is another machine's writing, so it
		// is taken only where it is a hypha's and names the document.
		const name = `${folder}/${id}.md`;
		const heard = await far.ask(id, undefined, far.signal);
		const names =
			"record" in heard &&
			isQuestId(heard.record.id) &&
			heard.record.documents.some((document) => document.name === name);
		return names
			? shown(far, id, { quest: heard.record.id, name })
			: saidAfter(
					here,
					`If it is a document of a hypha kept on another machine, give its hypha before it, as \`show\` with id <the hypha's tag>/${id}, or show that hypha by its id first: its record names its documents, and this then finds it.`,
				);
	}
	return shown(far, id, named);
}, "beneath");

/**
 * Show `id`, a far hypha or a document of one, by asking the node for
 * the file `named` says it is: the hypha's README, or the document.
 */
async function shown(far: Far, id: string, named: Named): Promise<QuestResult> {
	const { state, params, here, ask, signal } = far;
	const quest = isQuestId(id);
	const heard = await ask(named.quest, named.name, signal);
	if (!("record" in heard)) return failed(id, heard) ?? here;
	const { record, document, from } = heard;
	remember(state, record);
	const section = Boolean(params.title?.trim() || params.query?.trim());
	const said = document && "said" in document ? document.said : undefined;
	// A README's words are searched in its hypha's Journey too, which
	// the node is asked for only where the search reads lines at all.
	const sought =
		quest && said !== undefined ? wordsSought(said, params) : undefined;
	const journey =
		sought === undefined
			? undefined
			: await farJourney(
					(file) => ask(named.quest, file, signal),
					record,
					holding(sought),
					{ kept: keptElsewhere(heard), place: placeSaid() },
				);
	const text =
		said === undefined
			? undefined
			: readText(
					{
						name: id,
						where: keptElsewhere(heard),
						text: said,
						readOnly: true,
						...(journey ? { journey } : {}),
						...(quest ? {} : { hypha: named.quest }),
					},
					params,
				);
	if (!quest || section) {
		if (text) {
			return text.ok
				? ok(text.message, { ...text.details, far: record.id, readOnly: true })
				: text;
		}
		return refuse(
			document && "kept" in document
				? `${id}'s text stays on the machine that keeps it: ${keptWhy(document.kept)}. Its node answers only that it is there.`
				: `This ${placeSaid()}'s node answered for ${named.quest} with no text of ${named.name}.`,
		);
	}
	const lines = recordLines(record, heard);
	if (text?.ok) lines.push("", "Its README:", "", text.message);
	else if (document && "kept" in document) {
		lines.push(
			"",
			`Its README's text stays on the machine that keeps it: ${keptWhy(document.kept)}.`,
		);
	}
	return ok(lines.join("\n"), {
		far: record.id,
		record,
		...(from === undefined ? {} : { from }),
		readOnly: true,
	});
}

/**
 * `here`, the machine's own refusal to load `id`, saying too where a
 * quest this room wasn't given is read. It asks the node nothing: the
 * load is refused whatever the node would say. It names the share that
 * lets a session work on the quest on `machine`, this one, word for
 * word: on 5 December a seat told only that it needed a share asked
 * home for a bare one, which gave it the quest to read only (K205V7).
 * A machine that names no worker socket is told where it is read and
 * no more: a share for a seat is a room's.
 */
export function loadFar(
	here: QuestResult,
	id: string | undefined,
	machine: string = thisMachine(),
): QuestResult {
	const named = id?.trim();
	if (!named || !isQuestId(named)) return here;
	if (placeSaid() === "machine") {
		return saidAfter(
			here,
			`If another machine of the realm keeps it, \`hypha show ${named}\` reads it through this machine's node.`,
		);
	}
	return saidAfter(
		here,
		`If another machine keeps it, \`hypha show\` reads it through this room's node. Working on it here takes a share of it given to this room for its seat: a session on the machine that keeps it gives one with \`hypha inoculate\`, or by hand with \`mycelium share ${named} --to ${machine} --for-a-session\` (\`--seat\` where its mycelium knows only that). Shared without it, the hypha is here to read only.`,
	);
}

/** A hypha's record as a node gave it, and the machine it named. */
type Read = Extract<Hypha, { readonly record: unknown }>;

/** The hypha above a far one, traced on through this machine's files. */
function traced(
	state: QuestState,
	id: string,
	{ record, from }: Read,
): QuestResult {
	const above = record.parent;
	if (above === undefined) {
		return ok(
			`${id} is top-level; it has no ancestors, as ${from ?? "another machine"}'s record of it says.`,
			{ ancestors: [], far: id },
		);
	}
	const entry = getQuestEntry(state, above);
	const chain = entry
		? [
				{
					id: above,
					title: entry.doc.title ?? null,
					kind: entry.doc.frontMatter.kind,
					status: entry.doc.frontMatter.status,
				},
				...(ancestorsOf(state, above) ?? []),
			]
		: [];
	const lines = entry
		? chain.map((one, depth) =>
				`${"  ".repeat(depth)}-> ${one.id} ${one.title ?? ""} [${one.status}]`.trimEnd(),
			)
		: [
				`-> ${above} (this ${placeSaid()}'s files hold no record of it: \`hypha ancestors ${above}\` traces on from it)`,
			];
	return ok(
		[
			...lines,
			"",
			`${id} is ${keptOn(from)}, whose record of it names the hypha above it.`,
		].join("\n"),
		{ ancestors: chain, above, far: id },
	);
}

/**
 * What `sessions`, `expand` or `ancestors` comes to for the hypha
 * `params.id` names, which this machine's files hold no record of and
 * `here` refused: the node's record of it said as the verb can, with
 * the cells the mesh shows on it for `sessions`, or the node's own
 * no. A tag is read as `show` reads one. It answers `here` where the
 * id is no hypha's or the node is one from before the ask.
 */
export const readFar = ofLongId(async (far) => {
	const { state, params, here, ask, present, signal, id } = far;
	if (!isQuestId(id)) return here;
	const heard = await ask(id, undefined, signal);
	if (!("record" in heard)) return failed(id, heard) ?? here;
	remember(state, heard.record);
	if (params.action === "ancestors") return traced(state, id, heard);
	const { title } = heard.record;
	const place = placeSaid();
	if (params.action === "sessions") {
		const cells = extending(await present(), id);
		signal?.throwIfAborted();
		return farSessions({ id, title, from: heard.from, place }, cells);
	}
	return refuse(
		`${id}${title ? ` («${title}»)` : ""} is ${keptOn(heard.from)}, and this ${place}'s files hold no record of it, so the hyphae under it aren't listed here. \`hypha show ${id}\` reads its record and its README through this ${place}'s node.`,
	);
});

/** Whether `here` is `locate`'s answer that no hypha owns what it named. */
function ownedByNone(here: QuestResult): here is QuestResult & { ok: true } {
	const hits = here.ok ? here.details?.hits : undefined;
	return Array.isArray(hits) && hits.length === 0;
}

/**
 * What `locate` comes to for a hypha's id that `here` found no owner
 * of in this machine's files: the hypha as the node's record gives
 * it, with where it is kept and the call that reads it, or `here`
 * with the node's no said after it. A tag is read as the one long id
 * the session holds for it or the node names by it, and anything else
 * it was asked to locate, an alias or a session, asks the node
 * nothing; a tag the node names no hypha by is left as `here`.
 */
export async function locateFar(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	ask: FarAsk = askNode,
	signal?: AbortSignal,
	present: FarPresent = onMesh,
): Promise<QuestResult> {
	const given = (params.id ?? params.query ?? "").trim();
	if (!ownedByNone(here) || !given) return here;
	const id = await longIdOf(state, given, here, { ask, present, signal });
	if (typeof id !== "string" || !isQuestId(id)) return here;
	const heard = await ask(id, undefined, signal);
	const place = placeSaid();
	if ("record" in heard) {
		const { record, from } = heard;
		remember(state, record);
		return ok(
			`hypha: ${id} ${record.title ?? ""}`.trimEnd() +
				` (${keptOn(from)}; \`hypha show ${id}\` reads it through this ${place}'s node)`,
			{ hits: [], far: id, record, ...(from ? { from } : {}) },
		);
	}
	if ("refused" in heard) {
		return ok(
			`${here.message} This ${place}'s node was asked for it and says: ${heard.refused}`,
			{ ...here.details },
		);
	}
	return "unanswered" in heard
		? ok(
				`${here.message} This ${place}'s node couldn't be asked for it: ${heard.unanswered}.`,
				{ ...here.details },
			)
		: here;
}
