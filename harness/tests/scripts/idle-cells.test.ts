import { describe, expect, it } from "vitest";
import { PEER_STATES } from "../../lib/mesh/presence.ts";
import {
	formatIdleCells,
	idleCells,
	type LiveCell,
	STANDINGS,
} from "../../scripts/idle-cells.ts";
import { LogCount, type LogDay } from "../../scripts/idle-cells-log.ts";
import { idleSection } from "../../scripts/measure.ts";

const DAY = "2026-11-12";
/** Noon on the day after, so the whole day is counted. */
const NOW = Date.parse("2026-11-13T12:00:00.000Z");
const HOUR_MS = 3_600_000;
const GIB = 2 ** 30;

let sequence = 0;

/** `HH:MM:SS` on the counted day, as an ISO time. */
function on(clock: string, day = DAY): string {
	return `${day}T${clock}.000Z`;
}

/** A model call that ended at `clock`, having taken a second. */
function call(
	clock: string,
	opts: {
		stop?: string;
		read?: number;
		write?: number;
		cost?: number;
		tools?: readonly { name: string; command?: string; action?: string }[];
		id?: string;
		day?: string;
	} = {},
): string {
	sequence += 1;
	const ended = Date.parse(on(clock, opts.day));
	const tools = opts.tools ?? [];
	const write = opts.write ?? 0;
	return JSON.stringify({
		type: "message",
		id: opts.id ?? `a${sequence}`,
		timestamp: new Date(ended).toISOString(),
		message: {
			role: "assistant",
			content: tools.map((tool) => ({
				type: "toolCall",
				name: tool.name,
				arguments: {
					...(tool.command === undefined ? {} : { command: tool.command }),
					...(tool.action === undefined ? {} : { action: tool.action }),
				},
			})),
			usage: {
				input: 2,
				cacheRead: opts.read ?? 100_000,
				cacheWrite: write,
				cost: { total: opts.cost ?? 0.1, cacheWrite: write / 100_000 },
			},
			stopReason: opts.stop ?? (tools.length > 0 ? "toolUse" : "stop"),
			timestamp: ended - 1000,
		},
	});
}

/** A user message at `clock`. */
function said(clock: string, text: string): string {
	return JSON.stringify({
		type: "message",
		timestamp: on(clock),
		message: { role: "user", content: [{ type: "text", text }] },
	});
}

const JOB =
	"[Automated message, no human input: background work is reporting.]\n\n[j1] sleep 270";

/** A mesh message put in the conversation at `clock`. */
function mesh(clock: string, head: string): string {
	return JSON.stringify({
		type: "custom_message",
		customType: "mesh",
		content: `Mesh message [0a1b2c3d] ${head}:\n\nwords`,
		timestamp: on(clock),
	});
}

/**
 * A delivery as the mesh writes it in a log, copied from one of
 * 16 December with its words cut: every message that waited, each with
 * its intent, whom it went to and what it answers, and whether the
 * delivery began a turn. Each says it was sent at `sent`, or half a
 * second before it reached the log.
 */
function delivered(
	clock: string,
	messages: readonly { intent: string; to: readonly string[]; re?: string }[],
	turn = true,
	sent?: string,
): string {
	const at = Date.parse(on(clock));
	const stamped = sent === undefined ? at - 500 : Date.parse(on(sent));
	return JSON.stringify({
		type: "custom_message",
		customType: "mesh",
		content: messages
			.map(
				(one) =>
					`Mesh message [f937e8c3] (${one.intent}) from HARBOR to ${one.to.join(", ")} at 2026-11-11 22:10:\n\nwords`,
			)
			.join("\n\n"),
		display: true,
		details: {
			messages: messages.map((one) => ({
				v: 1,
				id: "1797402735894-HARBOR-1-f937e8c3",
				at: new Date(stamped).toISOString(),
				from: "HARBOR",
				to: one.to,
				intent: one.intent,
				text: "words",
				pid: 4153135,
				...(one.re === undefined ? {} : { re: one.re }),
			})),
			glanced: [],
			at,
			turn,
			why: ["answering this peer's question"],
			forThisPeer: true,
		},
		id: "0ad05b70",
		parentId: "675cbf17",
		timestamp: on(clock),
	});
}

/** What a session says as it starts again after a park of `restedMs`. */
function parkWoke(clock: string, restedMs: number): string {
	return JSON.stringify({
		type: "custom_message",
		customType: "park-woke",
		content: "This session was parked",
		details: { restedMs, wokeAt: on(clock) },
		timestamp: on(clock),
	});
}

/** Count `lines` as one log's day. */
function counted(lines: readonly string[], seen?: Set<string>): LogDay {
	const count = new LogCount(DAY, seen);
	for (const line of lines) count.feed(line);
	return count.done(NOW);
}

describe("what a log says of a day's rests and wakes", () => {
	it("reads a call after a run ended as a wake, with how long it rested", () => {
		const day = counted([
			call("10:00:00"),
			said("10:30:00", JOB),
			call("10:30:01", { tools: [{ name: "read" }] }),
			call("10:30:05"),
		]);
		expect(
			day.wakes.map((wake) => [
				wake.by,
				wake.restedMs,
				wake.calls,
				wake.tools,
				wake.outcome,
			]),
			"the job's wake and its run of two calls",
		).toEqual([
			["unknown", null, 1, 0, "nothing"],
			["job", 30 * 60_000, 2, 1, "acted"],
		]);
	});

	it("counts the time between runs as idle, within the day alone", () => {
		const day = counted([
			call("23:00:00", { day: "2026-11-11" }),
			said("06:00:00", JOB),
			call("06:00:01"),
		]);
		// Midnight to 06:00, then 06:00:01 to the day's end.
		expect(Math.round(day.idleMs / 1000), "seconds idle").toBe(
			6 * 3600 + (18 * 3600 - 1),
		);
		expect(day.wakes.at(0)?.restedMs, "its rest began the day before").toBe(
			7 * HOUR_MS,
		);
	});

	it("counts no rest before a session was made", () => {
		const made = (at: string) =>
			JSON.stringify({ type: "session", version: 3, id: "s", timestamp: at });
		const rests = (lines: readonly string[]) =>
			Math.round(counted(lines).idleMs / 1000);
		expect(
			rests([made("2026-11-13T06:00:00.000Z")]),
			"made the day after",
		).toBe(0);
		expect(rests([made(on("18:00:00"))]), "made at 18:00, no call yet").toBe(
			6 * 3600,
		);
		expect(
			rests([made("2026-10-01T06:00:00.000Z")]),
			"made weeks before and silent since",
		).toBe(24 * 3600);
	});

	it("says a first call cold where little of its prompt came from the cache", () => {
		const day = counted([
			call("10:00:00"),
			said("10:30:00", JOB),
			call("10:30:01", { read: 0, write: 200_000, cost: 2.5 }),
		]);
		expect(
			[
				day.wakes.at(1)?.warm,
				day.wakes.at(1)?.firstCost,
				day.wakes.at(1)?.firstWrite,
			],
			"cold, its cost, and what of it wrote the cache",
		).toEqual([false, 2.5, 2]);
	});

	it("takes a group's fyi that answers nothing as not meant for the cell", () => {
		const day = counted([
			call("10:00:00"),
			mesh("10:10:00", "(fyi) from HARBOR to #repo/skiff, @TERN at 10:10"),
			call("10:10:01"),
			mesh("10:20:00", "(fyi) from HARBOR to @TERN at 10:20"),
			call("10:20:01"),
			mesh(
				"10:30:00",
				"(fyi) from HARBOR to @TERN, @OSPREY at 10:30, answering [9f8e7d6c]",
			),
			call("10:30:01"),
			mesh("10:40:00", "(question) from HARBOR to #repo/skiff at 10:40"),
			call("10:40:01"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.kind, wake.reach, wake.meant]),
			"each mesh wake",
		).toEqual([
			["fyi", "group", false],
			["fyi", "alone", true],
			["fyi", "several", true],
			["question", "group", true],
		]);
	});

	it("reads a delivery's messages as its entry keeps them, one meant for the cell where any is", () => {
		const day = counted([
			call("10:00:00"),
			// A group's fyi that waited, handed over with the question that began the turn.
			delivered("10:10:00", [
				{ intent: "fyi", to: ["#repo/skiff"] },
				{ intent: "question", to: ["@TERN"] },
			]),
			call("10:10:01"),
			delivered("10:20:00", [{ intent: "finding", to: ["@TERN", "@OSPREY"] }]),
			call("10:20:01"),
			delivered("10:30:00", [
				{ intent: "fyi", to: ["#repo/skiff"], re: "1797-TERN-1-9f8e7d6c" },
			]),
			call("10:30:01"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.kind, wake.reach, wake.meant]),
			"each delivery's wake",
		).toEqual([
			["question", "alone", true],
			["finding", "several", false],
			["fyi", "group", true],
		]);
	});

	it("takes a message that starts a turn over a note that waits for one", () => {
		const note = (clock: string) =>
			JSON.stringify({
				type: "custom_message",
				customType: "harness-laid-elsewhere",
				content: "Another harness is laid",
				timestamp: on(clock),
			});
		const day = counted([
			call("10:00:00"),
			note("10:29:58"),
			delivered("10:29:59", [{ intent: "fyi", to: ["#repo/skiff"] }], false),
			said("10:30:00", JOB),
			call("10:30:01"),
			// Nothing that starts a turn came with this one: the note is all there is.
			note("10:40:00"),
			call("10:40:01"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.by, wake.kind]),
			"the job over two notes, then a note alone",
		).toEqual([
			["job", undefined],
			["harness", "harness-laid-elsewhere"],
		]);
	});

	it("books a wake to what came as its call began, not to a line long before", () => {
		const day = counted([
			call("10:00:00"),
			said("10:29:00", "a typed line"),
			delivered("10:29:55", [{ intent: "fyi", to: ["#repo/skiff"] }]),
			call("10:30:00"),
		]);
		expect(
			[day.wakes.at(1)?.by, day.wakes.at(1)?.meant],
			"the fyi five seconds before, not the line a minute before",
		).toEqual(["mesh", false]);
	});

	it("reads a call cut short as its run going on, unless the session then rests", () => {
		const day = counted([
			call("10:00:00"),
			said("10:30:00", JOB),
			call("10:30:01", { stop: "aborted" }),
			said(
				"10:30:01",
				"[Automated message, no human input: the context was compacted.]",
			),
			call("10:30:03", { stop: "error" }),
			call("10:30:05"),
			said("11:00:00", JOB),
			call("11:00:01", { stop: "aborted" }),
			said("12:00:00", "a typed line"),
			call("12:00:01"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.by, wake.calls]),
			"one run of three calls, a run cut short, and the line an hour on",
		).toEqual([
			["job", 3],
			["job", 1],
			["person", 1],
		]);
	});

	it("takes what began the turn over context that rode in with it", () => {
		const day = counted([
			call("10:00:00"),
			mesh("10:05:00", "(fyi) from HARBOR to #repo/skiff at 10:05"),
			said("10:30:00", JOB),
			mesh("10:30:00", "(fyi) from HARBOR to #repo/skiff at 10:29"),
			call("10:30:01"),
		]);
		expect(day.wakes.at(1)?.by, "the job, not the fyi logged after it").toBe(
			"job",
		);
	});

	it("reads a run that only set a wait again as having waited", () => {
		const day = counted([
			call("10:00:00"),
			said("10:04:30", JOB),
			call("10:04:31", {
				tools: [
					{ name: "bash", command: "sleep 270; date -u +%H:%M" },
					{ name: "standing" },
				],
			}),
			call("10:04:33"),
			said("10:09:00", JOB),
			call("10:09:01", {
				tools: [{ name: "bash", command: "sleep 5 && cargo test" }],
			}),
			call("10:09:30"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => wake.outcome),
			"a timer set again, then a wait that ran a test",
		).toEqual(["waited", "acted"]);
	});

	it.each([
		{
			what: "a sleep that runs a command in its echo",
			tool: { name: "bash", command: "sleep 5; echo $(make)" },
		},
		{
			what: "a sleep that writes a file",
			tool: { name: "bash", command: "sleep 5; date > stamp" },
		},
		{ what: "a job stopped", tool: { name: "jobs", action: "stop" } },
	])("reads $what as an act, not a wait", ({ tool }) => {
		const day = counted([
			call("10:00:00"),
			said("10:04:30", JOB),
			call("10:04:31", { tools: [tool] }),
			call("10:04:33"),
		]);
		expect(day.wakes.at(1)?.outcome).toBe("acted");
	});

	it("reads a first call as cold from just under half its prompt read from the cache", () => {
		const day = counted([
			call("10:00:00"),
			said("10:30:00", JOB),
			// The prompt is its two input tokens, what was read and what was written.
			call("10:30:01", { read: 100_002, write: 100_000 }),
			said("11:00:00", JOB),
			call("11:00:01", { read: 100_001, write: 100_000 }),
		]);
		expect(
			day.wakes.slice(1).map((wake) => wake.warm),
			"half read, then one token short of half",
		).toEqual([true, false]);
	});

	it("books the rest a session says it was parked for", () => {
		const day = counted([
			call("10:00:00"),
			JSON.stringify({
				type: "custom_message",
				customType: "park-woke",
				content: "This session was parked",
				details: { restedMs: 2 * HOUR_MS },
				timestamp: on("12:30:00"),
			}),
			mesh("12:30:00", "(question) from HARBOR to @TERN at 12:30"),
			call("12:30:01"),
		]);
		expect(day.parkedMs, "the two hours it held no process").toBe(2 * HOUR_MS);
		expect(day.wakes.at(1)?.by, "woken by the question").toBe("mesh");
	});

	it("says a wake from a park, and how long the message that woke it took to its first act", () => {
		const day = counted([
			call("10:00:00"),
			parkWoke("12:30:18", 2 * HOUR_MS),
			// Sent at 12:30:00, and in the log only once the session was
			// started again.
			delivered(
				"12:30:19",
				[{ intent: "question", to: ["@TERN"] }],
				true,
				"12:30:00",
			),
			call("12:30:21", { tools: [{ name: "bash" }] }),
			call("12:30:25"),
			said("13:00:00", JOB),
			call("13:00:05"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.by, wake.parked, wake.actMs]),
			"the parked wake from the question's sending to its first call's end, then a job's from its report",
		).toEqual([
			["mesh", true, 21_000],
			["job", undefined, 5000],
		]);
	});

	it("reads a message that reached a cell long since started again as finding its process held", () => {
		const day = counted([
			call("10:00:00"),
			// Its person ended the park and said nothing.
			parkWoke("12:30:00", 2 * HOUR_MS),
			delivered("14:30:00", [{ intent: "question", to: ["@TERN"] }]),
			call("14:30:05"),
			// Word of a park said mid-run is no word of the rest after it.
			said("15:00:00", JOB),
			call("15:00:01", { tools: [{ name: "bash" }] }),
			parkWoke("15:00:02", HOUR_MS),
			call("15:00:05"),
			said("15:00:30", JOB),
			call("15:00:31"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => [wake.by, wake.parked]),
			"none of the three is a wake from a park",
		).toEqual([
			["mesh", undefined],
			["job", undefined],
			["job", undefined],
		]);
		expect(day.parkedMs, "the park's two hours are still booked").toBe(
			2 * HOUR_MS,
		);
	});

	it("times a message stamped before the rest began, or after it came, from when it reached the log", () => {
		const woken = (clock: string, sent: string) => [
			parkWoke(clock, HOUR_MS),
			delivered(clock, [{ intent: "question", to: ["@TERN"] }], true, sent),
		];
		const day = counted([
			call("10:00:00"),
			// The sender's clock ran behind, then ahead.
			...woken("12:00:00", "09:00:00"),
			call("12:00:07"),
			...woken("14:00:00", "14:05:00"),
			call("14:00:09"),
		]);
		expect(
			day.wakes.slice(1).map((wake) => wake.actMs),
			"seven and nine seconds from the log's line",
		).toEqual([7000, 9000]);
	});

	it("times a message that says no sending from when it reached the log", () => {
		const day = counted([
			call("10:00:00"),
			parkWoke("12:30:00", 2 * HOUR_MS),
			mesh("12:30:01", "(question) from HARBOR to @TERN at 12:30"),
			call("12:30:09"),
		]);
		expect(
			[day.wakes.at(1)?.parked, day.wakes.at(1)?.actMs],
			"eight seconds from the log's line to the call's end",
		).toEqual([true, 8000]);
	});

	it("books a rest and a park that end after midnight to the day they began on", () => {
		const after = "2026-11-13";
		const day = counted([
			JSON.stringify({ type: "session", id: "s", timestamp: on("21:59:59") }),
			call("22:00:00"),
			JSON.stringify({
				type: "custom_message",
				customType: "park-woke",
				content: "This session was parked",
				details: {
					parkedAt: on("22:30:00"),
					wokeAt: on("01:30:00", after),
					restedMs: 3 * HOUR_MS,
				},
				timestamp: on("01:30:00", after),
			}),
			call("01:30:02", { day: after }),
			// Read no further: the day after is its own count's.
			call("02:00:00", { day: after }),
		]);
		expect(
			[day.idleMs, day.parkedMs, day.unendedMs, day.calls],
			"two hours at rest to midnight, an hour and a half of them parked",
		).toEqual([2 * HOUR_MS, 1.5 * HOUR_MS, 0, 1]);
	});

	it("says how much of its rest nothing in the log ended", () => {
		const day = counted([
			call("10:00:00"),
			said("18:00:00", JOB),
			call("18:00:01"),
		]);
		expect(Math.round(day.unendedMs / 1000), "from 18:00:01 to midnight").toBe(
			6 * 3600 - 1,
		);
	});

	it("counts what a fork copied once, its calls and the rests between them", () => {
		const seen = new Set<string>();
		const history = [
			call("08:00:00", { id: "first" }),
			said("10:00:00", JOB),
			call("10:00:01", { id: "second" }),
		];
		const first = counted(history, seen);
		const fork = counted(
			[
				JSON.stringify({
					type: "session",
					id: "fork",
					timestamp: on("12:00:00"),
				}),
				...history,
				said("12:30:00", "a typed line"),
				call("12:30:01"),
			],
			seen,
		);
		expect(
			[first.calls, fork.calls],
			"the original, then the fork's own",
		).toEqual([2, 1]);
		expect(
			[fork.wakes.length, fork.wakes.at(0)?.by],
			"the fork's one wake is its start",
		).toEqual([1, "start"]);
		expect(
			Math.round(fork.idleMs / 1000),
			"from its making to its first call, then to midnight",
		).toBe(30 * 60 + (11.5 * 3600 - 1));
	});

	it("skips a line that isn't JSON and reads the next", () => {
		const day = counted([
			`{"timestamp":"${DAY}T10:00:00.000Z"`,
			call("11:00:00"),
		]);
		expect(day.calls, "the call after the cut line").toBe(1);
	});
});

/** A log's day with one cold wake that came to nothing. */
function coldDay(idleMs: number): LogDay {
	const day = counted([
		call("10:00:00"),
		said("11:00:00", JOB),
		call("11:00:01", { read: 0, write: 200_000, cost: 2 }),
	]);
	return { ...day, idleMs };
}

describe("the day summed over a machine's cells", () => {
	const live: LiveCell[] = [
		{ session: "awake", address: "TERN", state: "listening", memory: GIB },
		{
			session: "asleep",
			state: "parked",
			since: Date.parse(on("12:00:00")),
		},
		{ session: "unread", state: "listening" },
	];

	it("prices idle hours with a process at the memory held, and parked hours at none", () => {
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([["awake", coldDay(10 * HOUR_MS)]]),
			live,
		});
		const cell = (session: string) =>
			count.cells.find((one) => one.session === session);
		expect(
			[cell("awake")?.gbHours, cell("asleep")?.gbHours],
			"ten hours at a gibibyte, and a parked cell",
		).toEqual([10, 0]);
		expect(cell("asleep")?.parkedMs, "parked from noon on").toBe(12 * HOUR_MS);
		expect(
			[cell("unread")?.memory, count.sums.memoryGuessed],
			"an unread cell takes the median, and is counted as guessed",
		).toEqual([GIB, 1]);
		expect(
			[count.sums.idleNow, count.sums.parkedNow],
			"idle cells, and those holding no process",
		).toEqual([3, 1]);
	});

	it("sums the wakes of cells that held no process, by the middle of those a message meant for them began", () => {
		const woken = (clock: string, intent = "question") => [
			parkWoke(clock, HOUR_MS),
			delivered(
				clock,
				[{ intent, to: intent === "fyi" ? ["#harbour"] : ["@TERN"] }],
				intent !== "fyi",
			),
		];
		const day = counted([
			call("08:00:00"),
			...woken("10:00:00"),
			call("10:00:20", { cost: 0.25 }),
			...woken("12:00:00"),
			call("12:00:30", { cost: 0.75 }),
			// A park its person ended, with only context waiting for it, whose
			// run went on to a second call.
			...woken("14:00:00", "fyi"),
			call("14:00:10", { cost: 0.5, tools: [{ name: "read" }] }),
			call("14:00:15", { cost: 8 }),
			said("16:00:00", JOB),
			call("16:00:01"),
		]);
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([["awake", day]]),
			live,
		});
		expect(
			count.sums.suspended,
			"three wakes from a park by their first calls alone, two by a message meant for the cell",
		).toEqual({
			wakes: 3,
			cost: 1.5,
			meant: 2,
			actMedianMs: 25_500,
			firstMedian: 0.5,
		});
		expect(formatIdleCells(count)).toContain(
			"- **Woken from a park:** 3 wakes of a cell that held no process, their first calls $1.50. The 2 begun by a message meant for the cell took a median of 25.5 seconds from its sending to the cell's first act, and that first call cost a median of $0.50.",
		);
	});

	it("says that no cell was woken from a park where none was", () => {
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([["awake", coldDay(HOUR_MS)]]),
			live,
		});
		expect(count.sums.suspended).toEqual({
			wakes: 0,
			cost: 0,
			meant: 0,
			actMedianMs: null,
			firstMedian: null,
		});
		expect(formatIdleCells(count)).toContain(
			"- **Woken from a park:** none: no cell that held no process was started again.",
		);
	});

	it("knows every way a presence says its session stands", () => {
		expect([...STANDINGS].sort()).toEqual([...PEER_STATES].sort());
	});

	it("counts a cell waiting on its person as idle, holding its process", () => {
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map(),
			live: [{ session: "asked", state: "waiting", memory: 2 * GIB }],
		});
		expect(
			[count.sums.idleNow, count.sums.idleHours, count.sums.gbHours],
			"one idle cell, a day at rest at two gibibytes",
		).toEqual([1, 24, 48]);
	});

	it("leaves out the rest a cell that ended left open, and keeps a living one's", () => {
		const rested = { ...coldDay(10 * HOUR_MS), unendedMs: 4 * HOUR_MS };
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([
				["awake", rested],
				["ended", rested],
			]),
			live,
		});
		const idle = (session: string) =>
			count.cells.find((one) => one.session === session)?.idleMs;
		expect([idle("awake"), idle("ended")], "ten hours, and six").toEqual([
			10 * HOUR_MS,
			6 * HOUR_MS,
		]);
	});

	it("says so where no cell at rest could say what one holds", () => {
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map(),
			live: [{ session: "unread", state: "listening" }],
			logsUnread: 2,
		});
		expect(
			[count.sums.memoryGuessed, count.sums.memoryUnread, count.sums.gbHours],
			"nothing guessed, one unread, priced at none",
		).toEqual([0, 1, 0]);
		const section = formatIdleCells(count);
		expect(section).toContain(
			"1 cells' memory could be neither read nor taken",
		);
		expect(section).toContain("2 logs couldn't be read and are left out.");
	});

	it("says in the measure that the count failed, rather than failing the measure", async () => {
		const section = await idleSection(DAY, NOW, async () => {
			throw new Error("EACCES: the presence folder can't be listed");
		});
		expect(section).toBe(
			`## Idle Cells\n\nNot counted for ${DAY}: EACCES: the presence folder can't be listed\n`,
		);
	});

	it("sums cold wakes by how long the cell rested, and wakes that came to nothing", () => {
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([["awake", coldDay(HOUR_MS)]]),
			live,
		});
		expect(
			[
				count.sums.cold.wakes,
				count.sums.cold.cost,
				count.sums.coldAfter.longer.wakes,
				count.sums.nothing.wakes,
			],
			"one cold wake of two dollars after an hour's rest, of two that called no tool",
		).toEqual([1, 2, 1, 2]);
		expect(
			formatIdleCells(count),
			"the section says the share parked",
		).toContain("1 of 3 idle cells hold no process (33%)");
	});
});
