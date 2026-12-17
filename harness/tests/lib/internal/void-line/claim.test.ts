/**
 * Which live cell claims a line said into the void: one he names, or
 * one whose quest says what he links or attaches is its work. Words
 * shared with a title, a window he said it over and a quest with no
 * session claim nothing.
 */

import { describe, expect, it } from "vitest";
import {
	type ClaimSources,
	claimOf,
} from "../../../../lib/internal/void-line/claim.ts";
import type { OpenQuest } from "../../../../lib/internal/void-owner.ts";

const TIDES: OpenQuest = {
	id: "QEST-20261201-K3STRL",
	title: "Tides Are Read From the Harbour's Own Gauge",
	aliases: [
		{ type: "github-pr", value: "quay/skiff#41" },
		{ type: "slack-thread", value: "harbour/C0TIDES01/p1765861200000100" },
		{ type: "url", value: "https://tides.harbour.test/gauge" },
	],
	body: "",
	repos: ["skiff"],
};
const OARS: OpenQuest = {
	id: "QEST-20261202-0SPREY",
	title: "Oars Are Counted Before a Skiff Leaves",
	aliases: [],
	body: "",
	repos: ["skiff"],
};

function sources(
	live: Readonly<Record<string, string>> = {
		K3STRL: "Tides at the gauge",
		"0SPREY": "Oars counted",
	},
	quests: readonly OpenQuest[] = [TIDES, OARS],
): ClaimSources {
	return {
		quests,
		sendersOf: () => [],
		relays: new Set(["V01D01", "ST3WRD"]),
		listed: (address) => live[address],
	};
}

function line(words: string, ...rows: string[]): string {
	return `${words}\n\nAttached:\n${rows.map((r) => `- ${r}`).join("\n")}\n`;
}

describe("a cell he names", () => {
	it("claims the line, and is said by what the node lists it as", () => {
		const { claim } = claimOf("0SPREY: count them twice", sources());

		expect(claim).toEqual({
			address: "0SPREY",
			title: "Oars counted",
			how: "is named in his words",
		});
	});

	it("claims nothing where the node lists no cell by those letters", () => {
		const { claim } = claimOf("the GAUGE1 reads high again", sources());

		expect(claim).toBeUndefined();
	});

	it("claims nothing for a cell that only passes lines on", () => {
		const live = { ST3WRD: "The steward" };

		expect(
			claimOf("ST3WRD, where is this at?", sources(live)).claim,
		).toBeUndefined();
	});

	it("is not found inside a longer word", () => {
		expect(claimOf("see X0SPREY9 for it", sources()).claim).toBeUndefined();
	});
});

describe("a cell whose quest claims what he points at", () => {
	it("claims a pull request he links in his words", () => {
		const { claim } = claimOf(
			"why is https://github.com/quay/skiff/pull/41 still open?",
			sources(),
		);

		expect(claim?.address).toBe("K3STRL");
		expect(claim?.title).toBe(TIDES.title);
	});

	it("claims a pull request in the tab he attached", () => {
		const { claim } = claimOf(
			line(
				"make this sparser",
				"tab: Read the gauge · quay/skiff#41 · https://github.com/quay/skiff/pull/41",
			),
			sources(),
		);

		expect(claim?.address).toBe("K3STRL");
	});

	it("claims a Slack thread it holds as an alias", () => {
		const { claim } = claimOf(
			"answer this: https://harbour.slack.com/archives/C0TIDES01/p1765861200000100?thread_ts=1765861200.000100.",
			sources(),
		);

		expect(claim).toEqual({
			address: "K3STRL",
			title: TIDES.title,
			how: "holds the Slack thread he linked as an alias",
		});
	});

	it("claims a page it holds as an alias, with the full stop after it left off", () => {
		const { claim } = claimOf(
			"this is wrong at https://tides.harbour.test/gauge.",
			sources(),
		);

		expect(claim?.address).toBe("K3STRL");
	});

	it("claims nothing once its session is gone, and says so", () => {
		const found = claimOf(
			"why is https://github.com/quay/skiff/pull/41 still open?",
			sources({ "0SPREY": "Oars counted" }),
		);

		expect(found.claim).toBeUndefined();
		expect(found.tried.join("; ")).toContain("K3STRL");
		expect(found.tried.join("; ")).toContain("the node lists no cell there");
	});

	it("claims nothing where a second live cell holds the same alias", () => {
		const rival: OpenQuest = { ...OARS, aliases: TIDES.aliases };
		const found = claimOf(
			"why is https://github.com/quay/skiff/pull/41 still open?",
			sources(undefined, [TIDES, rival]),
		);

		expect(found.claim).toBeUndefined();
		expect(found.near?.map((cell) => cell.address)).toEqual([
			"K3STRL",
			"0SPREY",
		]);
		expect(found.tried.join("; ")).toContain(
			"K3STRL and 0SPREY each holds quay/skiff#41 as an alias, so neither",
		);
	});

	it("still claims it where the second holder's session is gone", () => {
		const rival: OpenQuest = { ...OARS, aliases: TIDES.aliases };
		const { claim } = claimOf(
			"why is https://github.com/quay/skiff/pull/41 still open?",
			sources({ K3STRL: "Tides at the gauge" }, [TIDES, rival]),
		);

		expect(claim?.address).toBe("K3STRL");
	});
});

describe("what claims nothing", () => {
	it("is a title sharing words with what he said", () => {
		expect(
			claimOf("the oars are counted wrong before a skiff leaves", sources())
				.claim,
		).toBeUndefined();
	});

	it("is said as near the line where a guess finds a live cell", () => {
		const found = claimOf(
			line(
				"weather has no drawer",
				"pi session: Oars Are Counted Before a Skiff Leaves · 0SPREY",
			),
			sources(),
		);

		expect(found.claim).toBeUndefined();
		expect(found.near?.map((cell) => cell.address)).toEqual(["0SPREY"]);
	});

	it("is not said as near once its session is gone", () => {
		const found = claimOf(
			line(
				"weather has no drawer",
				"pi session: Oars Are Counted Before a Skiff Leaves · 0SPREY",
			),
			sources({}),
		);

		expect(found.near).toEqual([]);
	});

	it("is a pi window he happened to say it over", () => {
		const found = claimOf(
			line(
				"weather has no drawer",
				"window: kitty · π - Oars Counted - skiff",
				"pi session: Oars Are Counted Before a Skiff Leaves · 0SPREY",
			),
			sources(),
		);

		expect(found.claim).toBeUndefined();
	});

	it("is a link no quest holds", () => {
		const found = claimOf(
			"read https://harbour.slack.com/archives/C0OTHER01/p1765861200000999",
			sources(),
		);

		expect(found.claim).toBeUndefined();
	});
});
