/**
 * Whether a person is behind a session: by a line of theirs in its
 * log, or by its node's word that they asked its start.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import {
	personBehind,
	personSpokeIn,
} from "../../../../lib/internal/session/person-behind.ts";
import type { PersonAsked } from "../../../../lib/mesh/started-own.ts";

/** A log entry holding `text` as a user's. */
const said = (text: string) => ({
	type: "message",
	timestamp: "2026-12-14T04:19:46.000Z",
	message: { role: "user", content: text },
});

/** A session of its own, so no case reads what another kept. */
let sessions = 0;
const session = () => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	return { sessionManager: { getSessionId: () => `session-${sessions}` } };
};

const NODE = { MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock" };
const ASKED: PersonAsked = { at: 1, words: "c".repeat(64), from: "home" };

afterEach(() => vi.unstubAllEnvs());

describe("a line of the person's in a session's log", () => {
	it("is one a user's entry holds under no header of the harness", () => {
		const turn = automatedText("background work is reporting", "Done.");

		expect(
			[[said("keep on approving it")], [said(turn)], []].map((log) =>
				personSpokeIn(log, []),
			),
		).toEqual([true, false, false]);
	});

	it("is none that pi's command line handed it", () => {
		const words = "review the pool change";

		expect(
			[[said(words)], [said(words), said("and the build")]].map((log) =>
				personSpokeIn(log, [words]),
			),
		).toEqual([false, true]);
	});
});

describe("who is behind a session", () => {
	it("is the person by a line of theirs, with no node asked", async () => {
		const ask = vi.fn(async () => ASKED);

		expect(
			await personBehind(session(), {
				branch: [said("look at morgan's change")],
				env: NODE,
				args: [],
				ask,
			}),
		).toEqual({ by: "line" });
		expect(ask).not.toHaveBeenCalled();
	});

	it("is the person by its node's word of its start, said with whose word it is", async () => {
		const own = await personBehind(session(), {
			branch: [],
			env: NODE,
			ask: async () => ASKED,
		});
		const cells = await personBehind(session(), {
			branch: [],
			env: NODE,
			ask: async () => ({
				...ASKED,
				from: "this machine",
				typed: { cell: "CELL42", line: "b".repeat(64), at: 1, changes: [] },
			}),
		});

		expect(own).toEqual({ by: "start", from: "home" });
		expect(cells).toEqual({
			by: "start",
			from: "this machine",
			cell: "CELL42",
		});
	});

	it("keeps a node's yes for the process, and asks again after anything else", async () => {
		const answers: (PersonAsked | undefined)[] = [undefined, ASKED];
		const ask = vi.fn(async () => answers.shift());
		const one = session();
		const reads = { branch: [], env: NODE, ask };

		expect(await personBehind(one, reads)).toBeUndefined();
		expect(await personBehind(one, reads)).toEqual({
			by: "start",
			from: "home",
		});
		expect(await personBehind(one, reads)).toEqual({
			by: "start",
			from: "home",
		});
		expect(ask).toHaveBeenCalledTimes(2);
	});

	it("is nobody where its node can't be asked, or the machine names none", async () => {
		const fails = async (): Promise<PersonAsked> => {
			throw new Error("no node");
		};
		const ask = vi.fn(async () => ASKED);

		expect(
			await personBehind(session(), { branch: [], env: NODE, ask: fails }),
		).toBeUndefined();
		expect(
			await personBehind(session(), { branch: [], env: {}, ask }),
		).toBeUndefined();
		expect(ask).not.toHaveBeenCalled();
	});

	it("is nobody in a subagent, whatever its log and its node say", async () => {
		const ask = vi.fn(async () => ASKED);

		expect(
			await personBehind(session(), {
				branch: [said("review it")],
				env: { ...NODE, SUBAGENT_RUN_ID: "run-1" },
				args: [],
				ask,
			}),
		).toBeUndefined();
		expect(ask).not.toHaveBeenCalled();
	});
});
