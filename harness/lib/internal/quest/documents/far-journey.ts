/**
 * The Journey of a hypha another machine keeps, searched through this
 * machine's node.
 *
 * A hypha's history is in its Journey, a file for each day and machine
 * under its attachments, and `show` with words no item reads searched
 * only the README its node answered. A session that looked a far hypha
 * up for a word of its history was told no line held it, though the
 * Journey did: 10 such answers on two machines in the day to
 * 17 December 2026. A node lists a hypha's attachments under the name
 * `attachments`, a line a file, and answers each file by the name its
 * list gives, so the Journey's files are asked for one by one, the
 * newest day first, and searched as they are answered.
 *
 * Each ask may wait on a slow link, so one search asks for
 * {@link FILES_MOST} files at the most and for none after an ask that
 * went unanswered. Whatever was not read is counted and said with the
 * call that finds the passage in any hypha's record, so a search that
 * read part of a Journey never says the Journey holds nothing.
 */

import { JOURNEY_DAY_FILE_NAME } from "../../../core/internal/quest/record.ts";
import type { Hypha, HyphaRecord } from "../../../mesh/hyphae.ts";
import { count, noun } from "../../../ui/count.ts";
import { isRecord } from "../../record.ts";
import {
	FORMER_JOURNEY_FILE,
	type FoundJourneyLine,
	JOURNEY_FILE,
	JOURNEY_FOLDER,
	journeyLinesIn,
} from "./journey.ts";

/** A hypha's Journey as a search of its README read it. */
export interface JourneyRead {
	/** Its lines holding what the search asks for, the newest day first. */
	readonly lines: readonly FoundJourneyLine[];
	/** Where its files are and how their lines are numbered, as an answer says. */
	readonly where: string;
	/** What of it was not read and how a session reads it; none where all was. */
	readonly unread?: string;
	/** Whether a part of it was read, where not all of it was. */
	readonly part?: boolean;
}

/**
 * The words a search says where it read: where the hypha is kept, as
 * an answer says it, and what this machine is called where its node is
 * spoken of, a room or, where its realm's node serves no worker
 * socket, a machine.
 */
interface FarPlace {
	readonly kept: string;
	readonly place: "room" | "machine";
}

/** A room whose node named no machine that keeps the hypha. */
const A_ROOM: FarPlace = {
	kept: "kept on another machine and read through this room's node",
	place: "room",
};

/** The name a node lists a hypha's attachments under. */
const LISTED = "attachments";

/**
 * How many of a Journey's files one search asks its node for: past a
 * fortnight of days written from three machines. A search of 13 took a
 * second and a half through a node that asked the machine it hangs
 * from for each (17 December).
 */
const FILES_MOST = 40;

/** The call that finds a passage in a record this search didn't read. */
const RECALL =
	"`mesh_recall` with the words sought names each record that says them, with the passage.";

/** Asks a node for one document of the hypha being searched. */
type AskDocument = (document: string) => Promise<Hypha>;

/** Why a document's text stays on the machine that keeps it. */
export function keptWhy(word: string): string {
	switch (word) {
		case "Home":
			return "its hypha keeps its documents at home";
		case "Token":
			return "it holds something shaped like a token";
		case "Long":
			return "it is too long to send";
		default:
			return `the node's word for why is ${word}`;
	}
}

/** Why a node's answer holds no text of the document asked for. */
function unsaid(heard: Hypha): string {
	if ("refused" in heard) return heard.refused;
	if ("unanswered" in heard) return heard.unanswered;
	if ("older" in heard) return "its node is one from before the ask";
	const { document } = heard;
	return document && "kept" in document
		? keptWhy(document.kept)
		: "its node answered with no text of it";
}

/** The name of a Journey day file a list's `line` gives; none for another. */
function dayFile(line: string): string | undefined {
	let entry: unknown;
	try {
		entry = JSON.parse(line);
	} catch {
		// Another machine's text: a line that is no JSON names no file.
		return undefined;
	}
	const name = isRecord(entry) ? entry.name : undefined;
	if (typeof name !== "string") return undefined;
	const under = `${JOURNEY_FOLDER}/`;
	const day = name.startsWith(under) && name.slice(under.length);
	return (day && JOURNEY_DAY_FILE_NAME.test(day)) ||
		name === FORMER_JOURNEY_FILE
		? name
		: undefined;
}

/**
 * The Journey's files a hypha has, in the order they are read here:
 * each day's, the newest first, then the whole file beside its README
 * and the one at its former place.
 */
function journeyFiles(record: HyphaRecord, list: string): string[] {
	// The list is another machine's text: a name it says twice is one file.
	const listed = new Set(list.split("\n").flatMap((l) => dayFile(l) ?? []));
	const former = listed.delete(FORMER_JOURNEY_FILE);
	const whole = record.documents.some(({ name }) => name === JOURNEY_FILE);
	return [
		...[...listed].sort().reverse(),
		...(whole ? [JOURNEY_FILE] : []),
		...(former ? [FORMER_JOURNEY_FILE] : []),
	];
}

/**
 * How many of a hypha's attachments its list leaves unnamed, as the
 * list's last line counts them: any of them may be a file of its
 * Journey, so a list that leaves some out is no whole Journey.
 */
function unnamedIn(list: string): number {
	let last: unknown;
	try {
		last = JSON.parse(list.trimEnd().split("\n").at(-1) ?? "");
	} catch {
		// A list that doesn't end on its count says of none that it is left out.
		return 0;
	}
	if (!isRecord(last)) return 0;
	const counted = (value: unknown) =>
		typeof value === "number" && Number.isSafeInteger(value) && value > 0
			? value
			: 0;
	return counted(last.unsaid) + counted(last.past);
}

/** How a search's asks for a Journey's files went, by count. */
interface Asked {
	/** How many files of the hypha's Journey its node names. */
	readonly total: number;
	/** How many were answered with their text. */
	readonly read: number;
	/** How many stayed on the machine that keeps them. */
	readonly kept: number;
	/** How many were answered with no text and no word that it is kept. */
	readonly untold: number;
	/** Why an ask failed, which ends the asking, and how many were left. */
	readonly stopped?: { readonly why: string; readonly left: number };
	/** How many attachments, and documents, the node left unnamed. */
	readonly unnamed: number;
}

/** What is said of the files of a Journey a search on a `place` did not read. */
function unread(asked: Asked, place: FarPlace["place"]): string {
	const { total, read, kept, untold, stopped, unnamed } = asked;
	const causes = [
		...(total > FILES_MOST
			? [`it is asked for no more than the ${FILES_MOST} newest in one search`]
			: []),
		...(kept > 0
			? [`${kept} stayed on the machine that keeps ${noun(kept, "it", "them")}`]
			: []),
		...(untold > 0 ? [`it gave no text of ${untold}`] : []),
		...(stopped
			? [
					`an ask for one failed (${stopped.why})${stopped.left > 0 ? ", after which none was asked for" : ""}`,
				]
			: []),
		...(unnamed > 0
			? [
					`it left ${count(unnamed, "file")} of the hypha's unnamed, any of which may be its Journey's`,
				]
			: []),
	];
	const gave =
		total === 0
			? `This ${place}'s node named no file of its Journey`
			: `This ${place}'s node gave ${read} of the ${count(total, "Journey file")} it names`;
	const rest =
		read === 0
			? "Its Journey was not read"
			: "The rest of its Journey was not read";
	return `${gave}: ${causes.join("; ")}. ${rest}: ${RECALL}`;
}

/**
 * The Journey of the hypha `record` says, searched for the lines
 * `holds` says yes to by asking its node, through `ask`, for the list
 * of its attachments and then for each file of its Journey. Where the
 * node gives no list nothing of the Journey is read, and that is said.
 * `said` holds the words for where it was read; left out, a room's.
 */
export async function farJourney(
	ask: AskDocument,
	record: HyphaRecord,
	holds: (line: string) => boolean,
	said: FarPlace = A_ROOM,
): Promise<JourneyRead> {
	const { kept, place } = said;
	const where = `${kept}, each numbered as its file counts them`;
	const heard = await ask(LISTED);
	const list =
		"record" in heard && heard.document && "said" in heard.document
			? heard.document.said
			: undefined;
	if (list === undefined) {
		return {
			lines: [],
			where,
			unread: `This ${place}'s node gave no list of its attachments, where its Journey is kept (${unsaid(heard)}), so its Journey was not read: ${RECALL}`,
		};
	}
	const files = journeyFiles(record, list);
	const sought = files.slice(0, FILES_MOST);
	const lines: FoundJourneyLine[] = [];
	// A record that names no whole Journey file may leave it unnamed.
	const unnamed =
		unnamedIn(list) + (files.includes(JOURNEY_FILE) ? 0 : record.more);
	const asked = { total: files.length, read: 0, kept: 0, untold: 0, unnamed };
	let stopped: Asked["stopped"];
	for (const [at, file] of sought.entries()) {
		const answer = await ask(file);
		if ("unanswered" in answer || "older" in answer) {
			stopped = { why: unsaid(answer), left: sought.length - at - 1 };
			break;
		}
		const text = "record" in answer ? answer.document : undefined;
		if (text && "said" in text) {
			asked.read++;
			lines.push(...journeyLinesIn(text.said, file, holds));
		} else if (text) asked.kept++;
		else asked.untold++;
	}
	if (asked.read === asked.total && unnamed === 0) return { lines, where };
	return {
		lines,
		where,
		part: asked.read > 0,
		unread: unread({ ...asked, ...(stopped ? { stopped } : {}) }, place),
	};
}
