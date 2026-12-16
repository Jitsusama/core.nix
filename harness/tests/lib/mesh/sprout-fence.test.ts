/**
 * A sprout that asks for the strict fence, and the fence its answer
 * says the node declared.
 *
 * On 16 December 2026 a cell on a worker machine ran a stranger's
 * change in a lane no fence held, since a sprout could ask for none
 * and its answer said none. A fence asked for is never dropped to get
 * a start: a mycelium that takes no such word begins nothing.
 */

import { describe, expect, it } from "vitest";
import { sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import { answering } from "./support/sprout.ts";

/** A worker's sprout answered with the fence its node declared. */
const sprouted = (fence?: unknown): string =>
	JSON.stringify({
		Ok: {
			Sprouted: {
				held: "221afaaf",
				machine: "skiff",
				...(fence === undefined ? {} : { fence }),
			},
		},
	});

/** A worker's start that asks for the strict fence. */
const STRICT = { words: "tea", worker: true, fence: "strict" } as const;

describe("a sprout that asks for the strict fence", () => {
	it("says so first of its flags, so a mycelium from before the word refuses it before any other", () => {
		expect(
			sproutArguments({ ...STRICT, once: "sprout-1", behind: true }),
		).toEqual([
			"sprout",
			"-o",
			"json",
			"--fence=strict",
			"--once=sprout-1",
			"--behind",
			"--",
			"tea",
		]);
	});

	it("says no fence where none is asked", () => {
		expect(sproutArguments({ words: "tea", worker: true })).not.toContain(
			"--fence=strict",
		);
	});

	it.each([
		["clap's own refusal", 2, "error: unexpected argument '--fence' found\n"],
		[
			"mycelium's drawing of it",
			64,
			"mycelium: unexpected argument '--fence' found\n",
		],
	])(
		"begins nothing where this machine's mycelium takes no fence, by %s, and never asks without it",
		async (_how, code, stderr) => {
			const { run, asked } = answering({ code, stdout: "", stderr });

			const answer = await sprout(STRICT, "/work", run);

			expect(answer).toMatchObject({
				ok: false,
				reason: expect.stringMatching(
					/takes no fence on a sprout, so nothing was asked and nothing began: a start asked strict is never begun looser/u,
				),
			});
			expect(asked).toHaveLength(1);
		},
	);

	it("gives back no name to ask again under where mycelium took no fence, since nothing was asked", async () => {
		const { run } = answering({
			code: 2,
			stdout: "",
			stderr: "error: unexpected argument '--fence' found\n",
		});

		const answer = await sprout({ ...STRICT, once: "sprout-1" }, "/work", run);

		expect(answer).not.toHaveProperty("under");
	});
});

describe("the fence a sprout's answer says its node declared", () => {
	it.each(["strict", "fence", "none"])("reads %s", async (fence) => {
		const { run } = answering({
			code: 0,
			stdout: sprouted(fence),
			stderr: "",
		});

		const answer = await sprout(STRICT, "/work", run);

		expect(answer).toMatchObject({
			ok: true,
			sprouted: { held: "221afaaf", machine: "skiff", fence },
		});
	});

	it.each([
		["none said, as a node from before the word says", undefined],
		["a word that names no fence", "open"],
		["what is no word", { kind: "strict" }],
	])("reads no fence from %s", async (_what, fence) => {
		const { run } = answering({
			code: 0,
			stdout: sprouted(fence),
			stderr: "",
		});

		const answer = await sprout(STRICT, "/work", run);

		expect(answer).toMatchObject({ ok: true });
		expect(answer).not.toHaveProperty("sprouted.fence");
	});
});
