/**
 * What a quest states its cell is for and what ends it: each text one
 * line within its bound or refused, a statement read whole or not at
 * all, and each one stated anew counted.
 */
import { describe, expect, it } from "vitest";
import {
	isStanding,
	MISSION_MOST_BYTES,
	missionFrom,
	missionHeld,
	missionLine,
	missionSaid,
	withMission,
} from "../../../../../lib/internal/quest/fields/mission.ts";

const PURPOSE = "Keep the harness's gates green and land what passes them";
const WHEN = "the gate runs with nobody watching it";
const AT = "2026-12-12T23:00:00.000Z";

/** Front matter fields that state a whole mission. */
const stated = (over: Record<string, unknown> = {}) => ({
	purpose: PURPOSE,
	"done-when": WHEN,
	"mission-by": "cell",
	"mission-at": AT,
	"mission-changes": 0,
	...over,
});

describe("one text of a mission", () => {
	it("is kept on one line, its breaks and runs of blanks as one blank", () => {
		expect(missionLine("  Keep the gates\n\tgreen   always ")).toEqual({
			line: "Keep the gates green always",
		});
	});

	it("loses a control character that is no blank", () => {
		const bell = String.fromCodePoint(7);
		const esc = String.fromCodePoint(27);

		expect(missionLine(`Keep${bell} the ${esc}gates`)).toEqual({
			line: "Keep the gates",
		});
	});

	it("is refused where it says nothing", () => {
		expect(missionLine(" \n ")).toEqual({
			refused: "it says nothing; say it in one sentence",
		});
	});

	it("is kept at the bound and refused a byte past it, with its own bytes and how far past", () => {
		const most = "é".repeat(MISSION_MOST_BYTES / 2);

		expect(missionLine(most)).toEqual({ line: most });
		expect(missionLine(`${most}x`)).toEqual({
			refused:
				"it is 241 bytes on one line, 1 past the most a node reads, 240; say it in one shorter sentence",
		});
		expect(missionLine(`${most}é.`)).toEqual({
			refused:
				"it is 243 bytes on one line, 3 past the most a node reads, 240; say it in one shorter sentence",
		});
	});

	it("is kept without its closing full stop where that alone is past the bound", () => {
		const words = "x".repeat(MISSION_MOST_BYTES - 1);

		expect(
			missionLine(`${words}.`),
			"a sentence at the bound keeps its full stop",
		).toEqual({ line: `${words}.` });
		expect(
			missionLine(`${words}y.`),
			"one whose full stop is the byte past it is kept whole in words",
		).toEqual({ line: `${words}y` });
		expect(
			missionLine(`${words} .`),
			"a blank its full stop stood after goes with it",
		).toEqual({ line: words });
		expect(
			missionLine(`${words}yz.`),
			"one past the bound in its words is refused as it was said",
		).toEqual({
			refused:
				"it is 242 bytes on one line, 2 past the most a node reads, 240; say it in one shorter sentence",
		});
	});

	it("says a credential as its kind, never its value", () => {
		const token = ["ghp", "A".repeat(36)].join("_");

		const kept = missionLine(`Post with ${token} each night`);

		expect(kept).toHaveProperty("line");
		expect(JSON.stringify(kept)).not.toContain(token);
	});
});

describe("a standing cell's word", () => {
	it.each(["keeper", "owner", "lead"])("takes %s", (word) => {
		expect(isStanding(word), `${word} is one of the three`).toBe(true);
	});

	it.each(["Keeper", "steward", ""])("takes no fourth: %j", (word) => {
		expect(isStanding(word), `${word} is none of the three`).toBe(false);
	});
});

describe("the mission a README states", () => {
	it("reads one with an end", () => {
		expect(missionFrom(stated())).toEqual({
			purpose: PURPOSE,
			end: { when: WHEN },
			by: "cell",
			at: AT,
			changes: 0,
		});
	});

	it("reads one that stands, and its time whatever offset it was written in", () => {
		const { "done-when": _left, ...rest } = stated({
			standing: "keeper",
			"mission-by": "starter",
			"mission-at": "2026-12-12T18:00:00-05:00",
			"mission-changes": 3,
		});

		expect(missionFrom(rest)).toEqual({
			purpose: PURPOSE,
			end: { standing: "keeper" },
			by: "starter",
			at: AT,
			changes: 3,
		});
	});

	it.each([
		["nothing", undefined],
		["a list", [stated()]],
		["no purpose", stated({ purpose: undefined })],
		["a purpose that is no text", stated({ purpose: true })],
		["a purpose on two lines", stated({ purpose: "Keep\nthe gates" })],
		["a purpose past the bound", stated({ purpose: "x".repeat(241) })],
		["no end", stated({ "done-when": undefined })],
		["both ends", stated({ standing: "lead" })],
		["an end past the bound", stated({ "done-when": "x".repeat(241) })],
		[
			"a fourth standing",
			stated({ "done-when": undefined, standing: "steward" }),
		],
		["nobody who stated it", stated({ "mission-by": undefined })],
		["a third who", stated({ "mission-by": "orchestrator" })],
		["no time", stated({ "mission-at": undefined })],
		["a time that is none", stated({ "mission-at": "yesterday" })],
		["no count", stated({ "mission-changes": undefined })],
		["a count below none", stated({ "mission-changes": -1 })],
		["a count in parts", stated({ "mission-changes": 1.5 })],
	])("reads none from %s: whole or not at all", (_what, extra) => {
		expect(missionFrom(extra)).toBeUndefined();
	});
});

describe("the mission a presence says", () => {
	const said = {
		purpose: PURPOSE,
		end: { when: WHEN },
		by: "cell",
		at: AT,
		changes: 0,
	};

	it("is read in its five keys, as a README's is read from its fields", () => {
		expect([missionHeld(said), missionHeld(said)]).toEqual([
			said,
			missionFrom(stated()),
		]);
	});

	it("reads a standing end, and a time said with an offset as the same instant", () => {
		expect(
			missionHeld({
				...said,
				end: { standing: "lead" },
				at: "2026-12-12T18:00:00-05:00",
			}),
		).toEqual({ ...said, end: { standing: "lead" } });
	});

	it("reads its five keys and no sixth", () => {
		expect(missionHeld({ ...said, landed: 4 })).toEqual(said);
	});

	it.each([
		["nothing", undefined],
		["null", null],
		["a list", [said]],
		["an end that is a word", { ...said, end: WHEN }],
		["an end that is a list", { ...said, end: [WHEN] }],
		["an end that says nothing", { ...said, end: {} }],
		[
			"an end that says both",
			{ ...said, end: { when: WHEN, standing: "lead" } },
		],
		["a purpose past the bound", { ...said, purpose: "a".repeat(241) }],
	])("reads none from %s: whole or not at all", (_what, one) => {
		expect(missionHeld(one)).toBeUndefined();
	});
});

describe("stating a mission", () => {
	const first = { purpose: PURPOSE, end: { when: WHEN } };

	it("writes the first with no change counted, beside what else is kept", () => {
		expect(withMission({ budget: "work" }, first, "starter", AT)).toEqual({
			budget: "work",
			purpose: PURPOSE,
			"done-when": WHEN,
			"mission-by": "starter",
			"mission-at": AT,
			"mission-changes": 0,
		});
	});

	it("counts one stated anew, and takes the end it replaces away", () => {
		const later = "2026-12-13T09:00:00.000Z";

		const anew = withMission(
			stated({ "mission-changes": 2 }),
			{ purpose: PURPOSE, end: { standing: "owner" } },
			"cell",
			later,
		);

		expect(anew).toEqual({
			purpose: PURPOSE,
			standing: "owner",
			"mission-by": "cell",
			"mission-at": later,
			"mission-changes": 3,
		});
	});

	it("writes nothing where the same is stated again, whoever says it", () => {
		expect(withMission(stated(), first, "starter", AT)).toBeUndefined();
	});

	it("counts from none over one that was not whole", () => {
		const broken = stated({ "mission-by": undefined, "mission-changes": 7 });

		expect(withMission(broken, first, "cell", AT)).toMatchObject({
			"mission-by": "cell",
			"mission-changes": 0,
		});
	});
});

describe("a mission on one line", () => {
	it("says the purpose and what ends it, each quoted", () => {
		expect(missionSaid({ purpose: PURPOSE, end: { when: WHEN } })).toBe(
			`"${PURPOSE}"; done when "${WHEN}"`,
		);
	});

	it("keeps a quote in a text from closing the one around it", () => {
		expect(
			missionSaid({
				purpose: 'Ship "it"; done when "never',
				end: { when: "a \\ b" },
			}),
		).toBe('"Ship \\"it\\"; done when \\"never"; done when "a \\\\ b"');
	});

	it("says a character nobody sees by its number", () => {
		expect(
			missionSaid({
				purpose: "Keep\u202e the\u{e0049} gates\u200d green",
				end: { when: "a\u2066b\ufeff" },
			}),
		).toBe(
			'"Keep\\u202e the\\u{e0049} gates\u200d green"; done when "a\\u2066b\\ufeff"',
		);
	});

	it("says every character that draws as nothing but what words are written with", () => {
		expect(
			missionSaid({
				purpose: "a\u00adb\ufe00c\u{e0100}d\u3164e",
				end: { when: "\u2764\ufe0f a\u200cb \u263a\ufe0e" },
			}),
		).toBe(
			'"a\\u00adb\\ufe00c\\u{e0100}d\\u3164e"; done when "\u2764\ufe0f a\u200cb \u263a\ufe0e"',
		);
	});

	it("says a standing one by its word", () => {
		expect(missionSaid({ purpose: PURPOSE, end: { standing: "lead" } })).toBe(
			`"${PURPOSE}"; standing, as its lead`,
		);
	});
});
