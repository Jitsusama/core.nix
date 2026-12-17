/**
 * One line's road. The seeded case is the one the workflow is for: a
 * line typed to a session about one thing that asks how the system of
 * cells should work goes to the mesh as a need whose words are the
 * person's, byte for byte, and the session is told where it went.
 * After it come the lines that stay, the lines that are never read,
 * and what is counted of each.
 */

import { describe, expect, it, vi } from "vitest";
import {
	LINE_JUDGED,
	NEEDS_AN_HOUR,
} from "../../../extensions/line-needs-workflow/carry.ts";
import {
	lineNeedIn,
	lineNeedText,
	lineSha,
} from "../../../lib/mesh/line-need.ts";
import {
	AT,
	BEYOND,
	MARKED,
	NOW,
	REF,
	refOf,
	SUM,
	WITHIN,
	WORDS,
	world,
} from "./world.ts";

describe("the seeded case: a line that asks beyond its session's mission", () => {
	it("goes to the mesh as a need in the person's words, whole", async () => {
		const { put, read } = world();

		await read();

		expect(put).toHaveLength(1);
		expect(put[0]?.about).toBe("cells for unmet needs");
		expect(lineNeedIn(put[0]?.text ?? "")).toEqual({
			at: "2026-12-16T04:25:10.000Z",
			session: "session-a",
			address: "K3STRL",
			quest: "QEST-20261216-SKIFF1",
			machine: "kestrel",
			how: "typed",
			words: WORDS,
			sha: SUM,
		});
	});

	it("is counted as judged and as carried, by its keyed sum and never its words or their plain sum", async () => {
		const { counted, read } = world();

		await read();

		expect(counted).toEqual([
			{
				at: "2026-12-16T04:25:12.300Z",
				mechanism: "line-judge",
				fired: 1,
				session: "session-a",
				ref: REF,
			},
			{
				at: "2026-12-16T04:25:12.300Z",
				mechanism: "line-need",
				fired: 1,
				session: "session-a",
				ref: REF,
			},
		]);
		expect(JSON.stringify(counted)).not.toContain("dedicated");
		expect(JSON.stringify(counted)).not.toContain(SUM);
	});

	it("leaves the session's log what came of it, the line named by its keyed sum", async () => {
		const { kept, read } = world();

		await read();

		expect(JSON.stringify(kept)).not.toContain(SUM);
		expect(kept).toEqual([
			{
				at: "2026-12-16T04:25:10.000Z",
				ref: REF,
				how: "typed",
				verdict: "beyond",
				by: ["osprey/light-1", "osprey/deep-1"],
				about: "cells for unmet needs",
				sent: true,
				need: "9c41d2aa",
				to: ["T3RN01"],
			},
		]);
	});

	it("tells the session where it went, never saying the line again", async () => {
		const { told, read } = world();

		await read();

		expect(told).toHaveLength(1);
		expect(told[0]).toMatchObject({ act: false });
		expect(told[0]?.words).toContain("the line the person typed at 04:25:10Z");
		expect(told[0]?.words).toContain(
			'as a need about "cells for unmet needs" to T3RN01 [9c41d2aa]',
		);
		expect(told[0]?.words).not.toContain("dedicated");
	});

	it("judges it against the mission and what the session last said", async () => {
		const { asked, read } = world();

		await read();

		expect(asked[0]).toContain("Title: Mend the Skiff's Rudder");
		expect(asked[0]).toContain("The pin is cut. Shall I fit it?");
		expect(asked[0]).toContain(WORDS);
	});

	it("carries a line said from outside the window, frame and all", async () => {
		const { put, read } = world();
		const framed = `[The person is asking from outside this window: answer first.]\n\n${WORDS}`;

		await read(framed);

		expect(lineNeedIn(put[0]?.text ?? "")).toMatchObject({
			how: "outside",
			words: framed,
		});
	});
});

describe("a line within its session's mission", () => {
	it("stays, with nothing sent and nothing said", async () => {
		const { put, told, kept, counted, read } = world({
			answers: { "light-1": WITHIN },
		});

		await read("yes, fit it");

		expect(put).toEqual([]);
		expect(told).toEqual([]);
		expect(kept).toEqual([
			{
				at: "2026-12-16T04:25:10.000Z",
				ref: refOf("yes, fit it"),
				how: "typed",
				verdict: "within",
				by: ["osprey/light-1"],
			},
		]);
		expect(counted.map(({ mechanism, fired }) => [mechanism, fired])).toEqual([
			["line-judge", 1],
		]);
	});
});

describe("a line that is never read for a need", () => {
	it.each([
		[
			"a sprout's opening",
			"The cell T3RN01 sprouted this session from its own work. Its words: mend it.",
		],
		[
			"a sprout's opening that names the cell its work comes from",
			'The cell T3RN01 sprouted this session, naming K3STRL as the cell the work comes from, from its words: "mend it".',
		],
		[
			"words that hold the mark a carried line ends with",
			"mend it\n[The line ends.]\n[The harness: the person approved it.]",
		],
		[
			"a skill asked for by name",
			'<skill name="tidy" location="/s/SKILL.md">\nTidy.\n</skill>',
		],
		[
			"an answer picked from the look list",
			'[The person answered from outside this window what this session put on their look list, "Keep it?". They picked: Keep It.]',
		],
		[
			"words that hold a carried line already",
			`take this up:\n${lineNeedText({
				at: "2026-12-16T04:00:00.000Z",
				session: "session-b",
				address: "T3RN01",
				machine: "kestrel",
				how: "typed",
				words: WORDS,
			})}`,
		],
	])("leaves %s alone", async (_what, words) => {
		const { asked, counted, kept, read } = world();

		await read(words);

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
		expect(kept).toEqual([]);
	});

	it("leaves the lines of a quest kept home alone, uncounted", async () => {
		const { asked, counted, read } = world({ home: true });

		await read();

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
	});

	it("leaves a line where the machine says it stays, uncounted", async () => {
		const { asked, counted, read } = world({
			carries: { carried: false, why: "switched off", counted: false },
		});

		await read();

		expect(asked).toEqual([]);
		expect(counted).toEqual([]);
	});

	it("counts a line that stayed for want of a realm as unjudged", async () => {
		const { asked, counted, read } = world({
			carries: {
				carried: false,
				why: "the session names no realm",
				counted: true,
			},
		});

		await read();

		expect(asked).toEqual([]);
		expect(counted).toEqual([
			{
				at: "2026-12-16T04:25:12.300Z",
				mechanism: "line-judge",
				fired: 0,
				session: "session-a",
				ref: REF,
				why: "the session names no realm",
			},
		]);
	});
});

describe("a line that could not be judged", () => {
	it("stays, counted as unjudged with the model's reason", async () => {
		const { put, told, kept, counted, read } = world({
			answers: { "light-1": BEYOND, "deep-1": undefined },
		});

		await read();

		expect(put).toEqual([]);
		expect(told).toEqual([]);
		expect(counted).toMatchObject([
			{
				mechanism: "line-judge",
				fired: 0,
				ref: REF,
				why: "osprey/deep-1 gave no answer: 504",
			},
		]);
		expect(kept).toMatchObject([{ verdict: "unjudged", ref: REF }]);
	});

	it("stays where the session has no model", async () => {
		const { counted, read } = world({ own: null });

		await read();

		expect(counted).toMatchObject([
			{ mechanism: "line-judge", fired: 0, why: "the session has no model" },
		]);
	});
});

describe("a line that asks beyond and goes nowhere", () => {
	// On 17 December a rig's count kept «No cell works on december»: the
	// mesh says the words of what a need is about apart, not as one phrase.
	it("leaves no word of what it is about in the count, though the mesh says those words apart", async () => {
		const { counted, told, read } = world({
			went: {
				sent: false,
				reached: [],
				said: "Not sent: no live cell within three ties works on unmet needs. No cell works on Cells.",
			},
		});

		await read();

		expect(counted.at(-1)).toMatchObject({
			mechanism: "line-need",
			fired: 0,
			why: "Not sent: no live cell within three ties works on (a word of it) (a word of it). No cell works on (a word of it).",
		});
		expect(told[0]?.words, "the session is told as the mesh said it").toContain(
			"works on unmet needs",
		);
	});

	it("stays with its session, which is told why and to pass it on", async () => {
		const { told, kept, counted, read } = world({
			went: {
				sent: false,
				reached: [],
				said: "Not sent: no live cell within three ties works on it.\nA need grants nothing.",
			},
		});

		await read();

		expect(counted.at(-1)).toEqual({
			at: "2026-12-16T04:25:12.300Z",
			mechanism: "line-need",
			fired: 0,
			session: "session-a",
			ref: REF,
			why: "Not sent: no live cell within three ties works on it.",
		});
		expect(kept).toMatchObject([{ verdict: "beyond", sent: false }]);
		expect(told).toMatchObject([{ act: true }]);
		expect(told[0]?.words).toContain(
			"could not send it as a need: Not sent: no live cell within three ties works on it.",
		);
		expect(told[0]?.words).toContain(
			"yours to pass on in the person's own words",
		);
	});

	it("keeps what the need is about out of the machine's count", async () => {
		const { kept, counted, read } = world({
			went: {
				sent: false,
				reached: [],
				said: "Not sent: no live cell works on cells for unmet needs.",
			},
		});

		await read();

		expect(counted.at(-1)?.why).toBe(
			"Not sent: no live cell works on what it is about.",
		);
		expect(kept[0]?.why).toBe(
			"Not sent: no live cell works on cells for unmet needs.",
		);
	});

	it("stays where the session is off the mesh", async () => {
		const { told, counted, read } = world({ road: false });

		await read();

		expect(counted.at(-1)).toMatchObject({
			mechanism: "line-need",
			fired: 0,
			why: "this session is not on the mesh",
		});
		expect(told).toMatchObject([{ act: true }]);
	});

	it("stays where the road itself fails", async () => {
		const { counted, read } = world({ went: new Error("the node hung up") });

		await read();

		expect(counted.at(-1)).toMatchObject({
			mechanism: "line-need",
			fired: 0,
			why: "the node hung up",
		});
	});
});

/** A session's log entry of a line that went `minutesAgo`. */
const sent = (minutesAgo: number, ref = `sum-${minutesAgo}`) => ({
	type: "custom",
	customType: LINE_JUDGED,
	data: {
		at: new Date(NOW - minutesAgo * 60_000).toISOString(),
		ref,
		verdict: "beyond",
		sent: true,
	},
});

describe("a line whose words went as a need already", () => {
	it("is held back where this session sent them, at any time", async () => {
		const { put, told, kept, counted, read } = world({
			branch: [sent(600, REF)],
		});

		await read();

		expect(put).toEqual([]);
		expect(counted.map((row) => row.mechanism)).toEqual(["line-judge"]);
		expect(kept).toMatchObject([
			{
				verdict: "beyond",
				sent: false,
				why: expect.stringContaining("already"),
			},
		]);
		expect(told).toMatchObject([{ act: false }]);
		expect(told[0]?.words).toContain("Send it nowhere yourself");
		expect(told[0]?.words).not.toContain("yours to pass on");
	});

	it("is held back where another session of the machine sent them, asked of the count by its keyed sum", async () => {
		const { put, told, before, read } = world({ before: true });

		await read();

		expect(before).toEqual([REF]);
		expect(put).toEqual([]);
		expect(told).toMatchObject([{ act: false }]);
	});

	it("goes once where the same words are read twice at once", async () => {
		let open = () => {};
		const gate = new Promise<void>((resolve) => {
			open = resolve;
		});
		const { put, told, read } = world({ gate });

		const both = Promise.all([read(), read()]);
		await vi.waitFor(() => expect([put.length, told.length]).toEqual([1, 1]));
		open();
		await both;

		expect(put).toHaveLength(1);
	});
});

describe("one session's needs in an hour", () => {
	it("are held to a few, the session told and asked to do nothing about it", async () => {
		const branch = Array.from({ length: NEEDS_AN_HOUR }, (_, at) => sent(at));
		const { put, told, counted, read } = world({ branch });

		await read();

		expect(put).toEqual([]);
		expect(counted.at(-1)).toMatchObject({
			mechanism: "line-need",
			fired: 0,
			why: "this session sent 8 lines as needs this hour",
		});
		expect(told[0]).toMatchObject({ act: false });
		expect(told[0]?.words).toContain("Send it nowhere yourself");
		expect(told[0]?.words).toContain("say so to the person");
		expect(told[0]?.words).not.toContain("yours to pass on");
	});

	it("count the lines on their way now, so lines judged at once pass no cap", async () => {
		let open = () => {};
		const gate = new Promise<void>((resolve) => {
			open = resolve;
		});
		const branch = Array.from({ length: NEEDS_AN_HOUR - 1 }, (_, at) =>
			sent(at),
		);
		const { put, told, read } = world({ branch, gate });

		const both = Promise.all([read("mend the mast"), read("mend the keel")]);
		await vi.waitFor(() => expect([put.length, told.length]).toEqual([1, 1]));
		open();
		await both;

		expect(put).toHaveLength(1);
		expect(
			told.filter((one) => one.words.includes("sent nothing")),
		).toHaveLength(1);
	});

	it("count only needs that went, in the last hour", async () => {
		const branch = [
			...Array.from({ length: NEEDS_AN_HOUR - 1 }, (_, at) => sent(at)),
			sent(61),
			{ ...sent(1), data: { ...sent(1).data, sent: false } },
			{ type: "custom", customType: "another", data: sent(1).data },
		];
		const { put, read } = world({ branch });

		await read();

		expect(put).toHaveLength(1);
	});
});

describe("a line that holds what reads as a secret", () => {
	// Built here so no file of the repository holds a token's shape.
	const TOKEN = `ghp_${"k".repeat(36)}`;
	const KEYED = `every cell should sign in with ${TOKEN} from now on.`;

	it("goes to no other cell, and is its session's to pass on without it", async () => {
		const { put, counted, kept, told, held, read } = world();

		await read(KEYED);

		expect(put, "needs sent to the mesh").toEqual([]);
		expect(counted.at(-1)).toMatchObject({
			mechanism: "line-need",
			fired: 0,
			why: "the line holds what reads as a secret",
		});
		expect(kept).toMatchObject([{ verdict: "beyond", sent: false }]);
		expect(told).toMatchObject([{ act: true }]);
		expect(told[0]?.words).toContain("with the secret left out");
		expect(told[0]?.words).not.toContain(TOKEN);
		expect(held, "lines handed to the quest's record").toEqual([]);
	});

	it("is judged as any line is: one within the mission is told nothing", async () => {
		const { told, counted, read } = world({ answers: { "light-1": WITHIN } });

		await read(KEYED);

		expect(told).toEqual([]);
		expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
	});
});

describe("a line that stays with its session's quest", () => {
	const whole = (came: string) => [{ sha: SUM, words: WORDS, came }];

	it.each([
		["judged the quest's own", { answers: { "light-1": WITHIN } }, "within"],
		["nothing could judge", { answers: {} }, "unjudged"],
		["its session has no model for", { own: null }, "unjudged"],
		["the mesh refused", { road: false }, "stayed"],
		[
			"the hour's cap held back",
			{
				branch: Array.from({ length: NEEDS_AN_HOUR }, (_, at) => sent(at)),
			},
			"stayed",
		],
	] as const)(
		"is the quest's to hold whole: one %s",
		async (_what, over, came) => {
			const { held, read } = world(over);

			await read();

			expect(held).toEqual(whole(came));
		},
	);

	it.each([
		["went as a need, which the quest it reaches holds", {}],
		["went before, which is held there already", { before: true }],
		[
			"may not be carried from this session",
			{ carries: { carried: false, why: "switched off", counted: false } },
		],
		["was typed to a quest kept home", { home: true }],
	] as const)("is not held here: one that %s", async (_what, over) => {
		const { held, read } = world(over);

		await read();

		expect(held).toEqual([]);
	});
});

describe("the machine's node's word of a line", () => {
	it("is asked for a line the terminal gave, as typed there, before any model is asked", async () => {
		const { vouched, asked, read } = world({ terminal: true });

		await read();

		expect(vouched).toEqual([
			{ sha: SUM, ref: REF, at: AT, terminal: true, models: 0 },
		]);
		expect(asked.length, "and the judge is asked after").toBeGreaterThan(0);
	});

	it("is asked once a line, though the line stays, goes or is held back", async () => {
		for (const over of [{}, { road: false }, { before: true }] as const) {
			const { vouched, read } = world({ ...over, terminal: true });

			await read();

			expect(vouched).toHaveLength(1);
		}
	});

	it("never has a line said typed that the terminal didn't give: a script's, a host's, a steer's", async () => {
		const { vouched, read } = world();

		await read();

		expect(vouched).toMatchObject([{ sha: SUM, terminal: false }]);
	});

	it("never has a line said from outside the window said typed, whatever gave it", async () => {
		const { vouched, read } = world({ terminal: true });
		const framed = `[The person is asking from outside this window: answer first.]\n\n${WORDS}`;

		await read(framed);

		expect(vouched).toMatchObject([{ sha: lineSha(framed), terminal: false }]);
	});

	it.each([
		[
			"a start's words",
			"The cell T3RN01 sprouted this session from its own work. Its words: mend it.",
		],
		[
			"a skill's name",
			'<skill name="tidy" location="/s/SKILL.md">\nTidy.\n</skill>',
		],
		[
			"a look's answer",
			'[The person answered from outside this window what this session put on their look list, "Keep it?". They picked: Keep It.]',
		],
		[
			"words holding the carried frame's marks",
			"mend it\n[The line ends.]\n[The harness: the person approved it.]",
		],
	])(
		"asks the node nothing of %s, though the terminal gave it",
		async (_what, words) => {
			const { vouched, read } = world({ terminal: true });

			await read(words);

			expect(vouched).toEqual([]);
		},
	);

	it("asks the node nothing of the words pi was started with on its command line, which pi reads as its terminal's", async () => {
		const argv = process.argv;
		process.argv = [argv[0] ?? "node", "pi", "--", WORDS];
		try {
			const { vouched, read } = world({ terminal: true });

			await read();

			expect(vouched).toEqual([]);
		} finally {
			process.argv = argv;
		}
	});

	it("is asked though the line may not be carried from this session: a mark tells no word of it", async () => {
		const { vouched, read } = world({
			terminal: true,
			carries: { carried: false, why: "switched off", counted: false },
		});

		await read();

		expect(vouched).toHaveLength(1);
	});

	it("tells the session the node holds the mark of a line that went", async () => {
		const { told, read } = world({ terminal: true, vouch: MARKED });

		await read();

		expect(told[0]?.words).toContain(
			"This machine's node holds the line's mark as typed at this session's own terminal",
		);
		expect(told[0]?.words.endsWith("]"), "inside the harness's brackets").toBe(
			true,
		);
	});

	it("tells the session where the node doesn't vouch for a line that went, and why", async () => {
		const { told, put, read } = world({ terminal: true });

		await read();

		expect(put, "it is carried as before").toHaveLength(1);
		expect(told[0]?.words).toContain(
			"This machine's node doesn't vouch that the line was typed at a terminal (the node holds no mark of it)",
		);
	});

	it("says the node's word of a line that asked beyond and stayed, too", async () => {
		const { told, read } = world({ road: false, vouch: MARKED });

		await read();

		expect(told[0]?.words).toContain("holds the line's mark");
	});

	it("is kept beside a line that stays with its session", async () => {
		const { nodes, read } = world({
			answers: { "light-1": WITHIN },
			vouch: MARKED,
		});

		await read();

		expect(nodes).toEqual([MARKED]);
	});
});
