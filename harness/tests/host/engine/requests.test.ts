/** What a conversation's extensions are told at its start, from the open or adopt that made it. */
import { describe, expect, it } from "vitest";
import { hintsFor } from "../../../host/engine/requests.ts";

const QUEST = "QEST-20261112-ABCDEF";
const open = {
	v: 1,
	id: "o",
	op: "open",
	cwd: "/repo",
	attended: true,
} as const;

describe("a conversation's launch hints", () => {
	it("say its quest and first words, as plain pi's environment would", () => {
		expect(hintsFor({ ...open, quest: QUEST, first: "carry on" })).toEqual({
			questId: QUEST,
			firstWords: "carry on",
		});
	});

	// A spawn-decide from an install older than 16 December still sends
	// the key for the launcher's Orchestrate entry, and a host restarts
	// onto a laid harness before every client does (XL4N3E [a034fcc1]).
	it("start an open that carries `orchestrate` as one without it", () => {
		expect(hintsFor({ ...open, quest: QUEST, orchestrate: true })).toEqual(
			hintsFor({ ...open, quest: QUEST }),
		);
		expect(hintsFor({ ...open, quest: QUEST, orchestrate: true })).toEqual({
			questId: QUEST,
		});
	});

	// 16 December: a sprout started with no screen is opened in a host,
	// which until then had no way to be handed the seed plain pi reads.
	it("say a sprout's seed as the open hands it on, unread", () => {
		const seed = '{"v":1,"words":"mend the harbour","from":"AB12CD"}';

		expect(
			hintsFor({ ...open, first: "mend the harbour", sprout: seed }),
		).toEqual({ firstWords: "mend the harbour", sprout: seed });
	});

	it("say nothing of words it wasn't told", () => {
		expect(hintsFor({ ...open, quest: QUEST })).toEqual({ questId: QUEST });
		expect(hintsFor(undefined)).toEqual({});
	});
});
