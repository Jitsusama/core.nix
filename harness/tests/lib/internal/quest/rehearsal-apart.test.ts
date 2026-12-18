/**
 * What a session's log keeps of the hyphae it germinated, and how a
 * rehearsal reads a sprout's seed: its link as words alone.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	GERMINATED_ENTRY,
	germinatedIn,
	keepGerminated,
	seedRead,
} from "../../../../lib/internal/quest/rehearsal-apart.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../../lib/internal/session/rehearsal.ts";

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	forgetRehearsal();
});

afterEach(() => {
	forgetRehearsal();
	vi.unstubAllEnvs();
});

describe("what a session's log keeps of the hyphae it germinated", () => {
	it("is an entry a hypha, read back by each hypha's tag", () => {
		const log: unknown[] = [];
		const session = {
			appendEntry: (customType: string, data: unknown) => {
				log.push({ type: "custom", customType, data });
			},
		};

		keepGerminated(session, "QEST-20261218-AAA111");
		keepGerminated(session, "QEST-20261218-BBB222");

		expect(log).toHaveLength(2);
		expect(log[0]).toMatchObject({ customType: GERMINATED_ENTRY });
		expect([...germinatedIn(log)].sort()).toEqual(["AAA111", "BBB222"]);
	});

	it("reads none from entries of another kind or out of shape", () => {
		const log = [
			{ type: "message", message: { role: "user", content: "QEST-1" } },
			{ type: "custom", customType: "another", data: { id: "QEST-2" } },
			{ type: "custom", customType: GERMINATED_ENTRY, data: { id: 7 } },
			{ type: "custom", customType: GERMINATED_ENTRY },
			undefined,
		];

		expect(germinatedIn(log).size).toBe(0);
	});

	it("costs the germinate nothing where the log can't be written", () => {
		const session = {
			appendEntry: () => {
				throw new Error("no log");
			},
		};

		expect(() => keepGerminated(session, "QEST-20261218-AAA111")).not.toThrow();
	});
});

describe("a sprout's seed as its start reads it", () => {
	const raw = JSON.stringify({
		v: 1,
		words: "review it",
		link: "https://github.com/o/r/pull/41",
		id: "R1",
	});

	it("keeps its link where the session is no rehearsal", () => {
		expect(seedRead(raw)).toMatchObject({
			words: "review it",
			link: "https://github.com/o/r/pull/41",
		});
	});

	it("holds its link as words alone in a rehearsal", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const seed = seedRead(raw);

		expect(seed?.link).toBeUndefined();
		expect(seed?.words).toBe("review it\n\nhttps://github.com/o/r/pull/41");
		expect(seed?.id).toBe("R1");
	});

	it("makes the link the words in a rehearsal whose seed has no others", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const seed = seedRead(
			JSON.stringify({ v: 1, link: "https://github.com/o/r/pull/41" }),
		);

		expect(seed).toEqual({ words: "https://github.com/o/r/pull/41" });
	});

	it("is nothing where the seed is out of shape, rehearsal or not", () => {
		expect(seedRead("not a seed")).toBeUndefined();
		expect(seedRead(undefined)).toBeUndefined();
	});
});
