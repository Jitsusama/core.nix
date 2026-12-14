/**
 * A spawn's start says the person is behind its asker only where that
 * is the asker's own to say, as a sprout's does: a session they are
 * behind by its starter's word says nothing, so the word goes one
 * start and no further. A start asked strict says nothing either.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { startSaying } from "../../../../extensions/quest-workflow/verbs/spawn-behind.ts";
import { heldWords } from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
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

/**
 * What a spawn asks a node for `start` where the asker's node says
 * `more` of the asker's own start, and how often that node was asked
 * who started the asker.
 */
async function asked(more: object, start: object = START) {
	const heard = await node(() => [
		JSON.stringify({
			Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT, ...more } },
		}),
	]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
	// A subagent's shell names its run, and nobody is behind one.
	vi.stubEnv("SUBAGENT_RUN_ID", "");
	const starts: object[] = [];
	await startSaying(session(), async (asking) => {
		starts.push(asking);
		return { ok: false, reason: "refused" };
	})(start as typeof START);
	return { starts, asks: heard.connections.length };
}

describe("a spawn asking a start", () => {
	useStandInNode();
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	const of = { address: "CELL42", at: AT, words: "a".repeat(64), joined: 1 };
	const theirs = {
		asked: { by: "person", at: AT, words: of.words, from: "home" },
	};

	it("says nothing of who is behind it where only its starter's word says so", async () => {
		const { starts, asks } = await asked({ asked_of: of, behind: true });

		expect(starts).toEqual([START]);
		// Its node was asked, so the word was read and left unsaid.
		expect(asks).toBe(1);
	});

	it("says the person is behind it where they asked its start themselves", async () => {
		const { starts } = await asked(theirs);

		expect(starts).toEqual([{ ...START, behind: true }]);
	});

	// A strict session is the kind started for work that reads a
	// stranger's text: it posts by the person's list alone.
	it("says nothing of who is behind it of a start asked strict", async () => {
		const strict = { ...START, fence: { kind: "strict", from: "spawn" } };

		const { starts } = await asked(theirs, strict);

		expect(starts).toEqual([strict]);
	});

	// A strict session's spawn that names no fence claims none, and its
	// start still hands the session it starts the strict sandbox.
	it("says nothing of who is behind it of a start handed the strict sandbox", async () => {
		const command = heldWords("pi", "QEST-1", undefined, undefined, "strict");
		const handed = { ...START, command };

		const { starts } = await asked(theirs, handed);

		expect(starts).toEqual([handed]);
	});

	it("says it of a start asked in the agent fence", async () => {
		const fenced = { ...START, fence: { kind: "fence", from: "spawn" } };

		const { starts } = await asked(theirs, fenced);

		expect(starts).toEqual([{ ...fenced, behind: true }]);
	});
});
