/**
 * A need passes by a cell at rest: one parked that sent nothing in the
 * last day, and one whose own presence says its hypha is sealed.
 *
 * The first three cases are the wakes counted on the person's laptop on
 * 17 December 2026, each a need sent to a session parked for a week or
 * more. The first two started, said the need was no work of their own
 * and parked again, about two minutes of a core each; the third was
 * woken at 16:00Z, while this was being written.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import {
	type NeedRead,
	needRead,
} from "../../../extensions/mesh-workflow/tools/need.ts";
import type {
	NeedStartAsked,
	NeedStarted,
} from "../../../extensions/mesh-workflow/tools/need-start.ts";
import type { NeedRecord } from "../../../lib/mesh/need-route.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { cellIn, fixture, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	expectLostToNobody,
	keptNeedFile,
	tiedTo,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** The cell at rest, nearest the asker by its tie. */
const RESTED = "J7XHQN";

/** The live cell that works on the same, further off. */
const LIVE = "5HJZ8Z";

/** A tie on which the asker sent to the cell at rest, which sent nothing back. */
const unanswered = tiedTo(RESTED, { today: [1, 0] });

/** The live cell's tie to the asker, weaker, both ends having sent. */
const further = tiedTo(LIVE, { strength: 1, today: [1, 1] });

/** What the asker is told of a cell passed by for being parked and silent. */
const PARKED_AND_SILENT = `${RESTED} works on it but is parked and sent nothing in the last day, so it was passed by and not woken`;

/** Whom the one message the session wrote went to. */
function sentTo(): unknown {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	const [id] = transport.ids();
	return id && transport.read(id)?.to;
}

/** The session's tools beside the cell at rest, parked, and the live one. */
async function besideParked(
	titles: { rested: string; live: string },
	ties: object[],
) {
	cellIn("session-r", RESTED, [], { state: "parked" });
	peer("session-c", [LIVE], []);
	const env = await node(
		[
			asker,
			{ key: `cell:${RESTED}`, title: titles.rested },
			{ key: `cell:${LIVE}`, title: titles.live },
		],
		ties,
	);
	return (await startSession(env)).tools;
}

/** A need about tethers, asked beside two cells that work on them. */
const tethers = { rested: "Tether Rows", live: "Tether Chooser" };

describe("a need whose nearest holder is parked and sent nothing in the last day", () => {
	it("passes it by for the next cell that works on it, as the one that woke the Wi-Fi cell idle since 4 December would have", async () => {
		const tools = await besideParked(
			{
				rested: "Wi-Fi and Displays Rows Come Ready From Their Daemons",
				live: "Displays Lay Out by Hand",
			},
			[unanswered, further],
		);

		const said = await askingNeed(
			tools,
			"Which daemon serves the displays rows?",
			"displays",
		);

		expect(said).toContain(`went to ${LIVE}`);
		expect(sentTo(), "nothing is written to the parked cell").toEqual([
			`@${LIVE}`,
		]);
		expect(said).toContain(`${PARKED_AND_SILENT}.`);
		expect(JSON.parse(keptNeedFile())).toMatchObject({
			fit: LIVE,
			ended: [RESTED],
		});
	});

	it("passes by a cell parked since mid-November whose hypha another cell took up, as the one that woke it would have", async () => {
		const tools = await besideParked(
			{
				rested: "Run a Command on Any Machine of the Realm",
				live: "Run a Command on Any Machine of the Realm",
			},
			[unanswered, further],
		);

		const said = await askingNeed(
			tools,
			"Does a run on another machine keep its folder?",
			"command machine realm",
		);

		expect(said).toContain(`went to ${LIVE}`);
		expect(sentTo()).toEqual([`@${LIVE}`]);
		expect(JSON.parse(keptNeedFile())).toMatchObject({
			fit: LIVE,
			ended: [RESTED],
		});
	});

	it("passes by a cell parked since 10 December, as the one that woke the website's cell at 16:00Z would have", async () => {
		const tools = await besideParked(
			{
				rested:
					"The Website's First Playable Piece: A Live Map of Today's Network",
				live: "A Website for the Network",
			},
			[unanswered, further],
		);

		const said = await askingNeed(tools, "Who builds the website?", "website");

		expect(said).toContain(`went to ${LIVE}`);
		expect(sentTo()).toEqual([`@${LIVE}`]);
		expect(JSON.parse(keptNeedFile())).toMatchObject({ ended: [RESTED] });
	});

	it("goes by the list of cells to one no tie reaches, rather than being lost", async () => {
		const tools = await besideParked(tethers, [unanswered]);

		const said = await askingNeed(tools, "Who keeps a tether?", "tether");

		expect(said).toContain(`went to ${LIVE}`);
		expect(JSON.parse(keptNeedFile())).toMatchObject({
			fit: LIVE,
			byList: true,
			ended: [RESTED],
		});
	});

	it("is refused naming it, and sent to nobody, where it alone works on it and the session may start no cell", async () => {
		const tools = await besideParked(
			{ rested: "Tether Rows", live: "Displays Lay Out by Hand" },
			[unanswered, further],
		);

		const said = await askingNeed(tools, "Who keeps a tether?", "tether");

		expect(said).toContain("Not sent: no live cell");
		expect(said).toContain(`${PARKED_AND_SILENT}.`);
		expect(said).not.toContain("has ended");
		expectLostToNobody(said);
	});
});

describe("a need whose nearest holder is parked and sent in the last day", () => {
	it("goes to it where its tie says it sent", async () => {
		const tools = await besideParked(tethers, [
			tiedTo(RESTED, { today: [0, 1] }),
			further,
		]);

		const said = await askingNeed(tools, "Who keeps a tether?", "tether");

		expect(said).toContain(`went to ${RESTED}`);
	});

	it("goes to it where only its own talk says so, as one that sent to groups alone", async () => {
		const tools = await besideParked(tethers, [
			unanswered,
			further,
			{ key: `tie:${RESTED}`, today: 2 },
		]);

		const said = await askingNeed(tools, "Who keeps a tether?", "tether");

		expect(said).toContain(`went to ${RESTED}`);
	});

	it("goes to it where the node's ties say no count at all, as a node from before them", async () => {
		const tools = await besideParked(tethers, [
			tiedTo(RESTED),
			tiedTo(LIVE, { strength: 1 }),
		]);

		const said = await askingNeed(tools, "Who keeps a tether?", "tether");

		expect(said).toContain(`went to ${RESTED}`);
	});
});

describe("a need whose nearest holder's own presence says its hypha is sealed", () => {
	/** The cell at rest, listening, its presence saying its hypha's status. */
	function onHypha(status: string): void {
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "session-r",
			addresses: [RESTED],
			groups: [],
			joined: [],
			worksOn: "",
			owns: [],
			busy: false,
			questInfo: {
				id: `QEST-20261110-${RESTED}`,
				title: "Tether Rows and Their Chooser",
				short: RESTED,
				status,
			},
			at: new Date().toISOString(),
		});
	}

	/** The session's tools beside it and a live cell on less of the need. */
	async function besideIt() {
		peer("session-c", [LIVE], []);
		const env = await node(
			[
				asker,
				{ key: `cell:${RESTED}`, title: "Tether Rows and Their Chooser" },
				{ key: `cell:${LIVE}`, title: "Tether Signal" },
			],
			[tiedTo(RESTED, { today: [1, 1] }), further],
		);
		return (await startSession(env)).tools;
	}

	const ask = (tools: Awaited<ReturnType<typeof besideIt>>) =>
		askingNeed(tools, "Who keeps a tether's rows?", "tether chooser rows");

	it.each(["concluded", "retired"])(
		"passes it by though it sent today, and it owns nothing, where its hypha is %s",
		async (status) => {
			onHypha(status);

			const said = await ask(await besideIt());

			expect(said).toContain(`went to ${LIVE}`);
			expect(said).toContain(
				`${RESTED} works on it but its hypha is sealed, so it was passed by.`,
			);
			expect(JSON.parse(keptNeedFile())).toMatchObject({
				fit: LIVE,
				ended: [RESTED],
			});
		},
	);

	it("goes to it where its hypha is active", async () => {
		onHypha("active");

		const said = await ask(await besideIt());

		expect(said).toContain(`went to ${RESTED}`);
	});
});

describe("a need lost past a cell at rest", () => {
	const AT = Date.UTC(2026, 11, 17, 14, 8, 0);

	const STARTED: NeedStarted = {
		went: "started",
		machine: "skiff",
		held: "221afaaf",
	};

	/** A presence of `address`, as its session says it. */
	const presence = (
		address: string,
		over: Partial<Presence> = {},
	): Presence => ({
		session: `session-${address}`,
		addresses: [address],
		groups: [],
		joined: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date(AT).toISOString(),
		...over,
	});

	/** A need about tethers as routing leaves one lost. */
	const lost = (over: Partial<NeedRecord>): NeedRecord => ({
		need: "8XK2PQ/1",
		asker: "8XK2PQ",
		words: ["tether"],
		path: [],
		fit: null,
		at: AT,
		cells: 3,
		...over,
	});

	/** The need as read beside `present`, routing answering `found`. */
	function readBeside(
		found: NeedRecord,
		present: Presence[],
		start: (asked: NeedStartAsked) => Promise<NeedStarted>,
		turned: readonly string[] = [],
	): Promise<NeedRead> {
		const at = {
			peer: { session: "session-8XK2PQ", addresses: ["8XK2PQ"] },
			presences: { all: () => [presence("8XK2PQ"), ...present] },
			need: vi.fn().mockResolvedValue(found),
			startForNeed: start,
		} as unknown as Local;
		return needRead(
			at,
			{
				to: "need",
				intent: "question",
				text: "Who keeps a tether?",
				about: "tether",
			},
			AT,
			turned.length > 0 ? { need: "8XK2PQ/1", passed: turned } : undefined,
		);
	}

	/** What the need was answered beside `present`, routing answering `found`. */
	async function answered(
		found: NeedRecord,
		present: Presence[],
		start: (asked: NeedStartAsked) => Promise<NeedStarted>,
	): Promise<string> {
		const read = await readBeside(found, present, start);
		return "refused" in read ? (read.refused.content[0]?.text ?? "") : "";
	}

	const parkedOnItsHypha = presence(RESTED, {
		state: "parked",
		quest: `QEST-20261110-${RESTED}`,
	});
	const toldOfIt = {
		atRest: [{ address: RESTED, hypha: `QEST-20261110-${RESTED}` }],
	};

	it("tells a cell started once three live cells turned it away of the cell at rest too", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await readBeside(
			lost({ ended: [RESTED] }),
			[parkedOnItsHypha, presence(LIVE)],
			start,
			[LIVE, "W4S0N3", "K3M9PD"],
		);

		expect(start).toHaveBeenCalledWith(expect.objectContaining(toldOfIt));
	});

	it("says which cells at rest it passed on its way to a live one, for a caller that starts a cell beside that one", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const read = await readBeside(
			lost({ fit: LIVE, path: [LIVE], by: ["tether"], ended: [RESTED] }),
			[parkedOnItsHypha, presence(LIVE)],
			start,
		);

		expect(read).toMatchObject({ to: LIVE, ...toldOfIt });
		expect(start).not.toHaveBeenCalled();
	});

	it("starts a cell of its own where only cells passed by work on it", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(
			lost({ ended: [RESTED] }),
			[
				presence(RESTED, {
					state: "parked",
					quest: `QEST-20261110-${RESTED}`,
				}),
			],
			start,
		);

		expect(start).toHaveBeenCalledTimes(1);
		expect(
			start,
			"the cell started is told which cell at rest holds the work, by its node's list",
		).toHaveBeenCalledWith(
			expect.objectContaining({
				atRest: [{ address: RESTED, hypha: `QEST-20261110-${RESTED}` }],
			}),
		);
		expect(said).toMatch(
			/^Not sent to a live cell: J7XHQN works on it but is parked and sent nothing in the last day, so it was passed by and not woken, and no cell there to take it works on tether\. So a cell was started for it, with nobody's word: a lane of its own on skiff/,
		);
	});

	it("starts none where a cell that works on it has no presence here, which may be back", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(
			lost({ ended: [RESTED, "W4S0N3"] }),
			[presence(RESTED, { state: "parked" })],
			start,
		);

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain("W4S0N3 works on it but has ended");
		expect(said).toContain(`${PARKED_AND_SILENT}.`);
	});

	it("starts none round a cell that works on it and stopped this peer", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await answered(
			lost({ ended: [RESTED], stopped: [LIVE] }),
			[presence(RESTED, { state: "parked" }), presence(LIVE)],
			start,
		);

		expect(start).not.toHaveBeenCalled();
	});
});
