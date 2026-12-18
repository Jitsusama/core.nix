/**
 * What stands open on a quest, the one count the seal and a session's
 * own reading both go by: its plan's unchecked items, the quests under
 * it still live, its changes that may be open and what it has waiting
 * on the person.
 */

import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	keepProposed,
	ownerFolder,
} from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import {
	openCount,
	openOnQuest,
	questsListed,
} from "../../../lib/mesh/open-on-quest.ts";
import { addWaiting, waitingFile } from "../../../lib/mesh/waiting.ts";
import {
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";

const QUEST = "QEST-20261215-ABC123";
const PLAN = "PLAN-20261215-PLAN01";
const NOON = Date.parse("2026-12-15T12:00:00Z");

const questState = useQuestsRoot();
let folder: string;
beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "open-on-quest-"));
});
afterEach(() => rmSync(folder, { recursive: true, force: true }));

const ownChangesDir = () => join(folder, "own-changes");
const waitingDir = () => join(folder, "waiting");

/** What stands open on `QUEST` as its folder and the machine's records say. */
function open(questDir: string | undefined) {
	return openOnQuest(
		{
			questDir,
			index: discoverQuests(questState().questsRoot).index,
			ownChanges: ownChangesDir(),
			waiting: waitingDir(),
		},
		QUEST,
	);
}

/** Keeps one thing of `QUEST` as waiting on the person. */
function waitsOnThem(): void {
	addWaiting(waitingDir(), {
		id: "a",
		title: "Press the button",
		why: "only a hand can",
		minutes: 1,
		window: null,
		quest: QUEST,
		ready: true,
		doneWhen: { by: "person" },
	});
}

/** A pull request's page in a made-up repository. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

describe("what stands open on a quest", () => {
	it("is nothing on a quest with no plan, no quest under it, no change and nothing waiting", () => {
		const dir = seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(open(dir)).toEqual({
			planUnchecked: 0,
			liveChildren: 0,
			changes: 0,
			waiting: 0,
		});
		expect(openCount(open(dir))).toBe(0);
	});

	it("counts each of the four once: plan items unchecked, quests under it still live, changes that may be open, what waits on the person", () => {
		const dir = seedQuest(questState(), "Calm Water", {
			id: QUEST,
			primaryPlanId: PLAN,
		});
		seedDocument(
			dir,
			{ id: PLAN },
			"\n- [x] one\n- [ ] two\n- [ ] three\n- [ ] four\n",
		);
		for (const [id, status] of [
			["QEST-20261215-LIVE01", "active"],
			["QEST-20261215-LIVE02", "paused"],
			["QEST-20261215-DONE03", "concluded"],
			["QEST-20261215-GONE04", "retired"],
		] as const) {
			seedQuest(questState(), "Under It", { id, parent: QUEST, status });
		}
		seedQuest(questState(), "Beside It", { id: "QEST-20261215-OTHER5" });
		keepProposed(ownChangesDir(), QUEST, [pull(1), pull(2), pull(3)]);
		const [first, second] = ownChanges(ownChangesDir(), QUEST);
		if (!first || !second) throw new Error("the changes were not kept");
		keepStands(first, { state: "merged", readAt: NOON, onTrunk: true });
		keepStands(second, { state: "open", readAt: NOON });
		waitsOnThem();

		expect(open(dir)).toEqual({
			planUnchecked: 3,
			liveChildren: 2,
			changes: 2,
			waiting: 1,
		});
		expect(openCount(open(dir))).toBe(3 + 2 + 2 + 1);
	});

	it("counts no item of a sporulated primary plan, and an aborted one's only until something the quest delivered has reached the person", () => {
		const boxes = "\n- [ ] _first checklist item_\n- [ ] two\n";
		const sporulated = seedQuest(questState(), "Calm Water", {
			primaryPlanId: "PLAN-20261215-SPORED",
		});
		seedDocument(
			sporulated,
			{ id: "PLAN-20261215-SPORED", stage: "concluded" },
			boxes,
		);
		const aborted = seedQuest(questState(), "Still Water", {
			id: QUEST,
			primaryPlanId: PLAN,
		});
		seedDocument(aborted, { id: PLAN, stage: "retired" }, boxes);
		/** What is open on the aborted one, with `landed` on trunk and `notOn` of them on no machine. */
		const having = (landed: number, notOn: number) =>
			openOnQuest(
				{
					questDir: aborted,
					index: undefined,
					ownChanges: ownChangesDir(),
					waiting: waitingDir(),
				},
				QUEST,
				{
					landed,
					unread: 0,
					notOn: new Array(notOn).fill({
						url: pull(1),
						machines: ["kestrel"],
						nowhere: true,
					}),
				},
			).planUnchecked;

		expect([
			open(sporulated).planUnchecked,
			open(aborted).planUnchecked,
			having(0, 0),
			having(1, 1),
			having(1, 0),
			having(2, 1),
		]).toEqual([0, 2, 2, 2, 0, 0]);
	});

	it("counts no plan item where no folder of the quest's is given", () => {
		seedQuest(questState(), "Calm Water", { id: QUEST, primaryPlanId: PLAN });

		expect(open(undefined).planUnchecked).toBe(0);
	});

	it("says the plan's items are not known where the plan the README names is not there, and which file it is", () => {
		const dir = seedQuest(questState(), "Calm Water", {
			id: QUEST,
			primaryPlanId: PLAN,
		});

		expect(open(dir)).toMatchObject({
			planUnchecked: undefined,
			planUnread: "plan",
		});
		expect(openCount(open(dir))).toBe(1);
	});

	it("says the plan's items are not known where the README is there and can't be read as one", () => {
		const dir = seedQuest(questState(), "Calm Water", { id: QUEST });
		const index = discoverQuests(questState().questsRoot).index;
		writeFileSync(join(dir, "README.md"), "# Calm Water\n\nno front matter\n");

		const read = openOnQuest(
			{
				questDir: dir,
				index,
				ownChanges: ownChangesDir(),
				waiting: waitingDir(),
			},
			QUEST,
		);

		expect(read).toMatchObject({
			planUnchecked: undefined,
			planUnread: "readme",
		});
		expect(openCount(read)).toBe(1);
	});

	it("says what waits on the person is not known where its file is there and can't be parsed, and none where there is no file", () => {
		const dir = seedQuest(questState(), "Calm Water", { id: QUEST });
		const none = open(dir).waiting;
		waitsOnThem();
		writeFileSync(waitingFile(waitingDir(), QUEST), "{ torn");

		expect([none, open(dir).waiting]).toEqual([0, undefined]);
		expect(openCount(open(dir))).toBe(1);
	});

	it("counts each thing not known as one, and each beside what is known", () => {
		expect(
			openCount({
				planUnchecked: undefined,
				planUnread: "plan",
				liveChildren: undefined,
				changes: undefined,
				waiting: undefined,
			}),
		).toBe(4);
		expect(
			openCount({
				planUnchecked: 3,
				liveChildren: undefined,
				changes: 2,
				waiting: undefined,
			}),
		).toBe(3 + 1 + 2 + 1);
	});

	it("says the quests under it are not known where no quests could be read, which counts as one thing open", () => {
		seedQuest(questState(), "Under It", {
			id: "QEST-20261215-LIVE01",
			parent: QUEST,
		});

		expect(
			openOnQuest(
				{
					questDir: undefined,
					index: undefined,
					ownChanges: ownChangesDir(),
					waiting: waitingDir(),
				},
				QUEST,
			).liveChildren,
		).toBeUndefined();
	});

	// One who may read anything reads it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"says the changes are not known where their record can't be read, which counts as one thing open",
		() => {
			const dir = seedQuest(questState(), "Calm Water", { id: QUEST });
			keepProposed(ownChangesDir(), QUEST, [pull(1), pull(2)]);
			const kept = ownerFolder(ownChangesDir(), QUEST);
			chmodSync(kept, 0o000);
			try {
				expect(open(dir).changes).toBeUndefined();
				expect(openCount(open(dir))).toBe(1);
			} finally {
				chmodSync(kept, 0o700);
			}
		},
	);
});

describe("the quests a machine lists", () => {
	it("holds every quest under the folder of quests", () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		const listed = questsListed(questState().questsRoot);

		expect([...(listed?.quests.keys() ?? [])]).toEqual([QUEST]);
	});

	it("holds no quest, as a thing known, where there is no folder of quests", () => {
		const listed = questsListed(join(folder, "no-quests"));

		expect(listed?.quests.size).toBe(0);
	});

	// One who may read anything lists it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"is not known where the folder of quests is there and can't be listed, though what is in it can be reached",
		() => {
			seedQuest(questState(), "Calm Water", { id: QUEST });
			const quests = questState().questsRoot;
			chmodSync(quests, 0o300);
			try {
				expect(questsListed(quests)).toBeUndefined();
			} finally {
				chmodSync(quests, 0o700);
			}
		},
	);
});
