/**
 * A session takes the models its seed says the person named only
 * where its node says a person is behind its start. A seed is whoever
 * started pi's to write, and a model gate is a gate on their money.
 */

import { describe, expect, it } from "vitest";
import { KEPT_SEED } from "../../../../lib/internal/quest/sessions/kept-seed.ts";
import {
	namesStartCarried,
	seedsLogOf,
} from "../../../../lib/internal/session/person-behind.ts";
import type { BehindSaid } from "../../../../lib/mesh/started-own.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { TYPED_IN } from "../../../support/fake-pi.ts";

const AT = 1_797_000_000_000;
const NAMED = [{ model: "gemini", at: AT }];

/** A session reached by a node, which a start's word is asked of. */
const NODE = { [WORKER_SOCKET_VARIABLE]: "/run/worker.sock" };

/** They asked the start themselves, as a node says it. */
const THEIRS: BehindSaid = {
	who: { at: AT + 40, words: "a".repeat(64), from: "skiff" },
};

/** The cell that asked the start said they were behind it. */
const A_CELLS: BehindSaid = {
	who: { cell: "CELL42", at: AT + 40, from: "skiff" },
};

/** The ways a node names nobody behind a start, each by what it says. */
const NOBODY: readonly (readonly [string, BehindSaid])[] = [
	["nobody is behind its start", { none: "nobody" }],
	["its start has no person", { none: "unattended" }],
	["its start is still going", { none: "going" }],
	["nothing that reads", { none: "silent", why: "no answer" }],
];

/** A session of its own, so no case reads what another's node said. */
let sessions = 0;
function session(
	more: readonly unknown[] = [],
	seed: object = { persons_model: NAMED },
) {
	sessions += 1;
	// What a node said is kept for the process, so each case starts with none.
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const id = `names-carried-${sessions}`;
	const kept = {
		type: "custom",
		customType: KEPT_SEED,
		data: {
			session: id,
			seed: JSON.stringify({ v: 1, words: "tea", ...seed }),
		},
	};
	const ref = { sessionManager: { getSessionId: () => id } };
	return {
		ref: ref as unknown as Parameters<typeof namesStartCarried>[0],
		log: { entries: [kept, ...more], id },
	};
}

describe("the models a session's seed says the person named", () => {
	it.each([
		["they asked its start themselves", THEIRS],
		["the cell that asked said they were behind it", A_CELLS],
	])("are taken where its node says %s", async (_, said) => {
		const { ref, log } = session();

		expect(
			await namesStartCarried(ref, log, { env: NODE, ask: async () => said }),
		).toEqual(NAMED);
	});

	it.each(NOBODY)("are none where its node says %s", async (_, said) => {
		const { ref, log } = session();

		expect(
			await namesStartCarried(ref, log, { env: NODE, ask: async () => said }),
		).toEqual([]);
	});

	it("are none where its node can't be asked", async () => {
		const { ref, log } = session();

		expect(
			await namesStartCarried(ref, log, {
				env: NODE,
				ask: async () => {
					throw new Error("no socket there");
				},
			}),
		).toEqual([]);
	});

	it("are none where there is no node to ask", async () => {
		const { ref, log } = session();

		expect(await namesStartCarried(ref, log, { env: {} })).toEqual([]);
	});

	// A line in the log speaks for the session, not for the start its
	// seed came with: whoever writes the log could write both.
	it("are none on a line of theirs in its log alone", async () => {
		const { ref, log } = session(TYPED_IN);

		expect(
			await namesStartCarried(ref, log, {
				env: NODE,
				ask: async () => ({ none: "nobody" }),
			}),
		).toEqual([]);
		expect(await namesStartCarried(ref, log, { env: {} })).toEqual([]);
	});

	it("are none in a session that runs for another's", async () => {
		const { ref, log } = session();

		expect(
			await namesStartCarried(ref, log, {
				env: { ...NODE, SUBAGENT_RUN_ID: "fleet-1" },
				ask: async () => THEIRS,
			}),
		).toEqual([]);
	});

	// A fleet's own callers hand its tool a context with no session
	// manager, and eleven of their cases threw on one read unasked.
	it.each([
		["no session manager", {}],
		["a session manager that reads no log", { sessionManager: {} }],
	])("are none from a context with %s", async (_, context) => {
		const log = seedsLogOf(context);

		expect(log).toBeUndefined();
		expect(
			await namesStartCarried(session().ref, log, {
				env: NODE,
				ask: async () => THEIRS,
			}),
		).toEqual([]);
	});

	it("ask no node where the seed names no model", async () => {
		const { ref, log } = session([], {});
		let asked = 0;

		const named = await namesStartCarried(ref, log, {
			env: NODE,
			ask: async () => {
				asked += 1;
				return THEIRS;
			},
		});

		expect(named).toEqual([]);
		expect(asked).toBe(0);
	});
});
