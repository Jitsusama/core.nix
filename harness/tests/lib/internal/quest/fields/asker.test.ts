/**
 * Who a quest's record names as its asker: what it says itself, else
 * what the nearest quest above it says, and nothing where none does.
 */
import { describe, expect, it } from "vitest";
import { discoverQuests } from "../../../../../lib/internal/quest/discovery/discovery.ts";
import {
	ASKER,
	askerSaid,
} from "../../../../../lib/internal/quest/fields/asker.ts";
import {
	seedQuest,
	useQuestsRoot,
} from "../../../../core/quest/support/quests.ts";

const questState = useQuestsRoot();

/** A quest on disk under `parent`, saying `asker` where one is given; its id. */
function quest(id: string, parent: string | null, asker?: unknown): string {
	seedQuest(questState(), "Calm Water", {
		id,
		parent,
		...(asker === undefined ? {} : { _extra: { [ASKER]: asker } }),
	});
	return id;
}

const said = (id: string) =>
	askerSaid(discoverQuests(questState().questsRoot).index, id);

describe("who a quest's record names as its asker", () => {
	it("is what the quest says itself, whatever the quests above it say", () => {
		const top = quest("QEST-20261201-TOP111", null, "person");
		const low = quest("QEST-20261202-LOW222", top, "TOP111");

		expect([said(top), said(low)]).toEqual(["person", "TOP111"]);
	});

	it("is what the nearest quest above says, where the quest says nothing or nothing a line holds", () => {
		const top = quest("QEST-20261201-TOP111", null, "person");
		const mid = quest("QEST-20261202-MID222", top, "TOP111");
		const low = quest("QEST-20261203-LOW333", mid);
		const empty = quest("QEST-20261204-EMPTY4", top, "");
		const listed = quest("QEST-20261205-LIST55", top, ["TOP111"]);

		expect([said(low), said(empty), said(listed)]).toEqual([
			"TOP111",
			"person",
			"person",
		]);
	});

	it("is nothing where no quest up to the top says, or the quest is not held", () => {
		const top = quest("QEST-20261201-TOP111", null);
		const low = quest("QEST-20261202-LOW222", top);
		const orphan = quest(
			"QEST-20261203-ORPHAN",
			"QEST-20261101-GONE00",
			undefined,
		);

		expect([said(low), said(orphan), said("QEST-20261215-GONE00")]).toEqual([
			undefined,
			undefined,
			undefined,
		]);
	});

	it("reads no further than sixteen quests above one", () => {
		let above = quest("QEST-20261201-TOP000", null, "person");
		for (let depth = 1; depth <= 16; depth += 1) {
			above = quest(
				`QEST-20261201-DEEP${String(depth).padStart(2, "0")}`,
				above,
			);
		}

		expect([said(above), said("QEST-20261201-DEEP15")]).toEqual([
			undefined,
			"person",
		]);
	});
});
