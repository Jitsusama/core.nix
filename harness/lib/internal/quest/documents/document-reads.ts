/**
 * Which tool calls read a quest document the costly way: a shell
 * search or print of its file, or a `read` of the whole of it.
 *
 * A plan grows past 400 KB, and what a session reads stays in its
 * context for every turn after, so a whole read or a shell listing of
 * its headings is paid for again and again. `quest show` answers the
 * same questions from the document's parsed outline: its sections and
 * their sizes, one section by title, one item with its notes. On
 * 2026-10-26, 18 of the day's 33 sessions searched a quest document
 * from the shell, 105 times in all, and 7 read one whole.
 *
 * Only reading is judged here. A shell command that edits a document
 * in place is the record gate's to judge, and a `read` with an offset
 * or a limit is already a slice.
 *
 * A shell search is answered with the one `show` call that finds what
 * it sought, its own words in it (`shell-search.ts` reads them): the
 * refusal named three ways to read a document, and of 5 searches
 * refused in the day to 2026-12-18 none was followed by a call that
 * gave what the search would have.
 */

import * as path from "node:path";
import { stripHeredocBodies } from "../../../shell/index.ts";
import { DOCUMENT_PREFIXES } from "../creation/id.ts";
import { type ShellSearch, shellSearch } from "./shell-search.ts";

/** The document a call reads, by id, and how it reads it. */
export interface DocumentRead {
	readonly id: string;
	readonly how: "shell" | "whole";
	/** What a shell search of it asks for, where the call is one. */
	readonly search?: ShellSearch;
}

const DOCUMENT_DIRS = "(?:plans|research|briefs|reports)";
const DOCUMENT_ID = `((?:${DOCUMENT_PREFIXES.join("|")})-\\d{8}-[0-9A-Z]{6})`;

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * A document's file under the quests folder: the usual one, wherever
 * it sits, or `questsRoot` as a command spells it, whole, from `~` or
 * from `$HOME`.
 */
function documentFile(home: string, questsRoot?: string): RegExp {
	const roots = ["quest-workflow/quests"];
	if (questsRoot) {
		roots.push(escaped(questsRoot));
		if (questsRoot.startsWith(`${home}/`)) {
			const rest = escaped(questsRoot.slice(home.length));
			roots.push(`~${rest}`, `\\$HOME${rest}`, `\\$\\{HOME\\}${rest}`);
		}
	}
	return new RegExp(
		`(?:${roots.join("|")})/[^\\s'"/]+/${DOCUMENT_DIRS}/${DOCUMENT_ID}\\.md`,
	);
}

/** A program that prints or searches what it is given. */
const READER = /(?:^|[\s;&|(`$])(?:grep|rg|sed|awk|cat|head|tail|less|bat)\s/;

/** An edit in place, which the record gate judges rather than this. */
const IN_PLACE = /(?:^|[\s;&|(])(?:sed|perl)\s+(?:-\w*\s+)*-\w*i/;

/**
 * The quest document a tool call reads the costly way, or nothing.
 * `input` is the call's arguments; `cwd` and `home` resolve a `read`
 * path the way the read tool does, and `questsRoot` names a quests
 * folder kept somewhere other than the usual place.
 */
export function documentRead(
	toolName: string,
	input: Readonly<Record<string, unknown>>,
	cwd: string,
	home: string,
	questsRoot?: string,
): DocumentRead | undefined {
	const file = documentFile(home, questsRoot);
	if (toolName === "read") {
		if (input.offset != null || input.limit != null) return undefined;
		const raw = String(input.path ?? "");
		const expanded =
			raw === "~" || raw.startsWith("~/") ? path.join(home, raw.slice(1)) : raw;
		const id = path.resolve(cwd, expanded).match(file)?.[1];
		return id ? { id, how: "whole" } : undefined;
	}
	if (toolName !== "bash") return undefined;
	const command = stripHeredocBodies(String(input.command ?? ""));
	if (!READER.test(command) || IN_PLACE.test(command)) return undefined;
	const id = command.match(file)?.[1];
	if (!id) return undefined;
	const search = shellSearch(command);
	return { id, how: "shell", ...(search ? { search } : {}) };
}

/**
 * Why the call is sent to `hypha show`, naming the document, and the
 * call to make in its place: for a shell search the one that finds
 * what it sought, else the ways `show` reads a document.
 */
export function documentReadReason(read: DocumentRead): string {
	const what =
		read.how === "whole"
			? `This reads all of ${read.id}`
			: `This reads ${read.id} from the shell`;
	return `Hypha workflow: ${what}, and every turn after pays for what it brings into the context. ${instead(read)}`;
}

/** The call that reads what the refused one was after. */
function instead({ id, search }: DocumentRead): string {
	const show = `\`hypha show\` with id ${id}`;
	if (search && "query" in search) {
		const held = search.query.includes("|") ? "any of them" : "it";
		return `Make this call instead: ${show} and query ${JSON.stringify(search.query)}. It lists each line holding ${held}, whole, with its number in the file, its section and the item it sits under, for a \`read\` with an offset.`;
	}
	if (search) {
		return `Make this call instead: ${show} and nothing else. Its outline lists each \`##\` section with its size and the line it starts at, for a \`read\` with an offset.`;
	}
	return `Read it through the hypha tool instead: ${show} gives its outline (sections, their sizes and the line each starts at, open items), with \`title\` one section, and with \`query\` one item and its notes, or, given words no item reads, the lines holding them (\`a|b\` for either), each whole and numbered for a \`read\` with an offset.`;
}
