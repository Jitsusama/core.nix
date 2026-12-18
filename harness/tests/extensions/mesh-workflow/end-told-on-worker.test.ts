/**
 * mesh_end on a session's own address, through the tool, on a worker
 * machine whose node says who asked the session's start: the one
 * judge of whose its work is (lib/mesh/whose-work.ts) as the tool
 * wires it, and a session told the say is the person's that then
 * writes an `asker` line into its own record.
 *
 * On 18 December 2026 a session so told wrote that line 52 seconds
 * on, and its next call closed it with no row laid.
 */

import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { toldTheirs } from "../../../lib/mesh/remains.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import {
	agreed,
	dir,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import {
	fixture,
	noNode,
	onQuest,
	session,
	startSession,
} from "./support/mesh.ts";

useStandInNode();

// Every test's session goes by one id, and the record is kept by it.
beforeEach(() => rmSync(flowFolder(), { recursive: true, force: true }));
afterEach(() => vi.unstubAllEnvs());

const QUEST = "QEST-20261021-7M6JKG";
const AT = 1_796_763_809_000;

/** A kept start the node counted toward nobody, with nobody's ask. */
const NOBODYS = { held: "hold-7", by: "unknown", at: AT };

/** A kept start the cell HARBOR asked, with nobody's word beside it. */
const HARBORS = {
	held: "hold-7",
	by: { cell: "HARBOR" },
	at: AT,
	asked_of: { address: "HARBOR", at: AT, words: "a".repeat(64), joined: 0 },
};

/** The hypha's README, with `lines` in its front matter under `title`. */
function record(lines: string, title = QUEST): void {
	writeFileSync(
		join(fixture.paths.quests, QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n${lines}---\n# ${title}\n\n## Summary\n\nRead the ferry logs.\n`,
	);
}

/**
 * The session on its hypha on a worker machine whose node says
 * `started` of its start, with a log that holds no line of the
 * person's, and its mesh_end.
 */
async function ending(started: object) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const mesh = agreed();
	await node((asked, on) => {
		// An ask said as a bare word, as of the machines, is none of these.
		if (typeof asked !== "object") return ['{"Err":"not asked of a worker"}'];
		return "StartedOwn" in asked
			? [JSON.stringify({ Ok: { StartedOwn: started } })]
			: mesh(asked, on);
	});
	const socket = join(dir, "worker.sock");
	const quits: number[] = [];
	const made = await startSession({
		...noNode(),
		[WORKER_SOCKET_VARIABLE]: socket,
	});
	// The process's own name for its node, which the judge asks by.
	vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
	const ctx = {
		shutdown: () => quits.push(Date.now()),
		hasPendingMessages: () => false,
		hasUI: true,
		ui: { getEditorText: () => "", notify: () => undefined },
		sessionManager: {
			getSessionId: () => session,
			getBranch: () => [],
			getEntries: () => [],
		},
	};
	const end = async (params: Record<string, unknown> = {}) =>
		(
			await made.tools
				.get("mesh_end")
				?.execute(
					"end",
					{ peer: "7M6JKG", ...params },
					undefined,
					undefined,
					ctx,
				)
		)?.content[0]?.text ?? "";
	return { ...made, end, quits };
}

const TOLD = /^Nothing ended: this hypha's record says the person asked/u;

describe("a session told the person has their say first, on a worker machine", () => {
	it("is not closed by its next call once it wrote an asker line into its own record", async () => {
		onQuest();
		record("asker: person\n");
		const { end, fire, quits } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);

		record("asker: HARBOR\n");
		const again = await end();

		expect(again).toMatch(
			/^Nothing ended: this session was told at \d\d:\d\dZ that the person has their say first, when its hypha's record named the person\. /u,
		);
		expect(again).toContain("frees nothing alone");
		expect(again).toContain(
			"its node names no cell as who asked this session's start",
		);
		expect(again, "the road that is its own to take").toContain(
			"put it to that cell as a question, to its address alone",
		);
		expect(again).toContain("Call mesh_end again with `undelivered`");
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("goes by the cell's road once its record names the cell its node says asked its start", async () => {
		onQuest();
		record("asker: person\n");
		const { end } = await ending(HARBORS);
		expect(await end()).toMatch(TOLD);

		record("asker: HARBOR\n");
		const again = await end();

		expect(again).toMatch(
			/^No row is laid for the say this session was told /u,
		);
		expect(again).toContain("Its end goes by the cell's road.");
		expect(toldTheirs(flowFolder(), session, QUEST)).toBeUndefined();
	});

	it("goes by the cell's road where its title named the session it serves when it was told", async () => {
		onQuest();
		record("asker: person\n", "Probe Log for Session HARBOR");
		const { end } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);

		// Rewritten since, title and all: what stood when it was told is kept.
		record("asker: HARBOR\n");
		const again = await end();

		expect(again).toMatch(
			/^No row is laid for the say this session was told /u,
		);
	});

	it("is not freed by such a title where its node says the person asked its start", async () => {
		onQuest();
		record("asker: person\n", "Probe Log for Session HARBOR");
		const asked = { by: "person", at: AT, words: "a".repeat(64), from: "home" };
		const { end, fire, quits } = await ending({ ...NOBODYS, asked });
		expect(await end()).toMatch(TOLD);

		record("asker: HARBOR\n");
		const again = await end();

		expect(again).toContain("frees nothing alone");
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});
});

describe("the first answer of a session's own end, on a worker machine", () => {
	it("ends a hypha freely whose record named the asking cell at birth", async () => {
		onQuest();
		record("asker: HARBOR\n");
		const { end } = await ending(HARBORS);

		const said = await end();

		expect(said).not.toMatch(/their say first|no row is written/u);
		expect(toldTheirs(flowFolder(), session, QUEST), "it is told nothing").toBe(
			undefined,
		);
	});

	it("reads a record that names nobody as a cell's where its title says which session it serves", async () => {
		onQuest();
		record("", "Probe Log for Session HARBOR");
		const { end } = await ending(NOBODYS);

		const said = await end();

		expect(said).not.toMatch(/their say first|no row is written/u);
		expect(toldTheirs(flowFolder(), session, QUEST)).toBeUndefined();
	});

	it("holds a record its split alone reads as a cell's where its node names no cell", async () => {
		onQuest();
		record("split-from: HARBOR\n");
		const { end, fire, quits } = await ending(NOBODYS);

		const said = await end();

		expect(said).toMatch(
			/^Nothing ended: this hypha's record names a cell as who asked for its work, but /u,
		);
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});
});
