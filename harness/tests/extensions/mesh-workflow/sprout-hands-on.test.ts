/**
 * A session says the person is behind it, with a start it asks, only
 * where that is its own to say: its log holds a line of theirs, or
 * they asked its start themselves. One the person is behind by its
 * starter's word says nothing, so the word goes one start and no
 * further. A strict session says nothing whoever asked its start: it
 * is the kind that reads a stranger's text.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { seatOf } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { TYPED_IN } from "../../support/fake-pi.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

const HASH = "a".repeat(64);
const AT = 1_796_763_809_000;

/** How the hold that asked stood, as the node that counted it read it. */
const of = { address: "CELL42", at: AT, words: HASH, joined: 1 };

/** What a node answers of this session's start, saying `more` of it. */
const started = (more: object) =>
	JSON.stringify({
		Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT + 40, ...more } },
	});

/** A session of its own whose log holds `entries`, so no case reads another's. */
let sessions = 0;
const session = (entries: readonly unknown[] = []) => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const id = `hands-on-${sessions}`;
	return {
		sessionManager: { getSessionId: () => id, getEntries: () => entries },
	} as unknown as Parameters<typeof seatOf>[0];
};

/** Point a session at a node that says `more` of its start. */
async function nodeSaying(more: object) {
	const heard = await node(() => [started(more)]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
	return heard;
}

/** The seat of a session whose node says `more` of its start. */
async function seatSaid(more: object) {
	await nodeSaying(more);
	return seatOf(session(), "call-1");
}

/** They asked the start themselves, as a node says it. */
const THEIRS = { asked: { by: "person", at: AT, words: HASH, from: "home" } };

/** A start another session asked on its word alone, which says nobody is behind it. */
const A_STARTERS = { asked_of: of, behind: true };

describe("a session asking a start", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	// The person tells one session to review a change, it starts a
	// second to make the review, and the second starts a third: no
	// line of theirs stands within one start of the third.
	it("says nothing of who is behind it where only its starter's word says so", async () => {
		const seat = await seatSaid({ asked_of: of, behind: true });

		expect(seat).not.toHaveProperty("behind");
	});

	it("says nothing where a cell asked its start for a line the person typed there", async () => {
		const seat = await seatSaid({
			asked_of: of,
			typed: {
				line: "b".repeat(64),
				at: AT - 5_000,
				changes: ["acme/world#281"],
			},
		});

		expect(seat).not.toHaveProperty("behind");
	});

	it("says the person is behind it where they asked its start themselves", async () => {
		const seat = await seatSaid({
			asked: { by: "person", at: AT, words: HASH, from: "home" },
		});

		expect(seat).toMatchObject({ behind: true });
	});

	it("says nothing from a strict session, though they asked its start themselves", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");

		const seat = await seatSaid({
			asked: { by: "person", at: AT, words: HASH, from: "home" },
		});

		expect(seat).not.toHaveProperty("behind");
	});

	// The node says nothing of the person here, so the line in the log
	// is the one road, and the case after shows it is a road.
	it("says nothing from a strict session whose log holds a line of theirs", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");
		await nodeSaying(A_STARTERS);

		const seat = await seatOf(session(TYPED_IN), "call-1");

		expect(seat).not.toHaveProperty("behind");
	});

	it("says it from the same session where it does not run strict", async () => {
		await nodeSaying(A_STARTERS);

		const seat = await seatOf(session(TYPED_IN), "call-1");

		expect(seat).toMatchObject({ behind: true });
	});

	it("asks no node from a strict session, and says it sits strict", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");
		const heard = await nodeSaying(THEIRS);

		const seat = await seatOf(session(), "call-1");

		expect(heard.connections).toHaveLength(0);
		expect(seat).toMatchObject({ worker: true, strict: true });
		expect(seat).not.toHaveProperty("behind");
	});

	it("says it from a session whose commands run in the fence", async () => {
		vi.stubEnv("PI_SANDBOX", "fence");

		const seat = await seatSaid({
			asked: { by: "person", at: AT, words: HASH, from: "home" },
		});

		expect(seat).toMatchObject({ behind: true });
	});
});
