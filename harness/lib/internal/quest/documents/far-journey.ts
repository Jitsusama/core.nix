/**
 * The Journey of a hypha another machine keeps, searched through this
 * room's node.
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
}

/** Where an answer says a hypha read this way is kept. */
export const KEPT_ELSEWHERE =
	"kept on another machine and read through this room's node";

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
	"`mesh_recall` with the same words names the hypha and the passage that holds them.";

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
	const listed = list.split("\n").flatMap((line) => dayFile(line) ?? []);
	const days = listed.filter((name) => name !== FORMER_JOURNEY_FILE);
	const whole = record.documents.some(({ name }) => name === JOURNEY_FILE);
	return [
		...days.sort().reverse(),
		...(whole ? [JOURNEY_FILE] : []),
		...(listed.includes(FORMER_JOURNEY_FILE) ? [FORMER_JOURNEY_FILE] : []),
	];
}

/** How a search's asks for a Journey's files went, by count. */
interface Asked {
	/** How many files the hypha's Journey has. */
	readonly total: number;
	/** How many were answered with their text. */
	readonly read: number;
	/** How many stayed on the machine that keeps them. */
	readonly kept: number;
	/** How many the node refused. */
	readonly refused: number;
	/** Whether an ask went unanswered, which ends the asking. */
	readonly unanswered: boolean;
}

/** What is said of the files of a Journey a search did not read. */
function unread({ total, read, kept, refused, unanswered }: Asked): string {
	const one = total === 1;
	const causes = [
		...(total > FILES_MOST
			? [`it is asked for no more than the ${FILES_MOST} newest in one search`]
			: []),
		...(kept > 0
			? [
					`${kept} stayed on the machine that keeps ${kept === 1 ? "it" : "them"}`,
				]
			: []),
		...(refused > 0 ? [`its node refused ${refused}`] : []),
		...(unanswered
			? [`1 went unanswered${one ? "" : ", and none was asked for after it"}`]
			: []),
	];
	const gave = one
		? "This room's node didn't give its Journey's one file"
		: `This room's node gave ${read === 0 ? "none" : read} of its ${total} Journey files`;
	const left = total - read;
	let rest = `The other ${left} were not read`;
	if (one) rest = "It was not read";
	else if (read === 0)
		rest = total === 2 ? "Neither was read" : "None was read";
	else if (left === 1) rest = "The other was not read";
	return `${gave}: ${causes.join("; ")}. ${rest}: ${RECALL}`;
}

/**
 * The Journey of the hypha `record` says, searched for the lines
 * `holds` says yes to by asking its node, through `ask`, for the list
 * of its attachments and then for each file of its Journey. Where the
 * node gives no list nothing of the Journey is read, and that is said.
 */
export async function farJourney(
	ask: AskDocument,
	record: HyphaRecord,
	holds: (line: string) => boolean,
): Promise<JourneyRead> {
	const where = `${KEPT_ELSEWHERE}, each numbered as its file counts them`;
	const heard = await ask(LISTED);
	const list =
		"record" in heard && heard.document && "said" in heard.document
			? heard.document.said
			: undefined;
	if (list === undefined) {
		return {
			lines: [],
			where,
			unread: `This room's node gave no list of its attachments, where its Journey is kept (${unsaid(heard)}), so its Journey was not read: ${RECALL}`,
		};
	}
	const files = journeyFiles(record, list);
	const lines: FoundJourneyLine[] = [];
	const asked = { total: files.length, read: 0, kept: 0, refused: 0 };
	let unanswered = false;
	for (const file of files.slice(0, FILES_MOST)) {
		const answer = await ask(file);
		if ("unanswered" in answer || "older" in answer) {
			unanswered = true;
			break;
		}
		const text = "record" in answer ? answer.document : undefined;
		if (text && "said" in text) {
			asked.read++;
			lines.push(...journeyLinesIn(text.said, file, holds));
		} else if (text) asked.kept++;
		else asked.refused++;
	}
	return asked.read === asked.total
		? { lines, where }
		: { lines, where, unread: unread({ ...asked, unanswered }) };
}
