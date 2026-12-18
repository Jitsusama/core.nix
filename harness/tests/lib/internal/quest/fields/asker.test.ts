/**
 * Who a quest's record names as its asker: what it says itself, else
 * the quest that leads it, and nothing where it says nothing and no
 * quest leads it.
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

	it("is the quest that leads it, by its address, where the quest says nothing or nothing a line holds", () => {
		const top = quest("QEST-20261201-TOP111", null, "CELL42");
		const mid = quest("QEST-20261202-MID222", top, "TOP111");
		const low = quest("QEST-20261203-LOW333", mid);
		const empty = quest("QEST-20261204-EMPTY4", top, "");
		const listed = quest("QEST-20261205-LIST55", top, ["TOP111"]);

		expect([said(low), said(empty), said(listed)]).toEqual([
			"MID222",
			"TOP111",
			"TOP111",
		]);
	});

	// Their say stays on the quest that leads it, which stays open.
	it("is the quest that leads it and never the person, where that quest says the person or says nothing", () => {
		const theirs = quest("QEST-20261201-TOP111", null, "person");
		const nobodys = quest("QEST-20261202-BARE22", null);
		const under = quest("QEST-20261203-UNDER3", theirs);
		const deeper = quest("QEST-20261204-DEEP44", under);
		const bare = quest("QEST-20261205-LOW555", nobodys);
		const { index } = discoverQuests(questState().questsRoot);

		expect([under, deeper, bare].map((id) => askerRead(index, id))).toEqual([
			{ asker: "TOP111", split: false },
			{ asker: "UNDER3", split: false },
			{ asker: "BARE22", split: false },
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
			{ asker: "MADE22", split: false },
		]);
	});

	it.each(["person", "Machine", "ABC", "not a cell"])(
		"reads no asker from a split that names %s, and goes on to the quest that leads it",
		(split) => {
			const top = quest("QEST-20261201-TOP111", null, "CELL42");
			const alone = quest("QEST-20261202-ALONE2", null, undefined, split);
			const under = quest("QEST-20261203-UNDER3", top, undefined, split);

			expect([said(alone), said(under)]).toEqual([undefined, "TOP111"]);
		},
	);

	it("is the quest its record says leads it, where that quest is not held", () => {
		const orphan = quest("QEST-20261203-ORPHAN", "QEST-20261101-GONE00");

		expect(said(orphan)).toBe("GONE00");
	});

	it("is nothing where the quest says nothing and no quest leads it, or the quest is not held", () => {
		const top = quest("QEST-20261201-TOP111", null);

		expect([said(top), said("QEST-20261215-GONE00")]).toEqual([
			undefined,
			undefined,
		]);
	});
});
