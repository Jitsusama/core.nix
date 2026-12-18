import { describe, expect, it } from "vitest";
import { formatIdleCells, idleCells } from "../../scripts/idle-cells.ts";
import { LogCount, type LogDay } from "../../scripts/idle-cells-log.ts";

const DAY = "2026-11-12";
/** Noon on the day after, so the whole day is counted. */
const NOW = Date.parse("2026-11-13T12:00:00.000Z");

let sequence = 0;

/** `HH:MM:SS` on the counted day, as an ISO time. */
function on(clock: string): string {
	return `${DAY}T${clock}.000Z`;
}

/**
 * A model call that ended at `clock` and ended its run: what its
 * prompt read from the cache, what it wrote there, how much of that
 * to the cache kept an hour, and what it cost. `unsaid` leaves out how
 * much was kept an hour, as a provider that doesn't say it does, and
 * `empty` is a call cut short before it sent a prompt.
 */
function call(
	clock: string,
	usage: {
		read?: number;
		write?: number;
		hour?: number;
		cost?: number;
		unsaid?: true;
		empty?: true;
	} = {},
): string {
	sequence += 1;
	const ended = Date.parse(on(clock));
	return JSON.stringify({
		type: "message",
		id: `c${sequence}`,
		timestamp: on(clock),
		message: {
			role: "assistant",
			content: [],
			usage: {
				input: usage.empty ? 0 : 2,
				cacheRead: usage.empty ? 0 : (usage.read ?? 100_000),
				cacheWrite: usage.write ?? 0,
				...(usage.unsaid ? {} : { cacheWrite1h: usage.hour ?? 0 }),
				cost: { total: usage.cost ?? 0.1, cacheWrite: 0 },
			},
			stopReason: usage.empty ? "error" : "stop",
			timestamp: ended - 1000,
		},
	});
}

/**
 * What a session writes as it starts again on the harness laid at
 * `laid`, with whatever else `more` says: that it stayed after all,
 * as a quit that didn't hold writes after it.
 */
function restarted(
	clock: string,
	laid: string | undefined,
	more: Readonly<Record<string, unknown>> = {},
): string {
	return JSON.stringify({
		type: "custom",
		customType: "reload-restarting",
		data: {
			...(laid === undefined ? { reason: "asked" } : { laid }),
			...more,
			at: on(clock),
		},
		timestamp: on(clock),
	});
}

/** What a session writes as it sums its context up, at `clock`. */
function summedUp(clock: string): string {
	return JSON.stringify({
		type: "compaction",
		id: `k${clock}`,
		summary: "what stood",
		timestamp: on(clock),
	});
}

/** Count `lines` as one log's day. */
function counted(lines: readonly string[]): LogDay {
	const count = new LogCount(DAY);
	for (const line of lines) count.feed(line);
	return count.done(NOW);
}

/** A day in which one lay cost a session its cache, and one did not. */
const LAYS = [
	call("09:45:00", { write: 1000, hour: 1000 }),
	restarted("10:00:00", "/nix/store/1-harness-0.1.0-e4f1ae00"),
	call("10:00:30", { read: 100_000, write: 2000, hour: 2000, cost: 0.25 }),
	call("10:10:00"),
	restarted("11:00:00", "/nix/store/2-harness-0.1.0-a8fceb9d"),
	call("11:00:30", { read: 0, write: 300_000, hour: 300_000, cost: 5 }),
	restarted("11:30:00", "/nix/store/2-harness-0.1.0-a8fceb9d"),
	// Cut short before it sent a prompt: the restart's call is the next.
	call("11:30:10", { empty: true, cost: 0 }),
	call("11:30:30", { read: 1000, write: 100_000, hour: 100_000, cost: 2 }),
];

/** Entries and calls that are no restart onto a laid harness, or not its cost. */
const NO_LAYS = [
	call("09:45:00", { write: 1000, hour: 1000 }),
	// The quit didn't hold, and the session says it stayed.
	restarted("10:00:00", "/nix/store/3-harness-0.1.0-5tayed00"),
	restarted("10:00:01", "/nix/store/3-harness-0.1.0-5tayed00", {
		stayed: true,
	}),
	call("10:00:30", { read: 0, write: 100_000, hour: 100_000, cost: 2 }),
	// A reload onto a folder names no laid harness.
	restarted("10:30:00", undefined),
	call("10:30:30", { read: 0, write: 100_000, hour: 100_000, cost: 2 }),
	// Past the hour the cache was kept, the rest is why it read cold.
	restarted("11:00:00", "/nix/store/4-harness-0.1.0-1ate0000"),
	call("12:00:00", { read: 0, write: 100_000, hour: 100_000, cost: 2 }),
];

/** A day in which a session summed its context up before a restart, and before two wakes. */
const SUMMED = [
	call("09:45:00", { write: 1000, hour: 1000 }),
	summedUp("09:50:00"),
	restarted("10:00:00", "/nix/store/6-harness-0.1.0-5ummed00"),
	call("10:00:30", { read: 0, write: 100_000, hour: 100_000, cost: 2 }),
	// The summary is written by now: this restart's call is the lay's.
	restarted("10:20:00", "/nix/store/6-harness-0.1.0-5ummed00"),
	call("10:20:30", { read: 100_000, cost: 0.1 }),
	summedUp("10:25:00"),
	call("12:30:00", { read: 0, write: 100_000, hour: 100_000, cost: 3 }),
	// Another session of its hypha had written the same summary.
	summedUp("12:40:00"),
	call("12:50:00", { read: 100_000, write: 10, hour: 10, cost: 0.2 }),
];

/** A day on a harness that keeps the cache five minutes, then one that keeps it an hour. */
const KEEPS = [
	call("09:00:00", { write: 1000 }),
	call("09:30:00", { read: 0, write: 200_000, cost: 3 }),
	call("10:00:00", { read: 0, write: 200_000, hour: 200_000, cost: 4 }),
	call("10:30:00", { read: 200_000, cost: 0.05 }),
];

/** Cold wakes a cache kept five minutes is not why of, each after a write so kept. */
const NOT_ITS = [
	call("09:00:00", { write: 1000 }),
	// Two minutes on, within what it was kept.
	call("09:02:00", { read: 0, write: 1000, cost: 3 }),
	// Two hours on, when a cache kept an hour is gone too.
	call("11:02:00", { read: 0, write: 1000, cost: 3 }),
	// Warm after half an hour: another session kept its prefix read.
	call("11:32:00", { read: 100_000, write: 1000 }),
	// Cold after a write that says nothing of the hour, as another provider's.
	call("11:40:00", { write: 1000, unsaid: true }),
	call("12:10:00", { read: 0, write: 1000, hour: 1000, cost: 3 }),
];

describe("what a log says of the cache a call found", () => {
	it("says the first call after a restart by the harness laid, and how much of its prompt it read", () => {
		expect(
			counted(LAYS).restarts,
			"a warm restart, one that read nothing and one that read under half; the call ten minutes on is no restart's",
		).toEqual([
			{ laid: "e4f1ae00", read: "warm", cost: 0.25 },
			{ laid: "a8fceb9d", read: "none", cost: 5 },
			{ laid: "a8fceb9d", read: "part", cost: 2 },
		]);
	});

	it("takes for a restart only an entry that names a laid harness and doesn't say the session stayed, while the cache was kept", () => {
		expect(
			counted(NO_LAYS).restarts,
			"one that stayed, one onto a folder and one after an hour's rest",
		).toEqual([]);
	});

	it("says a first call that came after the session summed its context up", () => {
		const day = counted(SUMMED);
		expect(
			day.restarts,
			"the restart after a compaction says so; the one after its summary was written doesn't",
		).toEqual([
			{ laid: "5ummed00", read: "none", cost: 2, compacted: true },
			{ laid: "5ummed00", read: "warm", cost: 0.1 },
		]);
		expect(
			day.wakes.map((wake) => [wake.warm, wake.compacted]),
			"the day's first wake and the one after the summary was written followed no compaction",
		).toEqual([
			[true, undefined],
			[false, true],
			[true, undefined],
			[false, true],
			[true, true],
		]);
	});

	it("says a wake whose cell last wrote a cache kept five minutes", () => {
		expect(
			counted(KEEPS).wakes.map((wake) => [wake.warm, wake.short]),
			"two wakes after a write kept five minutes, then one after a write kept an hour",
		).toEqual([
			[true, undefined],
			[false, true],
			[false, true],
			[true, undefined],
		]);
	});
});

describe("the cache summed over a machine's cells", () => {
	const count = idleCells({
		day: DAY,
		now: NOW,
		machine: "kestrel",
		logs: new Map([
			["lays", counted(LAYS)],
			["keeps", counted(KEEPS)],
			["not-its", counted(NOT_ITS)],
		]),
		live: [
			{ session: "lays", address: "TERN", state: "listening" },
			{ session: "keeps", address: "OSPREY", state: "listening" },
			{ session: "not-its", address: "HARBOR", state: "listening" },
		],
	});

	it("sums first calls after a restart by the harness laid, the costliest first", () => {
		expect(count.sums.afterRestart).toEqual([
			{
				laid: "a8fceb9d",
				restarts: 2,
				unread: { wakes: 1, cost: 5 },
				part: { wakes: 1, cost: 2 },
				warm: { wakes: 0, cost: 0 },
			},
			{
				laid: "e4f1ae00",
				restarts: 1,
				unread: { wakes: 0, cost: 0 },
				part: { wakes: 0, cost: 0 },
				warm: { wakes: 1, cost: 0.25 },
			},
		]);
		const section = formatIdleCells(count);
		expect(section).toContain(
			"- **After a restart onto a newly laid harness:** 3 first calls while the cache written before the restart was still kept. 1 read nothing from the prompt cache, for $5.00, and 1 read under half of its prompt there, for $2.00.",
		);
		expect(section).toContain(
			[
				"| Harness laid | Restarts | Read nothing cached | Read under half | Warm |",
				"|---|---|---|---|---|",
				"| a8fceb9d | 2 | 1 ($5.00) | 1 ($2.00) | 0 ($0.00) |",
				"| e4f1ae00 | 1 | 0 ($0.00) | 0 ($0.00) | 1 ($0.25) |",
			].join("\n"),
		);
	});

	it("names the cells whose wakes found cold a cache kept five minutes", () => {
		expect(count.sums.shortKept).toEqual([
			{ cell: "OSPREY", wakes: 2, cost: 7 },
		]);
		expect(formatIdleCells(count)).toContain(
			"- **On a cache kept five minutes:** 2 wakes after five minutes to an hour of rest found cold a prompt cache their cell had last written to be kept five minutes, as a harness from before the hour cache writes it, for $7.00. By cell: OSPREY 2 ($7.00).",
		);
	});

	it("says wakes after a compaction apart, and leaves their restarts out of the lay's", () => {
		const summed = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([["summed", counted(SUMMED)]]),
			live: [{ session: "summed", address: "SKIFF", state: "listening" }],
		});
		expect(summed.sums.afterRestart).toEqual([
			{
				laid: "5ummed00",
				restarts: 1,
				unread: { wakes: 0, cost: 0 },
				part: { wakes: 0, cost: 0 },
				warm: { wakes: 1, cost: 0.1 },
			},
		]);
		expect(summed.sums.afterCompaction).toEqual({
			wakes: 3,
			cold: { wakes: 2, cost: 5 },
			restarts: 1,
		});
		expect(formatIdleCells(summed)).toContain(
			"- **After a compaction at rest:** 3 wakes came after their cell summed its context up as it rested, so their first calls wrote the summary to the prompt cache whatever the rest. 2 read under half of their prompt cached, for $5.00. 1 first call after a restart onto a newly laid harness followed one too, and is left out of that line.",
		);
	});

	it("says how many lays its table leaves out", () => {
		const nine = Array.from({ length: 9 }, (_, lay) => [
			restarted(`1${lay}:00:00`, `/nix/store/5-harness-0.1.0-lay0000${lay}`),
			call(`1${lay}:00:30`, { read: 0, write: 1000, hour: 1000, cost: lay }),
		]).flat();
		const section = formatIdleCells(
			idleCells({
				day: DAY,
				now: NOW,
				machine: "kestrel",
				logs: new Map([["nine", counted(nine)]]),
				live: [],
			}),
		);
		expect(section).toContain("| lay00008 | 1 | 1 ($8.00) |");
		expect(section, "the cheapest lay is the one left out").not.toContain(
			"| lay00000 |",
		);
		expect(section).toContain(
			"The table names the 8 lays that cost most, and leaves out 1 more.",
		);
	});

	it("says neither where no cell restarted or rested on a short cache", () => {
		const quiet = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([
				["one", counted([call("09:00:00", { write: 1000, hour: 1000 })])],
			]),
			live: [],
		});
		expect([quiet.sums.afterRestart, quiet.sums.shortKept]).toEqual([[], []]);
		expect(quiet.sums.afterCompaction).toEqual({
			wakes: 0,
			cold: { wakes: 0, cost: 0 },
			restarts: 0,
		});
		const section = formatIdleCells(quiet);
		expect(section).not.toContain("After a restart");
		expect(section).not.toContain("After a compaction");
		expect(section).not.toContain("kept five minutes");
		expect(section).not.toContain("Harness laid");
	});
});
