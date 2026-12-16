/**
 * What mesh_sprout tells a session of when to start a cell: by its
 * own judgement, asking nobody, and from the session's first turn.
 *
 * The person, 16 December 2026: "i have to tell cells to make cells".
 * The tool's words said to use it "when the person says to start,
 * branch out or hand off a piece of work", it took "the person's
 * words" for the work, and it was loaded only once searched for, so
 * nothing a session read told it to start a cell for a piece of work
 * with an outcome of its own.
 */

import { describe, expect, it } from "vitest";
import { startSession } from "./support/mesh.ts";

/** The tool as a conversation reads it. */
interface Read {
	readonly description?: string;
	readonly exposure?: string;
	readonly promptGuidelines?: readonly string[];
	readonly parameters?: {
		readonly properties?: Record<string, { description?: string }>;
	};
}

async function sprout(): Promise<Read> {
	const started = await startSession();
	return (started.tools.get("mesh_sprout") ?? {}) as unknown as Read;
}

describe("when mesh_sprout tells a session to start a cell", () => {
	it("says to use it by its own judgement, asking nobody", async () => {
		const tool = await sprout();

		expect(tool.description).toMatch(
			/Use it by your own judgement, asking nobody, when the work in hand holds a piece with an outcome of its own that is not this quest's/u,
		);
	});

	it("still says the person's word starts one", async () => {
		const tool = await sprout();

		expect(tool.description).toMatch(
			/as when the person says to start, branch out or hand off a piece of work rather than do it here\./u,
		);
	});

	it("takes the work in the session's own words as in the person's", async () => {
		const tool = await sprout();

		expect(tool.parameters?.properties?.words?.description).toMatch(
			/a link alone, or the words for it, yours or the person's/u,
		);
	});

	it("is shown to a session from its first turn, not once searched for", async () => {
		const tool = await sprout();

		expect(tool.description, "the tool is there").toBeDefined();
		expect(tool.exposure).toBeUndefined();
	});

	it("says the rule among the rules every session reads", async () => {
		const tool = await sprout();

		expect(tool.promptGuidelines ?? []).toEqual([
			expect.stringMatching(
				/^A piece of work with an outcome of its own that is not this quest's is started as a cell of its own with mesh_sprout, by your own judgement and asking nobody/u,
			),
		]);
	});
});
