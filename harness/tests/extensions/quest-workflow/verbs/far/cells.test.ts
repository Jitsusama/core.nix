/**
 * The sessions of a hypha this machine can't judge, said as the cells
 * the mesh shows extending it: one another machine keeps, and one
 * held here with no session at work here.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../../extensions/quest-workflow/transitions.ts";
import type { CellSeen } from "../../../../../extensions/quest-workflow/verbs/far/cells.ts";
import {
	type FarAsk,
	readFar,
} from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import { orOnMesh } from "../../../../../extensions/quest-workflow/verbs/far/of-node.ts";
import { ok, refuse } from "../../../../../lib/core/quest/verbs/shared.ts";
import { stateDir } from "../../../../../lib/internal/paths.ts";
import type { HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import { fakePi } from "../../../../support/fake-pi.ts";
import { caseFolder, succeeded } from "../../_helpers.ts";

const TAG = "1OGSE7";
const QUEST = `QEST-20261122-${TAG}`;
const OTHER = "QEST-20261101-ZZZZZZ";

const record = (over: Partial<HyphaRecord> = {}): HyphaRecord => ({
	id: QUEST,
	title: "Keep Every Cell Moving",
	status: "active",
	documents: [{ name: "README.md", size: 120 }],
	more: 0,
	...over,
});

/** A node that keeps the one hypha, as `from` answered it or as its own. */
const keeping =
	(from: string | null = "osprey", over?: Partial<HyphaRecord>): FarAsk =>
	() =>
		Promise.resolve({ record: record(over), ...(from ? { from } : {}) });

/** A cell the mesh shows on the hypha, at osprey, with what `over` changes. */
const cell = (address: string, over: Partial<CellSeen> = {}): CellSeen => ({
	addresses: [address, "A1B2C3D4"],
	quest: QUEST,
	state: "listening",
	machine: "osprey",
	at: "2026-12-17T22:43:37.166Z",
	...over,
});

/** This room's own refusal of the hypha. */
const NONE = refuse(`No hypha with id "${QUEST}".`);

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

/** `sessions` of the hypha, the mesh showing `cells` and the node as `ask`. */
const sessions = async (
	cells: readonly CellSeen[],
	ask: FarAsk = keeping(),
	id = QUEST,
) =>
	succeeded(
		await readFar(
			session,
			{ action: "sessions", id },
			NONE,
			ask,
			undefined,
			() => Promise.resolve(cells),
		),
	);

/** How an answer that names cells ends, for a hypha osprey keeps. */
const READ_THERE = `Which sessions its README lists, and which of them ended, is read only on osprey; \`hypha show ${QUEST}\` reads its record and its README through this room's node.`;

describe("the sessions of a hypha another machine keeps", () => {
	it("says the cell the mesh shows extending it, by its address, and where the hypha is kept", async () => {
		const answer = await sessions([cell(TAG, { state: "parked" })]);

		expect(answer.message).toBe(
			[
				`${QUEST} («Keep Every Cell Moving») is kept on osprey, and this room's files hold no record of it, so its sessions are said as the mesh shows them and not as its README lists them.`,
				"The mesh shows 1 cell that says now that it extends it, each by the address a message reaches it at:",
				`- ${TAG}, parked, on osprey, last heard 2026-12-17 22:43Z`,
				"`mesh_send` to that address writes to that cell.",
				READ_THERE,
			].join("\n"),
		);
		expect(answer.details).toEqual({
			sessions: [],
			far: QUEST,
			cells: [
				{
					address: TAG,
					state: "parked",
					machine: "osprey",
					at: "2026-12-17T22:43:37.166Z",
				},
			],
		});
	});

	it("names the cell signing with the hypha's own address first, then the one heard from last", async () => {
		const answer = await sessions([
			cell("K3STRL", { at: "2026-12-18T09:00:00.000Z", machine: "kestrel" }),
			cell("SK1FF0", { at: "2026-12-18T11:00:00.000Z", state: "busy" }),
			cell(TAG, { at: "2026-12-16T08:00:00.000Z", state: "parked" }),
		]);

		expect(answer.message.split("\n").slice(1, 5)).toEqual([
			"The mesh shows 3 cells that say now that they extend it, each by the address a message reaches it at:",
			`- ${TAG}, parked, on osprey, last heard 2026-12-16 08:00Z`,
			"- SK1FF0, busy, on osprey, last heard 2026-12-18 11:00Z",
			"- K3STRL, listening, on kestrel, last heard 2026-12-18 09:00Z",
		]);
		expect(answer.message).toContain(
			"`mesh_send` to an address writes to its cell.",
		);
	});

	it("says a cell is on this room where its presence names no machine, and the machine one came from over the one it came through", async () => {
		const here: CellSeen = { ...cell("SK1FF0"), machine: undefined };
		const answer = await sessions([
			here,
			cell("T3RN00", { machine: "osprey", relayedFrom: "tern" }),
		]);

		expect(answer.message).toContain("- SK1FF0, listening, on this room, last");
		expect(answer.message).toContain("- T3RN00, listening, on tern, last");
	});

	it("leaves out a cell that extends another hypha, one that extends none and one with no address", async () => {
		const answer = await sessions([
			cell("SK1FF0", { quest: OTHER }),
			{ ...cell("T3RN00"), quest: undefined },
			cell(TAG, { addresses: [] }),
			cell("K3STRL"),
		]);

		expect(answer.message).toContain("The mesh shows 1 cell that says");
		expect(answer.details?.cells).toEqual([
			expect.objectContaining({ address: "K3STRL" }),
		]);
	});

	it("says no machine whose name isn't shaped as one, and no time that is none", async () => {
		const answer = await sessions([
			cell(TAG, { machine: `osprey\n- ${OTHER}, busy`, at: "yesterday" }),
		]);

		expect(answer.message.split("\n")[2]).toBe(`- ${TAG}, listening`);
	});

	it("names eight cells and counts the rest", async () => {
		const cells = Array.from({ length: 11 }, (_, at) =>
			cell(`CELL0${at.toString(16).toUpperCase()}`),
		);

		const answer = await sessions(cells);

		const lines = answer.message.split("\n");
		expect(lines.filter((line) => line.startsWith("- CELL0"))).toHaveLength(8);
		expect(lines[10]).toBe("- and 3 more, not named here.");
		expect(answer.details?.cells).toHaveLength(11);
	});

	it("says no cell the mesh shows extends it, with the call that reads its record and where a need about it goes", async () => {
		const answer = await sessions([cell("SK1FF0", { quest: OTHER })]);

		expect(answer.message).toBe(
			`No cell the mesh shows says it extends ${QUEST} («Keep Every Cell Moving») now. It is kept on osprey, and this room's files hold no record of it, so the sessions its README lists aren't read here. \`hypha show ${QUEST}\` reads its record and its README through this room's node, and \`mesh_send\` to \`need\`, with what it is about, puts a need about its work to the network.`,
		);
		expect(answer.details).toEqual({ sessions: [], far: QUEST, cells: [] });
	});

	it("names no machine its node didn't, and takes the marks out of a title said inside marks", async () => {
		const answer = await sessions(
			[cell(TAG)],
			keeping(null, { title: "Keep «Every» Cell" }),
		);

		expect(answer.message).toContain(
			`${QUEST} («Keep Every Cell») is kept on another machine, and`,
		);
		expect(answer.message).toContain(
			"which of them ended, is read only where it is kept;",
		);
	});

	it("reads the mesh for the hypha a tag names", async () => {
		const answer = await sessions([cell(TAG)], keeping(), TAG);

		expect(answer.message).toContain(`- ${TAG}, listening, on osprey`);
	});
});

describe("the sessions of a hypha this machine holds, none of them at work here", () => {
	const folder = caseFolder("held-cells-");

	/** This machine's answer that no session is at work on the hypha. */
	const noneAtWork = (id: string) =>
		succeeded(
			ok(`No session is at work on ${id} right now.`, { sessions: [] }),
		);

	/** A session here that made a hypha, which it leaves with no session at work. */
	async function holding() {
		const state = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), folder.ctx(), params);
		succeeded(await run({ action: "create", title: "Here Hypha" }));
		return { id: state.questId ?? "", run, state };
	}

	it("says after its own answer the cells the mesh shows extending it", async () => {
		const { id, state } = await holding();
		const present = () =>
			Promise.resolve([cell("K3STRL", { quest: id, machine: "kestrel" })]);

		const answer = succeeded(
			await orOnMesh(
				state,
				{ action: "sessions", id },
				noneAtWork(id),
				present,
			),
		);

		expect(answer.message).toBe(
			[
				`No session is at work on ${id} right now. That is read from what this machine holds of the sessions its README lists, and a session on another machine keeps its log there.`,
				"The mesh shows 1 cell that says now that it extends it, each by the address a message reaches it at:",
				"- K3STRL, listening, on kestrel, last heard 2026-12-17 22:43Z",
				"`mesh_send` to that address writes to that cell.",
			].join("\n"),
		);
		expect(answer.details).toMatchObject({
			sessions: [],
			cells: [{ address: "K3STRL", machine: "kestrel" }],
		});
	});

	it("keeps its own answer where the mesh shows no cell on it", async () => {
		const { id, state } = await holding();
		const here = noneAtWork(id);

		const answer = await orOnMesh(state, { action: "sessions", id }, here, () =>
			Promise.resolve([cell("K3STRL")]),
		);

		expect(answer).toBe(here);
	});

	it.each([
		["sessions are at work on it", { sessions: [{ questId: "x" }] }, true],
		["every hypha's sessions were asked for", { sessions: [] }, false],
	])("reads no mesh where %s", async (_, details, named) => {
		const { id, state } = await holding();
		const here = succeeded(ok("As this machine answered.", details));
		let read = 0;

		const answer = await orOnMesh(
			state,
			{ action: "sessions", ...(named ? { id } : {}) },
			here,
			() => {
				read += 1;
				return Promise.resolve([cell("K3STRL", { quest: id })]);
			},
		);

		expect(answer).toBe(here);
		expect(read).toBe(0);
	});

	it("says them through the tool, from the presences this machine holds", async () => {
		const { id, run } = await holding();
		const presences = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(presences, { recursive: true });
		writeFileSync(
			join(presences, "session-on-kestrel.json"),
			JSON.stringify({
				session: "session-on-kestrel",
				addresses: ["K3STRL"],
				groups: [],
				quest: id,
				state: "busy",
				busy: true,
				machine: "kestrel",
				at: "2026-12-18T11:30:59.524Z",
			}),
		);

		const answer = succeeded(await run({ action: "sessions", id }));

		expect(answer.message).toContain(
			`No session is at work on ${id} right now. That is read from`,
		);
		expect(answer.message).toContain(
			"- K3STRL, busy, on kestrel, last heard 2026-12-18 11:30Z",
		);
	});
});
