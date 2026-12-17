/**
 * A session's own reading: what its harness tells it of its own
 * record, as words and as one line of a record.
 *
 * On 13 and 14 December four cells closed with something the person
 * had asked for undelivered; each took its merge for done. Joel, 14
 * December: «i just don't like undelivered things being closed without
 * me having a say». A cell that can see how much of what was asked is
 * still open, and that a merge is not known to have reached him, does
 * not make that mistake. So a session is told a few lines of fact
 * about its own record. It is a mirror: it judges nothing, asks
 * nothing and names no way out, and what the session does on reading
 * it is the session's.
 *
 * The words are fixed sentences that only counts, a date, kinds from
 * a closed list, addresses of an address's shape and machines' names
 * of a machine's shape fill. No model
 * writes them and no word the session read goes in: a model's reading
 * of a log would carry a stranger's text into a block the harness
 * marks as its own, and a count cannot. Each sentence names the record
 * it counted, never an act of the person's, since a record is
 * something any session of the account can write. The block opens
 * with the header every automated turn takes, so nothing reads it as a
 * line of the person's, and it stands only inside a tool's answer or a
 * message that opens with that header.
 *
 * A landing is counted from the quest's record of its own changes, so
 * at the call that says one the record may not hold that merge yet:
 * the sentence says whose count it is. What is not known is never said
 * as not reached. A landing is held against the machines whose build
 * could be read, and the sentence names them and the ones it could
 * not be read on, so «reached» is never taken as true of a machine
 * that was left out.
 *
 * Joel, 12 November: «is every dollar giving me value.» A cell that
 * reads its landings without its spend can't judge that, so under the
 * landings stands what the quest's sessions spent in seven days, as
 * the machine's ledger holds it. Where the ledger says nothing the
 * sentence is left out: no spend is never said for spend not known.
 *
 * Each saying is one line of a record, a file a UTC day in a folder
 * of its own, which a measure reads and nothing acts on. Three things
 * hold of a line, which whoever carries a session's last reading home
 * relies on: its `at` is a UTC ISO time with seconds and a «Z», so the
 * last is told by `at` and never by a file's order; a line with its
 * break is never past {@link MOST_LINE_BYTES}, a longer one refused
 * whole rather than cut; and no reader looks further back than seven
 * days before a session's end, so nothing here relies on an older
 * line being found.
 */

import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { automatedHeader } from "../internal/automated.ts";
import { isMachineName } from "../internal/machine/machine.ts";
import type { Standing } from "../internal/quest/fields/mission.ts";
import { count } from "../ui/count.ts";
import { isAddress } from "./address.ts";

/**
 * The most letters a reading is said in, its header counted. The
 * bound is there so a session reads the block whole each time. It
 * rose to 800 so a plain day's block keeps its machines' names, and
 * that is the last raise by adding (the design's holder, 16
 * December): the next sentence wanted here takes the place of one
 * that is there, or goes in a tool's answer of its own.
 */
export const MOST_LETTERS = 800;

/** The most bytes a line of the record takes, its break counted. */
export const MOST_LINE_BYTES = 1024;

/** The most askers a reading names by address. */
const MOST_ASKERS_NAMED = 4;

/** The most machines a reading names on either side of its reach. */
const MOST_MACHINES_NAMED = 3;

/** The most letters of a machine's name that a reading prints. */
const MOST_NAME_LETTERS = 32;

/** Why the block was sent, as its header says it. */
const REASON =
	"a reading of this session's own record. It asks nothing and nobody wrote it";

/** Who a quest's record names as its asker. */
export type Asker =
	| { readonly by: "person" }
	/** It names nobody, which is read as the person. */
	| { readonly by: "nobody" }
	/** Another quest's cell, by its address where the record gives one. */
	| { readonly by: "cell"; readonly address?: string }
	/** The session is on no quest, so there is no record to name one. */
	| { readonly by: "no-quest" };

/** What a session's own record holds, as counted at one moment. */
export interface OwnReading {
	readonly asker: Asker;
	/**
	 * How many things the quest named are open, as the seal counts them
	 * (open-on-quest.ts): its plan's unchecked items, the quests under
	 * it still live, its changes still open, its changes merged and not
	 * on a machine of the person's, and what it has waiting on the
	 * person, each counted once.
	 */
	readonly open: number;
	/** The quest's changes on trunk since its mission was stated, by kind. */
	readonly landed: {
		/** Known to have reached the person's machine. */
		readonly reached: number;
		/** Known not to have. */
		readonly mergedOnly: number;
		/** Merged, with nothing saying whether it has. */
		readonly unknown: number;
	};
	/**
	 * The machines that say what they are built from, where the quest
	 * has a landing to hold against them: those whose build reach was
	 * read on, and those it could not be read on. A machine left out of
	 * the deciding is named, so «reached» is never read as true of it.
	 */
	readonly machines?: {
		readonly read: readonly string[];
		readonly unknown: readonly string[];
	};
	/**
	 * What the quest's sessions spent in the seven days before, in
	 * dollars, where the machine's ledger said: in its own logs, and as
	 * sessions on other machines said they took.
	 */
	readonly spent?: { readonly here: number; readonly said: number };
	/** The quest's mission, where it states one whole. */
	readonly mission?: {
		/** When it was last stated, in milliseconds. */
		readonly at: number;
		readonly by: "starter" | "cell";
		/** What it waits on to be over, or what it stands as by design. */
		readonly end: "condition" | Standing;
	};
	/**
	 * Who asked each question put to this session in the last two hours
	 * that it has not answered, as the message says it.
	 */
	readonly unanswered: readonly string[];
	/** How many waits the session names on the mesh. */
	readonly waits: number;
}

/** A count as it is said and kept: a whole number, nought or more. */
function whole(count: number): number {
	return Number.isFinite(count) && count > 0 ? Math.trunc(count) : 0;
}

/** The three kinds of landing, each a whole number. */
function landedOf(reading: OwnReading) {
	const reached = whole(reading.landed.reached);
	const mergedOnly = whole(reading.landed.mergedOnly);
	const unknown = whole(reading.landed.unknown);
	return { reached, mergedOnly, unknown, all: reached + mergedOnly + unknown };
}

/** Who the record names as its asker, as the first sentence says it. */
function askerSaid(asker: Asker): string {
	if (asker.by === "no-quest") {
		return "This session is on no hypha, so no record names an asker.";
	}
	const names = {
		person: "names the person as its asker",
		nobody: "names no asker, which is read as the person",
		cell:
			asker.by === "cell" &&
			asker.address !== undefined &&
			isAddress(asker.address)
				? `names the cell ${asker.address} as its asker`
				: "names a cell as its asker",
	}[asker.by];
	return `This hypha's record ${names}.`;
}

/**
 * What the quest named and left open, as the second sentence says it:
 * the five things counted (open-on-quest.ts), named, and whose they
 * are. A session on no quest has no plan and no record, so its
 * sentence claims neither.
 */
function openSaid(reading: OwnReading): string {
	const counted =
		reading.asker.by === "no-quest"
			? "Open things counted with no hypha"
			: "This hypha's unchecked plan items, live hyphae under it, open changes, changes merged and not on the person's machines, and what it has waiting on the person";
	return `${counted}: ${whole(reading.open)}.`;
}

/**
 * Machines as one phrase: with `named`, each once by its name, three
 * at the most, where it has a machine's shape and a name's length;
 * else, and for the rest, how many.
 */
function machinesSaid(machines: readonly string[], named: boolean): string {
	const all = [...new Set(machines)];
	const shown = named
		? all
				.filter(
					(name) => isMachineName(name) && name.length <= MOST_NAME_LETTERS,
				)
				.slice(0, MOST_MACHINES_NAMED)
		: [];
	if (shown.length === 0) return count(all.length, "machine");
	const more = all.length - shown.length;
	return together([...shown, ...(more > 0 ? [`${more} more`] : [])]);
}

/**
 * Which machines the landings were held against and which they could
 * not be, as a sentence after the landings' own, led by a space:
 * nothing where no machine says its build, or for a session on no
 * quest.
 */
function reachSaid(reading: OwnReading, named: boolean): string {
	if (reading.asker.by === "no-quest") return "";
	const { read = [], unknown = [] } = reading.machines ?? {};
	const sides = [
		read.length > 0 && `read on ${machinesSaid(read, named)}`,
		unknown.length > 0 && `not known on ${machinesSaid(unknown, named)}`,
	].filter((side) => side !== false);
	return sides.length === 0 ? "" : ` Reach is ${sides.join("; ")}.`;
}

/**
 * The landings the record holds, a kind named only where it counts
 * one, and the machines they were held against ({@link reachSaid}).
 */
function landingsSaid(reading: OwnReading, named: boolean): string {
	const { reached, mergedOnly, unknown, all } = landedOf(reading);
	const since = reading.mission ? " since the mission was stated" : "";
	const held =
		reading.asker.by === "no-quest"
			? "Landings counted with no hypha"
			: `Landings this hypha's record holds${since}`;
	const kinds = [
		reached > 0 && `reached: ${reached}`,
		mergedOnly > 0 && `merged and not reached: ${mergedOnly}`,
		unknown > 0 && `not known as reached: ${unknown}`,
	].filter((kind) => kind !== false);
	return `${[`${held}: ${all}`, ...kinds].join("; ")}.${reachSaid(reading, named)}`;
}

/** An amount as it is said and kept: finite dollars, nought or more. */
const isAmount = (amount: number): boolean =>
	Number.isFinite(amount) && amount >= 0;

/**
 * What the quest spent in seven days and how much of it other
 * machines said, in dollars: nothing where the ledger said none, where
 * an amount is no amount, or for a session on no quest, which has no
 * quest to have spent.
 */
function spentOf(
	reading: OwnReading,
): { readonly all: number; readonly said: number } | undefined {
	const spent = reading.spent;
	if (spent === undefined || reading.asker.by === "no-quest") return undefined;
	if (!isAmount(spent.here) || !isAmount(spent.said)) return undefined;
	return { all: spent.here + spent.said, said: spent.said };
}

/** What the quest spent, as its sentence says it, where it is known. */
function spentSaid(reading: OwnReading): string[] {
	const spent = spentOf(reading);
	if (spent === undefined) return [];
	const dollars = (amount: number) => `$${amount.toFixed(2)}`;
	return [
		`Spent on this hypha in seven days: ${dollars(spent.all)} (of it ${dollars(spent.said)} said from other machines).`,
	];
}

/** The months as a day is said with one, January first. */
const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");

/** A time's UTC day, as «13 Dec». */
function dayOf(at: number): string {
	const day = new Date(at);
	return `${day.getUTCDate()} ${MONTHS[day.getUTCMonth()]}`;
}

/** The mission: stated or not, when, by which kind of writer, and its bound. */
function missionSaid(mission: OwnReading["mission"]): string {
	if (mission === undefined || !Number.isFinite(mission.at)) {
		return "Mission: not stated.";
	}
	const bound =
		mission.end === "condition"
			? "what ends it is a condition"
			: `it stands, as its ${mission.end}`;
	return `Mission: stated ${dayOf(mission.at)} by its ${mission.by}; ${bound}.`;
}

/** One thing, one and another, or a list closed by «and». */
function together(parts: readonly string[]): string {
	if (parts.length < 2) return parts.join("");
	return `${parts.slice(0, -1).join(", ")} and ${parts.at(-1)}`;
}

/**
 * The questions put here and unanswered: how many, and with `named`
 * each asker once by its address, four at the most, where what the
 * message says of it has an address's shape. Whatever else it says is
 * counted and never printed.
 */
function questionsSaid(reading: OwnReading, named: boolean): string {
	const put = `Questions put here in two hours and unanswered: ${reading.unanswered.length}`;
	const askers = [...new Set(reading.unanswered)];
	const shown = askers.filter(isAddress).slice(0, MOST_ASKERS_NAMED);
	if (!named || shown.length === 0) return `${put}.`;
	const more = askers.length - shown.length;
	return `${put}, from ${together([...shown, ...(more > 0 ? [`${more} more`] : [])])}.`;
}

/**
 * A reading as it is said: the header, then each sentence on a line of
 * its own. Past `most` letters it is cut from the bottom, the waits
 * first and then the askers' addresses and the machines' names to
 * their counts; the asker, the landings and what was spent are never
 * cut.
 */
export function ownReadingSaid(
	reading: OwnReading,
	most: number = MOST_LETTERS,
): string {
	const lines = (named: boolean, waits: boolean) =>
		[
			automatedHeader(REASON),
			`${askerSaid(reading.asker)} ${openSaid(reading)}`,
			landingsSaid(reading, named),
			...spentSaid(reading),
			missionSaid(reading.mission),
			questionsSaid(reading, named),
			...(waits ? [`Waits it names: ${whole(reading.waits)}.`] : []),
		].join("\n");
	const all = lines(true, true);
	if (all.length <= most) return all;
	const unwaited = lines(true, false);
	return unwaited.length <= most ? unwaited : lines(false, false);
}

/** One saying of a reading, as the record keeps it: counts and kinds. */
export interface ReadingLine {
	readonly kind: "reading";
	/** The session's id, as its log and its necromass carry it. */
	readonly session: string;
	/** The address the session signs with. */
	readonly cell: string;
	/** When it was said: a UTC ISO time with seconds and a «Z». */
	readonly at: string;
	/** The moment it was said at. */
	readonly when: "landing" | "idle";
	/**
	 * One, where something the person asked for is not known to have
	 * reached them: any asker but a cell, until the record holds a
	 * landing and every one it holds is known as reached.
	 */
	readonly undelivered: number;
	readonly open: number;
	readonly landings: number;
	readonly reached: number;
	/** Every landing not known as reached: not reached, or not known. */
	readonly merged_only: number;
	readonly mission: "stated" | "unstated";
	readonly unanswered: number;
	/**
	 * What the quest spent in the seven days before, in dollars to the
	 * cent, or null where the ledger said none. It moves with every
	 * turn, so a saying is never compared with the one before by it.
	 */
	readonly spent_7d: number | null;
	/**
	 * How many of `merged_only` are not known either way, or null where
	 * a line kept before this count says none. A saying is due where it
	 * fell, since a landing known as not reached is a firmer thing than
	 * one not known; a rise moves nothing.
	 */
	readonly not_known: number | null;
}

/** The keys a saying is compared with the one before by. */
const COUNTED = [
	"undelivered",
	"open",
	"landings",
	"reached",
	"merged_only",
	"mission",
	"unanswered",
] as const;

/** The latest and earliest time a date holds, in milliseconds. */
const MOST_TIME = 8.64e15;

/**
 * The line a `reading` said to `said.session` at `said.at` is kept as,
 * or no line where `said.at` is a time no date holds, since a line
 * with no time can be put in no day's file and ordered after none.
 */
export function readingLine(
	reading: OwnReading,
	said: {
		readonly session: string;
		readonly cell: string;
		/** When, in milliseconds. */
		readonly at: number;
		readonly when: ReadingLine["when"];
	},
): ReadingLine | undefined {
	if (!Number.isFinite(said.at) || Math.abs(said.at) > MOST_TIME) {
		return undefined;
	}
	const { reached, unknown, all } = landedOf(reading);
	const delivered = all > 0 && reached === all;
	const spent = spentOf(reading);
	return {
		kind: "reading",
		session: said.session,
		cell: said.cell,
		at: new Date(said.at).toISOString(),
		when: said.when,
		undelivered: reading.asker.by === "cell" || delivered ? 0 : 1,
		open: whole(reading.open),
		landings: all,
		reached,
		merged_only: all - reached,
		mission:
			reading.mission !== undefined && Number.isFinite(reading.mission.at)
				? "stated"
				: "unstated",
		unanswered: reading.unanswered.length,
		spent_7d: spent === undefined ? null : Math.round(spent.all * 100) / 100,
		not_known: unknown,
	};
}

/** A time as a line keeps it: UTC, with its seconds and a «Z». */
const KEPT_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z$/u;

/** The keys of a line that hold a count. */
const COUNTS = [
	"undelivered",
	"open",
	"landings",
	"reached",
	"merged_only",
	"unanswered",
] as const;

/** A count as a line keeps one: a whole number, nought or more. */
const isCount = (value: unknown): value is number =>
	typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/** A name as a line keeps one: a string that says something. */
const isName = (value: unknown): value is string =>
	typeof value === "string" && value !== "";

/**
 * The line `kept` holds, as a session's log or a day's file gave it
 * back, with its own keys and no other: nothing where any key is
 * missing or holds what a line never does, so a torn or foreign
 * record is read as no reading at all. What was spent is the one key
 * a line may lack, as every line kept before it was counted does: one
 * that keeps no amount there is read as saying none. How many were
 * not known is the other, read the same way.
 */
export function readingLineFrom(kept: unknown): ReadingLine | undefined {
	if (typeof kept !== "object" || kept === null || Array.isArray(kept)) {
		return undefined;
	}
	const read = (key: string): unknown => Reflect.get(kept, key);
	const session = read("session");
	const cell = read("cell");
	const at = read("at");
	const when = read("when");
	const mission = read("mission");
	const spent = read("spent_7d");
	const notKnown = read("not_known");
	const [undelivered, open, landings, reached, mergedOnly, unanswered] =
		COUNTS.map(read);
	if (read("kind") !== "reading" || !isName(session) || !isName(cell)) {
		return undefined;
	}
	if (!isName(at) || !KEPT_TIME.test(at) || Number.isNaN(Date.parse(at))) {
		return undefined;
	}
	if (when !== "landing" && when !== "idle") return undefined;
	if (mission !== "stated" && mission !== "unstated") return undefined;
	if (
		!isCount(undelivered) ||
		!isCount(open) ||
		!isCount(landings) ||
		!isCount(reached) ||
		!isCount(mergedOnly) ||
		!isCount(unanswered)
	) {
		return undefined;
	}
	return {
		kind: "reading",
		session,
		cell,
		at,
		when,
		undelivered,
		open,
		landings,
		reached,
		merged_only: mergedOnly,
		mission,
		unanswered,
		spent_7d: typeof spent === "number" && isAmount(spent) ? spent : null,
		not_known: isCount(notKnown) ? notKnown : null,
	};
}

/** Whether fewer landings are not known in `after` than `before` said. */
const fewerNotKnown = (before: ReadingLine, after: ReadingLine): boolean =>
	before.not_known !== null &&
	after.not_known !== null &&
	after.not_known < before.not_known;

/**
 * Whether `after` differs from the saying `before` it in any count or
 * in the mission's kind, or says fewer landings as not known: a
 * reading is said again only where one moved, and always where none
 * was said before. More landings not known than before is no move,
 * and neither is a count beside a line that says none.
 */
export function countsMoved(
	before: ReadingLine | undefined,
	after: ReadingLine,
): boolean {
	return (
		before === undefined ||
		COUNTED.some((key) => before[key] !== after[key]) ||
		fewerNotKnown(before, after)
	);
}

/** The file of `dir` a line is kept in: the UTC day of its saying. */
export function readingsFile(dir: string, line: ReadingLine): string {
	return join(dir, `${line.at.slice(0, "2026-12-15".length)}.jsonl`);
}

/**
 * Append `line` to the day's file in `dir`, made where it is missing,
 * as one write of the whole line, since every session on a machine
 * shares the file. Whether it was kept: not where it would run past
 * {@link MOST_LINE_BYTES} or the file can't be written, and a reading
 * not kept is not said.
 */
export function keepReading(dir: string, line: ReadingLine): boolean {
	const text = `${JSON.stringify(line)}\n`;
	if (Buffer.byteLength(text, "utf8") > MOST_LINE_BYTES) return false;
	try {
		mkdirSync(dir, { recursive: true });
		appendFileSync(readingsFile(dir, line), text);
		return true;
	} catch {
		// A folder that can't be written keeps no line, and the caller
		// says no reading: none is said that the record doesn't hold.
		return false;
	}
}
