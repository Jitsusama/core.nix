/**
 * A need that goes on past a cell that says it is none of its own:
 * what rides on its message and on that cell's answer, and how routing
 * reads who already said so.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	holderNamed,
	MOST_NOT_MINE,
	NEED_SCHEMA,
	needAsks,
	needPutIn,
	needPutOmni,
	notMineIn,
	notMineOmni,
} from "../../../lib/mesh/need-onward.ts";
import { keepNeedOnce, needsFile } from "../../../lib/mesh/need-route.ts";
import { omniRefusal } from "../../../lib/mesh/omni.ts";
import { AT, asked, cells, routeNeed, ties } from "./support/needs.ts";

const PUT = {
	id: "KESTRL/abc.123456",
	about: ["harness", "sprout", "answer"],
	by: ["harness"],
	passed: [],
};

describe("what a need's message carries", () => {
	it("reads back the need it was written with", () => {
		const omni = needPutOmni({ ...PUT, passed: ["OSPREY"] });

		expect(omniRefusal(omni), "a node carries it").toBeUndefined();
		expect(needPutIn({ omni })).toEqual({ ...PUT, passed: ["OSPREY"] });
	});

	it("reads back the cell it reached by one word alone that turned it away", () => {
		const walked = {
			...PUT,
			by: ["sprout", "answer"],
			passed: ["OSPREY"],
			alone: { cell: "OSPREY", word: "harness" },
		};
		const omni = needPutOmni(walked);

		expect(omniRefusal(omni), "a node carries it").toBeUndefined();
		expect(needPutIn({ omni })).toEqual(walked);
	});

	it("is no need where the record is another schema's or out of shape", () => {
		const need = { schema: NEED_SCHEMA, id: PUT.id, about: PUT.about };

		expect(needPutIn({}), "no omni").toBeUndefined();
		expect(
			needPutIn({ omni: { need: { ...need, schema: "omni.need/2" } } }),
			"another schema",
		).toBeUndefined();
		expect(
			needPutIn({ omni: { need: { ...need, about: [] } } }),
			"about nothing",
		).toBeUndefined();
		expect(
			needPutIn({ omni: { need: { ...need, about: ["two words"] } } }),
			"a word that is a line",
		).toBeUndefined();
		expect(
			needPutIn({ omni: { need: { ...need, id: "x".repeat(65) } } }),
			"an id past its length",
		).toBeUndefined();
		expect(
			needPutIn({ omni: { need: { ...need, passed: ["person"] } } }),
			"a passer that is no cell",
		).toBeUndefined();
		for (const alone of [
			"OSPREY",
			{ cell: "person", word: "harness" },
			{ cell: "OSPREY" },
			{ cell: "OSPREY", word: "two words" },
		]) {
			expect(
				needPutIn({ omni: { need: { ...need, alone } } }),
				`a cell reached alone said as ${JSON.stringify(alone)}`,
			).toBeUndefined();
		}
		expect(
			needPutIn({
				omni: {
					need: { ...need, passed: ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD"] },
				},
			}),
			"more passers than may say so",
		).toBeUndefined();
	});

	it("is not read as the need from the answer that turns it away", () => {
		const omni = notMineOmni({ id: PUT.id, holder: "OSPREY" });

		expect(needPutIn({ omni })).toBeUndefined();
		expect(notMineIn({ omni })).toEqual({ id: PUT.id, holder: "OSPREY" });
	});

	it("leaves out a holder that is no cell's address, the word still standing", () => {
		const said = { schema: NEED_SCHEMA, id: PUT.id, notMine: true };

		expect(
			notMineIn({ omni: { need: { ...said, holder: "the gate's cell" } } }),
		).toEqual({ id: PUT.id });
		expect(
			notMineIn({ omni: { need: { ...said, notMine: "yes" } } }),
			"only true says so",
		).toBeUndefined();
	});
});

describe("who a notMine names as holding the need", () => {
	it("names one address, in any letters, with or without its sign", () => {
		expect(holderNamed(" @osprey ")).toEqual({ holder: "OSPREY" });
		expect(holderNamed("TERN01")).toEqual({ holder: "TERN01" });
	});

	it("names nobody for unknown", () => {
		expect(holderNamed("Unknown")).toEqual({});
	});

	it("says why for anything else", () => {
		expect(holderNamed("the gate's cell")).toEqual({
			unfit: expect.stringContaining("or says unknown"),
		});
		expect(holderNamed("person"), "the person holds no need").toEqual({
			unfit: expect.stringContaining("neither"),
		});
	});
});

describe("what a need asks of the cell it reached", () => {
	it("says the words it was found by and how to send it on", () => {
		const said = needAsks(PUT, "1a2b3c4d");

		expect(said).toContain(
			"[1a2b3c4d] reached you as a need about harness sprout answer, found for you by harness alone, not by your name.",
		);
		expect(said).toContain("re set to its id and notMine naming the cell");
	});

	it("names who already turned it away, and a cell said to hold it", () => {
		const said = needAsks(
			{ ...PUT, by: [], passed: ["OSPREY", "TERN01"] },
			"1a2b3c4d",
		);

		expect(said).toContain("sent to you as the cell said to hold it");
		expect(said).toContain("OSPREY, TERN01 already said it is none of theirs.");
	});

	it("tells a cell said to hold it how to say what it takes, so a like need finds it first", () => {
		const said = needAsks({ ...PUT, by: [], passed: ["OSPREY"] }, "1a2b3c4d");

		expect(said).toMatch(
			/ or a cell of its own\. A need finds a cell by the words of its hypha's title and subjects, and those led this one to another cell, which named you\. Where work of this kind is yours, add it in a few plain words to your hypha's subjects \(hypha config, ref subjects= naming those it has and the new one\), and the next need like it reaches you on its first way\.$/,
		);
	});

	it("says nothing of subjects to a cell its own words found, nor to one no cell turned it away from", () => {
		expect(needAsks(PUT, "1a2b3c4d")).toMatch(/ or a cell of its own\.$/);
		expect(
			needAsks({ ...PUT, by: [], passed: ["KESTRL"] }, "1a2b3c4d"),
			"passed over by its asker alone",
		).toMatch(/ or a cell of its own\.$/);
	});

	it("names no asker that passed itself over as having turned it away", () => {
		expect(
			needAsks({ ...PUT, passed: ["KESTRL", "OSPREY"] }, "1a2b3c4d"),
		).toContain("not by your name. OSPREY already said it is none of theirs.");
		expect(
			needAsks({ ...PUT, passed: ["KESTRL"] }, "1a2b3c4d"),
			"passed over by its asker alone",
		).not.toContain("already said");
	});
});

describe("a need routed past who said it is none of theirs", () => {
	const reach = {
		foragers: cells({
			A: [],
			B: ["harness"],
			C: ["harness", "sprout"],
		}),
		ties: ties(["A", "B", 1], ["B", "C", 1]),
		hubs: [],
	};

	it("goes to the next cell that works on it, found through the one that passed", () => {
		const first = routeNeed(asked("A", "harness", "sprout"), reach);
		const next = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed: ["C"] },
			reach,
		);

		expect(first.fit, "C covers more of it").toBe("C");
		expect(next).toMatchObject({ fit: "B", path: ["B"], notMine: ["C"] });
		expect(
			next.ended,
			"C is there, so it is not named as ended",
		).toBeUndefined();
	});

	it("keeps no word where every cell that works on it said so", () => {
		const found = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed: ["B", "C"] },
			reach,
		);

		expect(found).toMatchObject({
			fit: null,
			path: [],
			words: [],
			notMine: ["B", "C"],
		});
	});

	it("is taken by nobody once as many said so as may", () => {
		const passed = ["X1", "X2", "X3"].slice(0, MOST_NOT_MINE);
		const found = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed },
			reach,
		);

		expect(found).toMatchObject({ fit: null, words: [], notMine: passed });
	});
});

describe("a need its asker passes itself over for", () => {
	const reach = {
		foragers: cells({
			A: ["harness", "sprout"],
			B: ["harness"],
			C: ["lanes"],
		}),
		ties: ties(["A", "B", 1], ["A", "C", 1]),
		hubs: [],
	};

	it("is its own where it names nobody", () => {
		const found = routeNeed(asked("A", "harness", "sprout"), reach);

		expect(found).toMatchObject({ fit: "A", path: [] });
	});

	it("goes to another cell that works on what the asker works on", () => {
		const found = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed: ["A"] },
			reach,
		);

		expect(found).toMatchObject({ fit: "B", path: ["B"], words: ["harness"] });
	});

	it("is kept as turned away by the cells that said so, never by its asker", () => {
		const own = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed: ["A"] },
			reach,
		);
		const sentOn = routeNeed(
			{ ...asked("A", "harness", "sprout"), passed: ["A", "B"] },
			reach,
		);

		expect(own.notMine, "no cell has seen it yet").toBeUndefined();
		expect(sentOn.notMine).toEqual(["B"]);
	});

	it("keeps no word where only the asker works on any of it", () => {
		const found = routeNeed({ ...asked("A", "sprout"), passed: ["A"] }, reach);

		expect(found).toMatchObject({ fit: null, path: [], words: [] });
	});

	it("is passed over under any address the asker answers to", () => {
		const found = routeNeed(
			{
				...asked("A2", "harness", "sprout"),
				selves: ["A"],
				passed: ["A"],
			},
			reach,
		);

		expect(found).toMatchObject({ fit: "B", path: ["B"] });
		expect(found.notMine, "under no address of its own").toBeUndefined();
	});
});

describe("a need's line kept on its way on", () => {
	let root: string;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "mesh-need-on-"));
	});

	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	it("is kept beside its first line, though asked in the same words a moment before", async () => {
		const line = {
			need: "A/1",
			asker: "A",
			words: ["harness"],
			at: AT,
			path: [],
			fit: null,
			cells: 3,
		};

		await keepNeedOnce(root, line);
		await keepNeedOnce(root, line);
		await keepNeedOnce(root, { ...line, at: AT + 1000, notMine: ["B"] });

		const kept = readFileSync(needsFile(root, AT), "utf8")
			.trim()
			.split("\n")
			.map((one) => JSON.parse(one));
		expect(kept.map((one) => one.notMine)).toEqual([undefined, ["B"]]);
	});
});
