/**
 * What mesh_sprout tells a session of when to start a cell: by its
 * own judgement, asking nobody, in the index every session reads.
 *
 * The person, 16 December 2026: "i have to tell cells to make cells".
 * The tool's words said to use it "when the person says to start,
 * branch out or hand off a piece of work", it took "the person's
 * words" for the work, and its line in the index said no rule, so
 * nothing a session read told it to start a cell for a piece of work
 * with an outcome of its own.
 *
 * The tool stays loaded on demand: declared, its words would cost
 * every turn of every session some 3,500 characters, where the rule
 * in the index is one line. A strict session, the kind that reads a
 * stranger's text, is told no such rule.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { loadableIndex } from "../../../extensions/loadout-workflow/loadable.ts";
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

/** The tool's line in the index of tools a session may load. */
async function indexLine(): Promise<string> {
	const tool = await sprout();
	return (
		loadableIndex(
			[
				{
					name: "mesh_sprout",
					description: tool.description ?? "",
					exposure: tool.exposure ?? "",
				},
			],
			{
				snippets: {},
				guidelines: { mesh_sprout: tool.promptGuidelines ?? [] },
			},
		) ?? ""
	);
}

afterEach(() => {
	vi.unstubAllEnvs();
});

describe("when mesh_sprout tells a session to start a cell", () => {
	it("says to use it by its own judgement, asking nobody", async () => {
		const tool = await sprout();

		expect(tool.description).toMatch(
			/Use it by your own judgement, asking nobody, when the work in hand holds a piece with an outcome of its own that is not this hypha's/u,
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

	it("stays loaded on demand, so its words cost no turn that starts none", async () => {
		const tool = await sprout();

		expect(tool.exposure).toBe("deferred");
	});

	it("says the rule in the index every session reads", async () => {
		expect(await indexLine()).toContain(
			"When the work in hand holds a piece with an outcome of its own that is not this hypha's, start it as a cell of its own with mesh_sprout, by your own judgement and asking nobody,",
		);
	});

	it("says to hand the piece to a live quest that already holds it", async () => {
		expect(await indexLine()).toContain(
			"unless hypha find shows a live hypha that already holds it, which is handed it by mesh_send instead:",
		);
	});

	it("says to say what done is and to carry on", async () => {
		expect(await indexLine()).toContain(
			"say in its words what done is, and carry on with what is yours.",
		);
	});

	it("sends a piece of the hypha's own to a ramus, which from a cloud machine the call germinates by its title, never to a second session on the hypha", async () => {
		const line = await indexLine();

		expect(line).toContain(
			"A piece of this hypha's own never goes to a second session on this hypha: germinate a ramus under it (kind ramus, a title naming the piece, a note saying what done is) and hypha inoculate the ramus, or where that starts nothing, as from a cloud machine, germinate none and start it with mesh_sprout and a title naming the piece, which germinates the ramus under this hypha and has its session extend it.",
		);
		expect(line).not.toMatch(/with the (?:hypha|ramus) named in its words/u);
	});

	it("tells a strict session no rule to start one unasked", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");

		const tool = await sprout();

		expect(tool.description, "the tool is there").toBeDefined();
		expect(tool.promptGuidelines ?? []).toEqual([]);
	});
});
