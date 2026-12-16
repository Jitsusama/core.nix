/**
 * A cell's load read back from the lines of its session's log.
 */
import { describe, expect, it } from "vitest";
import type { LoadMark } from "../../../lib/mesh/load.ts";
import {
	createLoadLogReader,
	SHED,
	sessionAddress,
} from "../../../lib/mesh/load-log.ts";

const SESSION = "01a27d2b-14b7-743b-bcbb-9a1224cad72d";
const at = (minute: number) =>
	`2026-12-16T04:${String(minute).padStart(2, "0")}:00.000Z`;
const ms = (minute: number) => Date.parse(at(minute));

/** A model call's line, as pi writes one: long, its stop near its end. */
function call(minute: number, stop: "toolUse" | "stop"): string {
	return JSON.stringify({
		type: "message",
		id: "c60ef6ca",
		parentId: "ce1180aa",
		timestamp: at(minute),
		message: {
			role: "assistant",
			content: [{ type: "text", text: 'it said "stopReason":"toolUse" once' }],
			stopReason: stop,
			timestamp: ms(minute),
			rawStopReason: stop === "stop" ? "end_turn" : "tool_use",
			dropped: [{ type: "thinking_dropped", reason: "x".repeat(900) }],
		},
	});
}

function user(minute: number, text: string): string {
	return JSON.stringify({
		type: "message",
		id: "a",
		parentId: "b",
		timestamp: at(minute),
		message: { role: "user", content: [{ type: "text", text }] },
	});
}

function note(
	minute: number,
	details: Record<string, unknown>,
	customType = "mesh",
): string {
	return JSON.stringify({
		type: "custom_message",
		customType,
		content: "Mesh message",
		details,
		timestamp: at(minute),
	});
}

function marksOf(lines: readonly string[]): LoadMark[] {
	const reader = createLoadLogReader(SESSION);
	return lines.flatMap((line) => reader.line(line).marks);
}

describe("a log's runs", () => {
	it("are the person's, the cell's own or another cell's by what came first", () => {
		const marks = marksOf([
			user(1, "what does the gate check?"),
			call(2, "toolUse"),
			call(3, "stop"),
			user(
				4,
				"[Automated message, no human input: background work is reporting.]",
			),
			call(5, "stop"),
			note(6, {
				messages: [{}],
				glanced: [],
				turn: true,
				why: ["sent to this peer"],
			}),
			call(7, "toolUse"),
			// Steered into the run under way: it starts nothing.
			user(8, "and the lint?"),
			call(9, "stop"),
			call(10, "stop"),
		]);

		expect(marks.filter((mark) => mark.kind !== "handed")).toEqual([
			{ kind: "ran", at: ms(2), by: "person" },
			{ kind: "called", at: ms(2), by: "person" },
			{ kind: "called", at: ms(3), by: "person" },
			{ kind: "ran", at: ms(5), by: "own" },
			{ kind: "called", at: ms(5), by: "own" },
			{ kind: "ran", at: ms(7), by: "others" },
			{ kind: "called", at: ms(7), by: "others" },
			{ kind: "called", at: ms(9), by: "others" },
			{ kind: "ran", at: ms(10), by: "own" },
			{ kind: "called", at: ms(10), by: "own" },
		]);
	});

	it("are not started by a note that asked no run, nor by one heard mid-run", () => {
		const marks = marksOf([
			note(1, {
				messages: [{}],
				glanced: [],
				turn: false,
				why: ["sent to this peer"],
			}),
			call(2, "toolUse"),
			note(3, {
				messages: [{}],
				glanced: [],
				turn: true,
				why: ["sent to this peer"],
			}),
			call(4, "stop"),
			call(5, "stop"),
		]);

		expect(
			marks.flatMap((mark) => (mark.kind === "ran" ? [mark.by] : [])),
		).toEqual(["own", "own"]);
	});

	it("are the cell's own where the note that started one handed nothing over", () => {
		// A hold the cell set itself, over: its note starts a run and holds
		// no message of another cell's.
		const marks = marksOf([
			note(1, { messages: [], glanced: [], turn: true, why: [] }),
			call(2, "stop"),
		]);

		expect(marks).toEqual([
			{ kind: "ran", at: ms(2), by: "own" },
			{ kind: "called", at: ms(2), by: "own" },
		]);
	});
});

describe("a log's notes", () => {
	it("count what was handed in full, awaited, beside the cell's work and glanced", () => {
		const marks = marksOf([
			note(1, {
				messages: [{}, {}, {}],
				glanced: ["a", "b"],
				beside: ["c"],
				turn: true,
				why: [
					"answering this peer's question",
					"from the peer this peer rests blocked on, the hour's turns from WCJQSG spent",
					"sent to this peer",
				],
			}),
			note(2, { messages: [], glanced: ["d"] }, "mesh-glances"),
			JSON.stringify({
				type: "custom",
				customType: SHED,
				data: { shed: ["e", "f"] },
				timestamp: at(3),
			}),
		]);

		expect(marks).toEqual([
			{
				kind: "handed",
				at: ms(1),
				heard: 3,
				awaited: 2,
				beside: 1,
				glanced: 2,
				asked: true,
			},
			{
				kind: "handed",
				at: ms(2),
				heard: 0,
				awaited: 0,
				beside: 0,
				glanced: 1,
				asked: false,
			},
			{ kind: "shed", at: ms(3), shed: 2 },
		]);
	});

	it("pass over a line cut off mid-write and one that says nothing of load", () => {
		expect(
			marksOf([
				'{"type":"custom_message","customType":"mesh","details":{"mess',
				'{"type":"custom","customType":"standing","data":{}}',
				"",
			]),
		).toEqual([]);
	});
});

describe("the cell a line counts to", () => {
	it("is the session's own address until a quest is loaded, then the quest's", () => {
		const reader = createLoadLogReader(SESSION);
		const loaded = (questId: string | null) =>
			JSON.stringify({
				type: "custom",
				customType: "quest-workflow",
				data: { questId },
				timestamp: at(1),
			});

		expect(reader.line(call(1, "stop")).cell).toBe(sessionAddress(SESSION));
		expect(sessionAddress(SESSION)).toBe("24CAD72D");
		expect(reader.line(loaded("QEST-20261216-70MAM0")).cell).toBe("70MAM0");
		expect(reader.line(call(2, "stop")).cell).toBe("70MAM0");
		expect(reader.line(loaded(null)).cell).toBe("24CAD72D");
	});
});
