/**
 * The signs that a session's work has outgrown one cell: what its
 * harness counts of its own record, the words it is told them in, and
 * the lines a record keeps of each telling and of each cell the
 * session then starts.
 *
 * On 16 December Joel: «i am finding too much that we are still
 * following a hub and spoke, and i have to tell cells to make cells.»
 * The web's design had named, a month before, what a cell reads to
 * know its purpose has outgrown it: it summarizes itself more often
 * than its work moves on, needs wait behind it, and it has more work
 * handed out than it can follow. A fourth is read beside them: many
 * cells bring it what they would ask, which holds for a cell that
 * answers each ask as it comes and so has none waiting. Nothing counted them: of the 42
 * session logs one cloud machine held that day, 13 held four or more
 * compactions, and nothing any of those sessions read said so. Here
 * they are counted from what the session
 * already has, and said to it with the rule that a cell starts a cell
 * itself. What it does on reading them is the session's: nothing here
 * starts a cell, and no cell stands anywhere to watch for the signs.
 *
 * The words are fixed sentences that only counts fill, as a session's
 * own reading's are (own-reading.ts) and for its reason: no model
 * writes them and no word the session read goes in, since a count
 * carries no stranger's text into a block the harness marks as its
 * own. The block is said only where a sign holds, so its header says
 * what the counts are signs of. It says hypha where older blocks say
 * quest: the workflow takes that word from 16 December, and a test
 * of the package refuses a new sentence that says the old one. The rule it ends with is the start
 * rule as its keeper worded it, whole.
 *
 * Each telling is one line of a record, a file a UTC day in a folder
 * of its own, and each cell the session starts after is a line beside
 * it naming the telling it came after. That pair is what a measure
 * counts: cells started on this sign with nobody's word. A line's `at`
 * is a UTC ISO time with seconds and a «Z», and a line with its break
 * is never past {@link MOST_LINE_BYTES}.
 *
 * What the record is worth: a telling's line was kept to be said, a
 * moment before it was, and a start's line is a start asked and
 * answered, which a start asked again under its name answers a second
 * time, so starts are counted by the id that holds them. The file is
 * one every session of the machine's account can write, as the record
 * of readings is, and nothing here decides anything by it. Two of the
 * counts are other cells' to move: who puts a question here, and who
 * files a hypha under this one.
 */

import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { automatedHeader } from "../internal/automated.ts";

/**
 * The most letters the block is said in, its header counted: a
 * reading's six hundred and a quarter more, since it ends with the
 * start rule whole.
 */
export const MOST_LETTERS = 750;

/** The most bytes a line of the record takes, its break counted. */
export const MOST_LINE_BYTES = 1024;

/**
 * Compactions in a day from which a session is read as summarizing
 * itself. One or two is a long piece of work; from three on, each
 * summary is made of summaries, and what the first held is gone. It
 * is also how many more a told session has before it is told again:
 * the sign anew, counted from its last telling.
 */
const SUMMARISING_FROM = 3;

/**
 * Cells with a question put to a session and unanswered in two hours
 * from which needs are read as waiting behind it: one or two is a busy
 * hour, and three is more than it is taking. Cells and not questions,
 * so one cell's three questions are not the sign: what a block marked
 * as the harness's own says is then no one stranger's to bring about.
 */
const WAITED_ON_FROM = 3;

/**
 * Live quests under a session's own past which it is read as having
 * more handed out than it can follow: the design's «about seven
 * pieces of delegated work under way at once».
 */
const DELEGATING_PAST = 7;

/**
 * Questions and findings put to a session by address in an hour from
 * which it is read as sought: the fifteen an hour the web's design
 * aims the busiest cell under, here of what asks something of it
 * alone, since news asks nothing a split would take. On 16 December
 * 2026 eleven cells of one cloud machine were put that many in one
 * hour. It is not the count of questions unanswered in two hours: a
 * desk answers each ask at once, none waits behind it, and it is a
 * funnel all the same, which spends its turns on answers.
 */
const SOUGHT_FROM = 15;

/**
 * Cells that must have put them: a funnel is many cells' asks meeting
 * at one, and as with the questions that wait, no one cell's messages
 * are the sign.
 */
const SOUGHT_BY_FROM = 5;

/**
 * The most a count is said as. No count here reaches it in a day, and
 * the block's length is fixed, so every sentence must fit whatever its
 * counts: a line of the record keeps each whole.
 */
const MOST_SAID = 999_999;

/** Why the block was sent, as its header says it. */
const REASON =
	"signs, counted from this session's own record, that its work has outgrown one cell. It asks nothing and nobody wrote it";

/**
 * The start rule, as the cell that keeps it worded it, and the tool
 * that starts a cell.
 */
const START_RULE =
	"A cell starts a cell itself for a piece of work with an outcome of its own, asking nobody, its maker recorded; the only bound is the node's own start limit. mesh_sprout starts one from its words.";

/** A sign that a session's work has outgrown one cell. */
export type Sign = (typeof SIGNS)[number];

/** Every sign, in the order they are named. */
const SIGNS = ["summarizing", "waited-on", "delegating", "sought"] as const;

/** What of a session's own record the signs are read from, at one moment. */
export interface Outgrowth {
	/** Whether the session is on a quest, whose record the rest counts. */
	readonly quest: boolean;
	/** Compactions of the session's log in the last day. */
	readonly compactions: number;
	/**
	 * The quest's own changes that reached trunk in that day, where
	 * its record could be read; none for a session on no quest.
	 */
	readonly landings: number | undefined;
	/** Cells with a question put to the session in two hours, unanswered. */
	readonly unanswered: number;
	/** The quest's plan's unchecked items, where they could be read. */
	readonly planUnchecked: number | undefined;
	/** Live quests under the session's own, where they could be read. */
	readonly liveUnder: number | undefined;
	/** Cells the session started in the last day. */
	readonly started: number;
	/**
	 * Questions and findings put to the session by address in the last
	 * hour, where the mesh counted them.
	 */
	readonly sought: number | undefined;
	/** The cells that put them, where the mesh counted. */
	readonly soughtBy: number | undefined;
}

/** A count as it is said and kept: a whole number, nought or more. */
function whole(count: number): number {
	if (!(count > 0)) return 0;
	return Math.min(Math.trunc(count), Number.MAX_SAFE_INTEGER);
}

/**
 * The signs `counted` holds, in one order. Summarizing is more
 * compactions than landings from {@link SUMMARISING_FROM} on: a
 * session that lands as often as it compacts is moving on. Landings
 * that could not be read hold no such sign, as live quests that could
 * not be read hold none of delegating, and asks the mesh did not
 * count none of sought.
 */
export function signsOf(counted: Outgrowth): Sign[] {
	const compactions = whole(counted.compactions);
	const holds: Record<Sign, boolean> = {
		summarizing:
			counted.landings !== undefined &&
			compactions >= SUMMARISING_FROM &&
			compactions > whole(counted.landings),
		"waited-on": whole(counted.unanswered) >= WAITED_ON_FROM,
		delegating: whole(counted.liveUnder ?? 0) > DELEGATING_PAST,
		sought:
			whole(counted.sought ?? 0) >= SOUGHT_FROM &&
			whole(counted.soughtBy ?? 0) >= SOUGHT_BY_FROM,
	};
	return SIGNS.filter((sign) => holds[sign]);
}

/** A count as it is said: whole, and no more than {@link MOST_SAID}. */
function said(count: number): string {
	return String(Math.min(whole(count), MOST_SAID));
}

/** A count that may not have been read, as it is said. */
function known(count: number | undefined): string {
	return count === undefined ? "not known" : said(count);
}

/**
 * The block a session is told: the header, each count on a line of
 * its own, then the start rule. A session on no quest has no plan and
 * no record of landings, so its lines claim neither.
 */
export function outgrownSaid(counted: Outgrowth): string {
	const compactions = `Compactions this session's log holds in the last day: ${said(counted.compactions)}.`;
	const landings = counted.quest
		? `Landings this hypha's record holds in that day: ${known(counted.landings)}.`
		: "This session extends no hypha, so no landing is counted.";
	const under = `This hypha's unchecked plan items: ${known(counted.planUnchecked)}. Live hyphae under it: ${known(counted.liveUnder)}.`;
	return [
		automatedHeader(REASON),
		`${compactions} ${landings}`,
		`Cells with a question put here in two hours and unanswered: ${said(counted.unanswered)}.`,
		...(counted.quest ? [under] : []),
		`Cells this session started in the last day: ${said(counted.started)}.`,
		`Questions and findings put here by address in the last hour: ${known(counted.sought)}, by ${known(counted.soughtBy)} cells.`,
		START_RULE,
	].join("\n");
}

/** One telling, as the record keeps it: counts and kinds. */
export interface OutgrownLine {
	readonly kind: "outgrown";
	/** The session's id, as its log carries it. */
	readonly session: string;
	/** The address the session signs with. */
	readonly cell: string;
	/** When it was told: a UTC ISO time with seconds and a «Z». */
	readonly at: string;
	readonly compactions: number;
	/** Nothing where it could not be read. */
	readonly landings: number | null;
	/** The cells whose questions waited. */
	readonly unanswered: number;
	/** Nothing where it could not be read. */
	readonly plan_unchecked: number | null;
	/** Nothing where it could not be read. */
	readonly live_under: number | null;
	readonly started: number;
	/**
	 * The questions and findings put to it in the hour; nothing where
	 * the mesh did not count them, as in a line kept before it did.
	 */
	readonly sought: number | null;
	/** The cells that put them; nothing where the mesh did not count. */
	readonly sought_by: number | null;
	/** The signs that held. */
	readonly signs: readonly Sign[];
}

/** One cell a session started, as the record keeps it. */
export interface SplitLine {
	readonly kind: "split";
	readonly session: string;
	/** The address of the session that started it. */
	readonly cell: string;
	/** When its start was answered. */
	readonly at: string;
	/**
	 * When the session was last told the signs, or nothing where it
	 * started the cell with no telling before.
	 */
	readonly told_at: string | null;
	/** The machine the start's answer named, where it named one. */
	readonly machine?: string;
	/**
	 * The id the start's answer names the cell by: what holds it on
	 * its machine for a sprout or a spawn held elsewhere, else the
	 * session's id, or the key its first words wait under.
	 */
	readonly held?: string;
	/**
	 * The tool that started it where that was a spawn; a line that
	 * says none is a `mesh_sprout` start, as every line kept before
	 * this was said is.
	 */
	readonly by?: "spawn";
}

/** What a start's answer named of the cell that began. */
export type StartedWhere = Pick<SplitLine, "machine" | "held" | "by">;

/** Who a line is about, and when. */
interface Said {
	readonly session: string;
	readonly cell: string;
	/** When, in milliseconds. */
	readonly at: number;
}

/** The latest and earliest time a date holds, in milliseconds. */
const MOST_TIME = 8.64e15;

/** `at` as a line keeps a time, or nothing where no date holds it. */
function keptTime(at: number): string | undefined {
	if (!Number.isFinite(at) || Math.abs(at) > MOST_TIME) return undefined;
	return new Date(at).toISOString();
}

/**
 * The line a telling of `counted` is kept as, or no line where
 * `said.at` is a time no date holds, since a line with no time can be
 * put in no day's file.
 */
export function outgrownLine(
	counted: Outgrowth,
	said: Said,
): OutgrownLine | undefined {
	const at = keptTime(said.at);
	if (at === undefined) return undefined;
	const maybe = (count: number | undefined) =>
		count === undefined ? null : whole(count);
	return {
		kind: "outgrown",
		session: said.session,
		cell: said.cell,
		at,
		compactions: whole(counted.compactions),
		landings: maybe(counted.landings),
		unanswered: whole(counted.unanswered),
		plan_unchecked: maybe(counted.planUnchecked),
		live_under: maybe(counted.liveUnder),
		started: whole(counted.started),
		sought: maybe(counted.sought),
		sought_by: maybe(counted.soughtBy),
		signs: signsOf(counted),
	};
}

/**
 * The line a cell `said.session` started is kept as, after the telling
 * `told` where one went before; `where` is what the start's answer
 * named. No line at a time no date holds.
 */
export function splitLine(
	said: Said,
	told: OutgrownLine | undefined,
	where: StartedWhere = {},
): SplitLine | undefined {
	const at = keptTime(said.at);
	if (at === undefined) return undefined;
	return {
		kind: "split",
		session: said.session,
		cell: said.cell,
		at,
		told_at: told?.at ?? null,
		...(where.machine ? { machine: where.machine } : {}),
		...(where.held ? { held: where.held } : {}),
		...(where.by ? { by: where.by } : {}),
	};
}

/** A time as a line keeps it: UTC, with its seconds and a «Z». */
const KEPT_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z$/u;

/** A count as a line keeps one: a whole number, nought or more. */
const isCount = (value: unknown): value is number =>
	typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/** A count a line keeps as nothing where it was not read. */
const isMaybeCount = (value: unknown): value is number | null =>
	value === null || isCount(value);

/** A name as a line keeps one: a string that says something. */
const isName = (value: unknown): value is string =>
	typeof value === "string" && value !== "";

/** A time as a line keeps one. */
export const isKeptTime = (value: unknown): value is string =>
	isName(value) && KEPT_TIME.test(value) && !Number.isNaN(Date.parse(value));

/** Whether `value` is a list of signs and nothing else. */
export const isSigns = (value: unknown): value is Sign[] =>
	Array.isArray(value) &&
	value.every((sign) => (SIGNS as readonly unknown[]).includes(sign));

/**
 * The telling `kept` holds, as a session's log or a day's file gave it
 * back, with its own keys and no other: nothing where any key is
 * missing or holds what a line never does, so a torn or foreign record
 * is read as no telling at all. The hour's asks alone may be missing,
 * read as not counted: a telling kept before they were is a telling
 * still, or its session would be told again for nothing new.
 */
export function outgrownLineFrom(kept: unknown): OutgrownLine | undefined {
	if (typeof kept !== "object" || kept === null || Array.isArray(kept)) {
		return undefined;
	}
	const read = (key: string): unknown => Reflect.get(kept, key);
	const session = read("session");
	const cell = read("cell");
	const at = read("at");
	const compactions = read("compactions");
	const landings = read("landings");
	const unanswered = read("unanswered");
	const planUnchecked = read("plan_unchecked");
	const liveUnder = read("live_under");
	const started = read("started");
	const sought = read("sought") ?? null;
	const soughtBy = read("sought_by") ?? null;
	const signs = read("signs");
	if (read("kind") !== "outgrown" || !isName(session) || !isName(cell)) {
		return undefined;
	}
	if (!isKeptTime(at) || !isSigns(signs)) return undefined;
	if (
		!isCount(compactions) ||
		!isMaybeCount(landings) ||
		!isCount(unanswered) ||
		!isCount(started) ||
		!isMaybeCount(planUnchecked) ||
		!isMaybeCount(liveUnder) ||
		!isMaybeCount(sought) ||
		!isMaybeCount(soughtBy)
	) {
		return undefined;
	}
	return {
		kind: "outgrown",
		session,
		cell,
		at,
		compactions,
		landings,
		unanswered,
		plan_unchecked: planUnchecked,
		live_under: liveUnder,
		started,
		sought,
		sought_by: soughtBy,
		signs,
	};
}

/**
 * Whether a session is owed the telling `after`, given the one
 * `before` it and how often it has `compactedSince`: never while no
 * sign holds; else the first time, again once it has compacted as
 * often since as raises the sign (its summaries no longer hold what
 * it was told), and again where a sign holds that did not at the
 * telling before. One compaction more is not enough: on 16 December
 * 2026 a session that compacted twice in 132 seconds was told twice,
 * and a block read that often is one a session learns to pass over.
 * A count that only grew is not said again, or every call would
 * carry the block; nor is a sign that went and came back, since only
 * the last telling is kept.
 */
export function owedTelling(
	before: OutgrownLine | undefined,
	after: OutgrownLine,
	compactedSince: number,
): boolean {
	if (after.signs.length === 0) return false;
	if (before === undefined || compactedSince >= SUMMARISING_FROM) return true;
	return after.signs.some((sign) => !before.signs.includes(sign));
}

/**
 * Append `line` to its UTC day's file in `dir`, made where it is
 * missing, as one write of the whole line, since every session on a
 * machine shares the file. Whether it was kept: not where it would run
 * past {@link MOST_LINE_BYTES} or the file can't be written, and a
 * telling not kept is not said.
 */
export function keepOutgrown(
	dir: string,
	line: OutgrownLine | SplitLine,
): boolean {
	const text = `${JSON.stringify(line)}\n`;
	if (Buffer.byteLength(text, "utf8") > MOST_LINE_BYTES) return false;
	try {
		mkdirSync(dir, { recursive: true });
		appendFileSync(
			join(dir, `${line.at.slice(0, "2026-12-16".length)}.jsonl`),
			text,
		);
		return true;
	} catch {
		// A folder that can't be written keeps no line, and the caller
		// says no telling: none is said that the record doesn't hold.
		return false;
	}
}
