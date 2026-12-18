/**
 * The words the keeping machine refuses a close asked from another
 * machine with: which say comes first where two refuse, and that each
 * names its machine first, stays under the length a node carries
 * whole, and ends on something the asking session can do.
 */

import { describe, expect, it } from "vitest";
import {
	type Facts,
	noAsker,
	noRecord,
	noShape,
	noUndo,
	refusal,
} from "../../../../../../extensions/quest-workflow/verbs/far/there/judged.ts";

/** A machine's name as long as one may be. */
const LONG = "v2s-kestrel-provider-abc123-179664";
const QUEST = "QEST-20261218-AVB9W0";

const facts = (over: Partial<Facts> = {}): Facts => ({
	machine: LONG,
	id: QUEST,
	address: "K3STRL",
	verb: "autolyse",
	steward: false,
	asker: "K3STRL",
	split: false,
	row: undefined,
	extending: [],
	waiting: 0,
	held: undefined,
	faults: 0,
	...over,
});

/** Each refusal there is, at the longest a machine's name is. */
const EVERY: readonly (readonly [string, string | undefined])[] = [
	["no record", noRecord(LONG, QUEST)],
	["no shape", noShape(LONG)],
	["no asker handed", noAsker(LONG)],
	["no close to undo", noUndo(LONG, QUEST, "K3STRL")],
	["the person's", refusal(facts({ asker: "person" }))],
	["a steward", refusal(facts({ steward: true }))],
	["no asker named", refusal(facts({ asker: undefined }))],
	["another's", refusal(facts({ address: "SK1FF2" }))],
	["a split", refusal(facts({ split: true }))],
	["kept open", refusal(facts({ row: "left" }))],
	["a row waits", refusal(facts({ row: "waits" }))],
	["extended", refusal(facts({ extending: ["AVB9W0", "T3RN22"] }))],
	["waiting unread", refusal(facts({ waiting: undefined }))],
	["waiting", refusal(facts({ waiting: 12 }))],
	["a line unanswered", refusal(facts({ held: { unanswered: "AVB9W0" } }))],
	["a log elsewhere", refusal(facts({ held: { unread: [LONG] } }))],
	["a log nowhere", refusal(facts({ held: { unread: [] } }))],
	["a record not whole", refusal(facts({ faults: 14 }))],
];

describe("what the keeping machine refuses a close with", () => {
	it("closes where nothing holds it", () => {
		expect(refusal(facts())).toBeUndefined();
	});

	it("regresses a hypha whose record is not whole, which it won't autolyse", () => {
		expect(refusal(facts({ verb: "regress", faults: 3 }))).toBeUndefined();
	});

	it.each(EVERY)("names its machine first, for %s", (_, why) => {
		expect(why?.slice(0, LONG.length)).toBe(LONG);
	});

	it.each(EVERY)(
		"is under 240 letters at a machine's longest name, for %s",
		(_, why) => {
			expect(LONG).toHaveLength(34);
			expect(why?.length).toBeLessThan(240);
		},
	);

	it.each(EVERY)(
		"ends on what the asking session can do, after a colon, for %s",
		(_, why) => {
			expect(why).toMatch(/: (ask|tell|leave|end|have|regress|feed) [^:]+\.$/u);
		},
	);

	it("says a line the person typed that has no reply, and lays no row", () => {
		expect(
			refusal(facts({ machine: "osprey", held: { unanswered: "AVB9W0" } })),
		).toBe(
			`osprey holds a line the person typed to a session of ${QUEST}, AVB9W0, with no finished reply, so it is theirs first: leave it open, lay no row, and tell AVB9W0 the line waits.`,
		);
	});

	it("names the machine that lists a session whose log it lacks", () => {
		expect(
			refusal(facts({ machine: "osprey", held: { unread: ["tern"] } })),
		).toBe(
			`osprey lacks the log of a session of ${QUEST}, which may hold the person's line, so it stays open: ask a cell on tern, which lists that session, to close it by its id.`,
		);
	});

	it("says how much of a record is to put right before an autolyse", () => {
		expect(refusal(facts({ machine: "osprey", faults: 2 }))).toBe(
			`osprey's record of ${QUEST} is not whole (2 to put right), so it is not autolysed: regress it with a reason, or have its own session put the record right first.`,
		);
	});

	it.each([
		[
			"the person's before a steward's",
			{ asker: "person", steward: true },
			/names the person/u,
		],
		[
			"a steward's before another asker's",
			{ steward: true, address: "SK1FF2" },
			/steward of the person's/u,
		],
		[
			"another asker's before a row",
			{ address: "SK1FF2", row: "waits" },
			/not SK1FF2/u,
		],
		[
			"a row before a session",
			{ row: "waits", extending: ["AVB9W0"] },
			/for the person's word/u,
		],
		[
			"a session before what waits",
			{ extending: ["AVB9W0"], waiting: 3 },
			/still extends/u,
		],
		[
			"what waits before a log",
			{ waiting: 3, held: { unread: [] } },
			/holds 3 waiting/u,
		],
		[
			"a log before the record's faults",
			{ held: { unread: [] }, faults: 2 },
			/lacks the log/u,
		],
	] as const)("says %s", (_, over, says) => {
		expect(refusal(facts(over))).toMatch(says);
	});
});
