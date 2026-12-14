/**
 * A spawn's start says the person is behind its asker only where that
 * is the asker's own to say, as a sprout's does: a session they are
 * behind by its starter's word says nothing, so the word goes one
 * start and no further.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { startSaying } from "../../../../extensions/quest-workflow/verbs/spawn-behind.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

const AT = 1_796_763_809_000;
const START = { machine: "osprey", command: ["pi"] };

/** A session of its own with an empty log, so no case reads another's. */
let sessions = 0;
const session = () => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const id = `spawn-hands-on-${sessions}`;
	return {
		sessionManager: { getSessionId: () => id, getEntries: () => [] },
	} as unknown as Parameters<typeof startSaying>[0];
};

/** What a spawn asks a node where the asker's node says `more` of its start. */
async function asked(more: object) {
	await node(() => [
		JSON.stringify({
			Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT, ...more } },
		}),
	]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
	const starts: object[] = [];
	await startSaying(session(), async (start) => {
		starts.push(start);
		return { ok: false, reason: "refused" };
	})(START);
	return starts;
}

describe("a spawn asking a start", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	const of = { address: "CELL42", at: AT, words: "a".repeat(64), joined: 1 };

	it("says nothing of who is behind it where only its starter's word says so", async () => {
		const starts = await asked({ asked_of: of, behind: true });

		expect(starts).toEqual([START]);
	});

	it("says the person is behind it where they asked its start themselves", async () => {
		const starts = await asked({
			asked: { by: "person", at: AT, words: of.words, from: "home" },
		});

		expect(starts).toEqual([{ ...START, behind: true }]);
	});
});
