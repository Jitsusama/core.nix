import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { readSessions, renderReport, tally } from "../../scripts/ask-sensor.ts";
import type { Ask, SessionRead } from "../../scripts/ask-session.ts";

/** An ask raised at `at`, with what became of it. */
function ask(at: string, outcome: Ask["outcome"], kind: Ask["kind"]): Ask {
	return {
		session: "session",
		at: Date.parse(at),
		how: "needs-you",
		said: "a question",
		kind,
		outcome,
		restated: 0,
	};
}

describe("tally", () => {
	const read: SessionRead = {
		asks: [
			ask("2026-12-10T13:00:00Z", "yours-to-settle", "go-ahead"),
			ask("2026-12-10T14:00:00Z", "taken-back", "choice"),
			ask("2026-12-11T18:00:00Z", "answered", "production"),
		],
		sentBack: [{ session: "session", at: Date.parse("2026-12-10T13:30:00Z") }],
		heldFirst: [
			{
				session: "session",
				at: Date.parse("2026-12-11T09:00:00Z"),
				said: "may I merge it.",
				kind: "go-ahead",
				next: "went-on",
			},
			{
				session: "session",
				at: Date.parse("2026-12-11T10:00:00Z"),
				said: "may I deploy.",
				kind: "production",
				next: "asked-again",
			},
		],
		saidAgain: [Date.parse("2026-12-11T11:00:00Z")],
		lines: 2,
	};
	const days = tally(
		[read],
		Date.parse("2026-12-10"),
		Date.parse("2026-12-12T01:00:00Z"),
	);

	it("gives each day of the span a row, a day of none among them", () => {
		expect(days.map((day) => [day.day, day.asks, day.settleable])).toEqual([
			["2026-12-10", 2, 2],
			["2026-12-11", 1, 0],
			["2026-12-12", 0, 0],
		]);
	});

	it("counts the settleable by kind, and the lines that sent an ask back", () => {
		expect(days[0]?.settleableByKind).toMatchObject({
			"go-ahead": 1,
			choice: 1,
			production: 0,
		});
		expect(days[0]?.sentBackLines).toBe(1);
		expect(days.map((day) => day.heldFirst)).toEqual([0, 2, 0]);
		expect(days.map((day) => day.wentOn)).toEqual([0, 1, 0]);
		expect(days[1]?.wentOnByKind).toMatchObject({
			"go-ahead": 1,
			production: 0,
		});
		expect(days[1]?.byKind.production).toBe(1);
	});

	it("renders a row a day and one of totals, with the share settleable", () => {
		const rows = renderReport(days)
			.split("\n")
			.filter((line) => line.startsWith("| "));
		expect(rows[2]).toMatch(/^\| 2026-12-10 \| 2 \| 2 \| 100% \| 1 \|/);
		expect(rows[4]).toMatch(/^\| 2026-12-12 \| 0 \| 0 \| - \| 0 \|/);
		expect(rows[5]).toMatch(/^\| all \| 3 \| 2 \| 67% \| 1 \|/);
	});

	// A rehearsal's asks reached nobody: counted apart, in no other count.
	it("counts a rehearsal's asks apart, those raised and those held first", () => {
		const both = tally(
			[read, { ...read, rehearsal: 0 }],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-12T01:00:00Z"),
		);

		expect(both.map((day) => day.rehearsal)).toEqual([2, 3, 0]);
		expect(
			both.map(({ rehearsal: _apart, ...rest }) => rest),
			"every other count as with no rehearsal",
		).toEqual(days.map(({ rehearsal: _apart, ...rest }) => rest));
		expect(days.map((day) => day.rehearsal)).toEqual([0, 0, 0]);
		expect(renderReport(both)).toContain(
			"- Asks of rehearsals, which reached nobody and are in no count above: 5\n",
		);
	});

	// A node that answered late: what the log asked before it said so
	// stood on his list, and is his in every count.
	it("counts as his what a log asked before it said it was a rehearsal", () => {
		const at = Date.parse("2026-12-11T12:00:00Z");
		const late = tally(
			[{ ...read, rehearsal: at }],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-12T01:00:00Z"),
		);
		const after = [...read.asks, ...read.heldFirst].filter(
			(one) => one.at >= at,
		).length;

		expect(late.map((day) => day.rehearsal)).toEqual([0, after, 0]);
		expect(late[0], "the day before it said so").toEqual(days[0]);
		expect(late.reduce((sum, day) => sum + day.asks, 0)).toBe(
			read.asks.filter((ask) => ask.at < at).length,
		);
	});

	// A line he typed in its window lifted the word: from that entry
	// on its asks are his, in every count.
	it("counts as his what a rehearsal asked from the line that lifted its word", () => {
		const lifted = Date.parse("2026-12-11T09:30:00Z");
		const both = tally(
			[{ ...read, rehearsal: 0, lifted }],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-12T01:00:00Z"),
		);

		expect(
			both.map((day) => day.rehearsal),
			"a rehearsal's until then",
		).toEqual([2, 1, 0]);
		expect(
			both.map((day) => [day.asks, day.heldFirst]),
			"his from then",
		).toEqual([
			[0, 0],
			[1, 1],
			[0, 0],
		]);
	});

	it("says how many asks were said again at a carry's landing", () => {
		expect(days.map((day) => day.saidAgain)).toEqual([0, 1, 0]);
		expect(renderReport(days)).toContain(
			"- Asks said again at a carry's landing: 1\n",
		);
	});
});

describe("readSessions", () => {
	/** A log's line for `entry`, with an id of its own. */
	const line = (id: string, entry: Record<string, unknown>) =>
		JSON.stringify({ id, ...entry });
	const reply = line("a1", {
		type: "message",
		timestamp: "2026-12-10T12:00:00Z",
		message: {
			role: "assistant",
			stopReason: "stop",
			content: [{ type: "text", text: "Needs you: which of the two." }],
		},
	});
	const words = "why are you asking me";
	const mark = line("a2", {
		type: "custom",
		customType: "harness-typed",
		timestamp: "2026-12-10T13:00:00Z",
		data: { chars: words.length },
	});
	const said = line("a3", {
		type: "message",
		timestamp: "2026-12-10T13:00:01Z",
		message: { role: "user", content: [{ type: "text", text: words }] },
	});

	it("reads a session's logs in order, an entry a rolled log copied once", () => {
		const folder = mkdtempSync(join(tmpdir(), "ask-sensor-"));
		mkdirSync(join(folder, "cwd"));
		const first = join(folder, "cwd", "2026-12-10T11-00-00-000Z_abc.jsonl");
		const rolled = join(folder, "cwd", "2026-12-10T12-30-00-000Z_abc.jsonl");
		// A result nothing here reads, longer than a line's start, and a
		// torn last line, as a live log has.
		const result = line("r1", {
			type: "message",
			timestamp: "2026-12-10T11:59:00Z",
			message: {
				role: "toolResult",
				toolName: "bash",
				content: "x".repeat(4000),
			},
		});
		writeFileSync(first, `${result}\n${reply}\n`);
		writeFileSync(rolled, `${reply}\n${mark}\n${said}\n{"type":"mess`);
		const reads = readSessions(
			[rolled, first],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-10T14:00:00Z"),
		);
		expect(reads).toHaveLength(1);
		expect(reads[0]?.asks).toHaveLength(1);
		expect(reads[0]?.asks[0]).toMatchObject({
			session: "abc",
			outcome: "yours-to-settle",
		});
		expect(reads[0]?.sentBack).toHaveLength(1);
		const alone = readSessions(
			[first],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-10T14:00:00Z"),
		);
		expect(alone[0]?.asks[0]?.outcome).toBe("open");
	});

	it("reads from a session's log that it was started as a rehearsal, said before the span or in it", () => {
		const folder = mkdtempSync(join(tmpdir(), "ask-sensor-"));
		mkdirSync(join(folder, "cwd"));
		const rehearsed = join(folder, "cwd", "2026-12-09T11-00-00-000Z_abc.jsonl");
		const plain = join(folder, "cwd", "2026-12-10T11-00-00-000Z_def.jsonl");
		const entry = line("e1", {
			type: "custom",
			customType: "session-rehearsal",
			timestamp: "2026-12-09T11:00:00Z",
			data: { rehearsal: true },
		});
		// The message that tells the session so is no entry of its start.
		const told = line("e2", {
			type: "custom_message",
			customType: "session-rehearsal",
			timestamp: "2026-12-10T11:00:00Z",
			content: "This session's node says it was started as a rehearsal",
		});
		writeFileSync(rehearsed, `${entry}\n${reply}\n`);
		writeFileSync(plain, `${told}\n${reply}\n`);

		const reads = readSessions(
			[rehearsed, plain],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-10T14:00:00Z"),
		);

		expect(
			reads.map((one) => [one.asks.length, one.rehearsal ?? false]),
		).toEqual([
			[1, Date.parse("2026-12-09T11:00:00Z")],
			[1, false],
		]);
	});

	it("reads from a session's log when a typed line lifted its rehearsal's word", () => {
		const folder = mkdtempSync(join(tmpdir(), "ask-sensor-"));
		mkdirSync(join(folder, "cwd"));
		const log = join(folder, "cwd", "2026-12-09T11-00-00-000Z_abc.jsonl");
		const entry = line("e1", {
			type: "custom",
			customType: "session-rehearsal",
			timestamp: "2026-12-09T11:00:00Z",
			data: { rehearsal: true },
		});
		const lifted = line("e2", {
			type: "custom",
			customType: "session-rehearsal-lifted",
			timestamp: "2026-12-10T11:30:00Z",
			data: { lifted: true },
		});
		// The message that tells the session so is no entry of the lift.
		const told = line("e3", {
			type: "custom_message",
			customType: "session-rehearsal-lifted",
			timestamp: "2026-12-10T11:45:00Z",
			content: "The person typed a line in this session's window",
		});
		writeFileSync(log, `${entry}\n${lifted}\n${told}\n${reply}\n`);

		const reads = readSessions(
			[log],
			Date.parse("2026-12-10"),
			Date.parse("2026-12-10T14:00:00Z"),
		);
		const days = tally(
			reads,
			Date.parse("2026-12-10"),
			Date.parse("2026-12-10T14:00:00Z"),
		);

		expect(reads.map((one) => [one.rehearsal, one.lifted])).toEqual([
			[Date.parse("2026-12-09T11:00:00Z"), Date.parse("2026-12-10T11:30:00Z")],
		]);
		expect(
			days.map((day) => [day.asks, day.rehearsal]),
			"the ask after the lift is his",
		).toEqual([[1, 0]]);
	});
});
