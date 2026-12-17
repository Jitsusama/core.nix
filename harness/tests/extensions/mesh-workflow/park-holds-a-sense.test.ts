/**
 * The idle clock parks no session on a worker machine that holds a
 * sense that moves while what it watches is open: its node wakes a
 * parked session there at each move, and each such wake is a turn
 * nothing asked for. A sense that moves only as a change ends wakes
 * it once, for the word it rests on, so it holds no park. Its
 * person's own Park, and any park off a worker machine, goes as
 * before.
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

/** A sense that moves only as its change is merged or closed. */
const ENDS: Sense = {
	id: "sense@2026-12-09T17:05:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:05:00.000Z",
	said: "changes/git.example/jsama/tern/14 on=state state=merged,closed",
};

/** A log that keeps `senses`, so the session's presence holds them. */
const sensing = (...senses: Sense[]) => [
	{
		type: "custom",
		customType: SENSES_KEPT,
		data: sensesToKeep(senses, "elsewhere"),
	},
];

const SENSING = sensing(SAID);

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
	it("is refused where the idle clock asks it on a worker machine, naming the sense, and goes where its person asks", async () => {
		const emit = await started(SENSING);

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${SAID.said}), and parked on a worker machine each move of what it senses would wake it for a turn`,
		]);
		expect(refusals(emit), "its person's Park, or off one").toEqual([]);
	});

	it("goes on a worker machine where it holds none", async () => {
		const emit = await started();

		expect(refusals(emit, { clockOnWorker: true })).toEqual([]);
	});

	it("goes on a worker machine where each sense it holds moves only as a change ends", async () => {
		const emit = await started(sensing(ENDS));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([]);
	});

	it("is refused for the one sense of several that moves while its change is open", async () => {
		const emit = await started(sensing(ENDS, SAID));

		expect(refusals(emit, { clockOnWorker: true })).toEqual([
			`it holds a sense (${SAID.said}), and parked on a worker machine each move of what it senses would wake it for a turn`,
		]);
	});
});
