/**
 * What mesh_sprout asks and says of why the session it starts stays on
 * the machine it starts on: the call's sentence goes to mycelium with
 * the start, and a start that can't carry it begins nothing, since one
 * begun without it is carried off as any other.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { answering, inTurn, STARTED } from "../../lib/mesh/support/sprout.ts";

const WHY = "it asks root of the cloud machines by a key kept here";

/** The words of an answer. */
const said = (answer: { content: readonly { text: string }[] }): string =>
	answer.content.map((part) => part.text).join("");

describe("why its session stays, as mesh_sprout asks it", () => {
	it("goes to mycelium with the start, first of its flags", async () => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea", stays: WHY },
			"/work",
			"42P0R4",
			run,
		);

		expect(asked[0]?.args[3]).toBe(`--stays=${WHY}`);
		expect(said(answer)).not.toMatch(/^⊘/u);
	});

	// A start naming no machine asks for a cloud one, where no session
	// stays by a start's word: this one's work is one machine's alone.
	it("asks for no cloud machine, naming none", async () => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });

		await sproutFrom({ words: "tea", stays: WHY }, "/work", "42P0R4", run);

		expect(asked).toHaveLength(1);
		expect(asked[0]?.args.join(" ")).not.toContain("--need");
	});

	it("says the word again on the ask its node's refusal of a kind leads to", async () => {
		const { run, asked } = inTurn([
			{
				code: 1,
				stdout:
					'{"Err":"unknown field `kind`, expected one of `words`, `folder`, `on`"}\n',
				stderr: "",
			},
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", kind: "find", stays: WHY },
			"/work",
			"42P0R4",
			run,
		);

		expect(said(answer)).not.toMatch(/^⊘/u);
		expect(asked).toHaveLength(2);
		expect(asked[1]?.args, "the second ask says the word too").toContain(
			`--stays=${WHY}`,
		);
		expect(asked[1]?.args.join(" "), "and no kind").not.toContain("--kind");
	});

	it("is asked of nothing where the call gives none", async () => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });

		await sproutFrom({ words: "tea" }, "/work", "42P0R4", run);

		expect(asked[0]?.args.join(" ")).not.toContain("--stays");
	});

	it.each([
		["empty", " ", "this one is empty"],
		["without a letter", "12 --", "this one is without a letter in it"],
		["too long", "b".repeat(241), "this one is 241 characters long"],
	])("asks nothing where it is %s", async (_, stays, what) => {
		const { run, asked } = answering({ code: 0, stdout: STARTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea", stays },
			"/work",
			"42P0R4",
			run,
		);

		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: a sprout's `stays`/u,
		);
		expect(said(answer)).toContain(what);
		expect(asked).toEqual([]);
	});

	it("starts nothing where this machine's mycelium takes no such word, and never asks without it", async () => {
		const { run, asked } = inTurn([
			{
				code: 2,
				stdout: "",
				stderr: "error: unexpected argument '--stays' found\n",
			},
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", stays: WHY },
			"/work",
			"42P0R4",
			run,
		);

		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: this machine's mycelium is from before a sprout could say why its session stays \(--stays\), so nothing was started/u,
		);
		for (const one of asked) {
			expect(one.args, "each ask still says the word").toContain(
				`--stays=${WHY}`,
			);
		}
	});
});
