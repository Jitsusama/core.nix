/**
 * Usage: what a session's model calls have taken, said in its presence
 * for the launcher's drawer.
 *
 * The launcher drew no figures for a session, and guessing them from its
 * log would be one more file it reads for every session it lists. So a
 * session says its own, under OpenTelemetry's gen_ai names where there
 * is one: the model asked for and the one that answered, its provider,
 * the tokens of its last call and of today, how full its context is, how
 * many calls it made today and how long the last one took, and what they
 * cost at the prices pi put on them. Spend-watch stays the authority on
 * the bill; these are the session's own reading.
 *
 * Today is the local day. It carries across a reload, a restart and a
 * rollover in the presence the peer takes over; one from an earlier day
 * gives only its last call, and a session that takes over none counts
 * its own log since midnight.
 *
 * A reader on another machine can't tell when that day began: a
 * presence names no time zone, and a day begins up to 26 hours apart
 * across the clocks there are. A spend ledger that takes a session's
 * turns here off the day it says elsewhere guessed, and took a carried
 * session's evening here off its next day there (round 000037 on
 * #2719, B). So a count says the moment it began beside its day.
 *
 * Its hour, week and month are counted beside today, for a reader on
 * another machine that holds none of this session's log: on 17
 * December 2026 the launcher could say what none of 74 cells on a
 * cloud machine had spent over any span. Each says when its count
 * began and when its span ends on the clock that counts it, so a
 * reader on another clock asks only whether that end has passed.
 * They are this session's own calls at pi's prices: a compaction's
 * and a side call's, and the runs it started, are in none.
 *
 * A week and a month hold the day, so neither is counted apart from
 * it: a span that is begun, by a call or from the log, takes the
 * day's count for the calls made since the day's began. On 18
 * December 2026 a session whose log rolled at 02:17 said, at its
 * first start on a version with spans, a week and a month of $96
 * counted from that roll under a day of $109 counted from midnight,
 * and its page read a week below its day. A span is below a shorter
 * one only where it says a later beginning on purpose: a day begun
 * afresh at a carry, under an hour said before it, and a span that
 * follows one another clock ended, under the day that clock's calls
 * are in.
 */

import { ROLLED_RECORD } from "../internal/logs/recall-lines.ts";

/** Tokens, in gen_ai's names. */
export interface Tokens {
	readonly "gen_ai.usage.input_tokens": number;
	readonly "gen_ai.usage.output_tokens": number;
	readonly "gen_ai.usage.cache_read.input_tokens": number;
	readonly "gen_ai.usage.cache_creation.input_tokens": number;
}

/** The last model call: when it ended, how long it took, and its first token. */
export interface LastTurn {
	readonly at: string;
	readonly duration_ms: number;
	/** Missing when the call streamed nothing before it ended. */
	readonly first_token_ms?: number;
}

/** The spans a session counts its own calls over, beside its day. */
const SPANS = ["hour", "week", "month"] as const;

type SpanName = (typeof SPANS)[number];

/** What a session's own calls cost over an hour, a week or a month. */
export interface Span {
	/**
	 * When its count began, as an ISO time, so no call counted was made
	 * before it: the span's start on the clock that counts it, or later
	 * where the count can't reach back that far, as past a log's roll
	 * on an earlier day or from a count a version before this one
	 * began. Never later than the beginning of a day's count the span
	 * holds, where it was begun here.
	 */
	readonly since: string;
	/**
	 * When the span ends on the clock that counts it, as an ISO time:
	 * the top of the next hour, the next Monday's midnight or the next
	 * month's. A reader past it knows the session has made no call in
	 * the span that followed, as of its last call.
	 */
	readonly until: string;
	readonly cost: number;
}

/** The spans a count says, each only where it says one. */
type Spans = { readonly [name in SpanName]?: Span };

/** A session's usage, as its presence says it. */
export interface SessionUsage {
	/**
	 * The day `today` counts, as YYYY-MM-DD: the local day, or a later
	 * one, up to two on, on a session carried in from a clock ahead of
	 * this one, until this clock reaches it.
	 */
	readonly day: string;
	/**
	 * When today's count began, as an ISO time, so no call counted today
	 * was made before it: the day's start on the clock that counts it,
	 * or, for a count begun afresh from a presence carried in from
	 * another day, the moment it was carried in. A count carried in
	 * from a clock ahead with nothing counted began with its first call
	 * here. Missing while nothing is counted in a session that carried
	 * none in, from a count begun by a version before this one, and
	 * from one carried in whole from such a count.
	 */
	readonly since?: string;
	/**
	 * When the day `today` counts ends on the clock that counts it, as
	 * an ISO time: a reader on another clock that is past it knows the
	 * session has made no call in the day that followed, as of its last
	 * call. Missing from a count a version before this one began, until
	 * its next call.
	 */
	readonly until?: string;
	readonly "gen_ai.request.model"?: string;
	readonly "gen_ai.response.model"?: string;
	readonly "gen_ai.provider.name"?: string;
	readonly last?: Tokens;
	readonly today: Tokens;
	/** Context tokens in use and the window's size, when pi can say. */
	readonly context?: { readonly used: number | null; readonly limit: number };
	readonly turns: { readonly today: number; readonly last?: LastTurn };
	readonly "pi.cost.usd": {
		readonly last?: number;
		readonly today: number;
	} & Spans;
}

/** What a model call's message says of itself, as pi records it. */
export interface CallMessage {
	readonly role: string;
	readonly provider?: string;
	readonly model?: string;
	readonly responseModel?: string;
	readonly usage?: {
		readonly input?: number;
		readonly output?: number;
		readonly cacheRead?: number;
		readonly cacheWrite?: number;
		readonly cost?: { readonly total?: number };
	};
}

const NONE: Tokens = {
	"gen_ai.usage.input_tokens": 0,
	"gen_ai.usage.output_tokens": 0,
	"gen_ai.usage.cache_read.input_tokens": 0,
	"gen_ai.usage.cache_creation.input_tokens": 0,
};

/** The local day a time falls on, as YYYY-MM-DD. */
export function localDay(at: Date): string {
	const month = String(at.getMonth() + 1).padStart(2, "0");
	const day = String(at.getDate()).padStart(2, "0");
	return `${at.getFullYear()}-${month}-${day}`;
}

/** When the local day a time falls on began, as an ISO time. */
function dayBegan(at: Date): string {
	const midnight = new Date(at);
	midnight.setHours(0, 0, 0, 0);
	return midnight.toISOString();
}

/** The widest a clock runs ahead of UTC, so the earliest a day begins anywhere. */
const CLOCKS_AHEAD_MS = 14 * 60 * 60_000;

/**
 * Whether a count for `day` was begun on a clock ahead of this one,
 * which hasn't reached that day yet at `at`: a session carried west
 * to a machine whose date is still the one before. A day no clock has
 * reached at `at` is a slip, not a clock ahead.
 */
function countedAhead(day: string, at: Date): boolean {
	if (day <= localDay(at)) return false;
	const earliest = Date.parse(`${day}T00:00:00.000Z`) - CLOCKS_AHEAD_MS;
	return at.getTime() >= earliest;
}

/**
 * When a call began, as an ISO time: the beginning of a count for a
 * day a clock ahead began, carried in with nothing counted, that this
 * call is its first to count on to. No call was made before it, so the
 * count begins with it. This clock's midnight would be a beginning
 * before calls the session counted under this clock's own date, which
 * a ledger would take off this count as well (the round on #2731, B).
 */
function callBegan(timing: CallTiming): string {
	const ended = timing.at.getTime();
	return new Date(Math.min(timing.startedAt ?? ended, ended)).toISOString();
}

/** When the span of `name` that `at` falls in began and ends, on this clock. */
function spanAround(name: SpanName, at: Date): { began: Date; ends: Date } {
	const began = new Date(at);
	if (name === "hour") {
		began.setMinutes(0, 0, 0);
		const ends = new Date(began);
		ends.setHours(began.getHours() + 1);
		return { began, ends };
	}
	began.setHours(0, 0, 0, 0);
	if (name === "week") {
		// A week begins on its Monday.
		began.setDate(began.getDate() - ((began.getDay() + 6) % 7));
		const ends = new Date(began);
		ends.setDate(began.getDate() + 7);
		return { began, ends };
	}
	began.setDate(1);
	const ends = new Date(began);
	ends.setMonth(began.getMonth() + 1);
	return { began, ends };
}

/** A day's count, for a span to take: when it began and its cost so far. */
interface DayCount {
	readonly since: number;
	readonly cost: number;
}

/**
 * The day's count a span that began at `began` takes, at `at`: one
 * that says its beginning, inside the span and not after `at`. A day
 * that says none, as a count a version before beginnings began, and
 * one begun before the span, as a day is to its hour, give nothing: a
 * span can't say when such a count's calls were made, or holds only
 * some of them.
 */
function dayWithin(
	day: DayCount | undefined,
	began: Date,
	at: Date,
): DayCount | undefined {
	if (!day || Number.isNaN(day.since)) return undefined;
	return day.since >= began.getTime() && day.since <= at.getTime()
		? day
		: undefined;
}

/** A span read from outside, where it is one. */
function spanSaid(value: unknown): Span | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const { since, until, cost } = value as Record<string, unknown>;
	if (typeof since !== "string" || typeof until !== "string") return undefined;
	if (Number.isNaN(Date.parse(since)) || Number.isNaN(Date.parse(until))) {
		return undefined;
	}
	if (typeof cost !== "number" || !Number.isFinite(cost) || cost < 0) {
		return undefined;
	}
	return { since, until, cost };
}

/** The spans a count says under its cost, each only where it reads. */
function spansSaid(cost: unknown): Spans {
	const one = (cost ?? {}) as Record<string, unknown>;
	const said: { [name in SpanName]?: Span } = {};
	for (const name of SPANS) {
		const span = spanSaid(one[name]);
		if (span) said[name] = span;
	}
	return said;
}

/**
 * A span with one more call counted. One said that hasn't ended is
 * counted on, whatever clock began it, as a day a clock ahead began
 * is. The span after one that ended is whole from its start, or from
 * that end where this clock's span began before it: a session carried
 * to a clock behind made those calls in the span it left. With none
 * said it takes the day's count as it stood before this call, where
 * `day` began inside the span, so it is never below the day it
 * holds; and otherwise the count begins with this call, since
 * nothing says what the session spent before it.
 */
function spanWith(
	said: Span | undefined,
	name: SpanName,
	cost: number,
	timing: CallTiming,
	day: DayCount | undefined,
): Span {
	if (said && timing.at.getTime() < Date.parse(said.until)) {
		return { ...said, cost: said.cost + cost };
	}
	const { began, ends } = spanAround(name, timing.at);
	const held = said ? undefined : dayWithin(day, began, timing.at);
	if (held) {
		return {
			since: new Date(held.since).toISOString(),
			until: ends.toISOString(),
			cost: held.cost + cost,
		};
	}
	const from = said ? Date.parse(said.until) : Date.parse(callBegan(timing));
	return {
		since: new Date(Math.max(began.getTime(), from)).toISOString(),
		until: ends.toISOString(),
		cost,
	};
}

/**
 * When the day `day` names ends on this clock, as an ISO time: the
 * midnight after it. Nothing for a day that isn't written as one.
 */
function dayEnds(day: string): string | undefined {
	const [year, month, date] = day.split("-").map(Number);
	if (year === undefined || month === undefined || date === undefined) {
		return undefined;
	}
	const ends = new Date(year, month - 1, date + 1);
	return Number.isNaN(ends.getTime()) ? undefined : ends.toISOString();
}

/** Usage with nothing counted, for a day. */
export function noUsage(day: string): SessionUsage {
	const until = dayEnds(day);
	return {
		day,
		...(until ? { until } : {}),
		today: NONE,
		turns: { today: 0 },
		"pi.cost.usd": { today: 0 },
	};
}

/**
 * Usage carried in from an earlier presence. One that counted another
 * day starts today's counts afresh but keeps the last call, which is no
 * less the last for the day having turned: on 9 November a session
 * reloaded at 02:36 said no last turn at all, so a reader took it as
 * never having made one, and idle since it began (80ECO2 [800fe3db]).
 *
 * The fresh count begins now, not with this clock's day: a session
 * carried here across a date line made calls on the clock it left
 * after this one's midnight, and they are in that machine's count for
 * its own day, not in this one (the round on #2720, C).
 *
 * One that counted a day this clock hasn't reached is carried in whole
 * and counted on under that day: a session carried west arrives on a
 * date it may already have counted, on this machine or another, before
 * it went east. A count begun afresh for that date would be a second
 * one of the same session and day, and the ledger that hears both
 * keeps one row a session and day, the greater, so the lesser's turns
 * were lost (the round on #2722).
 */
export function carriedUsage(
	value: unknown,
	now: Date,
): SessionUsage | undefined {
	if (!isUsage(value)) return undefined;
	const day = localDay(now);
	if (value.day === day || countedAhead(value.day, now)) return value;
	const fresh = noUsage(day);
	const last = value.turns.last;
	return {
		...fresh,
		since: now.toISOString(),
		...(value["gen_ai.request.model"]
			? { "gen_ai.request.model": value["gen_ai.request.model"] }
			: {}),
		...(value["gen_ai.response.model"]
			? { "gen_ai.response.model": value["gen_ai.response.model"] }
			: {}),
		...(value["gen_ai.provider.name"]
			? { "gen_ai.provider.name": value["gen_ai.provider.name"] }
			: {}),
		turns: { today: 0, ...(last ? { last } : {}) },
		// A week and a month outlast a day, and an hour is counted on
		// or begun again by the next call.
		"pi.cost.usd": { today: 0, ...spansSaid(value["pi.cost.usd"]) },
	};
}

/** How a call went, beside what its message says. */
export interface CallTiming {
	/** When it ended. */
	readonly at: Date;
	/** When it was asked, if seen. */
	readonly startedAt?: number;
	/** When its first token came, if any did. */
	readonly firstTokenAt?: number;
	/** The context pi reports after it. */
	readonly context?: { readonly used: number | null; readonly limit: number };
}

/**
 * Usage with one more model call counted, starting today afresh when the
 * day has turned. A count for a day this clock hasn't reached, carried
 * in from a clock ahead, is counted on under that day until this clock
 * passes it. A message that is not a model call's leaves it as it was.
 */
export function withCall(
	usage: SessionUsage,
	message: CallMessage,
	timing: CallTiming,
): SessionUsage {
	if (message.role !== "assistant" || !message.usage) return usage;
	const ahead = countedAhead(usage.day, timing.at);
	const day = ahead ? usage.day : localDay(timing.at);
	const base = usage.day === day ? usage : noUsage(day);
	// A count keeps the beginning it says: a carry's moment, or its
	// day's start. One this call opens with none said began with its
	// day; one under way that says none was begun by an earlier version,
	// or carried in whole from one, and still says none: a beginning
	// made up for it would be read as exact, and a ledger that takes one
	// for exact takes its turns off this day whatever an earlier day
	// took (the round on #2734, A).
	const opened = ahead ? callBegan(timing) : dayBegan(timing.at);
	const since = base.since ?? (base.turns.today === 0 ? opened : undefined);
	const last = tokensOf(message.usage);
	const cost = message.usage.cost?.total ?? 0;
	const end = timing.at.getTime();
	const started = timing.startedAt;
	const spans = spansSaid(usage["pi.cost.usd"]);
	const until = dayEnds(day);
	// The day as it stood before this call, for a span this call begins.
	const counted = since
		? { since: Date.parse(since), cost: base["pi.cost.usd"].today }
		: undefined;
	return {
		day,
		...(since ? { since } : {}),
		...(until ? { until } : {}),
		...(message.model ? { "gen_ai.request.model": message.model } : {}),
		"gen_ai.response.model": message.responseModel ?? message.model ?? "",
		...(message.provider ? { "gen_ai.provider.name": message.provider } : {}),
		last,
		today: added(base.today, last),
		...(timing.context ? { context: timing.context } : {}),
		turns: {
			today: base.turns.today + 1,
			...(started === undefined
				? {}
				: {
						last: {
							at: timing.at.toISOString(),
							duration_ms: Math.max(0, end - started),
							...(timing.firstTokenAt === undefined
								? {}
								: {
										first_token_ms: Math.max(0, timing.firstTokenAt - started),
									}),
						},
					}),
		},
		"pi.cost.usd": {
			last: cost,
			today: base["pi.cost.usd"].today + cost,
			hour: spanWith(spans.hour, "hour", cost, timing, counted),
			week: spanWith(spans.week, "week", cost, timing, counted),
			month: spanWith(spans.month, "month", cost, timing, counted),
		},
	};
}

/**
 * Today's usage from a session's own log: every model call recorded
 * since local midnight, for a session that carried none in.
 *
 * A session carried west whose presence didn't come with it is counted
 * this way too, under this clock's date, and that count holds the calls
 * it made on the clock ahead since this clock's midnight, which its
 * count there for the day ahead holds as well. A log says when a call
 * was made and not on which clock, and only an ordered carry leaves a
 * note in it, so nothing here can tell those calls apart; a ledger that
 * hears both counts them twice (the round on #2731, C, left open).
 */
export function usageFromLog(
	entries: readonly unknown[],
	now: Date,
): SessionUsage {
	const midnight = new Date(now);
	midnight.setHours(0, 0, 0, 0);
	let usage = noUsage(localDay(now));
	for (const entry of entries) {
		const call = callOf(entry, midnight.getTime());
		if (call) usage = withCall(usage, call.message, { at: call.at });
	}
	return withLogSpans(
		{ ...usage, "pi.cost.usd": costAlone(usage["pi.cost.usd"]) },
		entries,
		now,
	);
}

/** A count's last call and today, without the spans it says. */
function costAlone(
	cost: SessionUsage["pi.cost.usd"],
): SessionUsage["pi.cost.usd"] {
	return {
		...(cost.last === undefined ? {} : { last: cost.last }),
		today: cost.today,
	};
}

/**
 * Usage that says its hour, week and month: as it stands where it
 * says all three, and otherwise with each counted from the session's
 * own log, for a count carried in from a version before them and for
 * one counted from the log alone. A log holds every call the session
 * made, so a span is whole from its start; past a roll the log holds
 * only what followed, and a span the roll falls in begins there.
 *
 * The day's count stands in the log's place from where it began, for
 * a span that holds that beginning: the log gives only the calls
 * before it. So a week and a month are never below the day they
 * hold, and one whose log rolled after the day's count began reaches
 * back to that beginning, not to the roll. The day's count is this
 * usage's own: the one its presence carried, or the log's since
 * midnight, which holds the calls a roll kept from before it.
 */
export function withLogSpans(
	usage: SessionUsage,
	entries: readonly unknown[],
	now: Date,
): SessionUsage {
	const said = spansSaid(usage["pi.cost.usd"]);
	if (SPANS.every((name) => said[name])) return usage;
	const record = entries.map(isRollRecord).lastIndexOf(true);
	const kept = entries.slice(record + 1);
	const rolled = record < 0 ? undefined : timeOf(entries[record], now);
	const day = dayCounted(usage, now);
	const counted = (name: SpanName): Span => {
		const { began, ends } = spanAround(name, now);
		const logged = Math.max(began.getTime(), rolled ?? 0);
		const held = dayWithin(day, began, now);
		const before = held?.since ?? Number.POSITIVE_INFINITY;
		const cost = kept.reduce<number>((sum, entry) => {
			const call = callOf(entry, logged);
			return call && call.at.getTime() < before
				? sum + (call.message.usage?.cost?.total ?? 0)
				: sum;
		}, 0);
		return {
			since: new Date(Math.min(logged, before)).toISOString(),
			until: ends.toISOString(),
			cost: cost + (held?.cost ?? 0),
		};
	};
	return {
		...usage,
		"pi.cost.usd": {
			...costAlone(usage["pi.cost.usd"]),
			hour: counted("hour"),
			week: counted("week"),
			month: counted("month"),
		},
	};
}

/**
 * The day's count as usage says it at `now`, for a span to take:
 * nothing for a day that says no beginning, or that has ended.
 */
function dayCounted(usage: SessionUsage, now: Date): DayCount | undefined {
	if (usage.since === undefined) return undefined;
	const ends = usage.until === undefined ? undefined : Date.parse(usage.until);
	if (ends !== undefined && now.getTime() >= ends) return undefined;
	return {
		since: Date.parse(usage.since),
		cost: usage["pi.cost.usd"].today,
	};
}

/**
 * Whether a log's entry is its roll's record. Asked here by the
 * record's name, since the module that writes one binds pi, which a
 * script that reads a presence must load without.
 */
function isRollRecord(entry: unknown): boolean {
	const { type, customType } = (entry ?? {}) as Record<string, unknown>;
	return type === "custom" && customType === ROLLED_RECORD;
}

/** When a log's entry was written, or `now` where it doesn't say. */
function timeOf(entry: unknown, now: Date): number {
	const { timestamp } = (entry ?? {}) as Record<string, unknown>;
	const at = typeof timestamp === "string" ? Date.parse(timestamp) : Number.NaN;
	return Number.isNaN(at) ? now.getTime() : at;
}

/** A logged model call made at or after `since`, or nothing. */
function callOf(
	entry: unknown,
	since: number,
): { message: CallMessage; at: Date } | undefined {
	if (typeof entry !== "object" || entry === null) return undefined;
	const { type, timestamp, message } = entry as Record<string, unknown>;
	if (type !== "message" || typeof timestamp !== "string") return undefined;
	const at = Date.parse(timestamp);
	if (!Number.isFinite(at) || at < since) return undefined;
	if (typeof message !== "object" || message === null) return undefined;
	const call = message as CallMessage;
	return call.role === "assistant"
		? { message: call, at: new Date(at) }
		: undefined;
}

function tokensOf(usage: NonNullable<CallMessage["usage"]>): Tokens {
	return {
		"gen_ai.usage.input_tokens": usage.input ?? 0,
		"gen_ai.usage.output_tokens": usage.output ?? 0,
		"gen_ai.usage.cache_read.input_tokens": usage.cacheRead ?? 0,
		"gen_ai.usage.cache_creation.input_tokens": usage.cacheWrite ?? 0,
	};
}

function added(one: Tokens, other: Tokens): Tokens {
	return {
		"gen_ai.usage.input_tokens":
			one["gen_ai.usage.input_tokens"] + other["gen_ai.usage.input_tokens"],
		"gen_ai.usage.output_tokens":
			one["gen_ai.usage.output_tokens"] + other["gen_ai.usage.output_tokens"],
		"gen_ai.usage.cache_read.input_tokens":
			one["gen_ai.usage.cache_read.input_tokens"] +
			other["gen_ai.usage.cache_read.input_tokens"],
		"gen_ai.usage.cache_creation.input_tokens":
			one["gen_ai.usage.cache_creation.input_tokens"] +
			other["gen_ai.usage.cache_creation.input_tokens"],
	};
}

function isTokens(value: unknown): value is Tokens {
	if (typeof value !== "object" || value === null) return false;
	const one = value as Record<string, unknown>;
	return Object.keys(NONE).every((key) => typeof one[key] === "number");
}

/** Whether a value read from outside is usage as this version says it. */
export function isUsage(value: unknown): value is SessionUsage {
	if (typeof value !== "object" || value === null) return false;
	const one = value as Record<string, unknown>;
	const turns = one.turns as Record<string, unknown> | undefined;
	const cost = one["pi.cost.usd"] as Record<string, unknown> | undefined;
	return (
		typeof one.day === "string" &&
		isTokens(one.today) &&
		typeof turns?.today === "number" &&
		typeof cost?.today === "number"
	);
}
