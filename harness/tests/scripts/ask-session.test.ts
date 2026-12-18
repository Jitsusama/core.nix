import { describe, expect, it } from "vitest";
import { ANSWERED_A_LOOK, ASKING_FROM_OUTSIDE } from "../../lib/mesh/steer.ts";
import {
	eventOf,
	FROM_OUTSIDE,
	LOOK_ANSWERED,
	type LogEvent,
	sessionReader,
} from "../../scripts/ask-session.ts";

const HOUR = 60 * 60 * 1000;
const START = Date.parse("2026-12-10T12:00:00Z");

/** A run's last reply, said `hours` after the start. */
function reply(hours: number, text: string): LogEvent {
	return { is: "reply", at: START + hours * HOUR, ended: text, calls: [] };
}

/** A line he typed: its mark, then the message. */
function typed(hours: number, text: string): LogEvent[] {
	return [
		{ is: "typed", chars: text.length },
		{ is: "said", at: START + hours * HOUR, text },
	];
}

/** A tool's call and its answer. */
function called(
	hours: number,
	name: string,
	args: Record<string, unknown>,
	text: string,
): LogEvent[] {
	const id = `call-${hours}-${name}`;
	const at = START + hours * HOUR;
	return [
		{ is: "reply", at, calls: [{ id, name, arguments: args }] },
		{ is: "result", at, call: id, text, failed: false },
	];
}

/** What a session's events read as, an hour after the last of them. */
function read(events: readonly LogEvent[], hoursOn = 100) {
	const reader = sessionReader("session");
	for (const event of events) reader.take(event);
	return reader.end(START + hoursOn * HOUR);
}
describe("sessionReader", () => {
	it("counts an ask said again before he wrote once, answered by his line", () => {
		const { asks, lines } = read([
			reply(
				0,
				"Done with the first part.\n\nNeeds you: which of the two homes it gets.",
			),
			reply(1, "Still the same.\n\nNeeds you: which of the two homes it gets."),
			...typed(2, "the first"),
		]);
		expect(asks).toHaveLength(1);
		expect(asks[0]).toMatchObject({
			how: "needs-you",
			outcome: "answered",
			kind: "choice",
			restated: 1,
		});
		expect(lines).toBe(1);
	});

	it("reads his line sending it back, and counts the line", () => {
		const { asks, sentBack } = read([
			reply(0, "Needs you: shall I carry on with the second part."),
			...typed(1, "why are you asking me, figure it out"),
		]);
		expect(asks[0]?.outcome).toBe("yours-to-settle");
		expect(sentBack).toHaveLength(1);
	});

	it("reads an ask the session ended itself as taken back", () => {
		const { asks } = read([
			reply(0, "Needs you: shall I carry on with the second part."),
			reply(1, "A peer answered it.\n\nNeeds you: nothing"),
		]);
		expect(asks[0]?.outcome).toBe("taken-back");
	});

	it("reads an ask taken back by its own line's reason", () => {
		const outcomes = (nothing: string) =>
			read([
				reply(0, "Needs you: may I post the reply in your name."),
				reply(1, nothing),
			]).asks.map((ask) => ask.outcome);
		expect(
			outcomes(
				"Needs you: nothing, carried to another machine and asked again there",
			),
		).toEqual(["carried"]);
		expect(
			outcomes("Needs you: nothing, the write was approved and it is posted."),
		).toEqual(["answered"]);
	});

	it("ends a blocked run's ask when a later run says nothing is left", () => {
		const { asks } = read([
			reply(0, "Blocked: the sign-in only you can do."),
			reply(1, "Done: the token came from the keyring after all."),
		]);
		expect(asks[0]).toMatchObject({ how: "blocked", outcome: "taken-back" });
	});

	it("reads a question a run closed on as its own kind", () => {
		const { asks } = read([
			reply(0, "That part is in.\n\nShall I go on with the rest?"),
			...typed(1, "explain what the rest is"),
		]);
		expect(asks[0]).toMatchObject({
			how: "closing",
			outcome: "not-understood",
		});
	});

	it("tells an ask a day old with no word of his from one still open", () => {
		const events = [reply(0, "Needs you: which of the two homes it gets.")];
		expect(read(events, 25).asks[0]?.outcome).toBe("unanswered");
		expect(read(events, 2).asks[0]?.outcome).toBe("open");
	});

	it("reads no line of his where a program sent the message", () => {
		const { asks, lines } = read([
			reply(0, "Needs you: which of the two homes it gets."),
			{ is: "said", at: START + HOUR, text: "a peer's words" },
			...typed(2, "[Automated message, no human input: a job reports.] done"),
			...typed(3, "No person typed this brief; a cell did."),
		]);
		expect(lines).toBe(0);
		expect(asks[0]?.outcome).toBe("unanswered");
	});

	it("reads a line framed as his from outside the window", () => {
		const { asks } = read([
			reply(0, "Needs you: which of the two homes it gets."),
			{
				is: "said",
				at: START + HOUR,
				text: `[The person${FROM_OUTSIDE}: answer it.]\n\nthe first`,
			},
		]);
		expect(asks[0]?.outcome).toBe("answered");
	});

	it("counts an ask said again at a landing, and raises none for it", () => {
		const again: LogEvent = { is: "said-again", at: START + HOUR };
		const landed = read([
			reply(0, "Needs you: may I merge the change."),
			again,
		]);
		expect(landed.saidAgain).toEqual([START + HOUR]);
		expect(landed.asks).toHaveLength(1);
	});

	it("leaves out an ask the harness sent back to be settled first", () => {
		const held: LogEvent = { is: "held-first", at: START };
		const settled = read([
			reply(0, "Needs you: may I merge the change."),
			held,
			reply(0.1, "Merged; a revert undoes it."),
		]);
		expect(settled.asks).toHaveLength(0);
		expect(settled.heldFirst).toMatchObject([
			{
				said: "may I merge the change.",
				next: "went-on",
				ended: "Merged; a revert undoes it.",
			},
		]);
		const his = read([
			reply(0, "Needs you: may I deploy."),
			held,
			reply(0.1, "Needs you: a release to production: may I deploy."),
			...typed(1, "yes"),
		]);
		expect(his.asks.map((ask) => ask.outcome)).toEqual(["bare-yes"]);
		expect(his.heldFirst.map((held) => held.next)).toEqual(["asked-again"]);
		const unanswered = read([reply(0, "Needs you: may I deploy."), held]);
		expect(unanswered.heldFirst.map((one) => one.next)).toEqual(["open"]);
		expect(
			eventOf({
				type: "custom",
				customType: "away-settle-first",
				timestamp: "2026-12-10T12:00:00Z",
			}),
		).toEqual(held);
	});

	it("reads a held ask's words from its entry where none stands", () => {
		const held = eventOf({
			type: "custom",
			customType: "away-settle-first",
			timestamp: "2026-12-10T12:00:00Z",
			data: { asked: "may I close the old sessions." },
		});
		expect(held).toEqual({
			is: "held-first",
			at: START,
			asked: "may I close the old sessions.",
		});
		const { asks, heldFirst } = read([
			...(held ? [held] : []),
			reply(0.1, "Needs you: nothing"),
		]);
		expect(asks).toHaveLength(0);
		expect(heldFirst).toMatchObject([
			{
				said: "may I close the old sessions.",
				kind: "go-ahead",
				next: "went-on",
			},
		]);
	});

	it("reads only his own words in a framed line, never the frame's", () => {
		const ask = reply(0, "Needs you: shall I carry on with the second part.");
		const outside = read([
			ask,
			{
				is: "said",
				at: START + HOUR,
				text: `[The person${FROM_OUTSIDE}: explain it first, then do it.]\n\nyes`,
			},
		]);
		expect(outside.asks[0]?.outcome).toBe("bare-yes");
		const look = read([
			ask,
			{
				is: "said",
				at: START + HOUR,
				text: `[The person${LOOK_ANSWERED}, "A". It asked: explain? They answered in their own words: "why are you asking me". Act on it.]`,
			},
		]);
		expect(look.asks[0]?.outcome).toBe("yours-to-settle");
	});

	it("reads a look with choices as an ask, answered by his pick", () => {
		const look = {
			kind: "file",
			target: "/notes/verdict.md",
			title: "The verdict",
			choices: ["Keep It", "Drop It"],
		};
		const { asks } = read([
			...called(
				0,
				"show_person",
				look,
				"On the person's look list: The verdict.",
			),
			{
				is: "picked",
				at: START + HOUR,
				text: 'The person picked "Drop It" on the look "The verdict" (/notes/verdict.md).',
			},
		]);
		expect(asks).toHaveLength(1);
		expect(asks[0]).toMatchObject({ how: "look", outcome: "answered" });
	});

	it("reads no ask in a look that offers no choice, or one refused", () => {
		const { asks } = read([
			...called(
				0,
				"show_person",
				{ target: "/a.md", title: "A" },
				"On the list.",
			),
			...called(
				1,
				"show_person",
				{ target: "/b.md", title: "B", choices: ["Yes", "No"] },
				"\u2298 Nothing was added. A look's matters is at most 200 characters.",
			),
		]);
		expect(asks).toEqual([]);
	});

	it("reads a look withdrawn before he said anything as taken back", () => {
		const look = { target: "/a.md", title: "A", choices: ["Yes", "No"] };
		const { asks } = read([
			...called(0, "show_person", look, "On the person's look list: A."),
			...called(1, "show_person", { ...look, withdraw: true }, "Taken back."),
		]);
		expect(asks[0]?.outcome).toBe("taken-back");
	});

	it("reads a to-do settled after he wrote as answered", () => {
		const { asks } = read([
			...called(
				0,
				"mesh_wait",
				{
					id: "sign-in",
					title: "Sign in to the registry",
					why: "Only you can",
				},
				"Kept sign-in as waiting on the person.",
			),
			...typed(1, "done"),
			...called(2, "mesh_wait", { id: "sign-in", done: true }, "Settled."),
		]);
		expect(asks[0]).toMatchObject({
			how: "to-do",
			outcome: "answered",
			kind: "access",
		});
	});

	it("reads a panel's answer, and no ask where he was away", () => {
		const questions = { questions: [{ prompt: "Which of the two homes?" }] };
		const { asks } = read([
			...called(0, "ask", questions, "Home: 1. The first"),
			...called(1, "ask", questions, "The user is away, so nothing was asked."),
			...called(
				2,
				"ask",
				questions,
				"Nothing was decided: take no recommendation.",
			),
			...called(
				3,
				"ask",
				questions,
				"Cleared by the person: no yes and no no. Nothing was decided.",
			),
		]);
		expect(asks.map((ask) => ask.outcome)).toEqual([
			"answered",
			"unanswered",
			"unanswered",
		]);
	});

	it("counts nothing from before the span, and keeps its marks in step", () => {
		const reader = sessionReader("session", START + 2 * HOUR);
		for (const event of [
			reply(0, "Needs you: which of the two homes it gets."),
			...typed(1, "the first"),
			reply(3, "Needs you: which of the two homes it gets."),
			{ is: "said", at: START + 4 * HOUR, text: "the first" } as const,
		]) {
			reader.take(event);
		}
		const { asks, lines } = reader.end(START + 5 * HOUR);
		expect(asks).toHaveLength(1);
		expect(lines).toBe(0);
	});
});

describe("eventOf", () => {
	it("reads a run's last reply and the calls that put something before him", () => {
		const event = eventOf({
			type: "message",
			timestamp: "2026-12-10T12:00:00Z",
			message: {
				role: "assistant",
				stopReason: "stop",
				content: [
					{ type: "text", text: "Needs you: a choice." },
					{ type: "toolCall", id: "a", name: "bash", arguments: {} },
					{
						type: "toolCall",
						id: "b",
						name: "ask",
						arguments: { questions: [] },
					},
				],
			},
		});
		expect(event).toEqual({
			is: "reply",
			at: START,
			ended: "Needs you: a choice.",
			calls: [{ id: "b", name: "ask", arguments: { questions: [] } }],
		});
	});

	it("reads a typed mark, and nothing in an entry of another kind", () => {
		expect(
			eventOf({
				type: "custom",
				customType: "harness-typed",
				data: { chars: 9 },
			}),
		).toEqual({ is: "typed", chars: 9 });
		expect(eventOf({ type: "custom", customType: "standing" })).toBeUndefined();
	});
});
describe("the frames it reads as his", () => {
	it("are the ones the mesh writes", () => {
		expect(FROM_OUTSIDE).toBe(ASKING_FROM_OUTSIDE);
		expect(LOOK_ANSWERED).toBe(ANSWERED_A_LOOK);
	});
});
