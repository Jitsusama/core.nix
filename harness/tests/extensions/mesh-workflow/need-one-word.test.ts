/**
 * A need takes no cell by one word alone where many cells work on
 * that word.
 *
 * The case is B8NT92's on 17 December 2026. Its work on the bash gate
 * was merged and it waited only on its close: listening, not parked,
 * its hypha not sealed, so no rule passed it by. It was woken three
 * times and answered five needs that were no work of its own, each
 * found by bash alone or by gate alone, on a context past 200 thousand
 * tokens.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { needRead } from "../../../extensions/mesh-workflow/tools/need.ts";
import type { NeedStarted } from "../../../extensions/mesh-workflow/tools/need-start.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { fixture, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	expectLostToNobody,
	keptNeedFile,
	tiedTo,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** The cell at rest, nearest the asker by its tie, which sent today. */
const RESTED = "J7XHQN";

/** A cell no tie reaches that works on two words of the need. */
const FULLER = "5HJZ8Z";

/** The rested cell's work, as B8NT92's title said it. */
const BASH_GATE = "The Bash Gate Passes a Watch Loop";

/** Five more cells whose titles say gate, each on a gate of its own. */
const GATES = {
	W4S0N3: "A Merge Gate Reads Thirteen Heads",
	K3M9PD: "Gate Suites Share Their Fixture",
	Q2R8TV: "The Disk Gate Sweeps Nothing Kept",
	D6F1ZC: "A Review Gate Asks Its Council Twice",
	H9B4YN: "Gate Rows Ring Once",
};

/** What the asker is told of the cell one word alone would have woken. */
const passedBy = (cells: number) =>
	`${RESTED} works on gate alone of it, a word ${cells} cells work on, so it was passed by and not woken`;

/** Whom the one message the session wrote went to. */
function sentTo(): unknown {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	const [id] = transport.ids();
	return id && transport.read(id)?.to;
}

/**
 * The session's tools beside the rested cell, tied to the asker and
 * heard from today, and `gates` more cells on a gate, each there and
 * tied to nobody; `others` adds cells no tie reaches.
 */
async function besideTheBashGate(
	gates = 5,
	others: Record<string, string> = {},
) {
	const held = {
		[RESTED]: BASH_GATE,
		...Object.fromEntries(Object.entries(GATES).slice(0, gates)),
		...others,
	};
	for (const address of Object.keys(held)) {
		peer(`session-${address}`, [address], []);
	}
	const env = await node(
		[
			asker,
			...Object.entries(held).map(([address, title]) => ({
				key: `cell:${address}`,
				title,
			})),
		],
		[tiedTo(RESTED, { today: [1, 1] })],
	);
	return (await startSession(env)).tools;
}

describe("a need whose nearest cell works on one word of it, which many cells work on", () => {
	it("wakes no cell by gate alone, as each need that woke the rested bash gate's cell did, and says why", async () => {
		const tools = await besideTheBashGate();

		const said = await askingNeed(
			tools,
			"Which cell hands a landing on once it is green?",
			"landing gate",
		);

		expect(said).toContain("Not sent");
		expect(said).toContain(
			`${passedBy(6)}, and no cell there to take it works on more of it`,
		);
		expect(said).not.toContain("is one any cell works on");
		expectLostToNobody(said);
		expect(JSON.parse(keptNeedFile())).toMatchObject({ fit: null });
	});

	it("is lost so too where its other word is the asker's own work, never said to be all the asker's", async () => {
		const tools = await besideTheBashGate();

		const said = await askingNeed(
			tools,
			"Which gate does a web's head wait at?",
			"web gate",
		);

		expect(said).toContain(
			`${passedBy(6)}, and no cell there to take it works on more of it`,
		);
		expect(said).not.toContain("this peer works on all of");
		expectLostToNobody(said);
	});

	it("goes on by the list to a cell that works on more of it, which no tie reaches", async () => {
		const tools = await besideTheBashGate(5, {
			[FULLER]: "A Landing Gate Hands a Head On",
		});

		const said = await askingNeed(
			tools,
			"Which cell hands a landing on once it is green?",
			"landing gate",
		);

		expect(said).toContain(`went to ${FULLER}`);
		expect(sentTo(), "nothing is written to the rested cell").toEqual([
			`@${FULLER}`,
		]);
		expect(said).toContain(`${passedBy(7)}.`);
		expect(JSON.parse(keptNeedFile())).toMatchObject({
			fit: FULLER,
			byList: true,
		});
	});

	it("says of no word many cells work on that no cell works on it", async () => {
		const tools = await besideTheBashGate(5, {
			[FULLER]: "A Landing Strip for Heads",
		});

		const said = await askingNeed(
			tools,
			"Which cell hands a landing on once it is green?",
			"landing gate",
		);

		expect(said).toContain(`went to ${FULLER}`);
		expect(said).toContain(`${passedBy(6)}.`);
		expect(said).not.toContain("No cell works on gate");
	});
});

describe("a need whose nearest cell works on one word of it alone", () => {
	it("goes to that cell where fewer cells work on the word than are many", async () => {
		const tools = await besideTheBashGate(4);

		const said = await askingNeed(
			tools,
			"Which cell hands a landing on once it is green?",
			"landing gate",
		);

		expect(said).toContain(`went to ${RESTED}`);
		expect(said).not.toContain("passed by");
	});

	it("goes to that cell where it works on two words of the need, however many work on each", async () => {
		const tools = await besideTheBashGate();

		const said = await askingNeed(
			tools,
			"Does the gate refuse a watch loop that sleeps?",
			"bash gate",
		);

		expect(said).toContain(`went to ${RESTED}`);
		expect(said).not.toContain("passed by");
	});
});

describe("a need every cell found for takes by one word many work on", () => {
	const AT = Date.UTC(2026, 11, 17, 23, 0, 0);

	const STARTED: NeedStarted = {
		went: "started",
		machine: "skiff",
		held: "221afaaf",
	};

	it("starts a cell of its own where the session may, told of no cell passed by", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);
		const present = ["8XK2PQ", RESTED].map((address) => ({
			session: `session-${address}`,
			addresses: [address],
			groups: [],
			joined: [],
			worksOn: "",
			owns: [],
			busy: false,
			at: new Date(AT).toISOString(),
		}));
		const at = {
			peer: { session: "session-8XK2PQ", addresses: ["8XK2PQ"] },
			presences: { all: () => present },
			need: vi.fn().mockResolvedValue({
				need: "8XK2PQ/1",
				asker: "8XK2PQ",
				words: [],
				path: [],
				fit: null,
				at: AT,
				cells: 7,
				oneWord: { cell: RESTED, word: "gate", held: 6, common: ["gate"] },
			}),
			startForNeed: start,
		} as unknown as Local;

		const read = await needRead(
			at,
			{
				to: "need",
				intent: "question",
				text: "Which cell hands a landing on once it is green?",
				about: "landing gate",
			},
			AT,
		);

		const said = "refused" in read ? read.refused.content[0]?.text : "";
		expect(said).toContain(
			`Not sent to a live cell: ${passedBy(6)}, and no cell there to take it works on more of it.`,
		);
		expect(start).toHaveBeenCalledWith(
			expect.not.objectContaining({ atRest: expect.anything() }),
		);
	});
});
