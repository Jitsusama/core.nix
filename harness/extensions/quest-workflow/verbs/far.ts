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
 * A node is asked for a quest by its long id alone, and the tool names
 * a hypha by its tag, which says nothing of the day the long id holds.
 * On 17 December a session on a room showed ten hyphae by the tags its
 * peers go by and was told of nine that no hypha had the id, each kept
 * by the machine the room hangs from (CWDIDP's need, pain-68dff3c773).
 * So a tag no folder here ends in is given its long id from what the
 * session holds without asking anything: a hypha it was shown this
 * way, the leading hypha such a record named, and the hypha a cell the
 * mesh shows extends. Where exactly one ends in the tag it is read as
 * its long id is; else the refusal says to give the long id, since no
 * ask of a node's resolves a tag.
 *
 * On a machine that names no worker socket nothing is asked: its own
 * files are every quest it has.
 */

import { join } from "node:path";
import { isTag, tagOf } from "../../../lib/core/quest/said.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { isId } from "../../../lib/internal/quest/creation/id.ts";
import {
	farJourney,
	KEPT_ELSEWHERE,
	keptWhy,
} from "../../../lib/internal/quest/documents/far-journey.ts";
import {
	askHypha,
	type Hypha,
	type HyphaRecord,
	isQuestId,
} from "../../../lib/mesh/hyphae.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { count } from "../../../lib/ui/count.ts";
import type { QuestState } from "../state.ts";
import { addressOf } from "./address.ts";
import { holding, readText, wordsSought } from "./document.ts";
import { subdirForDocumentId } from "./queries.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** Asks a node for a quest's record, and one document's text beside it. */
export type FarAsk = (
	quest: string,
	document?: string,
	signal?: AbortSignal,
) => Promise<Hypha>;

const askNode: FarAsk = (quest, document, signal) =>
	askHypha(workerSocket(), quest, document, undefined, signal);

/** Reads the hyphae the mesh's cells say they extend, by long id. */
export type FarPresent = () => Promise<readonly string[]>;

/** The realm's mesh as this machine holds it, read off the thread. */
const onMesh: FarPresent = async () => {
	const present = await createPresences(
		join(stateDir("mesh-workflow"), "presence"),
	).listed();
	return present.flatMap(({ quest }) => (quest === undefined ? [] : [quest]));
};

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
	const extended = (await present()).filter(
		(id) => isQuestId(id) && tagOf(id) === tag,
	);
	return [...new Set(extended)].sort();
}

/** Ids said as one phrase: one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/** What is said of a tag that names no one hypha to ask a node for. */
function noneByTag(tag: string, ending: readonly string[]): string {
	return ending.length > 1
		? `${ending.length} hyphae the mesh shows cells on end in ${tag}, ${SAID_TOGETHER.format(ending)}: show the one meant by its long id.`
		: `This room's node is asked for a hypha by its long id alone, and nothing this session was shown, and no cell the mesh shows, names one ending in ${tag}. If ${tag} is the tag of a hypha another machine keeps, show it by its long id, as mesh_recall names a record: QEST-YYYYMMDD-${tag}, with the day it germinated.`;
}

function remember(state: QuestState, record: HyphaRecord): void {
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
 * in this machine's own files, and the machine names a worker socket.
 */
export function asksNode(state: QuestState, id: string | undefined): boolean {
	const named = id?.trim();
	if (!named || workerSocket() === undefined) return false;
	return "refusal" in addressOf(state, named, { focused: false });
}

/** What a node's no comes to; nothing for a node from before the ask. */
function failed(id: string, heard: Hypha): QuestResult | undefined {
	if ("unanswered" in heard) {
		return refuse(
			`This room's files hold no ${id}, and its node couldn't be asked for it: ${heard.unanswered}.`,
		);
	}
	if ("refused" in heard) {
		return refuse(
			`This room's files hold no ${id}, and its node says: ${heard.refused}`,
		);
	}
	return undefined;
}

function recordLines(record: HyphaRecord): string[] {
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
		`  ${[...standing, KEPT_ELSEWHERE].join(", ")}. It is read here, never written or loaded.`,
		"",
		`${count(record.documents.length + Math.max(0, record.more), "document")}, with their sizes in bytes:`,
		...listed.map((one) => {
			const id = documentId(one.name);
			return `- ${one.name} (${one.size.toLocaleString("en-CA")})${id ? `: show it with id ${id}` : ""}`;
		}),
		...(unlisted > 0 ? [`- and ${unlisted} more, not named here.`] : []),
	];
}

/**
 * Show the quest or document `params.id` names by asking this
 * machine's node, where `here` is the machine's own refusal of it. A
 * tag is read as the one long id ending in it that the session holds,
 * `present` giving those the mesh's cells extend, and is refused with
 * what to give instead where it holds none or several. It answers
 * `here` where the id is none a node is asked for or the node is one
 * from before the ask.
 */
export async function showFar(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	ask: FarAsk = askNode,
	signal?: AbortSignal,
	present: FarPresent = onMesh,
): Promise<QuestResult> {
	const given = params.id?.trim();
	if (!given) return here;
	let id = given;
	if (isTag(given)) {
		const ending = await endingIn(state, given, present);
		signal?.throwIfAborted();
		const [only] = ending;
		if (ending.length !== 1 || only === undefined) {
			return saidAfter(here, noneByTag(given, ending));
		}
		id = only;
	}
	const quest = isQuestId(id);
	const named: Named | undefined = quest
		? { quest: id, name: "README.md" }
		: seen(state).get(id);
	if (named === undefined) {
		return isId(id) && subdirForDocumentId(id)
			? saidAfter(
					here,
					"If it is a document of a hypha kept on another machine, show that hypha by its id first: its record names its documents, and this then finds it.",
				)
			: here;
	}
	const heard = await ask(named.quest, named.name, signal);
	if (!("record" in heard)) return failed(id, heard) ?? here;
	const { record, document } = heard;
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
				);
	const text =
		said === undefined
			? undefined
			: readText(
					{
						name: id,
						where: KEPT_ELSEWHERE,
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
				: `This room's node answered for ${named.quest} with no text of ${named.name}.`,
		);
	}
	const lines = recordLines(record);
	if (text?.ok) lines.push("", "Its README:", "", text.message);
	else if (document && "kept" in document) {
		lines.push(
			"",
			`Its README's text stays on the machine that keeps it: ${keptWhy(document.kept)}.`,
		);
	}
	return ok(lines.join("\n"), { far: record.id, record, readOnly: true });
}

/**
 * `here`, the machine's own refusal to load `id`, saying too where a
 * quest this room wasn't given is read. It asks the node nothing: the
 * load is refused whatever the node would say. It names the share that
 * lets a session work on the quest on `machine`, this one, word for
 * word: on 5 December a seat told only that it needed a share asked
 * home for a bare one, which gave it the quest to read only (K205V7).
 */
export function loadFar(
	here: QuestResult,
	id: string | undefined,
	machine: string = thisMachine(),
): QuestResult {
	const named = id?.trim();
	if (!named || !isQuestId(named)) return here;
	return saidAfter(
		here,
		`If another machine keeps it, \`hypha show\` reads it through this room's node. Working on it here takes a share of it given to this room for its seat: a session on the machine that keeps it gives one with \`hypha inoculate\`, or by hand with \`mycelium share ${named} --to ${machine} --for-a-session\` (\`--seat\` where its mycelium knows only that). Shared without it, the hypha is here to read only.`,
	);
}
