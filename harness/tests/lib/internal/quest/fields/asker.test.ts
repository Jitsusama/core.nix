/**
 * Who a quest's record names as its asker: what it says itself, else
 * what the nearest quest above it says, and nothing where none does.
 */
import { describe, expect, it } from "vitest";
import { discoverQuests } from "../../../../../lib/internal/quest/discovery/discovery.ts";
import {
	ASKER,
	askerRead,
	askerSaid,
} from "../../../../../lib/internal/quest/fields/asker.ts";
import {
	seedQuest,
	useQuestsRoot,
} from "../../../../core/quest/support/quests.ts";

const questState = useQuestsRoot();

/**
 * A quest on disk under `parent`, saying `asker` where one is given
 * and the cell its work `split` from where one is; its id.
 */
function quest(
	id: string,
	parent: string | null,
	asker?: unknown,
	split?: string,
): string {
	const extra = {
		...(asker === undefined ? {} : { [ASKER]: asker }),
		...(split === undefined ? {} : { "split-from": split }),
	};
	seedQuest(questState(), "Calm Water", {
		id,
		parent,
		...(Object.keys(extra).length > 0 ? { _extra: extra } : {}),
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

	it("is the cell its work split from, in capitals and read as a split, where it names no asker, and its own asker where it names one", () => {
		const top = quest("QEST-20261201-TOP111", null, "person");
		const made = quest("QEST-20261202-MADE22", top, undefined, "tern02");
		const named = quest("QEST-20261203-NAMED3", top, "person", "tern02");
		const low = quest("QEST-20261204-LOW444", made);
		const { index } = discoverQuests(questState().questsRoot);

		expect([made, named, low].map((id) => askerRead(index, id))).toEqual([
			{ asker: "TERN02", split: true },
			{ asker: "person", split: false },
			{ asker: "TERN02", split: true },
		]);
	});

	it.each(["person", "Machine", "ABC", "not a cell"])(
		"reads no asker from a split that names %s, and goes on to the quest above",
		(split) => {
			const top = quest("QEST-20261201-TOP111", null, "TOP111");
			const alone = quest("QEST-20261202-ALONE2", null, undefined, split);
			const under = quest("QEST-20261203-UNDER3", top, undefined, split);

			expect([said(alone), said(under)]).toEqual([undefined, "TOP111"]);
		},
	);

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
