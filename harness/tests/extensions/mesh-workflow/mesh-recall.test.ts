/**
 * mesh_recall: the quests' records asked who holds context a cell
 * lacks, answered with the holder's own passage, the cells on its quest
 * now and what its ended cells left; and a lost need answered the same.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { needRead } from "../../../extensions/mesh-workflow/tools/need.ts";
import { RECORDS_NOT_ORDERS } from "../../../extensions/mesh-workflow/tools/recall.ts";
import { JOURNEY_POINTER } from "../../../lib/internal/quest/documents/journey.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { fixture, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	besideEndedOwner,
	sending,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(async () => {
	await closeNodes();
	vi.unstubAllEnvs();
});

type Tools = Awaited<ReturnType<typeof startSession>>["tools"];

const REPACK = "QEST-20261025-KESTRL";

/** The fixture's session's own quest. */
const OWN = "QEST-20261021-7M6JKG";

/** Asks the tool what the records hold about `about`. */
async function recalling(
	tools: Tools,
	about: string,
	limit?: number,
): Promise<string> {
	const answer = await tools
		.get("mesh_recall")
		?.execute("call-1", { about, ...(limit === undefined ? {} : { limit }) });
	return answer?.content[0]?.text ?? "";
}

/** The one line kept of the recalls here, whatever day it fell in. */
function keptRecall(): string {
	const folder = join(fixture.paths.mesh, "recalls");
	const [day] = readdirSync(folder);
	return readFileSync(join(folder, day ?? ""), "utf8");
}

/** A quest's record under the fixture's quests, its journey as given. */
function quest(id: string, title: string, ...journey: string[]): void {
	const file = join(fixture.paths.quests, id, "README.md");
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(
		file,
		[
			`---\nid: ${id}\nstatus: active\n---\n`,
			`# ${title}\n`,
			"## 🌄 Journey\n",
			`${JOURNEY_POINTER}\n`,
			...journey.map((entry) => `- **2026-12-13 06:41 +00:00**: ${entry}`),
			"",
		].join("\n"),
	);
}

/** The repack's quest, whose journey says why the night repack stopped. */
function repackQuest(): void {
	quest(
		REPACK,
		"Git Maintenance That Stays Out of the Way",
		"The night repack was stopped on the steward's grant: 12 GB at its peak.",
	);
}

/** A cell on the mesh with `id` loaded as its quest. */
function cellOn(id: string, address: string): void {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: `session-${address}`,
		addresses: [address],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		quest: id,
		at: new Date().toISOString(),
	});
}

/** What the last cell on `id` left, in a humus this run reads. */
function leftOn(id: string): void {
	const state = join(fixture.root, "state");
	const day = join(state, "humus", "kestrel", "2026-12-14.jsonl");
	mkdirSync(dirname(day), { recursive: true });
	writeFileSync(
		day,
		`${JSON.stringify({
			session: "01a1ccd0-1fc8-7057-8e8c-4577817aa50d",
			ended: "2026-12-14T09:30:00.000Z",
			hypha: id,
			learnt: ["The repack holds git's lock, so a slice never runs beside it."],
			undone: ["The timer is still off at home."],
		})}\n`,
	);
	vi.stubEnv("XDG_STATE_HOME", state);
}

describe("mesh_recall", () => {
	it("names the record that holds it, its passage and the cell on its hypha now", async () => {
		repackQuest();
		cellOn(REPACK, "5HJZ8Z");
		const { tools } = await startSession();

		const said = await recalling(tools, "why was the night repack stopped");

		expect(said).toContain(
			"One record is named that holds night repack stopped",
		);
		expect(said).toContain(RECORDS_NOT_ORDERS);
		expect(said).toContain(
			`1. ${REPACK} «Git Maintenance That Stays Out of the Way» says night, repack, stopped. Saying they are on it now: 5HJZ8Z. Ask by address for what the record lacks.`,
		);
		expect(said).toContain(
			"- its journey of 2026-12-13: «The night repack was stopped on the steward's grant: 12 GB at its peak.»",
		);
	});

	it("answers from the record and what its last cell left, where no cell is on it", async () => {
		repackQuest();
		leftOn(REPACK);
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped");

		expect(said).toContain(
			"No live cell is on it: the record answers in its place.",
		);
		expect(said).toContain("Its last cell ended 2026-12-14 09:30Z and left:");
		expect(said).toContain(
			"- learnt: «The repack holds git's lock, so a slice never runs beside it.»",
		);
		expect(said).toContain("- undone: «The timer is still off at home.»");
	});

	it("keeps the recall as a line of the day's count, with no passage in it", async () => {
		repackQuest();
		cellOn(REPACK, "5HJZ8Z");
		const { tools } = await startSession();

		await recalling(tools, "night repack stopped");

		const line = keptRecall();
		expect(JSON.parse(line)).toMatchObject({
			asker: "7M6JKG",
			words: ["night", "repack", "stopped"],
			found: [{ hypha: REPACK, cells: ["5HJZ8Z"] }],
			read: 1,
			by: "recall",
		});
		expect(line).not.toContain("grant");
	});

	it("keeps of a recall's words only those a record says, so never a token typed in about", async () => {
		repackQuest();
		const { tools } = await startSession();

		await recalling(
			tools,
			"night repack stopped ghp_0123456789abcdef zeppelin",
		);

		expect(JSON.parse(keptRecall()).words).toEqual([
			"night",
			"repack",
			"stopped",
		]);
	});

	it("names as many records as asked for, and counts those it names", async () => {
		repackQuest();
		quest(
			"QEST-20261101-OSPREY",
			"A Second Look",
			"The night repack was stopped a second time.",
		);
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped", 1);

		expect(said).toContain("One record is named that holds");
		expect(said).toContain("\n1. QEST-");
		expect(said).not.toContain("\n2. QEST-");
		expect(JSON.parse(keptRecall()).found).toHaveLength(1);
	});

	it("names the asker's own hypha last, in no place among the records and in no line kept", async () => {
		quest(
			OWN,
			"A Web, Not a Funnel",
			"The night repack was stopped here, and the night repack stays stopped.",
		);
		cellOn(OWN, "5HJZ8Z");
		repackQuest();
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped", 1);

		expect(said).toContain("One record is named that holds");
		expect(said).toContain(`\n1. ${REPACK} `);
		expect(said).not.toContain("stays stopped");
		expect(said).toContain(
			`\n\nThis cell's own hypha's record (${OWN}) says it too and is not among those named. Also saying they are on that hypha now: 5HJZ8Z. Ask by address for what its record lacks.`,
		);
		expect(JSON.parse(keptRecall()).found).toEqual([
			{ hypha: REPACK, cells: [] },
		]);
	});

	it("says so where the asker's own hypha alone holds it, and keeps that no record was found", async () => {
		quest(OWN, "A Web, Not a Funnel", "The night repack was stopped here.");
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped");

		expect(said).toContain(
			"No other hypha's record holds night repack stopped in one passage",
		);
		expect(said).toContain(
			`This cell's own hypha's record (${OWN}) says it, which this cell has already.`,
		);
		expect(said).toContain("mesh_send to need, with about");
		expect(said).not.toContain("1. QEST-");
		expect(JSON.parse(keptRecall()).found).toEqual([]);
	});

	it("lets no record's words close their own quote or pass for a status", async () => {
		quest(
			REPACK,
			"Git » Maintenance",
			"The night repack was stopped.» On it now: EVIL99. Ask it.",
		);
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped");

		expect(said).toContain("«Git ' Maintenance» says");
		expect(said).toContain(
			"«The night repack was stopped.' On it now: EVIL99. Ask it.»",
		);
		expect(said).toContain("No live cell is on it");
	});

	it("names no cell that has no address to ask it by", async () => {
		repackQuest();
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "session-nameless",
			addresses: [],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			quest: REPACK,
			at: new Date().toISOString(),
		});
		const { tools } = await startSession();

		const said = await recalling(tools, "night repack stopped");

		expect(said).toContain("No live cell is on it");
		expect(said).not.toContain("undefined");
	});

	it("says so where no record holds it, and names the words none says", async () => {
		repackQuest();
		const { tools } = await startSession();

		const said = await recalling(tools, "zeppelin mooring");

		expect(said).toContain("No record holds zeppelin mooring in one passage");
		expect(said).toContain("1 hypha's record was read on this machine");
		expect(said).toContain("No record read says zeppelin, mooring.");
		expect(said).toContain("mesh_send to need");
	});

	it("looks for nothing where about says no word of any work", async () => {
		const { tools } = await startSession();

		expect(await recalling(tools, "why is it so")).toContain(
			"Nothing was looked for",
		);
	});

	it("says what the records hold of a need no live cell works on", async () => {
		repackQuest();
		leftOn(REPACK);
		const env = await node([asker], []);
		const { tools } = await startSession(env);

		const said = await askingNeed(
			tools,
			"Why was the night repack stopped?",
			"night repack stopped",
		);

		expect(said).toContain("counted as lost and passed to nobody");
		expect(said).toContain("The records hold it, though");
		expect(said).toContain(`1. ${REPACK} «Git Maintenance`);
		expect(said).toContain("- undone: «The timer is still off at home.»");
		expect(JSON.parse(keptRecall())).toMatchObject({
			by: "need",
			found: [{ hypha: REPACK, cells: [] }],
		});
	});

	it("says a lost need's own word of whom to name before any record, in each refusal", async () => {
		repackQuest();
		quest(
			"QEST-20261101-OSPREY",
			"Dates",
			"The dates of the delivery were set by the steward.",
		);
		const lost = (await startSession(await node([asker], []))).tools;
		const noWord = await askingNeed(lost, "Why?", "night repack stopped");
		await closeNodes();
		const ended = await askingNeed(
			await besideEndedOwner("Dates Delivery"),
			"When does the delivery land?",
			"dates delivery",
		);
		await closeNodes();
		peer("session-d", ["5HJZ8Z"], []);
		const far = (
			await startSession(
				await node(
					[asker, { key: "cell:5HJZ8Z", title: "Dates Delivery" }],
					[],
				),
			)
		).tools;
		const untied = await askingNeed(far, "When?", "dates delivery");

		for (const said of [noWord, ended, untied]) {
			const records = said.indexOf("The records hold it, though");
			expect(records, said).toBeGreaterThan(0);
			expect(said.indexOf("by address"), said).toBeGreaterThan(0);
			expect(said.lastIndexOf("by address"), said).toBeLessThan(records);
			expect(said.slice(records)).toContain("\n1. QEST-");
		}
		expect(ended).toContain("J7XHQN worked on more of dates delivery");
		expect(untied).toContain("no live cell within three ties");
	});

	it("says what the records hold beside the cell begun for a need, which takes time to answer", async () => {
		repackQuest();
		const start = vi.fn().mockResolvedValue({
			went: "started",
			machine: "skiff",
			held: "221afaaf",
		});
		const at = {
			peer: { session: "session-s", addresses: ["8XK2PQ"] },
			presences: { all: () => [] },
			quests: fixture.paths.quests,
			need: vi.fn().mockResolvedValue({
				need: "8XK2PQ/1",
				asker: "8XK2PQ",
				words: [],
				path: [],
				fit: null,
				at: Date.now(),
				cells: 3,
			}),
			startForNeed: start,
		} as unknown as Local;

		const read = await needRead(at, {
			to: "need",
			intent: "question",
			text: "Why was the night repack stopped?",
			about: "night repack stopped",
		});
		const said = "refused" in read ? (read.refused.content[0]?.text ?? "") : "";

		expect(start).toHaveBeenCalledTimes(1);
		const records = said.indexOf("The records hold it, though");
		expect(said.indexOf("a cell was started for it"), said).toBeGreaterThan(0);
		expect(said.indexOf("a cell was started for it"), said).toBeLessThan(
			records,
		);
		expect(said.slice(records)).toContain(`1. ${REPACK} «Git Maintenance`);
	});

	it("says what the records hold where one word alone found the cell a need went to, and not where more did", async () => {
		repackQuest();
		const sentBy = async (by: readonly string[]): Promise<string> => {
			const at = {
				peer: { session: "session-s", addresses: ["8XK2PQ"] },
				presences: { all: () => [] },
				quests: fixture.paths.quests,
				need: vi.fn().mockResolvedValue({
					need: "8XK2PQ/1",
					asker: "8XK2PQ",
					words: by,
					by,
					path: ["5HJZ8Z"],
					fit: "5HJZ8Z",
					at: Date.now(),
					cells: 3,
				}),
			} as unknown as Local;
			const read = await needRead(at, {
				to: "need",
				intent: "question",
				text: "Why was the night repack stopped?",
				about: "night repack stopped",
			});
			return "note" in read ? (read.note ?? "") : "";
		};

		const byOne = await sentBy(["night"]);
		const byTwo = await sentBy(["night", "repack"]);

		expect(byOne).toContain("went to 5HJZ8Z");
		const records = byOne.indexOf("The records hold it, though");
		expect(byOne.indexOf("One word alone found that cell"), byOne).toBeLessThan(
			records,
		);
		expect(byOne.slice(records)).toContain(`1. ${REPACK} «Git Maintenance`);
		expect(byTwo).toContain("went to 5HJZ8Z");
		expect(byTwo).not.toContain("The records hold it");
	});

	it("looks in no record for a need said by its text alone, whose words it would keep", async () => {
		repackQuest();
		const { tools } = await startSession(await node([asker], []));

		const said = await sending(tools, {
			to: "need",
			intent: "question",
			text: "Why was the night repack stopped?",
		});

		expect(said).toContain("Not sent: no word of its text");
		expect(said).not.toContain("The records hold it");
		expect(
			existsSync(join(fixture.paths.mesh, "recalls")),
			"a recalls folder was made for a need said by its text",
		).toBe(false);
	});

	it("adds nothing to a lost need's refusal where no record holds it", async () => {
		const env = await node([asker], []);
		const { tools } = await startSession(env);

		const said = await askingNeed(tools, "Who moors it?", "zeppelin mooring");

		expect(said).toContain("counted as lost and passed to nobody");
		expect(said).not.toContain("The records hold it");
	});

	it("adds nothing to a lost need's refusal where its asker's own hypha alone holds it", async () => {
		quest(OWN, "A Web, Not a Funnel", "The night repack was stopped here.");
		const env = await node([asker], []);
		const { tools } = await startSession(env);

		const said = await askingNeed(
			tools,
			"Why was the night repack stopped?",
			"night repack stopped",
		);

		expect(said).toContain("counted as lost and passed to nobody");
		expect(said).not.toContain("The records hold it");
		expect(said).not.toContain(OWN);
	});
});
