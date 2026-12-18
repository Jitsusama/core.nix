/**
 * What a provider says of its own keeps reaches the sweep outside the
 * hosts, which asks every provider through a watch.
 */

import { describe, expect, it } from "vitest";
import type { TreeProvider } from "../../../lib/core/work/broker.ts";
import {
	type ProviderCalls,
	watched,
} from "../../../lib/core/work/watched-provider.ts";

/** A provider other than git's, keeping every tree. */
const provider: TreeProvider = {
	id: "elsewhere",
	specificity: 0,
	appliesTo: () => false,
	ensure: async () => {
		throw new Error("a watch never cuts a tree");
	},
	release: async () => {},
	whyKept: async () => "it waits its turn to be read",
};

const calls = (): ProviderCalls => ({
	hung: new Set(),
	threw: new Map(),
	answered: new Map(),
});

describe("a watched provider", () => {
	it("says which of its keeps only wait their turn, as the provider itself does", () => {
		const seen = watched(
			{ ...provider, waitsItsTurn: (why) => why.startsWith("it waits") },
			calls(),
			1000,
		);

		const said = [
			"it waits its turn to be read",
			"it holds uncommitted changes",
		].map((why) => seen.waitsItsTurn?.(why));

		expect(said, "a wait, then a keep that is none").toEqual([true, false]);
	});

	it("says nothing of a keep's kind for a provider that doesn't", () => {
		expect(watched(provider, calls(), 1000).waitsItsTurn).toBeUndefined();
	});

	it("counts a release that says it refused its tree as an answer, and throws it on", async () => {
		// A refusal is the provider's word on the tree, as a keep is: on
		// 18 December one cloud machine's unit stood failed for hours over
		// three trees whose release said why each stays.
		const seen = calls();
		const refusing = watched(
			{
				...provider,
				release: async () => {
					throw Object.assign(new Error("it holds commits no remote has"), {
						treeRefused: true,
					});
				},
			},
			seen,
			1000,
		);

		await expect(refusing.release({} as never)).rejects.toThrow(
			"it holds commits no remote has",
		);

		expect([...seen.threw], "the calls it threw for").toEqual([]);
		expect(seen.answered.get("elsewhere"), "the calls it answered").toEqual(
			new Set(["take"]),
		);
	});

	it("counts a release that throws with no such word as one it couldn't make", async () => {
		const seen = calls();
		const failing = watched(
			{
				...provider,
				release: async () => {
					throw new Error("its tool is gone");
				},
			},
			seen,
			1000,
		);

		await expect(failing.release({} as never)).rejects.toThrow(
			"its tool is gone",
		);

		expect(seen.threw.get("elsewhere"), "the calls it threw for").toEqual(
			new Set(["take"]),
		);
		expect([...seen.answered], "the calls it answered").toEqual([]);
	});

	it("counts a judging that throws a refusal as one it couldn't make, since a judging refuses by its answer", async () => {
		const seen = calls();
		const judging = watched(
			{
				...provider,
				whyKept: async () => {
					throw Object.assign(new Error("it stays"), { treeRefused: true });
				},
			},
			seen,
			1000,
		);

		await expect(judging.whyKept?.({} as never)).rejects.toThrow("it stays");

		expect(seen.threw.get("elsewhere"), "the calls it threw for").toEqual(
			new Set(["judge"]),
		);
	});
});
