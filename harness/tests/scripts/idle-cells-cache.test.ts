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
 * to the cache kept an hour, and what it cost.
 */
function call(
	clock: string,
	usage: { read?: number; write?: number; hour?: number; cost?: number } = {},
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
				input: 2,
				cacheRead: usage.read ?? 100_000,
				cacheWrite: usage.write ?? 0,
				cacheWrite1h: usage.hour ?? 0,
				cost: { total: usage.cost ?? 0.1, cacheWrite: 0 },
			},
			stopReason: "stop",
			timestamp: ended - 1000,
		},
	});
}

/** What a session writes as it starts again on the harness laid at `laid`. */
function restarted(clock: string, laid: string): string {
	return JSON.stringify({
		type: "custom",
		customType: "reload-restarting",
		data: { laid, from: "/nix/store/0-harness-0.1.0-0ld0ld0l", at: on(clock) },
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
	call("09:00:00", { write: 1000, hour: 1000 }),
	restarted("10:00:00", "/nix/store/1-harness-0.1.0-e4f1ae00"),
	call("10:00:30", { read: 100_000, write: 2000, hour: 2000, cost: 0.25 }),
	call("10:10:00"),
	restarted("11:00:00", "/nix/store/2-harness-0.1.0-a8fceb9d"),
	call("11:00:30", { read: 0, write: 300_000, hour: 300_000, cost: 5 }),
	restarted("12:00:00", "/nix/store/2-harness-0.1.0-a8fceb9d"),
	call("12:00:30", { read: 1000, write: 100_000, hour: 100_000, cost: 2 }),
];

/** A day on a harness that keeps the cache five minutes, then one that keeps it an hour. */
const KEEPS = [
	call("09:00:00", { write: 1000 }),
	call("09:30:00", { read: 0, write: 200_000, cost: 3 }),
	call("10:00:00", { read: 0, write: 200_000, hour: 200_000, cost: 4 }),
	call("10:30:00", { read: 200_000, cost: 0.05 }),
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
		]),
		live: [
			{ session: "lays", address: "TERN", state: "listening" },
			{ session: "keeps", address: "OSPREY", state: "listening" },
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
			"- **After a restart onto a newly laid harness:** 3 first calls. 1 read nothing from the prompt cache, for $5.00, and 1 read under half of its prompt there, for $2.00.",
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
			"- **On a cache kept five minutes:** 2 wakes found cold a prompt cache their cell had last written to be kept five minutes, as a harness from before the hour cache writes it, for $7.00. By cell: OSPREY 2 ($7.00).",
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
		const section = formatIdleCells(quiet);
		expect(section).not.toContain("After a restart");
		expect(section).not.toContain("kept five minutes");
		expect(section).not.toContain("Harness laid");
	});
});
