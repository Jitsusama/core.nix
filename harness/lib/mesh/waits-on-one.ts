/**
 * Waits on one: what cells waited on that one named cell or machine
 * alone could give, counted from a machine's own records.
 *
 * Joel, 12 November 2026: «Having somebody own an issue does not
 * scale.» 14 December: «why is there a merge machine? why can't every
 * cell merge?» An act kept for one cell makes every cell that needs it
 * wait on that cell being awake and asked. Nothing said how often that
 * happens, for how long, or over which acts, so nothing could say which
 * act to open to every cell first. This counts it, a UTC day at a time,
 * from two records a machine already keeps:
 *
 * - the waits a session said itself: each change of its standing's
 *   «waiting on» line is an entry in its log, so a line stood from the
 *   moment it was said until the next change. A line names several
 *   things, set apart by semicolons, and each is a wait of its own for
 *   as long as the line stood;
 * - the questions put to named cells on the mesh: how many, what share
 *   went to the few most asked, and how long a cell asked alone took
 *   to answer first.
 *
 * Each said wait is read twice by its words, never by a model, so a
 * count costs nothing and reads the same on every machine: what it
 * waits on ({@link On}: a cell, a machine, the person, a program, a
 * time) and, for a cell or a machine, which act ({@link ACTS}). Each
 * act says
 * whether the waiting cell could safely have done it itself
 * ({@link Safely}): behind a check that decides in a cell's place, or
 * only through one place, which then should be a program that answers
 * and never a cell that must be awake.
 *
 * The words are patterns, held for precision over recall as the
 * learning sensor's habits are: a count that bends is the goal, not a
 * census. A line is written for the person in plain words and seldom
 * names an address, so a cell is known by an address the mesh has
 * heard, or by the word for what it is (an owner, a lead, a hub, a
 * keeper). What a session did while its line stood is not known: a
 * wait's hours are how long it was said, not how long nothing else
 * could be done.
 *
 * Counting is half of it. Where a road is open today that takes an act
 * out of one cell's hands, a session that says it waits on a cell for
 * that act is told the road as it says so ({@link roadOf}), by the same
 * words that count it. Only a merge has one: in the seven days to
 * 16 December the sessions of one cloud machine said 166 waits on a
 * cell or machine for a merge and stood 118 hours in them, and the
 * words for one sort well. A read's do not (of 22 things drawn from
 * those that read as a cell's read of a change, 13 were reads of
 * something else), and the road to who holds a thing is the need that
 * may itself have named the cell.
 *
 * Two places have rows of their own, since most waits name them: on
 * one cloud machine on 17 December, of 637 waits first said on a cell
 * or machine, 176 named a gate desk or a merge loop and 142 an update
 * of the person's own machine, which the acts sorted under a merge,
 * another cell's work, anything else and a lay. Whoever keeps such a
 * place reads its day from its row.
 */

import { readsNoAnswer } from "./address.ts";
import { groupNamed } from "./group.ts";
import type { Message } from "./message.ts";
import { owesAnswer } from "./owed.ts";

const HOUR_MS = 3_600_000;
const DAY_MS = 86_400_000;

/** What a wait is on. */
export type On =
	| "cell"
	| "machine"
	| "person"
	| "program"
	| "time"
	| "nothing"
	| "unknown";

/** Whether the waiting cell could safely have done the act itself. */
export type Safely =
	/** Yes, behind a check that decides in a cell's place. */
	| "itself"
	/** Only one place can, which should be a program that answers. */
	| "program"
	/** No: it is the other cell's own work, which a need rightly waits on. */
	| "theirs"
	/** Not judged: the words say no act this knows. */
	| "unjudged";

/** An act a cell or machine is waited on for, and how its words show. */
export interface Act {
	readonly act: string;
	/** What the act is, for a reader of the count. */
	readonly what: string;
	readonly words: RegExp;
	readonly safely: Safely;
	/** What makes it safe, or which place must do it. */
	readonly how: string;
	/**
	 * What a cell does in place of waiting, where that road is open
	 * today: a sentence said to a session as it names such a wait. It
	 * says when the road is the session's, never that it is: the words
	 * can't tell whose change a merge is of.
	 */
	readonly road?: string;
	/**
	 * A place rather than an act: a desk is waited on for whatever it
	 * does, so the road a session is told is that of the act its words
	 * name beside the place.
	 */
	readonly place?: true;
}

/**
 * The acts, the first whose words a wait says being the wait's. The
 * order is from the narrowest words to the widest: a desk that gates
 * or merges is a gate whatever it is waited on for, an update that
 * carries a merge to a machine is a lay, and one of the person's own
 * machine a lay at home, a merge that waits on a cell's yes is a
 * merge, and a read at home is a read at home.
 */
export const ACTS: readonly Act[] = [
	{
		act: "key",
		what: "a secret, a sign-in or a grant",
		words:
			/\b(secrets?|tokens?|log-?ins?|sign-?ins?|credentials?|grants?|permissions?)\b|\baccess to\b/i,
		safely: "program",
		how: "a broker hands it out by the person's standing rule",
	},
	{
		act: "gate",
		what: "a gate desk's run or a merge loop's merge",
		words: /\b(gate|merge) ?(desk|loop|line|keeper)(s|'s)?\b/i,
		safely: "itself",
		how: "the gate is a program any cell runs on its own head, and merges on its yes",
		place: true,
	},
	{
		act: "home-lay",
		what: "an update of the person's own machine that carries a change",
		words:
			/^(?=.*\b(home|laptop|mac|macbook|desktop)('s)?\b).*(\b(lay|lays|laid|switch|switches|switched|update|updates|rollout|release|newer build|new harness)\b|\bimage \d+\b|\bgo(es)? live\b)/i,
		safely: "program",
		how: "the machine takes what is green by itself, with no cell asked",
	},
	{
		act: "lay",
		what: "a build or a harness laid on a machine",
		words:
			/\b(lay|lays|laid|switch|switches|switched|update|updates|rollout|release|newer build|new harness)\b|\bimage \d+\b|\bgo(es)? live\b/i,
		safely: "program",
		how: "the machine follows main by itself and lays what is green",
	},
	{
		act: "merge",
		what: "a merge, or leave to merge",
		words: /\bmerg(e|es|ed|ing)\b|\bgate seat\b/i,
		safely: "itself",
		how: "the repository's gate decides, and any cell merges on its yes",
		road: "If the change is your own, no cell gives its merge or runs it for you: the rule on merging a change you put up yourself says when that merge is yours to make, through the repository's own gate with review_offer merge, and what waits for the person instead",
	},
	{
		act: "restart",
		what: "a restart of a program or a machine",
		words:
			/\b(restart\w*|reboot\w*|reload\w*|begin again|start(s|ed)? again)\b/i,
		safely: "program",
		how: "the machine's node runs it as an act the machine declares",
	},
	{
		act: "end",
		what: "a cell ended by another's word",
		words:
			/\bto (end|close|conclude|retire) (this|the|a|its|my) (session|cell|quest|seat)\b/i,
		safely: "itself",
		how: "a cell whose mission is met ends itself, and its own web knows it",
	},
	{
		act: "home",
		what: "a read or a run on the person's own machine",
		words: /\b(at home|home's|from home|laptop('s)?|the mac('s)?)\b/i,
		safely: "program",
		how: "the machine answers a read itself, not a cell on it",
	},
	{
		act: "say",
		what: "a cell's yes, go, word or ruling",
		words:
			/\b(yes|yeses|go|go-ahead|word|ruling|rulings|ruled|approval|sign-off|leave|consent|verdict)\b/i,
		safely: "itself",
		how: "a rule the repository checks decides, not a cell's yes",
	},
	{
		act: "review",
		what: "a cell's read of a change before it lands",
		words: /\b(read|reads|review|reviews|proof|proofs|print|prints)\b/i,
		safely: "itself",
		how: "a council any cell calls reads the change",
	},
	{
		act: "owner",
		what: "a cell named as an owner",
		words: /\bwho (owns|holds)\b|\ban owner\b|\bname (of )?an? (owner|cell)\b/i,
		safely: "itself",
		how: "a need put to the network finds the cell or starts it",
	},
	{
		act: "work",
		what: "another cell's own work: its next head, fix or landing",
		words:
			/\b(heads?|fix(es)?|cures?|mends?|changes?|push(es)?|landings?|pull requests?|commits?|recuts?|drafts?)\b/i,
		safely: "theirs",
		how: "it is that cell's work, which a need rightly waits on",
	},
];

/** The act of a wait nothing in {@link ACTS} names. */
export const OTHER_ACT = "other";

/** The act a wait's words say, or {@link OTHER_ACT}. */
export function actOf(words: string): string {
	return ACTS.find((one) => one.words.test(words))?.act ?? OTHER_ACT;
}

/** Whether the waiting cell could safely have done an act itself. */
export function safelyOf(act: string): Safely {
	return ACTS.find((one) => one.act === act)?.safely ?? "unjudged";
}

const NOTHING = /^(nothing|none|nobody|no one)\b/i;
/** A close that says the person is not waited on, which is no wait. */
const NOT_THE_PERSON =
	/[,.]?\s*(and\s+)?nothing\s+(of yours|from (you|joel)|for you|needs you)\.?$/i;
/** What a session calls its own, which is no other cell. */
const ITS_OWN =
	/\bmy (own )?(room|seat|council|cell|session|gate|quest|lane)('s)?\b/gi;
/** The person's cell or machine, which is not the person. */
const THE_PERSONS =
	/\b(your|joel's) (?=steward|cells?\b|sessions?\b|machines?\b|laptop|mac\b)/gi;
/** The word for a cell, alone: «seat-change» and «kept-seat» name a change. */
const ROLE =
	/(?<![-\w])(owner|lead|hub|keeper|steward|orchestrator|seat|desk|writer|holder|peer|maker|reviewer|lane|watch)(s|'s|s')?(?![-\w])|\bother cells\b/i;
const PERSON = /\b(you|your|yours|joel|joel's)\b/i;
const PROGRAM =
	/\b(gate|check|run|build|test|queue|council|round|fetch|judge|lint|job|drill|trial|rehearsal|timer|bot)s?\b|\bCI\b/i;
const MACHINE =
	/\b(laptop|home|mac|macbook|room|machine|builder|node|image|switch|update|release|roll|harness)('s|s)?\b/i;
const TIME =
	/\b\d{1,2}:\d{2}|\b\d{1,2} ?[ap]m\b|\b(mon|tues|wednes|thurs|fri|satur|sun)day\b|\b(tomorrow|tonight|morning|hourly|daily)\b/i;
/** A wait that opens with a clock time and what comes at it: a time, whoever it then names. */
const AT_A_TIME =
	/^(the |next )?\d{1,2}:\d{2}(:\d{2})?z? (wake|read|timer|mark|journal|line)\b/i;
/** The word a later thing in a line opens with. */
const THEN = /^then\s+/i;
/** The shape of a mesh address: a quest's six capitals or digits, or a session's eight. */
const ADDRESS = /\b[A-Z0-9]{6,8}\b/g;

/**
 * The address a message's group names, or undefined for a named group,
 * the machine, or anything not written as the mesh writes an address.
 * A message file is whatever its writer made it, so a `to` is taken
 * for an address only in that shape: what it holds is printed in the
 * report.
 */
export function addressIn(group: string): string | undefined {
	if (!group.startsWith("@") || groupNamed(group) !== group) return undefined;
	return group.slice(1);
}

/**
 * What one thing a session waits on is: a cell where it names an
 * address the mesh has heard or the word for a cell, then the person,
 * a program, a machine or a time, by the first its words say.
 */
export function onOf(item: string, heard: ReadonlySet<string>): On {
	if (NOTHING.test(item)) return "nothing";
	const said = item.replace(THEN, "").replace(NOT_THE_PERSON, "");
	if (AT_A_TIME.test(said)) return "time";
	const others = said.replace(ITS_OWN, "").replace(THE_PERSONS, "");
	const addressed = (others.match(ADDRESS) ?? []).some((one) => heard.has(one));
	if (addressed || ROLE.test(others)) return "cell";
	if (PERSON.test(others)) return "person";
	if (PROGRAM.test(said)) return "program";
	if (MACHINE.test(said)) return "machine";
	if (TIME.test(said)) return "time";
	return "unknown";
}

/** A wait that says itself why it stands: a hold, which a cell keeps until it lifts it. */
const HELD = /\bholds?\b|\bheld\b/i;

/**
 * What a session is told as it says what it waits on: for the first
 * thing in `line` that reads as a wait on a cell or a machine for an
 * act with an open road, the road, the act being the first its words
 * say that is no place. Nothing where the line names none,
 * and nothing of a thing that names the person or a hold, whose wait
 * is theirs to end. The mesh's record is not read here, so a cell is
 * known only by the word for one, never by an address. The words can't
 * tell whose change a merge is of, so what is said quotes what it read,
 * says when the road is the session's and leaves the line to it.
 */
export function roadOf(line: string): string | undefined {
	for (const item of itemsOf(line)) {
		const on = onOf(item, new Set());
		if (on !== "cell" && on !== "machine") continue;
		if (PERSON.test(item) || HELD.test(item)) continue;
		const act = ACTS.find((one) => !one.place && one.words.test(item));
		if (act?.road === undefined) continue;
		return `"${item}" reads as a wait on one cell or machine for ${act.what}. ${act.road}. If it is another cell's change, a hold or the person's leave that you wait on, the line stands as you said it.`;
	}
	return undefined;
}

/** The things a «waiting on» line names, each a wait of its own. */
export function itemsOf(line: string): string[] {
	return line
		.split(";")
		.map((item) => item.trim())
		.filter((item) => item !== "");
}

/** A session's «waiting on» line at one moment; "" where it waits on nothing. */
export interface Said {
	readonly session: string;
	/** When this was said, in milliseconds since the epoch. */
	readonly at: number;
	readonly line: string;
}

/** One thing a session waited on, for as long as its line stood. */
export interface Wait {
	readonly session: string;
	readonly item: string;
	readonly on: On;
	/** The act, for a wait on a cell or a machine. */
	readonly act?: string;
	readonly from: number;
	readonly to: number;
	/** The line still stood where the session's log ends. */
	readonly open: boolean;
}

/**
 * The waits one session's lines make. `said` is the session's lines in
 * the order they were said; `ended` is when a line still standing is
 * taken to end: the moment of the count for a session still there, and
 * the last moment its log holds for one that is gone, since nothing
 * later says it stood.
 */
export function waitsOf(
	said: readonly Said[],
	ended: number,
	heard: ReadonlySet<string>,
): Wait[] {
	const waits: Wait[] = [];
	for (const [at, one] of said.entries()) {
		const next = said[at + 1];
		if (next !== undefined && next.line === one.line) continue;
		// A line said again unchanged stands from when it was first said.
		let first = at;
		while (first > 0 && said[first - 1]?.line === one.line) first--;
		const from = said[first]?.at ?? one.at;
		const to = Math.max(from, next?.at ?? ended);
		for (const item of itemsOf(one.line)) {
			const on = onOf(item, heard);
			const named = on === "cell" || on === "machine";
			waits.push({
				session: one.session,
				item,
				on,
				...(named ? { act: actOf(item) } : {}),
				from,
				to,
				open: next === undefined,
			});
		}
	}
	return waits;
}

/**
 * Each wait once. A session whose log rolled over carries its earlier
 * standing entries into the new log, under a new session, so a wait
 * read from both is one wait: those said at the same moment in the same
 * words, of which the one that stood longest is kept.
 */
export function onceEach(waits: readonly Wait[]): Wait[] {
	const kept = new Map<string, Wait>();
	for (const wait of waits) {
		const key = `${wait.from} ${wait.item}`;
		const seen = kept.get(key);
		if (seen === undefined || seen.to < wait.to) kept.set(key, wait);
	}
	return [...kept.values()];
}

/** A question put to one address, and when the cell asked first answered. */
export interface Ask {
	readonly id: string;
	readonly asker: string;
	readonly asked: string;
	readonly at: number;
	/** When the cell asked first answered, if it has. */
	readonly answered?: number;
}

/** A question still waiting on the cell asked, as {@link asksOf} holds it. */
interface Asked {
	readonly ask: Ask;
	/** The last part of its id, which a text names it by. */
	readonly short: string;
	/** The first message of the thread it was asked in: itself, asked afresh. */
	readonly thread: string;
	/** Every address the cell asked goes by. */
	readonly theirs: readonly string[];
}

/** The last part of a message's id, which a text names it by. */
function shortOf(id: string): string {
	return id.slice(id.lastIndexOf("-") + 1);
}

/**
 * Whether `message` is a question a cell could answer its asker. One
 * signed as a machine or its node is left out by that name alone: a
 * day is counted from a machine's records, long after any node could
 * vouch for a message in them (node-word.ts), and a name written
 * falsely here only leaves a question out of a count. One a node said
 * for a program is counted: that program reads its answer.
 */
function counted(message: Message): boolean {
	return owesAnswer(message) && !readsNoAnswer(message.from, message.program);
}

/** The one address a question that owes an answer is put to, if it is put to one alone. */
function askedAlone(message: Message): string | undefined {
	const [only] = message.to;
	if (!counted(message) || message.to.length !== 1 || only === undefined) {
		return undefined;
	}
	return addressIn(only);
}

/**
 * Every question put to exactly one address, by another cell, with the
 * first answer of the cell asked: a message of its own, under any of
 * its addresses, in the thread the question was asked in, or one that
 * names the question by its short id and is put to the asker. A
 * question asked again within a thread stays in that thread, so an
 * answer to the second closes the first too. Left out, as the mesh's
 * own list of unanswered questions leaves them: a question a machine's
 * node signed or one from another realm, which nobody can answer; one
 * its asker took back with a later message; and one whose time does
 * not read. `messages` are in the order they were sent. What a question
 * asks for is not read: its words run to a page and name every act in
 * passing.
 */
export function asksOf(
	messages: readonly Message[],
	aliases: (address: string) => readonly string[],
): Ask[] {
	const root = new Map<string, string>();
	const open = new Map<string, Asked>();
	const asks: Ask[] = [];
	for (const message of messages) {
		const within = message.re === undefined ? undefined : root.get(message.re);
		const thread = within ?? message.id;
		root.set(message.id, thread);
		for (const [id, one] of open) {
			if (!one.theirs.includes(message.from)) continue;
			const named =
				message.text.includes(one.short) &&
				message.to.includes(`@${one.ask.asker}`);
			if (within === one.thread || named) {
				asks.push({ ...one.ask, answered: Date.parse(message.at) });
				open.delete(id);
			}
		}
		const replaced =
			message.supersedes === undefined
				? undefined
				: open.get(message.supersedes);
		if (replaced?.ask.asker === message.from && message.supersedes) {
			open.delete(message.supersedes);
		}
		const asked = askedAlone(message);
		const at = Date.parse(message.at);
		if (asked === undefined || Number.isNaN(at)) continue;
		const theirs = aliases(asked);
		if (theirs.includes(message.from)) continue;
		open.set(message.id, {
			ask: { id: message.id, asker: message.from, asked, at },
			short: shortOf(message.id),
			thread,
			theirs,
		});
	}
	for (const { ask } of open.values()) asks.push(ask);
	return asks.sort((a, b) => a.at - b.at);
}

/** How many of the most-asked cells the share is taken over. */
export const MOST_ASKED = 5;

/** One act's waits over a span. */
export interface ActCount {
	readonly act: string;
	readonly safely: Safely;
	/** Waits on a cell or machine for it that stood in the span. */
	readonly waits: number;
	/** The hours they stood within the span, summed. */
	readonly hours: number;
	/** The hours the longest of them stood within the span. */
	readonly longestHours: number;
}

/** One UTC day's count. */
export interface Day {
	readonly day: string;
	/** Sessions whose «waiting on» line stood at any time in the day. */
	readonly sessions: number;
	/** Waits on one named cell or machine for an act any cell could safely do. */
	readonly needless: number;
	readonly needlessHours: number;
	/** Waits on a cell or machine for an act one place must do. */
	readonly onOnePlace: number;
	readonly onOnePlaceHours: number;
	/** Every wait said in the day, by what it was on. */
	readonly on: Readonly<Record<On, number>>;
	/** Questions put to named cells: each address of each question. */
	readonly questions: number;
	/** The share of them put to the {@link MOST_ASKED} most-asked cells. */
	readonly mostAskedShare: number | null;
	readonly mostAsked: readonly (readonly [string, number])[];
	/** Questions put to one address alone in the day, and those it has not answered since. */
	readonly asks: number;
	readonly unanswered: number;
	/** The minutes the answered ones took, in the middle and at the slow tenth. */
	readonly medianMinutes: number | null;
	readonly slowMinutes: number | null;
	readonly acts: readonly ActCount[];
}

const PLACES = 100;
const MEDIAN = 0.5;
const SLOW_TENTH = 0.9;
const MINUTE_MS = 60_000;

function rounded(value: number): number {
	return Math.round(value * PLACES) / PLACES;
}

/** The value a share of the way through the sorted `values`, or null with none. */
function partWay(values: readonly number[], share: number): number | null {
	if (values.length === 0) return null;
	const sorted = [...values].sort((a, b) => a - b);
	const index = Math.min(sorted.length - 1, Math.floor(sorted.length * share));
	return rounded(sorted[index] ?? 0);
}

/** The hours of `wait` that fall between `from` and `to`. */
function hoursWithin(wait: Wait, from: number, to: number): number {
	return (
		Math.max(0, Math.min(wait.to, to) - Math.max(wait.from, from)) / HOUR_MS
	);
}

function summed(waits: readonly Wait[], from: number, to: number): number {
	return rounded(
		waits.reduce((sum, wait) => sum + hoursWithin(wait, from, to), 0),
	);
}

function stoodWithin(waits: readonly Wait[], from: number, to: number): Wait[] {
	return waits.filter((wait) => wait.from < to && wait.to >= from);
}

/**
 * Each act's waits on a cell or machine between `from` and `to`, the act
 * with the most hours first.
 */
export function actsOf(
	waits: readonly Wait[],
	from: number,
	to: number,
): ActCount[] {
	const stood = stoodWithin(waits, from, to);
	return [...ACTS.map((one) => one.act), OTHER_ACT]
		.map((act) => {
			const theirs = stood.filter((wait) => wait.act === act);
			const hours = theirs.map((wait) => hoursWithin(wait, from, to));
			return {
				act,
				safely: safelyOf(act),
				waits: theirs.length,
				hours: summed(theirs, from, to),
				longestHours: rounded(Math.max(0, ...hours)),
			};
		})
		.sort((a, b) => b.hours - a.hours || b.waits - a.waits);
}

/** What a day is counted from. */
export interface Records {
	readonly waits: readonly Wait[];
	readonly asks: readonly Ask[];
	/** Every message of the record, for the questions put to named cells. */
	readonly messages: readonly Message[];
}

/**
 * How many questions that owe an answer were put to each address
 * between `from` and `to`. One whose time does not read is in no day.
 */
function putTo(
	messages: readonly Message[],
	from: number,
	to: number,
): Map<string, number> {
	const put = new Map<string, number>();
	for (const message of messages) {
		const sent = Date.parse(message.at);
		if (!counted(message) || !(sent >= from && sent < to)) continue;
		for (const group of message.to) {
			const address = addressIn(group);
			if (address === undefined) continue;
			put.set(address, (put.get(address) ?? 0) + 1);
		}
	}
	return put;
}

/** The count of the UTC day that begins at `from`. */
export function dayOf(records: Records, from: number): Day {
	const to = from + DAY_MS;
	const stood = stoodWithin(records.waits, from, to);
	const kept = (safely: Safely) =>
		stood.filter(
			(wait) => wait.act !== undefined && safelyOf(wait.act) === safely,
		);
	const needless = kept("itself");
	const onOnePlace = kept("program");
	const on: Record<On, number> = {
		cell: 0,
		machine: 0,
		person: 0,
		program: 0,
		time: 0,
		nothing: 0,
		unknown: 0,
	};
	for (const wait of stood) on[wait.on]++;
	const put = putTo(records.messages, from, to);
	const mostAsked = [...put].sort((a, b) => b[1] - a[1]).slice(0, MOST_ASKED);
	const questions = [...put.values()].reduce((sum, one) => sum + one, 0);
	const toMost = mostAsked.reduce((sum, [, count]) => sum + count, 0);
	const asks = records.asks.filter((ask) => ask.at >= from && ask.at < to);
	// An answer past midnight is still the day's ask answered: cut at the
	// day's end, the slow tenth could never pass what was left of the day.
	const answered = asks.flatMap((ask) =>
		ask.answered === undefined ? [] : [(ask.answered - ask.at) / MINUTE_MS],
	);
	return {
		day: new Date(from).toISOString().slice(0, "YYYY-MM-DD".length),
		sessions: new Set(stood.map((wait) => wait.session)).size,
		needless: needless.length,
		needlessHours: summed(needless, from, to),
		onOnePlace: onOnePlace.length,
		onOnePlaceHours: summed(onOnePlace, from, to),
		on,
		questions,
		mostAskedShare: questions === 0 ? null : rounded(toMost / questions),
		mostAsked,
		asks: asks.length,
		unanswered: asks.length - answered.length,
		medianMinutes: partWay(answered, MEDIAN),
		slowMinutes: partWay(answered, SLOW_TENTH),
		acts: actsOf(records.waits, from, to),
	};
}

/** The days counted, and each act's waits over all of them. */
export interface Counted {
	readonly days: readonly Day[];
	readonly acts: readonly ActCount[];
}

/** The count of each of the `days` UTC days up to the one holding `now`. */
export function countOf(records: Records, now: number, days: number): Counted {
	const today = Math.floor(now / DAY_MS) * DAY_MS;
	const first = today - (days - 1) * DAY_MS;
	return {
		days: Array.from({ length: days }, (_, at) =>
			dayOf(records, first + at * DAY_MS),
		),
		acts: actsOf(records.waits, first, today + DAY_MS),
	};
}

function shown(value: number | null): string {
	return value === null ? "" : String(value);
}

const COULD: Readonly<Record<Safely, string>> = {
	itself: "yes",
	program: "through a program",
	theirs: "no",
	unjudged: "not judged",
};

/**
 * The count as a section of a report: what it can't see, said first,
 * then a row a day, then each act over all the days.
 */
export function renderWaits(counted: Counted): string {
	const lines = [
		"# Waits on One Named Cell or Machine",
		"",
		"Known wrong: words sort each wait, not a model, so some are missorted;",
		"a wait's hours are how long its line stood, not how long nothing else",
		"could be done; a line naming three things counts its hours three times,",
		"and a line reworded is a new wait; the line of a session that is gone",
		"ends where its log ends; a log this machine no longer holds is not",
		"read; the last day is not over, and an earlier day's unanswered falls",
		"as answers come; an answer is the asked cell's first line back, which",
		"may only promise one, and one given under another address is seen only",
		"while the answering session is still on the mesh.",
		"",
		"Needless waits are on a cell or machine for an act any cell could",
		"safely do behind a check. One-place waits are for an act one place must",
		`do, which should be a program. The share is of questions put to the ${MOST_ASKED}`,
		"most-asked cells over all put to named cells; the minutes are a cell's",
		"first answer to a question put to it alone.",
		"",
		"| Day | Sessions | Needless | Hours | One place | Hours | Questions | Share | Unanswered | Median min | Slow tenth min | Most asked |",
		"| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |",
	];
	for (const day of counted.days) {
		const most = day.mostAsked
			.map(([address, count]) => `${address} ${count}`)
			.join(", ");
		lines.push(
			`| ${day.day} | ${day.sessions} | ${day.needless} | ${day.needlessHours} | ${day.onOnePlace} | ${day.onOnePlaceHours} | ${day.questions} | ${shown(day.mostAskedShare)} | ${day.unanswered} | ${shown(day.medianMinutes)} | ${shown(day.slowMinutes)} | ${most} |`,
		);
	}
	lines.push(
		"",
		`The acts over the ${counted.days.length} days, the most hours first:`,
		"",
		"| Act | Could the cell do it itself | Waits | Hours | Longest |",
		"| --- | --- | ---: | ---: | ---: |",
	);
	for (const count of counted.acts) {
		const act = ACTS.find((one) => one.act === count.act);
		const could =
			act === undefined
				? COULD[count.safely]
				: `${COULD[count.safely]}: ${act.how}`;
		lines.push(
			`| ${act?.what ?? "anything else"} | ${could} | ${count.waits} | ${count.hours} | ${count.longestHours} |`,
		);
	}
	return `${lines.join("\n")}\n`;
}
