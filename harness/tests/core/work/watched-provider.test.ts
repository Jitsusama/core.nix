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
});
