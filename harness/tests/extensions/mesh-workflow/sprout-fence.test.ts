/**
 * What mesh_sprout asks and says of the fence of the session it starts.
 *
 * A session that hands a stranger's text to the cell it starts must
 * know that cell's commands run strict, from its node's word and not
 * a guess. So a call may ask for the strict fence, the answer says
 * the fence the node declared, and a start asked strict that the node
 * declared anything else for, or nothing, is said to be one no
 * stranger's text goes to.
 *
 * A node's word of the agent fence names the launcher a start ran in
 * and the doors that launcher opens. On 18 December 2026 eight of
 * eight sessions so declared ran their own commands in no sandbox, as
 * their machines' launchers start them, so the answer says the word
 * tells nothing of a sandbox, on any machine: only strict does.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { answering, STARTED } from "../../lib/mesh/support/sprout.ts";

/** A worker's sprout answered with the fence its node declared. */
const sprouted = (fence?: string): string =>
	JSON.stringify({
		Ok: {
			Sprouted: {
				held: "221afaaf",
				machine: "skiff",
				...(fence === undefined ? {} : { fence }),
			},
		},
	});

/** A worker's own machine, which names each start it asks. */
const worker = { worker: true, name: () => "sprout-17-4bca" };

/** The words of an answer. */
const said = (answer: { content: readonly { text: string }[] }): string =>
	answer.content.map((part) => part.text).join("");

/** Sprouts `params` from a worker's seat, its mycelium writing `stdout`. */
async function asked(
	params: { words: string; fence?: "strict" },
	stdout: string,
	seat: typeof worker | undefined = worker,
) {
	const { run, asked } = answering({ code: 0, stdout, stderr: "" });
	const answer = await sproutFrom(
		params,
		"/work",
		"42P0R4",
		run,
		undefined,
		seat,
	);
	return { answer, asked };
}

describe("the fence mesh_sprout asks for", () => {
	it("asks mycelium for the strict fence where the call does", async () => {
		const { asked: ran } = await asked(
			{ words: "tea", fence: "strict" },
			sprouted("strict"),
		);

		expect(ran[0]?.args).toContain("--fence=strict");
	});

	it("asks for none where the call names none", async () => {
		const { asked: ran } = await asked({ words: "tea" }, sprouted("fence"));

		expect(ran[0]?.args).not.toContain("--fence=strict");
	});

	it("starts nothing where this machine's mycelium takes no fence", async () => {
		const { run, asked: ran } = answering({
			code: 64,
			stdout: "",
			stderr: "mycelium: unexpected argument '--fence' found\n",
		});

		const answer = await sproutFrom(
			{ words: "tea", fence: "strict" },
			"/work",
			"42P0R4",
			run,
			undefined,
			worker,
		);

		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: this machine's mycelium takes no fence on a sprout/u,
		);
		expect(ran).toHaveLength(1);
	});
});

describe("what mesh_sprout says of the fence its node declared", () => {
	it("says a lane asked strict and declared strict runs its commands in the strict sandbox, by its node's word", async () => {
		const { answer } = await asked(
			{ words: "tea", fence: "strict" },
			sprouted("strict"),
		);

		expect(said(answer)).toMatch(
			/Its node declared the strict fence for its start, so its session's commands run in the strict sandbox or it doesn't start/u,
		);
		expect(answer.details).toMatchObject({ sprouted: { fence: "strict" } });
	});

	it("says the agent fence its node declared names a launcher and its doors, and no sandbox round its commands", async () => {
		const { answer } = await asked({ words: "tea" }, sprouted("fence"));

		expect(said(answer)).toMatch(
			/Its node declared the agent fence for its start, not the strict one\. That word names the launcher its start ran in and the doors that launcher opens, and says nothing of whether its session's own commands run in a sandbox: only the strict fence says that\. Give it no stranger's text to read, build or run\.$/u,
		);
	});

	it("says no fence its node declared plainly, with no launcher's word", async () => {
		const { answer } = await asked({ words: "tea" }, sprouted("none"));

		expect(said(answer)).toMatch(
			/Its node declared no fence for its start, not the strict one: give it no stranger's text to read, build or run\.$/u,
		);
		expect(said(answer)).not.toMatch(/launcher/u);
	});

	it.each([
		["the agent fence", "fence", /its node declared the agent fence/u],
		["no fence", "none", /its node declared no fence/u],
		["nothing its answer says", undefined, /its node's answer says no fence/u],
	])(
		"says a lane asked strict and declared %s takes no stranger's text",
		async (_what, fence, why) => {
			const { answer } = await asked(
				{ words: "tea", fence: "strict" },
				sprouted(fence),
			);

			expect(said(answer)).toMatch(/It was asked strict and /u);
			expect(said(answer)).toMatch(why);
			expect(said(answer)).toMatch(
				/give it no stranger's text and nothing a stranger wrote to build or run/u,
			);
		},
	);

	it("says nothing of a fence where none was asked and the node said none", async () => {
		const { answer } = await asked({ words: "tea" }, sprouted());

		expect(said(answer)).not.toMatch(/fence/u);
	});

	it("says a start the node answered as a session, asked strict, names no fence in its answer", async () => {
		const { answer } = await asked(
			{ words: "tea", fence: "strict" },
			STARTED,
			undefined,
		);

		expect(said(answer)).toMatch(
			/It was asked strict and its node's answer says no fence/u,
		);
	});
});
