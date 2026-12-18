/**
 * A hypha read through this room's node from a copy, the machine that
 * keeps it having given no answer: `show` says whose copy it is, how
 * new and which machine said nothing, so nobody reads a copy as the
 * hypha whole and as it stands.
 */

import { beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import {
	type FarAsk,
	showFar,
} from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import { refuse } from "../../../../../lib/core/quest/verbs/shared.ts";
import type { HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import { succeeded } from "../../_helpers.ts";

const QUEST = "QEST-20261101-OSPREY";
const README = [
	"---",
	`id: ${QUEST}`,
	"status: concluded",
	"---",
	"# Osprey Fishes the Bay",
	"",
	"## Summary",
	"",
	"The halibut run past the bar at dusk.",
	"",
].join("\n");

const RECORD: HyphaRecord = {
	id: QUEST,
	title: "Osprey Fishes the Bay",
	status: "concluded",
	documents: [{ name: "README.md", size: README.length }],
	more: 0,
};

/** The room's own refusal of an id its files hold nothing by. */
const NONE = refuse(`No hypha with id "${QUEST}".`);

/** A node that answers from skiff's copy, osprey having said nothing. */
const copied =
	(asOf?: string): FarAsk =>
	(_, document) =>
		Promise.resolve({
			record: RECORD,
			...(document === "README.md" ? { document: { said: README } } : {}),
			from: "skiff",
			asked: "osprey",
			...(asOf === undefined ? {} : { asOf }),
		});

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

describe("showing a hypha read from a copy", () => {
	it("says whose copy its record is, how new and which machine gave no answer", async () => {
		const shown = succeeded(
			await showFar(
				session,
				{ action: "show", id: QUEST },
				NONE,
				copied("2026-11-30T00:53:20Z"),
			),
		);

		expect(shown.message).toContain(
			"status concluded, read from skiff's copy of it (newest change there: 2026-11-30T00:53:20Z), since osprey gave no answer. It is read here, never written or loaded.",
		);
		expect(shown.message, "it is not said to be kept there").not.toContain(
			"kept on skiff",
		);
	});

	it("says the same over a section of a document", async () => {
		const shown = succeeded(
			await showFar(
				session,
				{ action: "show", id: QUEST, title: "Summary" },
				NONE,
				copied("2026-11-30T00:53:20Z"),
			),
		);

		expect(shown.message).toContain("The halibut run past the bar at dusk.");
		expect(shown.message).toContain(
			", read from skiff's copy of it (newest change there: 2026-11-30T00:53:20Z), since osprey gave no answer:",
		);
	});

	it("says a copy whose node gave no time is as new as nothing says", async () => {
		const shown = succeeded(
			await showFar(session, { action: "show", id: QUEST }, NONE, copied()),
		);

		expect(shown.message).toContain(
			"read from skiff's copy of it (newest change there: unknown), since osprey gave no answer.",
		);
	});
});
