/**
 * Who a ramus's record names as its asker as it closes: the hypha
 * that leads it where its record names the person, while that hypha
 * stands, and what its record says in every other case.
 */
import { describe, expect, it } from "vitest";
import { discoverQuests } from "../../../../../lib/internal/quest/discovery/discovery.ts";
import { ASKER } from "../../../../../lib/internal/quest/fields/asker.ts";
import {
	askerAtClose,
	ledAtClose,
	standingLeadOf,
} from "../../../../../lib/internal/quest/fields/ramus-leading.ts";
import type { QuestFrontMatter } from "../../../../../lib/quest/index.ts";
import {
	seedQuest,
	useQuestsRoot,
} from "../../../../core/quest/support/quests.ts";

const questState = useQuestsRoot();

/** The hypha every case's ramus is cut off. */
const LEADING = "QEST-20261201-TOP111";

/** A hypha on disk as `said`, naming `asker` where one is given; its id. */
function hypha(said: Partial<QuestFrontMatter>, asker?: string): string {
	const id = said.id ?? LEADING;
	seedQuest(questState(), "Calm Water", {
		...said,
		id,
		...(asker === undefined ? {} : { _extra: { [ASKER]: asker } }),
	});
	return id;
}

/** A ramus on disk under `parent`, naming `asker` where one is given; its id. */
const ramus = (asker?: string, parent: string = LEADING) =>
	hypha({ id: "QEST-20261202-LOW222", kind: "subquest", parent }, asker);

const index = () => discoverQuests(questState().questsRoot).index;

describe("who a ramus's record names as its asker as it closes", () => {
	it("is the hypha that leads it, by its address, where its record names the person and that hypha stands", () => {
		hypha({}, "person");
		const low = ramus("person");

		expect(askerAtClose(index(), low)).toEqual({
			asker: "TOP111",
			split: false,
		});
		expect(ledAtClose(index(), low)).toBe(LEADING);
	});

	it("is that hypha where the ramus names it by the id it had before it took another", () => {
		hypha({ id: "HYPH-20261201-TOP111" }, "person");
		const low = ramus("person");

		expect(standingLeadOf(index(), low)).toBe("HYPH-20261201-TOP111");
		expect(askerAtClose(index(), low)?.asker).toBe("TOP111");
	});

	it.each([["concluded"], ["retired"]] as const)(
		"is the person where the hypha that led it is %s",
		(status) => {
			hypha({ status }, "person");
			const low = ramus("person");

			expect(askerAtClose(index(), low)).toEqual({
				asker: "person",
				split: false,
			});
			expect(ledAtClose(index(), low)).toBeUndefined();
		},
	);

	it("is the person where this machine holds no record of the hypha that leads it", () => {
		const low = ramus("person");

		expect(askerAtClose(index(), low)?.asker).toBe("person");
		expect(ledAtClose(index(), low)).toBeUndefined();
	});

	it("is the person for an anastomosis and for a hypha no other leads, which are no ramus", () => {
		const top = hypha({}, "person");
		const beside = hypha(
			{ id: "QEST-20261203-SIDE33", kind: "sidequest", parent: top },
			"person",
		);

		expect([top, beside].map((id) => askerAtClose(index(), id)?.asker)).toEqual(
			["person", "person"],
		);
		expect([top, beside].map((id) => ledAtClose(index(), id))).toEqual([
			undefined,
			undefined,
		]);
	});
});

describe("the hypha whose work a ramus is as it closes", () => {
	it("is the one that leads it where its record names that hypha or names nobody", () => {
		hypha({}, "person");
		const named = ramus("TOP111");
		const bare = hypha({
			id: "QEST-20261204-BARE44",
			kind: "subquest",
			parent: LEADING,
		});

		expect([named, bare].map((id) => ledAtClose(index(), id))).toEqual([
			LEADING,
			LEADING,
		]);
	});

	it("is none where its record names another cell, whose say that cell has", () => {
		hypha({}, "person");
		const low = ramus("SKIFF1");

		expect(ledAtClose(index(), low)).toBeUndefined();
		expect(askerAtClose(index(), low)?.asker).toBe("SKIFF1");
	});
});
