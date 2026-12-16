/**
 * The idle clock parks no session on a worker machine that holds a
 * sense: a parked session there comes back only for what its node
 * wakes it for, and on 16 December a question, an answer and a job's
 * report were shown to reach one while word of a sense was not yet
 * (KP0L6A's second term). Its person's own Park, and any park off a
 * worker machine, goes as before.
 */
import { describe, expect, it, vi } from "vitest";
import { PARK_ASK } from "../../../lib/internal/session/park.ts";
import type { Sense } from "../../../lib/mesh/sense.ts";
import { SENSES_KEPT, sensesToKeep } from "../../../lib/mesh/senses-kept.ts";
import { noNode, session, startSession } from "./support/mesh.ts";

/** A sense the session said before this start. */
const SAID: Sense = {
	id: "sense@2026-12-09T17:00:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:00:00.000Z",
	said: "changes/git.example/jsama/tern/12 on=state",
};

/** A log that keeps {@link SAID}, so the session's presence holds it. */
const SENSING = [
	{
		type: "custom",
		customType: SENSES_KEPT,
		data: sensesToKeep([SAID], "elsewhere"),
	},
];

/** What a park asked now is refused for. */
const refusals = (
	emit: (channel: string, data: unknown) => void,
	more: object = {},
) => {
	const ask = { session, refusals: [] as string[], ...more };
	emit(PARK_ASK, ask);
	return ask.refusals;
};

/**
 * A session started on `branch`, once it has read what it missed: a
 * start counts as hearing, which refuses a park by itself.
 */
async function started(branch: unknown[] = []) {
	const { emit } = await startSession(noNode(), {}, branch);
	await vi.waitFor(() => expect(refusals(emit)).toEqual([]));
	return emit;
}

describe("a park asked of a session that holds a sense", () => {
	it("is refused where the idle clock asks it on a worker machine, naming the sense", async () => {
		const emit = await started(SENSING);

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${SAID.said}), and nothing yet shows word of one would wake it parked on a worker machine`,
		]);
	});

	it("goes where its person asks it, or off a worker machine", async () => {
		const emit = await started(SENSING);

		expect(refusals(emit)).toEqual([]);
	});

	it("goes on a worker machine where it holds none", async () => {
		const emit = await started();

		expect(refusals(emit, { clockOnWorker: true })).toEqual([]);
	});
});
