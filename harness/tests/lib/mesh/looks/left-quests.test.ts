/**
 * The rotation over the quests no session is left on: who takes the
 * machine's turn, which quests are still asked about and in what
 * order, and what the landing of one says and is kept by.
 */

import { existsSync, mkdtempSync, rmSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { SAID_CHARS } from "../../../../lib/internal/session/wants.ts";
import { writeWhole } from "../../../../lib/internal/write-whole.ts";
import {
	keepLeftAsked,
	keptOfLeft,
	LEFT_ASKED_FOR_MS,
	LEFT_TURN_MS,
	leftLine,
	leftQuests,
	leftTurnDue,
	takeLeftTurn,
} from "../../../../lib/mesh/looks/left-quests.ts";
import {
	keepProposed,
	ownerFolder,
	saidElsewhereBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { keepJudged } from "../../../../lib/mesh/looks/untold.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const DAY = 24 * 60 * 60_000;
const COMMIT = "89abcdef0123456789abcdef0123456789abcdef";
const quest = (n: number) => `QEST-2026120${n}-LEFT0${n}`;
const pull = (n: number) => `https://github.com/acme/gadgets/pull/${n}`;

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "left-quests-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Quest `n` with one change, put up `ago` before noon, standing as said. */
function proposed(n: number, ago = DAY, stands?: Partial<Stands>): string {
	keepProposed(dir, quest(n), [pull(n)]);
	const [change] = ownChanges(dir, quest(n));
	if (change === undefined) throw new Error("the change is not kept");
	if (stands) {
		keepStands(change, { state: "open", readAt: NOON - 60_000, ...stands });
	}
	const at = new Date(NOON - ago);
	utimesSync(change.file, at, at);
	return change.file;
}

/** The quests in the rotation at noon, with `live` having a session. */
const rotation = (...live: number[]) =>
	leftQuests(dir, new Set(live.map(quest)), NOON).map((one) => one.quest);

describe("the machine's turn at its left quests", () => {
	it("is taken by the first session to look, and by no other for ten minutes", () => {
		expect(takeLeftTurn(dir, NOON), "the first to look").toBe(true);
		expect(takeLeftTurn(dir, NOON + 1), "one a moment later").toBe(false);
		expect(
			takeLeftTurn(dir, NOON + LEFT_TURN_MS - 1),
			"one just short of ten minutes on",
		).toBe(false);
	});

	it("is taken again ten minutes on, leaving one mark behind", () => {
		takeLeftTurn(dir, NOON);

		expect(takeLeftTurn(dir, NOON + LEFT_TURN_MS), "ten minutes on").toBe(true);

		const mark = (at: number) => join(dir, `.left-turn-${at / LEFT_TURN_MS}`);
		expect(existsSync(mark(NOON + LEFT_TURN_MS)), "its own mark").toBe(true);
		expect(existsSync(mark(NOON)), "the mark before it").toBe(false);
	});

	it("is never due on a machine that keeps no record of a quest's changes", () => {
		const none = join(dir, "own-changes");

		expect(leftTurnDue(none, NOON), "with no folder of records").toBe(false);
		expect(takeLeftTurn(none, NOON), "nor taken").toBe(false);

		keepProposed(none, quest(1), [pull(1)]);
		expect(leftTurnDue(none, NOON), "once a quest put one up").toBe(true);
	});

	it("is held across the boundary of two ten minutes", () => {
		takeLeftTurn(dir, NOON + LEFT_TURN_MS - 1_000);

		expect(
			takeLeftTurn(dir, NOON + LEFT_TURN_MS + 1_000),
			"two seconds after a turn, in the next ten minutes",
		).toBe(false);
	});

	it("is due until it is taken, and takes nothing by being looked at", () => {
		expect(leftTurnDue(dir, NOON), "before any turn").toBe(true);
		expect(leftTurnDue(dir, NOON), "looked at twice").toBe(true);
		takeLeftTurn(dir, NOON);

		expect(leftTurnDue(dir, NOON + 1), "once taken").toBe(false);
	});

	// A mark dated ahead reads as long ago, so the turn looks due; only
	// the mark being made new or not at all keeps a second session out.
	it("goes to one session alone where two find it due in the same ten minutes", () => {
		writeWhole(
			join(dir, `.left-turn-${NOON / LEFT_TURN_MS}`),
			`${NOON + DAY}\n`,
		);

		expect(leftTurnDue(dir, NOON + 1), "it looks due").toBe(true);
		expect(takeLeftTurn(dir, NOON + 1), "its mark is another's").toBe(false);
	});

	it("is not held for good by a mark a clock set back left ahead of now", () => {
		takeLeftTurn(dir, NOON + DAY);

		expect(takeLeftTurn(dir, NOON), "a day before the mark's time").toBe(true);
	});

	it("reads a mark it can't read by the ten minutes it is named for", () => {
		writeWhole(join(dir, `.left-turn-${NOON / LEFT_TURN_MS}`), "torn");

		expect(takeLeftTurn(dir, NOON + 60_000), "within its ten minutes").toBe(
			false,
		);
		expect(takeLeftTurn(dir, NOON + LEFT_TURN_MS), "past them").toBe(true);
	});
});

describe("the quests still asked about", () => {
	it("are those with a change put up and not yet read, or read open", () => {
		proposed(1);
		proposed(2, DAY, { state: "open" });

		expect(rotation()).toEqual([quest(1), quest(2)]);
	});

	it("leave out a quest a session is heard on", () => {
		proposed(1);
		proposed(2);

		expect(rotation(2)).toEqual([quest(1)]);
	});

	it("leave out a quest whose every change is closed or merged onto trunk and judged", () => {
		proposed(1, DAY, { state: "closed" });
		const file = proposed(2, DAY, {
			state: "merged",
			onTrunk: true,
			mergeRead: true,
		});
		keepJudged(file, "said", NOON);

		expect(rotation()).toEqual([]);
	});

	it("leave out a quest whose only open change another machine said", () => {
		proposed(1, DAY, { state: "closed" });
		keepProposed(saidElsewhereBeside(dir), quest(1), [pull(7)]);

		expect(
			ownChanges(dir, quest(1)).map((one) => one.url),
			"what the quest's readers are handed",
		).toEqual([pull(1), pull(7)]);
		expect(rotation(), "what this machine says landed").toEqual([]);
	});

	it("keep a quest whose change merged beneath another, off trunk", () => {
		proposed(1, DAY, { state: "merged", onTrunk: false });

		expect(rotation()).toEqual([quest(1)]);
	});

	it("keep a quest with a change on trunk still to be judged, however old", () => {
		proposed(1, 45 * DAY, {
			state: "merged",
			onTrunk: true,
			mergeRead: true,
			mergedAt: NOON - 60_000,
		});

		expect(rotation()).toEqual([quest(1)]);
	});

	it("keep a quest thirty days past its change's proposal, and no longer", () => {
		proposed(1, LEFT_ASKED_FOR_MS, { state: "open" });
		proposed(2, LEFT_ASKED_FOR_MS + 1_000, { state: "open" });

		expect(rotation()).toEqual([quest(1)]);
	});

	it("never open a quest's folder nothing was written in for thirty days", () => {
		proposed(1, DAY, { state: "open" });
		const folder = ownerFolder(dir, quest(1));
		const long = new Date(NOON - LEFT_ASKED_FOR_MS - 1_000);
		utimesSync(folder, long, long);

		expect(rotation()).toEqual([]);
	});

	it("come the one asked longest ago first, one never asked before them all", () => {
		for (const n of [1, 2, 3]) proposed(n);
		keepLeftAsked(dir, quest(1), NOON - 60_000);
		keepLeftAsked(dir, quest(2), NOON - 120_000);

		expect(rotation()).toEqual([quest(3), quest(2), quest(1)]);
	});
});

describe("the landing of a left quest's change", () => {
	const said = {
		ref: "gadgets#4",
		what: "Wind the Gadgets Daily",
		url: pull(4),
		commit: COMMIT,
		onto: "main",
		undo: `git revert -m 1 ${COMMIT}`,
	};
	const whose = { quest: quest(4), machine: "skiff" };

	it("says that no session was left and how it is undone, asking him to try nothing", () => {
		const line = leftLine(COMMIT);

		expect(line).toBe(
			"Merged with no session left to say what it changes for you. What undoes it: any session reverts 89abcde at your word.",
		);
		expect(
			line.length,
			"within what a landing's line is cut at",
		).toBeLessThanOrEqual(SAID_CHARS);
		// The launcher lists a landing under To Try where a part of its
		// line opens on a word that asks for an act, as "say" does.
		expect(
			line
				.split(/[.;:?!,]\s*/)
				.map((part) => part.split(" ")[0]?.toLowerCase()),
		).toEqual(["merged", "what", "any", ""]);
		expect(leftLine(undefined)).toContain("any session reverts it at your");
	});

	it("is kept under no session, as its quest's, marked as left and not as untold", () => {
		const landing = keptOfLeft(
			{ ...said, person: "any line", untold: true },
			NOON,
			whose,
		);

		expect(landing).toEqual({
			key: `${pull(4)}@${COMMIT}`,
			at: new Date(NOON).toISOString(),
			ref: "gadgets#4",
			what: "Wind the Gadgets Daily",
			person: leftLine(COMMIT),
			undo: `git revert -m 1 ${COMMIT}`,
			url: pull(4),
			commit: COMMIT,
			onto: "main",
			session: "",
			quest: quest(4),
			proposedBy: quest(4),
			repo: "acme/gadgets",
			machine: "skiff",
			noSession: true,
		});
	});

	it("says no session was left where the one that ended kept no line for it", () => {
		const landing = keptOfLeft({ ...said, noticeKind: "none" }, NOON, whose);

		expect(landing.person).toBe(leftLine(COMMIT));
		expect(landing.noticeKind).toBe("none");
	});

	it("keeps the line and the kind a session that ended left for it", () => {
		const landing = keptOfLeft(
			{ ...said, person: "Try winding one.", noticeKind: "interest" },
			NOON,
			whose,
		);

		expect(landing.person).toBe("Try winding one.");
		expect(landing.noticeKind).toBe("interest");
		expect(landing.noSession, "kept with no session left").toBe(true);
	});

	it("stays untold where a session merged it by the fault road", () => {
		const landing = keptOfLeft(
			{ ...said, person: "The fixed line.", untold: true, byFault: true },
			NOON,
			whose,
		);

		expect(landing.person).toBe("The fixed line.");
		expect(landing.untold, "a session merged it and told nothing").toBe(true);
		expect(landing.byFault, "by the fault road").toBe(true);
	});

	it("is kept by the same key on every machine that reads it", () => {
		const here = keptOfLeft({ ...said, untold: true }, NOON, whose);
		const there = keptOfLeft(
			{ ...said, url: `${pull(4)}/`, untold: true },
			NOON,
			{ quest: quest(4), machine: "yawl" },
		);

		expect(there.key).toBe(here.key);
	});
});
