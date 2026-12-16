/**
 * Whether a message puts work off to a day or an hour, the sender's or
 * a peer's, and what its sender is then told.
 *
 * On 16 December at 20:22Z the person wrote: "i am finding that cells
 * are way too focused on dates. each time i find this, they get lazy
 * and don't work because they have put something off to a future
 * date. dates should only be things that I pass in, otherwise, work
 * should be constantly moving towards done. we need flow, not
 * scheduling". That day's messages held "my head is due at its gate by
 * 18:00Z Fri 18", "the builder is mine by 18:00Z Mon 21 Dec" and "the
 * head promised for 23:00Z Thu", each a day a cell had chosen for
 * itself.
 *
 * So a sentence that names a day or an hour still to come as when work
 * is done is said back to its sender, and the message goes: refused,
 * it would hold back everything else the message says, as a refused
 * order did on 7 December (lib/orchestration/unasked-limits.ts).
 *
 * It would rather miss a put-off than name a report, so it reads the
 * clock: a day or an hour that has passed only reports ("merged at
 * 20:07:43Z", "pushed 20:02Z Wed 16 Dec"). It leaves alone words in
 * quotation marks, which are named and not promised; a date the
 * sentence says is the person's; and a time that bounds a wait and so
 * ends it ("no answer by 21:00Z is read as none", "look again in
 * twenty minutes"), which is no put-off.
 */

const DAY_NAMES = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"] as const;

const MONTH_NAMES = [
	"jan",
	"feb",
	"mar",
	"apr",
	"may",
	"jun",
	"jul",
	"aug",
	"sep",
	"oct",
	"nov",
	"dec",
] as const;

/** A day's name: short only with its capital, since "sat" and "sun" are words. */
const DAY =
	"(?:Sun|Mon|Tues?|Wed|Thu(?:rs?)?|Fri|Sat|(?:[Ss]un|[Mm]on|[Tt]ues|[Ww]ednes|[Tt]hurs|[Ff]ri|[Ss]atur)day)";

const MONTH = "(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*";

/** A day of a month: "17 Dec", "December 17". */
const DATE = String.raw`(?:(?<![\d:])\d{1,2} ${MONTH}\b|${MONTH} \d{1,2}\b(?!:))`;

/** A time of day: "18:00Z", "20:07:43Z". */
const CLOCK = String.raw`\d{1,2}:\d\d(?::\d\d)?Z?`;

/** A named day, with the hour said before or after it: "18:00Z Thu 17 Dec", "Thu 18:00Z", "21 Dec". */
const WHEN = String.raw`(?:(?:(?<before>${CLOCK}),? )?(?:(?<day>${DAY})\b(?:,? (?<date>${DATE}))?|(?<dateAlone>${DATE}))(?:,? (?:at )?(?<after>${CLOCK}))?)`;

/** Words that say when work is to be done, ahead of the day: "by", "due", "promised for". */
const FORWARD = String.raw`(?<!\bnot )\b(?:by|before|until|till|til|due(?: (?:on|by|at|for))?|no later than|(?:promised|set|slated|scheduled|planned|dated) for|(?:put off|moved|pushed back|deferred|postponed|re-?dated?) (?:to|past|until|till))\s+(?:the\s+)?(?:end of\s+)?`;

/**
 * A day named as when: "by 18:00Z Thu 17 Dec", "due Tue". "By
 * Tuesday's key list" says what something is read from.
 */
const DAY_AS_WHEN = new RegExp(
	String.raw`${FORWARD}${WHEN}(?!(?: (?:morning|afternoon|evening|night))?['\u2019]s)`,
	"g",
);

/**
 * A day of a month, wherever it stands: "the seed mend (gate Fri 18
 * Dec)". "About 28 Dec" forecasts, "since" and "from" tell of what
 * began, and "on" and "to" as often tell of a grant's end as of work.
 */
const DATE_ANYWHERE = new RegExp(
	String.raw`(?<!\b(?:about|around|since|from|as of|on|to) (?:${CLOCK},? )?)${WHEN}`,
	"g",
);

/** An hour named as when, with no day: "raw to its asker by 22:00Z". */
const HOUR_AS_WHEN = new RegExp(
	`${FORWARD}(?<hour>${CLOCK})(?! (?:${DAY}|${DATE}))`,
	"g",
);

/** Work named for the day it is put off to: "Friday's head". */
const WORK = String.raw`(?:head|push|merge|gate|pass|run|round|change|commit|fix|mend|restart|build)\b`;

const A_DAYS_WORK = new RegExp(
	String.raw`\b(?:(?<day>${DAY})|[Tt]omorrow|[Tt]onight)['\u2019]s\s+${WORK}`,
	"g",
);

/** A day said without its name, which is never one that has passed. */
const LATER = /\b(tomorrow|next week|later this week|over the weekend)\b/i;

/**
 * Tonight as a promise: straight after "by", within a few words of what
 * will be done, or beside "I'll". "Why wait till tonight?" asks, and
 * "tonight's count" tells of it; neither promises.
 */
const TONIGHT =
	/\b(?:by|(?:restart|land|merge|push|ship|follow|finish)(?:s|es)?(?:\s+\w+){0,4}|(?:I|we)(?:['\u2019]ll| will)\b[^.;:?]{0,40})\s+tonight\b(?!['\u2019]s)(?![^.;:]*\?)|\btonight\b(?!['\u2019]s)[^.;:?]{0,20}\b(?:I|we)(?:['\u2019]ll| will)\b/i;

/** Words quoted, which are named there and not promised. */
const QUOTED = /"[^"]*"|\u201c[^\u201d]*\u201d|\u00ab[^\u00bb]*\u00bb|`[^`]*`/g;

/** A date the sentence says is the person's own. */
const HIS =
	/\b(?:joel|the person)(?:['\u2019]s)?\b[^.]{0,60}\b(?:said|typed|asked|wrote|passed|gave|set|wants?|wanted|date|day|deadline|words?)\b|\b(?:his|her|their) (?:own )?(?:date|day|deadline|words?)\b|\bhe (?:said|typed|asked|wrote|passed|gave|set)\b/i;

/**
 * A time that bounds a wait, and so ends it: "no answer by 21:00Z is
 * read as none", "if it isn't merged by then I ask again".
 */
const BOUNDS_A_WAIT =
	/\b(?:no|none|nothing|not|n['\u2019]t|without)\b[^,;:]{0,40}\b(?:by|before|until|till)\b|\b(?:if|unless)\b[^.;]{0,80}\b(?:by|until|till|before)\b|\b(?:until|till)\b[^.;]{0,60}\bthen\b|\b(?:then|and) (?:I )?(?:ask|look|read)\b|\bread as\b|\b(?:look|ask|read) again\b|\b(?:sleeps?|holds?|held|parks?|parked)\b[^.;]{0,60}\b(?:by|until|till)\b/i;

/**
 * A day told of and not promised: one that was kept ("two days ahead
 * of its date", "21 hours inside its day", "is met at 19:25Z"), or when
 * a grant or a key ends.
 */
const TOLD_OF =
	/\b(?:ahead of|inside|within)\b[^.;]{0,20}\b(?:date|day)\b|\b(?:date|day)\b[^.;]{0,30}\bwas\b|\bmet\b|\b(?:laps|expir)\w+/i;

/** How far ahead an hour of today is before it is a put-off, not the bound of what is under way. */
const AN_HOUR_AHEAD_MS = 60 * 60 * 1000;

const A_DAY_MS = 24 * 60 * 60 * 1000;

/** How much of a sentence is said back ahead of the words that put off, and after them. */
const SAID_BEFORE = 100;
const SAID_AFTER = 40;

/** The sentences of a message, its links left out. */
function sentences(text: string): string[] {
	return text
		.replace(/https?:\/\/\S+/g, "URL")
		.split(/(?<=[.!?])\s+|\n+/)
		.map((part) => part.trim())
		.filter(Boolean);
}

/** The start of the day `at` falls in, by the mesh's clock, which is UTC. */
function dayOf(at: number): number {
	return Math.floor(at / A_DAY_MS) * A_DAY_MS;
}

/** How many days ahead of `now` a day of a month is; one long past is next year's. */
function daysToDate(date: string, now: number): number | undefined {
	const month = MONTH_NAMES.findIndex((name) =>
		date.toLowerCase().includes(name),
	);
	const day = Number(/\d{1,2}/.exec(date)?.[0]);
	if (month < 0 || !Number.isInteger(day)) return undefined;
	const year = new Date(now).getUTCFullYear();
	const today = dayOf(now);
	const days = (Date.UTC(year, month, day) - today) / A_DAY_MS;
	return days < -180
		? (Date.UTC(year + 1, month, day) - today) / A_DAY_MS
		: days;
}

/**
 * How many days ahead a day's name is. Said as when ("by Mon"), it is
 * the next of that name; said alone ("Tuesday's merge"), the nearest,
 * which may have passed.
 */
function daysToName(name: string, now: number, saidAsWhen: boolean): number {
	const named = DAY_NAMES.findIndex((day) =>
		name.toLowerCase().startsWith(day),
	);
	const ahead = (named - new Date(now).getUTCDay() + 7) % 7;
	return saidAsWhen || ahead <= 3 ? ahead : ahead - 7;
}

/** The time of day `clock` says on the day `days` ahead of `now`. */
function clockOn(clock: string, days: number, now: number): number {
	const [hours = 0, minutes = 0] = clock
		.split(":")
		.map((part) => Number.parseInt(part, 10));
	return dayOf(now) + days * A_DAY_MS + (hours * 60 + minutes) * 60 * 1000;
}

/** Whether a named day is still to come: a later day, or a later hour of today said as when. */
function toCome(
	groups: Record<string, string | undefined>,
	now: number,
	saidAsWhen: boolean,
): boolean {
	const date = groups.date ?? groups.dateAlone;
	const days =
		date !== undefined
			? daysToDate(date, now)
			: daysToName(groups.day ?? "", now, saidAsWhen);
	if (days === undefined) return false;
	if (days !== 0) return days > 0;
	const clock = groups.before ?? groups.after;
	return (
		saidAsWhen &&
		clock !== undefined &&
		clockOn(clock, 0, now) - now >= AN_HOUR_AHEAD_MS
	);
}

/** Where in a sentence its words put work off, read at `now`. */
function putsOffAt(sentence: string, now: number): RegExpExecArray | undefined {
	const said = sentence.replace(QUOTED, (quote) => " ".repeat(quote.length));
	if (HIS.test(said) || BOUNDS_A_WAIT.test(said) || TOLD_OF.test(said)) {
		return undefined;
	}
	return (
		LATER.exec(said) ??
		TONIGHT.exec(said) ??
		[...said.matchAll(DAY_AS_WHEN)].find((when) =>
			toCome(when.groups ?? {}, now, true),
		) ??
		[...said.matchAll(DATE_ANYWHERE)].find(
			(when) =>
				(when.groups?.date ?? when.groups?.dateAlone) !== undefined &&
				toCome(when.groups ?? {}, now, false),
		) ??
		[...said.matchAll(A_DAYS_WORK)].find(
			(work) =>
				work.groups?.day === undefined || toCome(work.groups, now, false),
		) ??
		[...said.matchAll(HOUR_AS_WHEN)].find(
			(when) =>
				clockOn(when.groups?.hour ?? "", 0, now) - now >= AN_HOUR_AHEAD_MS,
		)
	);
}

/** A sentence's words about `found`, whole words, with "..." where it was cut. */
function wordsAbout(sentence: string, found: RegExpExecArray): string {
	const from = Math.max(0, found.index - SAID_BEFORE);
	const to = Math.min(
		sentence.length,
		found.index + found[0].length + SAID_AFTER,
	);
	const start = from === 0 ? 0 : sentence.indexOf(" ", from) + 1;
	const cut = sentence.lastIndexOf(" ", to);
	const end = to === sentence.length || cut <= found.index ? to : cut;
	return `${start > 0 ? "..." : ""}${sentence.slice(start, end)}${end < sentence.length ? "..." : ""}`;
}

/**
 * The words of a message that put work off to a day or an hour still
 * to come at `now`, with those about them; undefined when none do.
 */
export function putOff(text: string, now: number): string | undefined {
	for (const sentence of sentences(text)) {
		const found = putsOffAt(sentence, now);
		if (found !== undefined) return wordsAbout(sentence, found);
	}
	return undefined;
}

/**
 * What a message is said to do, for its sender to mend, in the words
 * its keeper of words gave (KP0L6A, d422c7bd), where its
 * `words` put work off. It reads on from "It".
 */
export function putOffSaid(words: string): string {
	return `puts work off to a day or an hour ("${words}"). A date stands only where the person passed it in, quoted as his with its time. What is open is one of four: done now; waiting on a named thing that is not the clock (a merge, a machine, a cell's answer, his word); handed on now, as a need put to the network or a cell started for it; or dropped, and said so. It went as written, and this is said once: where the day is your own, send a message that \`supersedes\` this one and names none.`;
}
