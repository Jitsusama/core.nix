/**
 * What the quest tool's `lines` answers: the lines the person typed
 * that a quest holds whole, and the one thing its cell sets beside
 * each, a state (`person-lines.ts`).
 *
 * Asked nothing but the quest, it reads them: how many, how many have
 * nothing live against them, and each line as he typed it, those with
 * nothing live first. Asked with the start of a line's sha256 and a
 * state, it sets what stands against that line, and never its words.
 *
 * Live is a behaviour a real session showed on one of his machines,
 * read there: never a merge, and never a cell's say-so. So `live` is
 * refused unless it names the machine, when it was read and the check
 * that read it: a command or a record any cell can run or read again
 * on that machine. `dropped` names why and by whose word. Merged is no
 * state: a line with neither has nothing live against it.
 */

import { appendJourneyByPath } from "./append-journey.ts";
import {
	cameSaidOf,
	countLines,
	countMarks,
	type Dropped,
	type KeepInto,
	type KeptLine,
	type LinesCount,
	type Live,
	linesSaid,
	marksSaid,
	nodeSaidOf,
	readLines,
	setLineState,
	stateSaid,
} from "./person-lines.ts";

/** How many lines are said whole when the call names no limit. */
const SAID_AT_FIRST = 10;

/** How much of a line's sum names it in a listing. */
const SUM_SHOWN = 12;

/** How a state is set, said wherever the lines are read. */
const HOW =
	"To set what stands against one, name it by `query`, the start of its sum, and give `status`: live with `machine` (where the behaviour was read), `since` (when) and `note` (the check that read it, a command or a record any cell can run or read again there; where the person is the judge, on his own machine), or dropped with `reason` and `name` (whose word). Merged is no state.";

/** What a call of `lines` says, by the quest tool's own parameters. */
export interface LinesAsked {
	/** The start of a line's sha256. */
	readonly query?: string;
	/** live or dropped. */
	readonly status?: string;
	/** Live: the machine the behaviour was read on. */
	readonly machine?: string;
	/** Live: when it was read. */
	readonly since?: string;
	/** Live: the check that read it. */
	readonly note?: string;
	/** Dropped: why. */
	readonly reason?: string;
	/** Dropped: whose word. */
	readonly name?: string;
	readonly limit?: number;
}

/** What `lines` answers: what it says and the count, or why it did nothing. */
export type LinesAnswer =
	| { readonly said: string; readonly count: LinesCount }
	| { readonly refused: string };

/** `said` as given, or nothing where it is left out or blank. */
const given = (said: string | undefined) =>
	said === undefined || said.trim() === "" ? undefined : said.trim();

/**
 * A line as a listing says it: its sum, how it came, what stands, what
 * a machine's node said of it, the words.
 */
function listed(line: KeptLine, state: string): string {
	const words = line.words
		.split("\n")
		.map((row) => `    ${row}`)
		.join("\n");
	return `${line.sha.slice(0, SUM_SHOWN)} · ${line.at} · ${cameSaidOf(line)} · ${state} · ${nodeSaidOf(line)}\n${words}`;
}

/** Read the lines the quest at `questDir` holds. */
function read(quest: string, questDir: string, limit: number): LinesAnswer {
	const held = readLines(questDir);
	const count = countLines(held);
	const sentence = linesSaid(count);
	if (sentence === undefined) {
		return { said: `${quest} holds no line of the person's.`, count };
	}
	const open = (line: KeptLine) => !held.states.has(line.sha);
	// What nothing stands against comes first: it is what is owed.
	const ordered = [
		...held.lines.filter(open),
		...held.lines.filter((line) => !open(line)),
	];
	const shown = ordered.slice(0, limit);
	const more =
		ordered.length > shown.length
			? `\n\n${ordered.length - shown.length} more; raise limit to read them.`
			: "";
	const each = shown
		.map((line) => listed(line, stateSaid(held.states.get(line.sha))))
		.join("\n\n");
	return {
		said: `${quest}. ${sentence} ${marksSaid(countMarks(held))} Each as he typed it, those with nothing live first:\n\n${each}${more}\n\n${HOW}`,
		count,
	};
}

/** The state `asked` says, or why it is none. */
function stateOf(
	asked: LinesAsked,
): Live | Dropped | { readonly refused: string } {
	const status = given(asked.status);
	if (status === "live") {
		const machine = given(asked.machine);
		const when = given(asked.since);
		const check = given(asked.note);
		if (!machine || !when || !check) {
			return {
				refused:
					"Live is a behaviour read on one of his machines, so it names all three: `machine` where it was read, `since` when, and `note` the check that read it, a command or a record any cell can run or read again there. A merge is not live, and neither is a cell's word for it.",
			};
		}
		return { state: "live", machine, read: when, check };
	}
	if (status === "dropped") {
		const why = given(asked.reason);
		const by = given(asked.name);
		if (!why || !by) {
			return {
				refused:
					"A dropped line says why (`reason`) and by whose word (`name`).",
			};
		}
		return { state: "dropped", why, by };
	}
	return {
		refused: `\`status\` is live or dropped; ${status === undefined ? "none was given" : `"${status}" is neither`}. ${HOW}`,
	};
}

/**
 * Answer `lines` for the quest `quest` at `questDir`: read its lines,
 * or set the state `asked` names beside one, journaled by the line's
 * sum and never its words.
 */
export function linesAnswer(
	quest: string,
	questDir: string,
	asked: LinesAsked,
	into: KeepInto,
): LinesAnswer {
	const named = given(asked.query);
	if (named === undefined) {
		if (given(asked.status) !== undefined) {
			return {
				refused:
					"Name the line by `query`, the start of its sha256, as `hypha lines` lists it.",
			};
		}
		return read(quest, questDir, asked.limit ?? SAID_AT_FIRST);
	}
	const stated = stateOf(asked);
	if ("refused" in stated) return stated;
	const set = setLineState(questDir, named, stated, into);
	if ("refused" in set) return set;
	const sum = set.line.sha.slice(0, SUM_SHOWN);
	const now = stateSaid({ ...stated, sha: set.line.sha, set: "" });
	appendJourneyByPath(
		questDir,
		`Line ${sum} of the person's, typed ${set.line.at}, set ${now}.`,
		into,
	);
	const count = countLines(readLines(questDir));
	return {
		said: `${quest}'s line ${sum} is set ${now}. ${linesSaid(count) ?? ""}`.trim(),
		count,
	};
}

/**
 * A quest's page with what the quest at `questDir` holds of the
 * person's lines said under it: how many, and how many have nothing
 * live against them. A quest that holds none says nothing of them, and
 * a page whose lines can't be read is the page still.
 */
export function pageWithLines(page: string, questDir: string): string {
	let counted: string | undefined;
	try {
		counted = linesSaid(countLines(readLines(questDir)));
	} catch {
		// A folder that won't list: the page stands without the count.
		return page;
	}
	return counted === undefined
		? page
		: `${page}\n\n${counted} \`hypha lines\` reads them.`;
}
