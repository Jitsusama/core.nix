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
const DAY = String.raw`\b(?:Sun|Mon|Tues?|Wed|Thu(?:rs?)?|Fri|Sat|(?:[Ss]un|[Mm]on|[Tt]ues|[Ww]ednes|[Tt]hurs|[Ff]ri|[Ss]atur)day)`;

/** A month's name, whole: "Marked 12 rows" and "Decision 20" name none. */
const MONTH = String.raw`\b(?:Jan(?:uary)?|Feb(?:ruary)?|Mar(?:ch)?|Apr(?:il)?|May|June?|July?|Aug(?:ust)?|Sept?(?:ember)?|Oct(?:ober)?|Nov(?:ember)?|Dec(?:ember)?)\b`;

/** A day of a month, with its year where one is said: "17 Dec", "December 17", "20 Dec 2025". */
const DATE = String.raw`(?:(?<![\d:])\d{1,2} ${MONTH}|(?<!\d )${MONTH} \d{1,2}\b(?!:))(?: \d{4}\b)?`;

/** A time of day: "18:00Z", "20:07:43Z". */
const CLOCK = String.raw`(?<![\d:])\d{1,2}:\d\d(?::\d\d)?Z?`;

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
 * began, and "on", "to" and "ends" as often tell of a grant's end as
 * of work, with the day's name between or without it. One said as
 * when ("by", "due") is read as that, with its hour, and not here.
 */
const DATE_ANYWHERE = new RegExp(
	String.raw`(?<!\b(?:about|around|since|from|as of|on|to|ends?|by|before|until|till?|due|for|than) (?:${CLOCK},? )?(?:${DAY},? )?)${WHEN}`,
	"g",
);

/**
 * An hour named as when, with no day: "raw to its asker by 22:00Z".
 * The hour is read whole, so one with a day after it is never read
 * short of its Z as one with none.
 */
const HOUR_AS_WHEN = new RegExp(
	String.raw`${FORWARD}(?<hour>${CLOCK})(?![Z\d:])(?! (?:${DAY}|${DATE}))`,
	"g",
);

/** Work named for the day it is put off to: "Friday's head". */
const WORK = String.raw`(?:head|push|merge|gate|pass|run|round|change|commit|fix|mend|restart|build)\b`;

/** "Tuesday's merge took the row out" tells of one that was. */
const A_DAYS_WORK = new RegExp(
	String.raw`\b(?:(?<day>${DAY})|[Tt]omorrow|[Tt]onight)['\u2019]s\s+${WORK}(?!\s+(?:took|was|were|had|did|went|came|left|fell|held|ran|\w+ed)\b)`,
	"g",
);

/**
 * A day said without its name, which is never one that has passed.
 * "Do not put this off to tomorrow" and "did you mean tomorrow?"
 * promise nothing.
 */
const LATER =
	/(?<!\b(?:not|never|no|n['\u2019]t)\b[^.;:]{0,40})\b(tomorrow|next week|later this week|over the weekend)\b(?![^.;:]*\?)/i;

/**
 * Tonight as a promise: straight after "by", within a few words of what
 * will be done, or beside "I'll". "Why wait till tonight?" asks, and
 * "tonight's count" tells of it; neither promises.
 */
const TONIGHT =
	/\b(?:by|(?:restart|land|merge|push|ship|follow|finish)(?:s|es)?(?:\s+\w+){0,4}|(?:I|we)(?:['\u2019]ll| will)\b[^.;:?]{0,40})\s+tonight\b(?!['\u2019]s)(?![^.;:]*\?)|\btonight\b(?!['\u2019]s)[^.;:?]{0,20}\b(?:I|we)(?:['\u2019]ll| will)\b/i;

/** Words quoted, which are named there and not promised. */
const QUOTED =
	/"[^"]{0,4000}"|\u201c[^\u201d]{0,4000}\u201d|\u00ab[^\u00bb]{0,4000}\u00bb|`[^`]{0,4000}`/g;

/** A link, whose letters say no day. */
const LINK = /https?:\/\/\S+/g;

/** A date the sentence says is the person's own. */
const HIS =
	/\b(?:joel|the person)(?:['\u2019]s)?\b[^.]{0,60}\b(?:said|typed|asked|wrote|passed|gave|set|wants?|wanted|date|day|deadline|words?)\b|\b(?:his|her|their) (?:own )?(?:date|day|deadline|words?)\b|\bhe (?:said|typed|asked|wrote|passed|gave|set)\b/i;

/**
 * A time that bounds a wait, and so ends it: "no answer by 21:00Z is
 * read as none", "if it isn't merged by then I ask again".
 */
const BOUNDS_A_WAIT =
	/\b(?:no|none|nothing|not|n['\u2019]t|without)\b[^,;:]{0,40}\b(?:by|before|until|till)\b|\b(?:if|unless)\b[^.;]{0,80}\b(?:by|until|till|before)\b|\b(?:until|till)\b[^.;]{0,60}\bthen\b|\b(?:then|and) (?:I )?(?:ask|look|read)\b|\bread as\b|\b(?:look|ask|read|check) again\b|\b(?:sleeps?|holds?|held|parks?|parked|waits? on)\b[^.;]{0,60}\b(?:by|until|till)\b/i;

/**
 * A day told of and not promised: one that was kept ("two days ahead
 * of its date", "21 hours inside its day", "is met at 19:25Z"), what
 * was done by one ("it merged by 19:00Z Tue"), or when a grant or a
 * key ends.
 */
const TOLD_OF =
	/\b(?:ahead of|inside|within)\b[^.;]{0,20}\b(?:date|day)\b|\b(?:date|day)\b[^.;]{0,30}\bwas\b|\bmet\b|\b(?:laps|expir)\w+|\b(?:was|were|had|merged|landed|passed|went|came|took|ended|finished|shipped)\b[^.;,:]{0,40}\b(?:by|before|until|till)\b/i;

/** How far ahead an hour of today is before it is a put-off, not the bound of what is under way. */
const AN_HOUR_AHEAD_MS = 60 * 60 * 1000;

const A_DAY_MS = 24 * 60 * 60 * 1000;

/**
 * How many days ahead a date with no year may be and still be read as
 * next year's: "4 Jan" said in December. One further off is read as
 * this year's or last year's, which has passed.
 */
const NEXT_YEARS_WITHIN = 62;

/** How many days ahead a date with no year reads as last year's instead. */
const LAST_YEARS_PAST = 182;

/** How much of a sentence is said back ahead of the words that put off, and after them. */
const SAID_BEFORE = 100;
const SAID_AFTER = 40;

/** A sentence as its sender wrote it, and as it is read: letter for letter, but for quoted words and links, which are blank. */
interface Sentence {
	readonly written: string;
	readonly read: string;
}

/** As many spaces as `words` has letters, so what is read keeps its places. */
const blank = (words: string) => " ".repeat(words.length);

/**
 * The sentences of a message. Quoted words are blanked before it is
 * split, so a quote that runs over a full stop or a line's end stays
 * one quote.
 */
function sentences(text: string): Sentence[] {
	const read = text.replace(QUOTED, blank).replace(LINK, blank);
	const cuts = [...read.matchAll(/(?<=[.!?])\s+|\n+/g)];
	const starts = [0, ...cuts.map((cut) => cut.index + cut[0].length)];
	const ends = [...cuts.map((cut) => cut.index), read.length];
	return starts
		.map((start, nth) => ({
			written: text.slice(start, ends[nth]),
			read: read.slice(start, ends[nth]),
		}))
		.filter((sentence) => sentence.read.trim() !== "");
}

/** The start of the day `at` falls in, by the mesh's clock, which is UTC. */
function dayOf(at: number): number {
	return Math.floor(at / A_DAY_MS) * A_DAY_MS;
}

/**
 * How many days ahead of `now` a day of a month is, in the year it
 * says. With none said it is this year's, but for one just past the
 * year's end either way: "4 Jan" said in December is next year's, and
 * "30 Dec" said in January last year's.
 */
function daysToDate(date: string, now: number): number | undefined {
	const month = MONTH_NAMES.findIndex((name) =>
		date.toLowerCase().includes(name),
	);
	const day = Number(/(?<!\d)\d{1,2}(?!\d)/.exec(date)?.[0]);
	if (month < 0 || !(day >= 1 && day <= 31)) return undefined;
	const today = dayOf(now);
	const daysIn = (year: number) =>
		(Date.UTC(year, month, day) - today) / A_DAY_MS;
	const said = /\d{4}/.exec(date)?.[0];
	if (said !== undefined) return daysIn(Number(said));
	const year = new Date(now).getUTCFullYear();
	const days = daysIn(year);
	if (days > LAST_YEARS_PAST) return daysIn(year - 1);
	const next = daysIn(year + 1);
	return days < 0 && next <= NEXT_YEARS_WITHIN ? next : days;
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

/**
 * Whether a named day is still to come. Said as when with its hour, it
 * is to come an hour or more on, whatever day that falls in, so "by
 * 00:10Z Thu" said at 23:50Z bounds what is under way. With no hour, a
 * later day is to come and today is not.
 */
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
	if (days === undefined || days < 0) return false;
	const clock = groups.before ?? groups.after;
	if (clock === undefined || !saidAsWhen) return days > 0;
	return clockOn(clock, days, now) - now >= AN_HOUR_AHEAD_MS;
}

/**
 * Whether an hour said with no day is still to come today: an hour or
 * more on, and within half a day, since "it merged by 23:40Z" said
 * just past midnight tells of the day before.
 */
function hourToCome(clock: string, now: number): boolean {
	const ahead = clockOn(clock, 0, now) - now;
	return ahead >= AN_HOUR_AHEAD_MS && ahead <= A_DAY_MS / 2;
}

/** Where in a sentence, as it is read, its words put work off at `now`. */
function putsOffAt(said: string, now: number): RegExpExecArray | undefined {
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
		[...said.matchAll(HOUR_AS_WHEN)].find((when) =>
			hourToCome(when.groups?.hour ?? "", now),
		)
	);
}

/** The place at or just after `at` that splits no character of `text` in two. */
function betweenCharacters(text: string, at: number): number {
	const code = text.charCodeAt(at);
	return at > 0 && code >= 0xdc00 && code <= 0xdfff ? at + 1 : at;
}

/**
 * A sentence's words about `found`, with "..." where it was cut: at a
 * space where one stands clear of the words found, which are always
 * kept whole.
 */
function wordsAbout(sentence: string, found: RegExpExecArray): string {
	const foundEnds = found.index + found[0].length;
	const from = Math.max(0, found.index - SAID_BEFORE);
	const to = Math.min(sentence.length, foundEnds + SAID_AFTER);
	const space = sentence.indexOf(" ", from);
	const start = betweenCharacters(
		sentence,
		from === 0 ? 0 : space === -1 || space >= found.index ? from : space + 1,
	);
	const cut = sentence.lastIndexOf(" ", to);
	const end = betweenCharacters(
		sentence,
		to === sentence.length || cut < foundEnds ? to : cut,
	);
	return `${start > 0 ? "..." : ""}${sentence.slice(start, end).trim()}${end < sentence.length ? "..." : ""}`;
}

/**
 * The words of a message that put work off to a day or an hour still
 * to come at `now`, with those about them; undefined when none do.
 */
export function putOff(text: string, now: number): string | undefined {
	for (const sentence of sentences(text)) {
		const found = putsOffAt(sentence.read, now);
		if (found !== undefined) return wordsAbout(sentence.written, found);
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
