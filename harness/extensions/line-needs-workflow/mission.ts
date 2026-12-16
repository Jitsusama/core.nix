/**
 * The mission of the session a line was typed to, as the judge reads
 * it: its quest's title and summary, read from the quest's README as
 * the line arrives, since a quest's summary is rewritten as its work
 * moves; and the end of what the session last said, which a line most
 * often answers.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseQuestFrontMatter } from "../../lib/internal/quest/documents/frontmatter.ts";
import { readmeKeepsHome } from "../../lib/internal/quest/documents/kept-home.ts";
import {
	extractSection,
	extractTitle,
} from "../../lib/internal/quest/documents/quest-doc.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { BEFORE_CHARS } from "../../lib/mesh/line-judge.ts";

/**
 * The quest the session `session` has loaded, as its record under
 * `sessions` says: none where it has no record or its record names
 * none, and `unreadable` where a record is there and can't be read.
 * The two are kept apart because a quest kept home must never be read
 * for a need, and a record that won't read may be such a quest's.
 */
export function questOf(
	session: string,
	sessions: string,
): { readonly quest?: string } | "unreadable" {
	let text: string;
	try {
		text = readFileSync(join(sessions, `${session}.json`), "utf8");
	} catch (error) {
		const missing = isRecord(error) && error.code === "ENOENT";
		return missing ? {} : "unreadable";
	}
	try {
		const record: unknown = JSON.parse(text);
		if (!isRecord(record)) return "unreadable";
		return typeof record.quest === "string" ? { quest: record.quest } : {};
	} catch {
		// A record half written reads as no JSON: nothing says which quest.
		return "unreadable";
	}
}

/** What a session works on, as far as a line is judged against it. */
export interface Mission {
	readonly title: string;
	readonly summary?: string;
	/**
	 * Whether the quest keeps its documents home, so no word said to its
	 * session may go to another machine.
	 */
	readonly home: boolean;
}

/**
 * The mission of a session on `quest`, whose README lies under `root`;
 * `unnamed`, how a session with no quest names itself, where it has
 * none. A quest whose README can't be read keeps its documents home,
 * as every reader of that mark takes it.
 */
export function missionOf(
	quest: string | undefined,
	root: string,
	unnamed: string,
): Mission {
	if (quest === undefined) return { title: unnamed, home: false };
	let text: string;
	try {
		text = readFileSync(join(root, quest, "README.md"), "utf8");
	} catch {
		// Nothing says this quest's words may leave, so none do.
		return { title: quest, home: true };
	}
	const home = readmeKeepsHome(text);
	const body = parseQuestFrontMatter(text)?.body ?? text;
	const summary = extractSection(body, "summary").join("\n").trim();
	return {
		title: extractTitle(body) ?? quest,
		...(summary !== "" && { summary }),
		home,
	};
}

/** The text parts of a log entry's assistant message, joined, or none. */
function assistantText(entry: unknown): string | undefined {
	if (!isRecord(entry) || entry.type !== "message") return undefined;
	const message = entry.message;
	if (!isRecord(message) || message.role !== "assistant") return undefined;
	if (!Array.isArray(message.content)) return undefined;
	const text = message.content
		.map((part) =>
			isRecord(part) && part.type === "text" && typeof part.text === "string"
				? part.text
				: "",
		)
		.join("")
		.trim();
	return text === "" ? undefined : text;
}

/**
 * The end of what the session last said to the person, read from its
 * `branch` backwards: the newest assistant message that holds words,
 * past the ones that only call tools.
 */
export function lastSaid(branch: readonly unknown[]): string | undefined {
	for (let at = branch.length - 1; at >= 0; at -= 1) {
		const text = assistantText(branch[at]);
		if (text !== undefined) return text.slice(-BEFORE_CHARS);
	}
	return undefined;
}
