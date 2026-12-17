/**
 * What the mesh hands its session is said on the session's bus, whole,
 * whether or not it starts a turn: pi tells an extension of a message
 * only where a run reads it, and a note put in at rest is told to none.
 */

import { describe, expect, it, vi } from "vitest";
import {
	fromElsewhere,
	judging,
	notYours,
	startSession,
} from "./support/mesh.ts";

const HANDED = "agentic-harness.pi/mesh/handed";

describe("what the mesh hands its session", () => {
	it("is said on the bus where it starts no turn, as a finding put to a resting peer", async () => {
		const { sent, emitted } = await startSession({}, { isIdle: () => true });

		const need = fromElsewhere({
			intent: "finding",
			to: ["@7M6JKG"],
			text: "the tide table for December is wrong",
		});
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(sent[0]?.options).toEqual({ triggerTurn: false });
		expect(emitted.filter(([channel]) => channel === HANDED)).toEqual([
			[HANDED, { messages: [need] }],
		]);
	});

	it("is said on the bus where it starts a turn too, once", async () => {
		const { sent, emitted } = await startSession({}, { isIdle: () => true });

		const asked = fromElsewhere({
			intent: "question",
			to: ["@7M6JKG"],
			text: "why?",
		});
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(emitted.filter(([channel]) => channel === HANDED)).toEqual([
			[HANDED, { messages: [asked] }],
		]);
	});

	it("is said whole for another peer's own business, which reaches the model as one line", async () => {
		const { entries, emitted } = await startSession({}, judging(notYours));

		const news = fromElsewhere({ text: "merging core.nix#330 now" });
		await vi.waitFor(() => expect(entries.length).toBeGreaterThan(0));

		expect(emitted.filter(([channel]) => channel === HANDED)).toEqual([
			[HANDED, { messages: [news] }],
		]);
	});
});
