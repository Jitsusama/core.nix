/**
 * Usage: what a session's model calls took, counted for its presence.
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	type CallMessage,
	carriedUsage,
	isUsage,
	localDay,
	noUsage,
	usageFromLog,
	withCall,
	withLogSpans,
} from "../../../lib/mesh/usage.ts";

const call = (over: Partial<CallMessage> = {}): CallMessage => ({
	role: "assistant",
	provider: "anthropic",
	model: "claude-opus-5-5",
	usage: {
		input: 10,
		output: 200,
		cacheRead: 90_000,
		cacheWrite: 1_500,
		cost: { total: 0.25 },
	},
	...over,
});

describe("a session's usage", () => {
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	const evening = new Date("2026-11-06T22:00:00");
	/** When that evening's day began, on this machine's clock. */
	const midnight = new Date("2026-11-06T00:00:00");
	/** When that evening's hour, week and month end, on this clock. */
	const ends = {
		hour: new Date("2026-11-06T23:00:00").toISOString(),
		week: new Date("2026-11-09T00:00:00").toISOString(),
		month: new Date("2026-12-01T00:00:00").toISOString(),
	};
	const logged = (at: string, message: unknown) => ({
		type: "message",
		timestamp: new Date(at).toISOString(),
		message,
	});

	it("counts a call under gen_ai's names, as its last and into today", () => {
		const usage = withCall(noUsage(localDay(evening)), call(), {
			at: evening,
			startedAt: evening.getTime() - 4_000,
			firstTokenAt: evening.getTime() - 3_100,
			context: { used: 91_510, limit: 200_000 },
		});
		const again = withCall(
			usage,
			call({ responseModel: "claude-opus-5-5-20261101" }),
			{ at: evening },
		);
		// With no span said before it, a week and a month begin as the day
		// this call opens does, and the hour, asked before it began, at its top.
		const day = midnight.toISOString();

		expect(usage).toEqual({
			day: "2026-11-06",
			since: midnight.toISOString(),
			until: new Date("2026-11-07T00:00:00").toISOString(),
			"gen_ai.request.model": "claude-opus-5-5",
			"gen_ai.response.model": "claude-opus-5-5",
			"gen_ai.provider.name": "anthropic",
			last: {
				"gen_ai.usage.input_tokens": 10,
				"gen_ai.usage.output_tokens": 200,
				"gen_ai.usage.cache_read.input_tokens": 90_000,
				"gen_ai.usage.cache_creation.input_tokens": 1_500,
			},
			today: {
				"gen_ai.usage.input_tokens": 10,
				"gen_ai.usage.output_tokens": 200,
				"gen_ai.usage.cache_read.input_tokens": 90_000,
				"gen_ai.usage.cache_creation.input_tokens": 1_500,
			},
			context: { used: 91_510, limit: 200_000 },
			turns: {
				today: 1,
				last: {
					at: evening.toISOString(),
					duration_ms: 4_000,
					first_token_ms: 900,
				},
			},
			"pi.cost.usd": {
				last: 0.25,
				today: 0.25,
				hour: { since: evening.toISOString(), until: ends.hour, cost: 0.25 },
				week: { since: day, until: ends.week, cost: 0.25 },
				month: { since: day, until: ends.month, cost: 0.25 },
			},
		});
		expect(again).toMatchObject({
			"gen_ai.response.model": "claude-opus-5-5-20261101",
			today: { "gen_ai.usage.output_tokens": 400 },
			turns: { today: 2 },
			"pi.cost.usd": { last: 0.25, today: 0.5 },
		});
	});

	it("starts today afresh once the day turns", () => {
		const late = withCall(noUsage(localDay(evening)), call(), { at: evening });

		const next = withCall(late, call(), {
			at: new Date("2026-11-07T00:00:05"),
		});

		expect(next).toMatchObject({
			day: "2026-11-07",
			turns: { today: 1 },
			"pi.cost.usd": { today: 0.25 },
			today: { "gen_ai.usage.output_tokens": 200 },
		});
	});

	it("says when the day it counts began, for as long as it counts that day", () => {
		const first = withCall(noUsage(localDay(evening)), call(), {
			at: new Date("2026-11-06T09:00:00"),
		});
		const later = withCall(first, call(), { at: evening });
		const next = withCall(later, call(), {
			at: new Date("2026-11-07T00:00:05"),
		});

		expect(first.since).toBe(midnight.toISOString());
		expect(later.since).toBe(midnight.toISOString());
		expect(next.since).toBe(new Date("2026-11-07T00:00:00").toISOString());
	});

	it("says when the day it counts ends on its clock, so a reader on another asks only whether that has passed", () => {
		const nextMidnight = new Date("2026-11-07T00:00:00").toISOString();
		const late = withCall(noUsage(localDay(evening)), call(), { at: evening });
		const next = withCall(late, call(), {
			at: new Date("2026-11-07T00:00:05"),
		});
		const rested = carriedUsage(late, new Date("2026-11-08T02:36:00"));
		// A count a version before this one began says none until its next call.
		const { until: _, ...before } = late;

		expect(noUsage("2026-11-06").until).toBe(nextMidnight);
		expect(late.until).toBe(nextMidnight);
		expect(next.until).toBe(new Date("2026-11-08T00:00:00").toISOString());
		expect(rested?.until).toBe(new Date("2026-11-09T00:00:00").toISOString());
		expect(carriedUsage(before, evening)).toEqual(before);
		expect(withCall(before, call(), { at: evening }).until).toBe(nextMidnight);
		expect(usageFromLog([], evening).until).toBe(nextMidnight);
	});

	it("says no beginning for a count under way that said none", () => {
		// Begun by a version before `since`, or on another machine's clock:
		// this one's midnight may be hours from when its count began.
		const { since: _since, ...before } = withCall(
			noUsage(localDay(evening)),
			call(),
			{ at: new Date("2026-11-06T09:00:00") },
		);

		const later = withCall(before, call(), { at: evening });
		const next = withCall(later, call(), {
			at: new Date("2026-11-07T00:00:05"),
		});

		expect(later.turns.today).toBe(2);
		expect(later.since).toBeUndefined();
		expect(next.since).toBe(new Date("2026-11-07T00:00:00").toISOString());
	});

	// The round on #2720, C: a count begun afresh after a carry said
	// this clock's midnight, hours before the carry, so the calls the
	// session made on the machine it left came off the wrong day.
	it("says a count begun afresh after a carry began at the carry, until the day turns", () => {
		const yesterday = withCall(noUsage(localDay(evening)), call(), {
			at: evening,
		});
		const carriedAt = new Date("2026-11-07T02:36:00");
		const carried = carriedUsage(yesterday, carriedAt);
		if (carried === undefined) throw new Error("nothing was carried in");

		const first = withCall(carried, call(), {
			at: new Date("2026-11-07T03:00:00"),
		});
		const later = withCall(first, call(), {
			at: new Date("2026-11-07T09:00:00"),
		});
		const next = withCall(later, call(), {
			at: new Date("2026-11-08T00:00:05"),
		});

		expect(carried.since).toBe(carriedAt.toISOString());
		expect(first.since).toBe(carriedAt.toISOString());
		expect(later.since).toBe(carriedAt.toISOString());
		expect(later.turns.today).toBe(2);
		expect(next.since).toBe(new Date("2026-11-08T00:00:00").toISOString());
	});

	it("counts on under the day a clock ahead began, for a session carried west onto the date before", () => {
		// Its count for the 7th, begun where the 7th had come, carried to
		// a clock five hours behind UTC, where it is still the 6th, which
		// the session counted before. The clock is set: on one two hours
		// ahead of UTC or more the 7th has come by the first call, and
		// the case passed with nothing counted on (the round on #2731, D).
		vi.stubEnv("TZ", "Etc/GMT+5");
		const carriedAt = new Date("2026-11-06T22:00:00.000Z");
		const everywhereLater = new Date("2026-11-08T12:00:00.000Z");
		const ahead = {
			...withCall(noUsage("2026-11-06"), call(), { at: evening }),
			day: "2026-11-07",
			since: "2026-11-06T12:00:00.000Z",
		};

		const carried = carriedUsage(ahead, carriedAt);
		if (carried === undefined) throw new Error("nothing was carried in");
		const sameEvening = withCall(carried, call(), {
			at: new Date("2026-11-06T23:00:00.000Z"),
		});
		const nextDayHere = withCall(sameEvening, call(), {
			at: new Date("2026-11-07T09:00:00.000Z"),
		});
		const dayAfter = withCall(nextDayHere, call(), { at: everywhereLater });

		expect(carried).toEqual(ahead);
		expect(sameEvening).toMatchObject({
			day: "2026-11-07",
			since: "2026-11-06T12:00:00.000Z",
			turns: { today: 2 },
		});
		expect(nextDayHere).toMatchObject({
			day: "2026-11-07",
			since: "2026-11-06T12:00:00.000Z",
			turns: { today: 3 },
		});
		expect(dayAfter).toMatchObject({
			day: localDay(everywhereLater),
			turns: { today: 1 },
		});
	});

	// The round on #2731, B: the first call of a count carried in with
	// nothing counted said this clock's midnight as its beginning, which
	// a ledger takes as exact, so the calls the session counted under
	// this clock's own date came off the day ahead too.
	it("says a count carried in from a clock ahead with nothing counted began with its first call", () => {
		vi.stubEnv("TZ", "Etc/GMT+11");
		const ahead = { ...noUsage("2026-11-07"), day: "2026-11-07" };
		const at = new Date("2026-11-06T22:00:00.000Z");

		const timed = withCall(ahead, call(), {
			at,
			startedAt: at.getTime() - 4_000,
		});
		const untimed = withCall(ahead, call(), { at });

		expect(timed).toMatchObject({
			day: "2026-11-07",
			since: "2026-11-06T21:59:56.000Z",
			turns: { today: 1 },
		});
		expect(untimed.since).toBe(at.toISOString());
		expect(withCall(timed, call(), { at }).since).toBe(timed.since);
	});

	// The round on #2734, A: a beginning made up for such a count, the
	// earliest its day began anywhere, was read by a ledger as exact,
	// which takes a turn off this day whatever an earlier day took.
	it("says no beginning for a count carried in from a clock ahead under way that said none", () => {
		vi.stubEnv("TZ", "Etc/GMT+5");
		const { since: _unsaid, ...ahead } = {
			...withCall(noUsage("2026-11-06"), call(), { at: evening }),
			day: "2026-11-07",
		};

		const carried = carriedUsage(ahead, new Date("2026-11-06T22:00:00.000Z"));
		if (carried === undefined) throw new Error("nothing was carried in");
		const counted = withCall(carried, call(), {
			at: new Date("2026-11-06T23:00:00.000Z"),
		});

		expect(carried.since).toBeUndefined();
		expect(counted).toMatchObject({ day: "2026-11-07", turns: { today: 2 } });
		expect(counted.since).toBeUndefined();
	});

	it("takes a day for one a clock ahead began from the moment the earliest clock reaches it", () => {
		const ahead = {
			...withCall(noUsage("2026-11-06"), call(), { at: evening }),
			day: "2026-11-07",
		};
		// The 7th begins fourteen hours ahead of UTC first, at 10:00Z.
		const reached = new Date("2026-11-06T10:00:00.000Z");
		const notYet = new Date("2026-11-06T09:59:00.000Z");

		expect(carriedUsage(ahead, reached)).toEqual(ahead);
		expect(carriedUsage(ahead, notYet)).toMatchObject({
			day: localDay(notYet),
			turns: { today: 0 },
		});
	});

	it("begins afresh from a count for a day no clock has reached, which is a slip", () => {
		const slipped = {
			...withCall(noUsage("2026-11-06"), call(), { at: evening }),
			day: "2026-11-09",
		};

		expect(carriedUsage(slipped, evening)).toMatchObject({
			day: "2026-11-06",
			turns: { today: 0 },
		});
		expect(withCall(slipped, call(), { at: evening })).toMatchObject({
			day: "2026-11-06",
			turns: { today: 1 },
		});
	});

	it("counts nothing for a message that is not a model call's", () => {
		const usage = noUsage(localDay(evening));

		expect(withCall(usage, { role: "user" }, { at: evening })).toBe(usage);
		expect(withCall(usage, call({ usage: undefined }), { at: evening })).toBe(
			usage,
		);
	});

	it("counts a call into its hour, week and month until each ends", () => {
		const first = withCall(noUsage(localDay(evening)), call(), { at: evening });
		const second = withCall(first, call(), {
			at: new Date("2026-11-06T22:59:59"),
		});
		const nextHour = withCall(second, call(), {
			at: new Date("2026-11-06T23:00:00"),
		});
		const nextWeek = withCall(nextHour, call(), {
			at: new Date("2026-11-09T08:00:00"),
		});
		const nextMonth = withCall(nextWeek, call(), {
			at: new Date("2026-12-01T00:00:00"),
		});

		// The week and the month begin with the day's count, which they
		// hold; the hour began before nothing the day says, so with its call.
		const day = midnight.toISOString();
		expect(second["pi.cost.usd"]).toMatchObject({
			hour: { since: evening.toISOString(), until: ends.hour, cost: 0.5 },
			week: { since: day, until: ends.week, cost: 0.5 },
			month: { since: day, until: ends.month, cost: 0.5 },
		});
		expect(nextHour["pi.cost.usd"]).toMatchObject({
			hour: {
				since: ends.hour,
				until: new Date("2026-11-07T00:00:00").toISOString(),
				cost: 0.25,
			},
			week: { since: day, until: ends.week, cost: 0.75 },
		});
		expect(nextWeek["pi.cost.usd"]).toMatchObject({
			week: {
				since: ends.week,
				until: new Date("2026-11-16T00:00:00").toISOString(),
				cost: 0.25,
			},
			month: { since: day, until: ends.month, cost: 1 },
		});
		expect(nextMonth["pi.cost.usd"].month).toEqual({
			since: ends.month,
			until: new Date("2027-01-01T00:00:00").toISOString(),
			cost: 0.25,
		});
	});

	it("counts on under a span another clock began, and begins the next where that one ended", () => {
		// A week begun on a clock five hours behind ends five hours into
		// this clock's Monday: the calls made until then are that week's.
		const until = new Date("2026-11-09T05:00:00").toISOString();
		const carried = {
			...noUsage("2026-11-09"),
			"pi.cost.usd": {
				today: 0,
				week: { since: evening.toISOString(), until, cost: 3 },
			},
		};

		const inside = withCall(carried, call(), {
			at: new Date("2026-11-09T04:00:00"),
		});
		const after = withCall(inside, call(), {
			at: new Date("2026-11-09T06:00:00"),
		});

		expect(inside["pi.cost.usd"].week).toEqual({
			since: evening.toISOString(),
			until,
			cost: 3.25,
		});
		expect(after["pi.cost.usd"].week).toEqual({
			since: until,
			until: new Date("2026-11-16T00:00:00").toISOString(),
			cost: 0.25,
		});
	});

	it("begins a span that reads as none with the call, as one never said", () => {
		const garbled = {
			...noUsage(localDay(evening)),
			"pi.cost.usd": { today: 0, hour: { since: "soon", until: 5, cost: -1 } },
		} as unknown as ReturnType<typeof noUsage>;

		expect(
			withCall(garbled, call(), { at: evening })["pi.cost.usd"].hour,
		).toEqual({ since: evening.toISOString(), until: ends.hour, cost: 0.25 });
	});

	it("counts its hour, week and month whole from a session's own log", () => {
		const entries = [
			logged("2026-10-31T23:00:00", call()),
			logged("2026-11-01T12:00:00", call()),
			logged("2026-11-02T08:00:00", call()),
			logged("2026-11-06T21:59:00", call()),
			logged("2026-11-06T22:00:00", call()),
		];

		expect(usageFromLog(entries, evening)["pi.cost.usd"]).toEqual({
			last: 0.25,
			today: 0.5,
			hour: { since: evening.toISOString(), until: ends.hour, cost: 0.25 },
			week: {
				since: new Date("2026-11-02T00:00:00").toISOString(),
				until: ends.week,
				cost: 0.75,
			},
			month: {
				since: new Date("2026-11-01T00:00:00").toISOString(),
				until: ends.month,
				cost: 1,
			},
		});
	});

	it("counts a rolled log's spans from its roll, which holds nothing before it", () => {
		const rolled = new Date("2026-11-05T10:00:00").toISOString();
		const entries = [
			logged("2026-11-03T09:00:00", call()),
			{ type: "custom", customType: "session-rollover", timestamp: rolled },
			logged("2026-11-06T21:00:00", call()),
		];

		expect(usageFromLog(entries, evening)["pi.cost.usd"]).toMatchObject({
			hour: { since: evening.toISOString(), cost: 0 },
			week: { since: rolled, until: ends.week, cost: 0.25 },
			month: { since: rolled, until: ends.month, cost: 0.25 },
		});
	});

	it("says no week or month below the day, for a log that rolled after the day's count began", () => {
		// 18 December 2026: a session's log rolled at 02:17, and its first
		// start on a version with spans counted a week and a month of $96
		// from that roll, under a day of $109 its presence carried from
		// midnight. Its page read a week and a month below its day.
		const before = {
			...noUsage(localDay(evening)),
			since: midnight.toISOString(),
			"pi.cost.usd": { last: 0.25, today: 13.25 },
		};
		const entries = [
			logged("2026-11-03T09:00:00", call()),
			{
				type: "custom",
				customType: "session-rollover",
				timestamp: new Date("2026-11-06T02:17:39.870").toISOString(),
			},
			logged("2026-11-06T21:00:00", call()),
		];

		const cost = withLogSpans(before, entries, evening)["pi.cost.usd"];

		expect(cost.today).toBe(13.25);
		expect(cost.week).toEqual({
			since: midnight.toISOString(),
			until: ends.week,
			cost: 13.25,
		});
		expect(cost.month).toEqual({
			since: midnight.toISOString(),
			until: ends.month,
			cost: 13.25,
		});
		expect(cost.hour, "an hour the day began before is the log's").toEqual({
			since: evening.toISOString(),
			until: ends.hour,
			cost: 0,
		});
	});

	it("counts the day into its week and month as the day says it, and the log only before it", () => {
		// The day's count holds a call the branch left behind, which the
		// log read here doesn't: counted apart, the week would be below it.
		const before = {
			...noUsage(localDay(evening)),
			since: midnight.toISOString(),
			"pi.cost.usd": { last: 0.25, today: 0.75 },
		};
		const entries = [
			logged("2026-10-31T23:00:00", call()),
			logged("2026-11-04T09:00:00", call()),
			logged("2026-11-06T21:00:00", call()),
		];

		const cost = withLogSpans(before, entries, evening)["pi.cost.usd"];

		expect(cost.week).toMatchObject({
			since: new Date("2026-11-02T00:00:00").toISOString(),
			cost: 1,
		});
		expect(cost.month).toMatchObject({
			since: new Date("2026-11-01T00:00:00").toISOString(),
			cost: 1,
		});
	});

	it("counts the log up to a day begun afresh at a carry, and the day from there", () => {
		const carriedAt = new Date("2026-11-06T15:00:00");
		const before = {
			...noUsage(localDay(evening)),
			since: carriedAt.toISOString(),
			"pi.cost.usd": { last: 0.25, today: 0.5 },
		};
		const entries = [
			logged("2026-11-06T09:00:00", call()),
			logged("2026-11-06T16:00:00", call()),
			logged("2026-11-06T17:00:00", call()),
		];

		const cost = withLogSpans(before, entries, evening)["pi.cost.usd"];

		expect(cost.week).toEqual({
			since: new Date("2026-11-02T00:00:00").toISOString(),
			until: ends.week,
			cost: 0.75,
		});
	});

	it("counts a rolled log's day and the spans that hold it alike, the calls a roll kept among them", () => {
		// A roll keeps the calls the model still sees before its record.
		// With no presence carried the day is counted from all the log
		// holds since midnight, and so are the week and month that hold it.
		const entries = [
			logged("2026-11-06T01:00:00", call()),
			{
				type: "custom",
				customType: "session-rollover",
				timestamp: new Date("2026-11-06T02:17:39.870").toISOString(),
			},
			logged("2026-11-06T21:00:00", call()),
		];

		expect(usageFromLog(entries, evening)["pi.cost.usd"]).toMatchObject({
			today: 0.5,
			week: { since: midnight.toISOString(), cost: 0.5 },
			month: { since: midnight.toISOString(), cost: 0.5 },
		});
	});

	it("leaves a span the log counts apart from a day that says no beginning or has ended", () => {
		const rolled = new Date("2026-11-06T02:17:39.870").toISOString();
		const entries = [
			{ type: "custom", customType: "session-rollover", timestamp: rolled },
			logged("2026-11-06T21:00:00", call()),
		];
		const unsaid = {
			...noUsage(localDay(evening)),
			"pi.cost.usd": { today: 13 },
		};
		const ended = {
			...noUsage("2026-11-05"),
			since: new Date("2026-11-05T00:00:00").toISOString(),
			"pi.cost.usd": { today: 13 },
		};

		for (const usage of [unsaid, ended]) {
			expect(withLogSpans(usage, entries, evening)["pi.cost.usd"].week).toEqual(
				{ since: rolled, until: ends.week, cost: 0.25 },
			);
		}
	});

	it("begins a span no count says with the day's count, where the day began inside it", () => {
		const counted = {
			...noUsage(localDay(evening)),
			since: midnight.toISOString(),
			"pi.cost.usd": { last: 0.25, today: 13 },
		};

		const cost = withCall(counted, call(), { at: evening })["pi.cost.usd"];

		expect(cost).toMatchObject({
			today: 13.25,
			hour: { since: evening.toISOString(), cost: 0.25 },
			week: { since: midnight.toISOString(), until: ends.week, cost: 13.25 },
			month: { since: midnight.toISOString(), until: ends.month, cost: 13.25 },
		});
	});

	it("begins a week with its call on a Monday whose day another clock began before it", () => {
		// A day counted since a clock ahead's midnight began before this
		// clock's week: its calls are not all this week's.
		const monday = new Date("2026-11-09T08:00:00");
		const counted = {
			...noUsage(localDay(monday)),
			since: new Date("2026-11-08T19:00:00").toISOString(),
			"pi.cost.usd": { today: 13 },
		};

		expect(
			withCall(counted, call(), { at: monday })["pi.cost.usd"].week,
		).toEqual({
			since: monday.toISOString(),
			until: new Date("2026-11-16T00:00:00").toISOString(),
			cost: 0.25,
		});
	});

	it("takes its spans from the log only for a count that says none", () => {
		const entries = [logged("2026-11-04T09:00:00", call())];
		const before = {
			...noUsage(localDay(evening)),
			"pi.cost.usd": { last: 0.25, today: 0.5 },
		};
		const said = withCall(noUsage(localDay(evening)), call(), { at: evening });

		expect(withLogSpans(before, entries, evening)).toEqual({
			...before,
			"pi.cost.usd": {
				last: 0.25,
				today: 0.5,
				hour: { since: evening.toISOString(), until: ends.hour, cost: 0 },
				week: {
					since: new Date("2026-11-02T00:00:00").toISOString(),
					until: ends.week,
					cost: 0.25,
				},
				month: {
					since: new Date("2026-11-01T00:00:00").toISOString(),
					until: ends.month,
					cost: 0.25,
				},
			},
		});
		expect(
			withLogSpans(said, entries, evening),
			"a count that says its spans is left as it stands",
		).toBe(said);
	});

	it("counts a session's own log from local midnight", () => {
		const entries = [
			logged("2026-11-05T23:59:00", call()),
			logged("2026-11-06T08:00:00", call()),
			{ type: "compaction", timestamp: new Date().toISOString() },
			logged("2026-11-06T09:00:00", {
				role: "user",
				content: "hi",
			}),
			logged("2026-11-06T21:00:00", call()),
		];

		expect(usageFromLog(entries, evening)).toMatchObject({
			day: "2026-11-06",
			since: midnight.toISOString(),
			turns: { today: 2 },
			"pi.cost.usd": { today: 0.5 },
			today: { "gen_ai.usage.cache_read.input_tokens": 180_000 },
		});
	});

	it("is carried in whole for today, and only when it reads", () => {
		const today = withCall(noUsage(localDay(evening)), call(), {
			at: evening,
		});

		expect(carriedUsage(today, evening)).toEqual(today);
		expect(carriedUsage({ day: "2026-11-06" }, evening)).toBeUndefined();
		expect(
			isUsage(JSON.parse(JSON.stringify(today))),
			"the carried usage reads back from JSON",
		).toBe(true);
	});

	it("keeps its last call past midnight, with today's counts started afresh", () => {
		// 02:36 on 9 November: a session reloaded after midnight said no last
		// turn, and was read as idle since it began (80ECO2 [800fe3db]).
		const yesterday = withCall(noUsage(localDay(evening)), call(), {
			at: evening,
			startedAt: evening.getTime() - 4000,
		});

		const carried = carriedUsage(yesterday, new Date("2026-11-07T02:36:00"));

		expect(carried).toEqual({
			...noUsage("2026-11-07"),
			since: new Date("2026-11-07T02:36:00").toISOString(),
			"gen_ai.request.model": "claude-opus-5-5",
			"gen_ai.response.model": "claude-opus-5-5",
			"gen_ai.provider.name": "anthropic",
			turns: {
				today: 0,
				last: { at: evening.toISOString(), duration_ms: 4000 },
			},
			// Its hour, week and month are carried as said: a week and a
			// month outlast the day, and the next call begins the hour again.
			"pi.cost.usd": {
				today: 0,
				hour: yesterday["pi.cost.usd"].hour,
				week: yesterday["pi.cost.usd"].week,
				month: yesterday["pi.cost.usd"].month,
			},
		});
	});
});
