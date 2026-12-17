/**
 * Verbs that edit the body of a quest document under the quest lock:
 * `journal`, `tick`, `untick`, `section` and `retitle`.
 *
 * They exist because hand edits to these files kept missing. The
 * workflow rewrites a README or plan on its own (a Journey line after
 * a stage change, the sessions list on load) between the moment an
 * edit reads the file and the moment it writes, and the edit then
 * fails on text that has moved. A verb reads and writes inside one
 * lock, and never touches the front matter.
 *
 * Each takes any quest's id or any document's id, loaded or not, since
 * writing a file is no reason to move the session off its own work.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import {
	alternativesOf,
	type EditRefused,
	type FoundLine,
	itemOf,
	linesHolding,
	outlineOf,
	replaceSection,
	sectionOf,
	setCheckbox,
	splitAtBody,
	subsectionOf,
} from "../../../lib/internal/quest/documents/body-edits.ts";
import type { JourneyRead } from "../../../lib/internal/quest/documents/far-journey.ts";
import {
	type FoundJourneyLine,
	journeyLinesHolding,
} from "../../../lib/internal/quest/documents/journey.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import {
	atomicWriteFile,
	withQuestLock,
} from "../../../lib/internal/quest/io.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { refreshProgress, stampQuestUpdated } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { type Address, addressOf } from "./address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/**
 * Add a dated entry to a quest's Journey: the quest `id` names, or
 * the quest owning the document it names, loaded or not; else the
 * loaded quest's. A Journey lives in the README, so a document's id
 * stands for its quest.
 */
export function journal(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	const entry = params.note?.trim();
	if (!entry) return refuse("Pass the entry to add as `note`.");
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return refuse(target.refusal);
	if (!appendJourneyByPath(target.questDir, entry)) {
		return refuse(
			`Could not add to ${displayPath(join(target.questDir, "README.md"))}; check it exists and is readable.`,
		);
	}
	stamp(state, target);
	return ok(`Added to ${target.questId}'s Journey.`);
}

/**
 * Mark the quest written to as updated today. The loaded quest also
 * recounts its progress, which the footer shows; another quest has
 * nothing in memory to refresh.
 */
function stamp(state: QuestState, target: Address): void {
	if (target.loaded) {
		refreshProgress(state);
		stampQuestUpdated(state);
		return;
	}
	// An identity transform: the write stamps `updated` and nothing else.
	mutateQuestFrontMatter(target.questDir, (fm) => fm);
}

/**
 * How large a section must be before `section` checks what a new body
 * drops. A smaller one is read whole, so its rewrite was written from
 * all of it.
 */
const GUARDED_SECTION_BYTES = 2_048;

/** The share of a guarded section a new body may drop without `force`. */
const MOST_DROPPED = 0.5;

/**
 * What a read of one section or item says when it is cut to fit: where
 * the rest is, since paging and filtering don't reach inside a section,
 * and what a write built from the cut view would lose.
 */
const CUT_SECTION_ADVICE =
	"The whole section is stored: read its $.text with result_query. " +
	"A section written back from this cut view loses everything cut.";

/**
 * What a cut answer to this call should advise, when the call reads one
 * section or item of a document; otherwise nothing, and a listing's
 * paging advice applies.
 */
export function cutReadAdvice(params: QuestToolParams): string | undefined {
	const reads = params.action === "show" || params.action === "status";
	return reads && (params.title?.trim() || params.query?.trim())
		? CUT_SECTION_ADVICE
		: undefined;
}

/** How much of an item's line an outline shows. */
const ITEM_CHARS = 160;

/**
 * How many open items an outline lists: enough to work from, and a
 * plan with 300 open would otherwise answer some 50 KB inline.
 */
const OPEN_LISTED = 40;

/**
 * Read a document without reading all of it: one section (`title`),
 * one checkbox item with its notes (`query`), or, with neither, its
 * outline: its sections and their sizes, its open items and the next.
 * Plans grow past 400 KB, mostly as notes under done items, and
 * sessions hunted them with grep and sed some 3,000 times in a week.
 */
export function read(state: QuestState, params: QuestToolParams): QuestResult {
	const target = addressOf(state, params.id, { focused: true });
	if ("refusal" in target) return refuse(target.refusal);
	const shown = displayPath(target.path);
	let text: string;
	try {
		text = readFileSync(target.path, "utf8");
	} catch (err) {
		return refuse(`Cannot read ${shown}: ${reasonOf(err)}`);
	}
	return readText(
		{
			name: target.documentId ?? target.questId,
			where: shown,
			text,
			...(target.documentId
				? { hypha: target.questId }
				: { journeyIn: target.questDir }),
		},
		params,
	);
}

/** A document's text in hand: what it goes by, and where it was read. */
export interface DocumentText {
	readonly name: string;
	/** Where it is kept, as the outline says beside its size. */
	readonly where: string;
	readonly text: string;
	/** Read and never written here, so its outline names no verb that writes. */
	readonly readOnly?: boolean;
	/**
	 * The folder of the hypha whose README this is, where its files are
	 * here: a search of the README reads the Journey kept there too.
	 */
	readonly journeyIn?: string;
	/**
	 * The Journey of the hypha whose README this is, where its files
	 * are another machine's and were searched as they were answered.
	 */
	readonly journey?: JourneyRead;
	/**
	 * The hypha a document other than its README belongs to, whose
	 * Journey a search of the document doesn't read.
	 */
	readonly hypha?: string;
}

/**
 * The words a read of `text` finds lines by: a `query` that names no
 * item of it, with no `title` beside it. None where the read is of a
 * section, an item or the outline, which search nothing.
 */
export function wordsSought(
	text: string,
	params: QuestToolParams,
): string | undefined {
	const words = params.query?.trim();
	if (!words || params.title?.trim()) return undefined;
	const { body } = splitAtBody(text);
	if (itemOf(body, words).ok) return undefined;
	// A bare number names an item wherever the document has any; in
	// one with none it can only be words to find, as a change's number.
	const numbers = /^\d+$/.test(words) && outlineOf(body).items.length > 0;
	return numbers ? undefined : words;
}

/** What a found line of a document's front matter is said to sit under. */
const FRONT_MATTER = "its front matter";

/**
 * The lines of a document's front matter holding the words asked for,
 * numbered as the file counts them. A search of the body alone told 2
 * sessions on one machine, on 17 December, that no line held `status`
 * or `asker`, words a README says only there.
 */
function frontMatterHolding(head: string, query: string): FoundLine[] {
	return linesHolding(head, query)
		.filter((one) => one.text.trim() !== "---")
		.map(({ line, text }) => ({ line, section: FRONT_MATTER, text }));
}

/** How an outline says to read further into its document. */
const READ_FURTHER =
	"Read one section with `title`, or one item and its notes with `query` (its number or its first words); `query` with words no item reads lists the lines holding them.";

/**
 * What {@link read} says of a document's text, wherever it was read
 * from: a file here, or a node's answer for a quest kept elsewhere.
 */
export function readText(
	{
		name,
		where: shown,
		text,
		readOnly,
		journeyIn,
		journey: answered,
		hypha,
	}: DocumentText,
	params: QuestToolParams,
): QuestResult {
	const { head, body } = splitAtBody(text);
	const heading = params.title?.trim();
	const item = params.query?.trim();
	if (heading || item) {
		const found = heading
			? subsectionOf(body, heading)
			: itemOf(body, item ?? "");
		if (!found.ok) {
			if (!item || wordsSought(text, params) === undefined) {
				return refuse(found.reason);
			}
			const above = head.split("\n").length - 1;
			const lines = [
				...frontMatterHolding(head, item),
				...linesHolding(body, item).map((one) => ({
					...one,
					line: one.line + above,
				})),
			];
			const read = journeyIn ? journeyHere(journeyIn, item) : answered;
			const journey = read?.lines ?? [];
			if (lines.length === 0 && journey.length === 0) {
				return refuse(`${found.reason}\n${heldNowhere(read, hypha)}`);
			}
			if (!read || (journey.length === 0 && !read.unread)) {
				return ok(foundLines(name, item, lines), { document: name, lines });
			}
			const said = [
				lines.length > 0
					? foundLines(name, item, lines)
					: `${name}: No line of the README holds "${item}", and no item reads it.`,
			];
			if (journey.length > 0) {
				said.push("", foundInJourney(read.where, item, journey));
			}
			if (read.unread) said.push("", read.unread);
			return ok(said.join("\n"), {
				document: name,
				lines,
				journey,
				...(read.unread ? { unread: read.unread } : {}),
			});
		}
		// One read and never written here says where it is kept.
		const kept = readOnly ? `, ${shown}` : "";
		const lines = heading
			? [`${name}, section ${found.found}${kept}:`, ""]
			: [`${name}, item${kept}:`, "", found.found];
		if (found.text) lines.push(found.text);
		else if (heading) lines.push("(nothing under it)");
		return ok(lines.join("\n"), {
			document: name,
			found: found.found,
			text: found.text,
		});
	}
	const outline = outlineOf(body);
	const open = outline.items.filter((one) => !one.done);
	const title = /^#[ \t]+(.+)$/m.exec(body)?.[1]?.trim();
	const stage = /^stage:\s*(\S+)/m.exec(head)?.[1];
	const lines = [
		`${name}: ${title ?? "(untitled)"}`,
		`  ${[stage, `${Buffer.byteLength(text).toLocaleString("en-CA")} bytes`].filter(Boolean).join(", ")}; ${shown}`,
		"",
		"Sections, with their sizes in bytes:",
		...outline.sections.map(
			(one) => `- ${one.heading} (${one.bytes.toLocaleString("en-CA")})`,
		),
	];
	if (outline.items.length > 0) {
		lines.push(
			"",
			`Open, ${open.length} of ${outline.items.length} items:`,
			...open
				.slice(0, OPEN_LISTED)
				.map(
					(one) =>
						`${"  ".repeat(one.depth)}- [ ] ${one.position ? `${one.position}. ` : ""}${cut(one.text, ITEM_CHARS)}`,
				),
		);
		if (open.length > OPEN_LISTED) {
			lines.push(
				`- and ${open.length - OPEN_LISTED} more; read the section that holds them with \`title\`.`,
			);
		}
		if (open[0]) {
			const at = open[0].position ? `${open[0].position}. ` : "";
			lines.push("", `Next: ${at}${cut(open[0].text, ITEM_CHARS)}`);
		}
	}
	lines.push(
		"",
		readOnly
			? READ_FURTHER
			: `${READ_FURTHER} \`tick\` and \`section\` change them.`,
	);
	return ok(lines.join("\n"), {
		document: name,
		sections: outline.sections,
		open: open.map((one) => one.text),
	});
}

/** Whether a Journey's line holds what a search asks for, for `query`. */
export function holding(query: string): (line: string) => boolean {
	const wanted = alternativesOf(query);
	return (line) => {
		const lower = line.toLowerCase();
		return wanted.some((one) => lower.includes(one));
	};
}

/** The Journey kept in `questDir`, searched for what `query` asks for. */
function journeyHere(questDir: string, query: string): JourneyRead {
	return {
		lines: journeyLinesHolding(questDir, holding(query)),
		where: `under ${displayPath(questDir)}, each numbered as its file counts them, for read's offset`,
	};
}

/**
 * What a search that found no line says of where it read, and of where
 * it didn't: a README's search reads its Journey, a plan's doesn't, and
 * a session that searched a plan for a word of the hypha's history is
 * told which call reads it. A Journey another machine keeps may be
 * read in part or not at all, and its search says so rather than that
 * it holds nothing.
 */
function heldNowhere(journey?: JourneyRead, hypha?: string): string {
	if (journey?.unread) {
		const read = journey.part
			? ", nor does the part of its Journey that was read"
			: "";
		return `No line of its README holds it either${read}. ${journey.unread}`;
	}
	if (journey) return "No line holds it either, nor does its Journey.";
	const searched = hypha
		? ` Its hypha's Journey is searched by \`show\` with \`id\` ${hypha} and the same \`query\`.`
		: "";
	return `No line holds it either.${searched}`;
}

/** How many found lines an answer lists inline; the rest are stored. */
const FOUND_LISTED = 40;

/**
 * How many of a Journey's found lines an answer lists inline, fewer
 * than a document's since each is a part of a long entry.
 */
const JOURNEY_LISTED = 20;

/** How much of a found line an answer shows. */
const FOUND_CHARS = 200;

/**
 * The lines a search found, each with its number in the file and its
 * section, so a `read` with that offset can take the lines around it.
 */
function foundLines(
	name: string,
	query: string,
	lines: readonly FoundLine[],
): string {
	const shown = lines.slice(0, FOUND_LISTED);
	const wanted = alternativesOf(query);
	const out = [
		`${name}, ${lines.length === 1 ? "the line" : `${lines.length} lines`} holding "${query.trim()}" (no item reads it), numbered as the file counts them, for read's offset:`,
		"",
		...shown.map(
			(one) =>
				`- ${one.line}${one.section ? `, under ${one.section}` : ""}: ${partHolding(one.text.trim(), wanted, FOUND_CHARS)}`,
		),
	];
	if (lines.length > FOUND_LISTED) {
		out.push(
			`- and ${lines.length - FOUND_LISTED} more, stored in $.lines; name more of what you look for, or read one section with \`title\`.`,
		);
	}
	return out.join("\n");
}

/**
 * The lines a search found in a hypha's Journey, under the file each is
 * in, with its number there and its entry's stamp. An entry is one line
 * of up to some 4 KB, so each shows the part that holds the words.
 */
function foundInJourney(
	where: string,
	query: string,
	lines: readonly FoundJourneyLine[],
): string {
	const wanted = alternativesOf(query);
	const out = [
		`Its Journey, ${lines.length === 1 ? "the line" : `${lines.length} lines`} holding it, the newest day first, ${where}:`,
	];
	let file: string | undefined;
	for (const one of lines.slice(0, JOURNEY_LISTED)) {
		if (one.file !== file) out.push("", `${one.file}:`);
		file = one.file;
		out.push(
			`- ${one.line}${one.stamp ? `, ${one.stamp}` : ""}: ${partHolding(one.text, wanted, FOUND_CHARS)}`,
		);
	}
	if (lines.length > JOURNEY_LISTED) {
		out.push(
			"",
			`And ${lines.length - JOURNEY_LISTED} more, stored in $.journey; name more of what you look for.`,
		);
	}
	return out.join("\n");
}

/**
 * A line cut to `chars` around the first of the words it holds, so a
 * long one shows why it was found rather than how it opens.
 */
function partHolding(
	text: string,
	wanted: readonly string[],
	chars: number,
): string {
	if (text.length <= chars) return text;
	const lower = text.toLowerCase();
	const starts = wanted
		.map((one) => lower.indexOf(one))
		.filter((at) => at >= 0);
	if (starts.length === 0) return cut(text, chars);
	const end = Math.min(
		text.length,
		Math.max(chars, Math.min(...starts) + Math.floor((chars * 2) / 3)),
	);
	const start = Math.max(0, end - chars);
	return `${start > 0 ? "..." : ""}${text.slice(start, end)}${end < text.length ? "..." : ""}`;
}

/**
 * A refusal when a new body would drop most of a large section. A read
 * of a section past the answer's budget is cut, and a body built from
 * that read silently took everything cut with it: 12 of a plan's 25
 * Discovery entries on 26 October. `force` shrinks one on purpose.
 */
function droppingMost(
	body: string,
	heading: string,
	text: string,
	force: boolean,
): EditRefused | undefined {
	if (force) return undefined;
	const found = sectionOf(body, heading);
	if (!found.ok) return undefined;
	const before = Buffer.byteLength(found.text);
	const after = Buffer.byteLength(text.trim());
	if (before < GUARDED_SECTION_BYTES || after >= before * (1 - MOST_DROPPED)) {
		return undefined;
	}
	return {
		ok: false,
		reason:
			`This would replace the ${found.found} section's ${before.toLocaleString("en-CA")} bytes with ${after.toLocaleString("en-CA")}, dropping most of it, and nothing was changed. ` +
			"A section read with `show` is cut past its budget, so a body built from that read loses the rest: " +
			"read the whole section from the stored result, or add an entry with `journal`. " +
			"Pass force: true to shrink it on purpose.",
	};
}

/**
 * The note a read tool leaves where it cut a file short, as
 * "[Showing lines 1-165 of 211 (50.0KB limit). Use offset=166 to
 * continue.]" or "[81 more lines in file. Use offset=115 to continue.]",
 * or a stored answer's where it cut lines to fit, as "Cut 9 of 56 lines
 * to fit the 8,192 byte budget.", which a `show` of a long section
 * ends with.
 */
const CUT_NOTE =
	/\[[^\]\n]*Use offset=\d+ to continue\.\]|Cut [\d,]+ of [\d,]+ lines to fit the [\d,]+ byte budget\./;

/**
 * A refusal when a new body holds a read's note that it was cut short.
 * A body built from such a read loses everything past the cut, and when
 * the cut drops only a tail the size guard can't tell: a 75 KB plan's
 * Work section lost its tail six times on 29 October this way. `force`
 * writes one on purpose, as a body quoting the note would.
 */
function cutShort(text: string, force: boolean): EditRefused | undefined {
	const note = force ? null : CUT_NOTE.exec(text);
	if (!note) return undefined;
	return {
		ok: false,
		reason:
			`This body holds a read's note that it was cut short ("${note[0]}"), so whatever came after that point is missing, and nothing was changed. ` +
			"Read the rest with the offset it names, or read the document's file itself, then write the section whole. " +
			"Pass force: true if the note belongs in the text.",
	};
}

/** What a failed read says, whatever was thrown. */
function reasonOf(err: unknown): string {
	return err instanceof Error ? err.message : String(err);
}

function cut(text: string, chars: number): string {
	return text.length <= chars ? text : `${text.slice(0, chars - 3)}...`;
}

/** Mark a checkbox item done (`tick`) or not done (`untick`). */
export function tick(
	state: QuestState,
	params: QuestToolParams,
	done: boolean,
): QuestResult {
	const item = params.query?.trim();
	if (!item) {
		return refuse("Pass the item as `query`: its text, or the start of it.");
	}
	return editBody(state, params, (body) => setCheckbox(body, item, done), {
		changed: (path, line) =>
			`${done ? "Ticked" : "Unticked"} in ${path}: ${line?.trim()}`,
		unchanged: (path, line) =>
			`Already ${done ? "ticked" : "unticked"} in ${path}: ${line?.trim()}`,
	});
}

/** A checkbox item's line: whether it is ticked, its number when it has one, and its text. */
const CHECKBOX_ITEM = /^\s*[-*]\s+\[([ xX])\]\s+(?:(\w+)\.\s+)?(.*)$/;

/** A checkbox item a tick or untick changed. */
export interface CheckedItem {
	/** The item, as `DOC#14a`, or the document's id for an item with no number. */
	readonly ref: string;
	/** Its first sentence. */
	readonly what: string;
	readonly ticked: boolean;
}

/**
 * The item a tick or untick in a document changed; nothing for a README's,
 * or a result that changed nothing.
 */
export function checkedItem(result: QuestResult): CheckedItem | undefined {
	if (!result.ok) return undefined;
	const { documentId, line } = result.details ?? {};
	if (typeof documentId !== "string" || typeof line !== "string") {
		return undefined;
	}
	const item = CHECKBOX_ITEM.exec(line);
	if (!item) return undefined;
	const [, box, number, text = ""] = item;
	// Up to the first full stop: a colon often comes before what the item is.
	const first = text.split(/(?<=\.)\s/)[0] ?? text;
	return {
		ref: number ? `${documentId}#${number}` : documentId,
		what: first,
		ticked: box !== " ",
	};
}

/**
 * Replace the body of one `##` section, or add it: at the end of a
 * document other than the README, and in a README, whose sections are
 * a closed set, only one of the format's optional sections, in its place.
 */
export function section(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	const heading = params.title?.trim();
	if (!heading) return refuse("Pass the section's heading as `title`.");
	const text = params.body;
	if (text === undefined) {
		return refuse(
			"Pass the section's new text as `body`, without its heading.",
		);
	}
	return editBody(
		state,
		params,
		(body, readme) =>
			cutShort(text, params.force === true) ??
			droppingMost(body, heading, text, params.force === true) ??
			replaceSection(body, heading, text, readme ? "readme" : "append"),
		{
			changed: (path, _line, added) =>
				`${added ? "Added" : "Replaced"} the ${heading} section ${added ? "to" : "of"} ${path}.`,
			unchanged: (path) =>
				`The ${heading} section of ${path} already reads that way.`,
		},
	);
}

/**
 * Give the quest or document `id` names a new title: its H1, which is
 * where every listing reads a title from. The old title goes into the
 * quest's Journey, so a rename can be read back and undone by hand.
 *
 * With no `id` it renames the hypha this session extends, which is
 * what a cell with a hypha of its own means by it. A title is the one
 * thing a person recognises a record by, so it never guesses between
 * two: while a document is focused, where every other verb here would
 * take the document, it refuses and names both.
 */
export function retitle(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	if (!params.id?.trim() && state.questId && state.documentId) {
		return refuse(
			`This session extends ${state.questId} with ${state.documentId} focused, and a rename never guesses between two: pass \`id\` ${state.questId} to retitle the hypha, or \`id\` ${state.documentId} to retitle the document.`,
		);
	}
	const title = params.title?.trim();
	if (!title) return refuse("Pass the new title as `title`.");
	if (/[\r\n]/.test(title)) {
		return refuse("A title is one line; pass it without line breaks.");
	}
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return refuse(target.refusal);
	let old: string | undefined;
	const result = editBody(
		state,
		params,
		(body) => {
			const h1 = /^#[ \t]+(.+)$/m.exec(body);
			if (!h1) return { ok: false, reason: "It has no `# ` title line." };
			old = h1[1]?.trim();
			if (old === title) return { ok: true, body, changed: false };
			const at = h1.index;
			return {
				ok: true,
				body: `${body.slice(0, at)}# ${title}${body.slice(at + h1[0].length)}`,
				changed: true,
			};
		},
		{
			changed: (path) => `Retitled ${path}: "${title}".`,
			unchanged: (path) => `${path} is already titled "${title}".`,
		},
		false,
	);
	if (!result.ok || old === undefined || old === title) return result;
	const what = target.documentId ? `${target.documentId} ` : "";
	appendJourneyByPath(
		target.questDir,
		`Retitled ${what}from "${old}" to "${title}".`,
	);
	if (target.loaded && !target.documentId) state.questTitle = title;
	return result;
}

type BodyEdit = (
	body: string,
	readme: boolean,
) =>
	| {
			ok: true;
			body: string;
			changed: boolean;
			line?: string;
			added?: boolean;
	  }
	| { ok: false; reason: string };

/**
 * Read a document, edit its body and write it back, all under the
 * quest lock, with the front matter kept byte for byte.
 */
function editBody(
	state: QuestState,
	params: QuestToolParams,
	edit: BodyEdit,
	say: {
		changed: (path: string, line?: string, added?: boolean) => string;
		unchanged: (path: string, line?: string) => string;
	},
	focused = true,
): QuestResult {
	const target = addressOf(state, params.id, { focused });
	if ("refusal" in target) return refuse(target.refusal);
	const shown = displayPath(target.path);
	const readme = target.documentId === undefined;
	const outcome = withQuestLock(target.questDir, () => {
		let text: string;
		try {
			text = readFileSync(target.path, "utf8");
		} catch (err) {
			return {
				ok: false as const,
				reason: `Cannot read ${shown}: ${reasonOf(err)}`,
			};
		}
		const { head, body } = splitAtBody(text);
		const result = edit(body, readme);
		if (!result.ok || !result.changed) return result;
		atomicWriteFile(target.path, head + result.body);
		return result;
	});
	if (!outcome.ok) return refuse(outcome.reason);
	if (!outcome.changed) return ok(say.unchanged(shown, outcome.line));
	stamp(state, target);
	return ok(say.changed(shown, outcome.line, outcome.added), {
		path: target.path,
		...(target.documentId ? { documentId: target.documentId } : {}),
		...(outcome.line ? { line: outcome.line } : {}),
	});
}
