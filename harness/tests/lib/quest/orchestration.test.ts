/**
 * Where a hypha sits under the person's steward, and that a mark from
 * before the mark was retired puts no hypha above another.
 */
import { describe, expect, it } from "vitest";
import { orchestrationOf } from "../../../lib/internal/quest/fields/orchestration.ts";
import type { QuestFrontMatter } from "../../../lib/quest/types.ts";

function quest(
	id: string,
	parent: string | null,
	over: Partial<QuestFrontMatter> = {},
): QuestFrontMatter {
	return {
		id,
		kind: parent ? "subquest" : "quest",
		parent,
		status: "active",
		priority: "active",
		rank: 1,
		started: "2026-10-25",
		updated: "2026-10-25",
		aliases: [],
		sessions: [],
		...over,
	};
}

function store(...quests: QuestFrontMatter[]) {
	const byId = new Map(quests.map((one) => [one.id, one]));
	return (id: string) => byId.get(id);
}

const MISSION = "QEST-20261007-WCJQSG";
const LOOP = "QEST-20261025-QCXZEB";
const SWARM = "QEST-20261026-SWARM1";
const WORKER = "QEST-20261026-WORKR1";
const KARST = "QEST-20260924-19AMVE";

describe("the person's steward", () => {
	it("is the nearest steward above, whatever is marked between", () => {
		const read = store(
			quest(MISSION, null, { orchestrator: true, steward: true }),
			quest(SWARM, MISSION, { orchestrator: true }),
			quest(WORKER, SWARM),
		);

		expect(orchestrationOf(WORKER, read)).toEqual({ steward: MISSION });
	});

	it("is never the quest itself, which stewards instead", () => {
		const read = store(quest(MISSION, null, { steward: true }));

		expect(orchestrationOf(MISSION, read)).toEqual({ stewards: MISSION });
	});

	// A steward under a marked hypha ends the person's path itself, and
	// the mark above it says nothing of it.
	it("is said of a steward under a marked hypha, and nothing else is", () => {
		const read = store(
			quest(MISSION, null, { orchestrator: true }),
			quest(SWARM, MISSION, { steward: true }),
		);

		expect(orchestrationOf(SWARM, read)).toEqual({ stewards: SWARM });
	});

	it("is the nearer of two stewards", () => {
		const read = store(
			quest(MISSION, null, { steward: true }),
			quest(SWARM, MISSION, { steward: true }),
			quest(WORKER, SWARM),
		);

		expect(orchestrationOf(WORKER, read).steward).toBe(SWARM);
	});

	it("is not chained from a steward to the one above it", () => {
		const read = store(
			quest(MISSION, null, { steward: true }),
			quest(SWARM, MISSION, { steward: true }),
		);

		expect(orchestrationOf(SWARM, read)).toEqual({ stewards: SWARM });
	});

	// Written by hand as text, it is kept for config to name, and makes
	// no steward.
	it("is not a steward written by hand as text", () => {
		const read = store(
			quest(MISSION, null, { _extra: { steward: "yes" } }),
			quest(LOOP, MISSION),
		);

		expect(orchestrationOf(LOOP, read).steward).toBeUndefined();
	});

	it("ends at a loop of parents rather than walking it forever", () => {
		const read = store(quest(SWARM, WORKER), quest(WORKER, SWARM));

		expect(orchestrationOf(WORKER, read).steward).toBeUndefined();
	});
});

describe("a mark left on a hypha", () => {
	it("puts no hypha below it under it", () => {
		const middle = "QEST-20261025-MIDDLE";
		const read = store(
			quest(MISSION, null, { orchestrator: true }),
			quest(middle, MISSION),
			quest(LOOP, middle),
		);

		expect(orchestrationOf(LOOP, read)).toEqual({});
		expect(orchestrationOf(middle, read)).toEqual({});
	});

	it("says nothing of the hypha that bears it", () => {
		const read = store(
			quest(MISSION, null, { orchestrator: true }),
			quest(SWARM, MISSION, { orchestrator: true }),
		);

		expect(orchestrationOf(MISSION, read)).toEqual({});
		expect(orchestrationOf(SWARM, read)).toEqual({});
	});

	it("is not followed by the name a README gives one, either", () => {
		const read = store(
			quest(MISSION, null, { orchestrator: true }),
			quest(KARST, null, { _extra: { orchestratedBy: MISSION } }),
			quest(WORKER, KARST),
		);

		expect(orchestrationOf(KARST, read)).toEqual({});
		expect(orchestrationOf(WORKER, read)).toEqual({});
	});

	it("is on its own with nothing above it", () => {
		expect(orchestrationOf(KARST, store(quest(KARST, null)))).toEqual({});
	});

	it("is nothing for a hypha that can't be read", () => {
		expect(orchestrationOf(KARST, store())).toEqual({});
	});
});
