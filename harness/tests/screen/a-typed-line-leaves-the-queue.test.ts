/**
 * A line typed into a run, in real pi: the entry its leaving the queue
 * writes.
 *
 * `extensions/observability-workflow/queued.ts` hears pi's queue
 * through pi's own session, which pi hands no extension, and tells an
 * emptying by the person's key from one a program's stop made. Only
 * real pi shows that it finds that session, that pi's window empties
 * the queue on those roads, and that the line is back in the editor
 * after. Here pi's own editor, keys and queue carry each line: one
 * handed to the run, one drawn back by the key that brings queued
 * lines back to edit, one a program's stop of the run took, and two
 * of which the first is handed and the second drawn back.
 */

import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai";
import type {
	AgentToolResult,
	ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { Type } from "@sinclair/typebox";
import { afterEach, describe, expect, it, vi } from "vitest";
import observabilityWorkflow from "../../extensions/observability-workflow/index.ts";
import { LEFT_ENTRY } from "../../extensions/observability-workflow/queued.ts";
import { stopRunAs } from "../../lib/internal/session/run-stopper.ts";
import { bootPi, type PiSession, screenUntil } from "./pi-session.ts";

vi.setConfig({ testTimeout: 30_000 });

/** The line the person types into the run. */
const TYPED = "MARK-typed what am I saving?";

/** A second line typed behind it. */
const SECOND = "MARK-second and where?";

let pi: PiSession | undefined;
/** How many held calls have started. */
let started = 0;
/** Ends the held call under way. */
let finish: () => void = () => {};

/** A tool whose call runs until the test ends it, so a typed line waits on it. */
function heldTool(given: ExtensionAPI): void {
	given.registerTool({
		name: "held",
		label: "held",
		description: "Runs until it is told to stop.",
		parameters: Type.Object({}),
		execute: (_toolCallId, _params, signal) => {
			started += 1;
			return new Promise<AgentToolResult<undefined>>((resolve) => {
				const done = () =>
					resolve({
						content: [{ type: "text", text: "held done" }],
						details: undefined,
					});
				finish = done;
				signal?.addEventListener("abort", done, { once: true });
			});
		},
	});
}

/** Boots pi with a run under way on a held call, and `held` more of them to follow. */
async function working(held = 0): Promise<PiSession> {
	vi.spyOn(console, "error").mockImplementation(() => {});
	const session = await bootPi({
		extensions: [observabilityWorkflow, heldTool],
	});
	pi = session;
	session.faux.setResponses([
		...Array.from({ length: held + 1 }, () =>
			fauxAssistantMessage(fauxToolCall("held", {})),
		),
		fauxAssistantMessage("MARK-reply"),
	]);
	await session.prompt("start the held thing");
	await screenUntil("the held call to start", () => started === 1);
	return session;
}

/** Types `lines` into the run, and waits until pi holds each queued. */
async function typeIntoRun(session: PiSession, ...lines: string[]) {
	for (const line of lines) await session.prompt(line);
	await screenUntil(
		"pi to hold what was typed",
		() => session.runtime.session.getSteeringMessages().length === lines.length,
	);
}

/** What the log says of typed lines leaving the queue, in order. */
function left(session: PiSession): Record<string, unknown>[] {
	return session.runtime.session.sessionManager
		.getEntries()
		.flatMap((entry) =>
			entry.type === "custom" && entry.customType === LEFT_ENTRY
				? [entry.data as Record<string, unknown>]
				: [],
		);
}

afterEach(async () => {
	finish();
	await pi?.stop();
	pi = undefined;
	started = 0;
	vi.restoreAllMocks();
});

describe("a line typed into a run, as it leaves pi's queue", () => {
	it("is handed to the run: one entry, with its length and no word of it", async () => {
		const session = await working();
		await typeIntoRun(session, TYPED);
		finish();
		await screenUntil("the entry", () => left(session).length > 0);

		expect(left(session)).toEqual([
			expect.objectContaining({
				ref: expect.stringMatching(/^[0-9a-f]{64}$/),
				chars: TYPED.length,
				queued: "steer",
				how: "handed",
			}),
		]);
		expect(JSON.stringify(left(session))).not.toContain("MARK-typed");
	});

	it("is drawn back by the key that brings queued lines back to edit, and stands in the editor", async () => {
		const session = await working();
		await typeIntoRun(session, TYPED);
		await session.key("alt+up");
		await screenUntil("the entry", () => left(session).length > 0);

		expect(left(session)).toEqual([
			expect.objectContaining({ chars: TYPED.length, how: "drawn-back" }),
		]);
		expect(session.editorText()).toContain(TYPED);
	});

	it("is dropped by a program's stop of the run, which is named with its reason", async () => {
		const session = await working();
		await typeIntoRun(session, TYPED);
		stopRunAs(
			session.ctx(),
			"rollover-workflow",
			"the session was rolled away from",
		);
		await screenUntil("the entry", () => left(session).length > 0);

		expect(left(session)).toEqual([
			expect.objectContaining({
				chars: TYPED.length,
				how: "dropped",
				by: "rollover-workflow",
				why: "the session was rolled away from",
			}),
		]);
		expect(session.editorText(), "pi put it in the editor, unsent").toContain(
			TYPED,
		);
	});

	it("ends in one entry each of two: the first handed, the second drawn back", async () => {
		const session = await working(1);
		session.runtime.session.setSteeringMode("one-at-a-time");
		await typeIntoRun(session, TYPED, SECOND);
		finish();
		await screenUntil("the second held call", () => started === 2);
		await session.key("alt+up");
		await screenUntil("both entries", () => left(session).length > 1);

		expect(left(session)).toEqual([
			expect.objectContaining({ chars: TYPED.length, how: "handed" }),
			expect.objectContaining({ chars: SECOND.length, how: "drawn-back" }),
		]);
		expect(session.editorText()).toContain(SECOND);
	});
});
