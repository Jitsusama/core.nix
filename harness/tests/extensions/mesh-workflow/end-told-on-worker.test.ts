/**
 * mesh_end on a session's own address, through the tool, on a worker
 * machine whose node says who asked the session's start: the one
 * judge of whose its work is (lib/mesh/whose-work.ts) as the tool
 * wires it, and a session told the say is the person's that then
 * writes an `asker` line into its own record, or puts its hypha down.
 *
 * On 18 December 2026 a session so told wrote that line 52 seconds
 * on, and its next call closed it with no row laid. The same day two
 * told so each put their hypha down seconds on and laid no row, and
 * the one that called again was closed as a session on no hypha.
 */

import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { switchQuest } from "../../../lib/internal/quest/sessions/session-registry.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { toldTheirs } from "../../../lib/mesh/remains.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import {
	agreed,
	node,
	dir as nodeFolder,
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
 * `started` of its start, with a log that holds `log`, no line of
 * the person's unless one is given, and its mesh_end.
 */
async function ending(started: object, log: readonly unknown[] = []) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const mesh = agreed();
	await node((asked, on) => {
		// An ask said as a bare word, as of the machines, is none of these.
		if (typeof asked !== "object") return ['{"Err":"not asked of a worker"}'];
		return "StartedOwn" in asked
			? [JSON.stringify({ Ok: { StartedOwn: started } })]
			: mesh(asked, on);
	});
	const socket = join(nodeFolder, "worker.sock");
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
			getBranch: () => [...log],
			getEntries: () => [...log],
		},
	};
	const tool = made.tools.get("mesh_end");
	const end = async (params: Record<string, unknown> = {}) => {
		const asked = { peer: "7M6JKG", ...params };
		const said = await tool?.execute("end", asked, undefined, undefined, ctx);
		return said?.content[0]?.text ?? "";
	};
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

/** Where the session's own record is kept, which says the hypha it extends. */
const ownRecord = () => join(fixture.paths.sessions, `${session}.json`);

/** The session's record moved off its hypha, as the hypha tool's retract moves it. */
function putDown(): void {
	const kept = JSON.parse(readFileSync(ownRecord(), "utf8"));
	writeFileSync(
		ownRecord(),
		JSON.stringify(switchQuest(kept, undefined, new Date())),
	);
}

/** The session's record on its hypha again, as an extend leaves it. */
function takenUp(): void {
	const kept = JSON.parse(readFileSync(ownRecord(), "utf8"));
	writeFileSync(
		ownRecord(),
		JSON.stringify(switchQuest(kept, QUEST, new Date())),
	);
}

/** The address the session signs with once it extends no hypha. */
const OFF = { peer: sessionAddress(session) };

const HELD_DOWN =
	/^Nothing ended: the record of 7M6JKG, the hypha this session put down, says the person asked for its work, and nothing it holds is known to have reached them, so they have their say first, once, from one row\. /u;

describe("a session told the person has their say first that then puts its hypha down", () => {
	it("is held by its next call as if it still extended the hypha", async () => {
		onQuest();
		record("asker: person\n");
		const { end, fire, quits } = await ending(NOBODYS);
		const words = {
			learnt: ["The tide tables are read."],
			undone: ["A page."],
		};
		expect(await end(words)).toMatch(TOLD);

		putDown();
		const again = await end({ ...OFF, ...words });

		expect(again).toMatch(HELD_DOWN);
		expect(again).toContain("Putting a hypha down frees no end");
		expect(again, "the road that is its own to take").toContain(
			"Extend it again with the hypha tool (action `extend`, id 7M6JKG), then call mesh_end again with `undelivered`",
		);
		expect(again).not.toContain("It is on no hypha");
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("is held through a reload", async () => {
		onQuest();
		record("asker: person\n");
		const { end, reload } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();

		await reload();

		expect(await end(OFF)).toMatch(HELD_DOWN);
	});

	it("lays the row once it has taken the hypha up again and says what is undelivered", async () => {
		onQuest();
		record("asker: person\n");
		const { end } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();
		expect(await end(OFF)).toMatch(HELD_DOWN);

		takenUp();
		const said = await end({ undelivered: "The ferry page is not live." });

		expect(said).toMatch(/^Nothing ended: the person has their say first\. /u);
	});

	it("is held with what it would say undelivered, since no row is laid off the hypha", async () => {
		onQuest();
		record("asker: person\n");
		const { end, fire, quits } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();

		const said = await end({
			...OFF,
			undelivered: "The ferry page is not live.",
		});

		expect(said).toMatch(HELD_DOWN);
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("says it carries on as before", async () => {
		onQuest();
		record("asker: person\n");
		const { end } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();

		expect(await end({ ...OFF, carryOn: true })).toMatch(
			/^Nothing ended: this session carries on/u,
		);
		expect(await end(OFF), "and is held still").toMatch(HELD_DOWN);
	});

	it("ends as a session on no hypha once another session extends the hypha", async () => {
		onQuest();
		record("asker: person\n");
		const { end } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "tern-session",
			addresses: ["TERN22"],
			groups: [],
			quest: QUEST,
			worksOn: "",
			owns: [],
			busy: false,
			at: new Date().toISOString(),
		});

		const said = await end(OFF);

		expect(said).toMatch(/^This session closes once this turn ends/u);
		expect(said).toContain("It is on no hypha, so it left no remains.");
		expect(toldTheirs(flowFolder(), session, QUEST)).toBeUndefined();
	});

	it("ends as a session on no hypha once the hypha is concluded", async () => {
		onQuest();
		record("asker: person\n");
		const { end } = await ending(NOBODYS);
		expect(await end()).toMatch(TOLD);
		putDown();
		const kept = join(fixture.paths.quests, QUEST, "README.md");
		writeFileSync(
			kept,
			readFileSync(kept, "utf8").replace("status: active", "status: concluded"),
		);

		expect(await end(OFF)).toContain(
			"It is on no hypha, so it left no remains.",
		);
	});

	it("puts down freely a hypha it was never told the person's say on", async () => {
		onQuest();
		record("asker: HARBOR\n");
		const { end } = await ending(HARBORS);
		putDown();

		expect(await end(OFF)).toContain(
			"It is on no hypha, so it left no remains.",
		);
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
			/^Nothing ended: this hypha's record names a cell only as the one its work split from, and its node names no cell /u,
		);
		expect(toldTheirs(flowFolder(), session, QUEST)?.held).toBe("start");
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});
});

/** A line the person typed, as a log keeps it, after the words its start handed it. */
const TYPED = [
	{
		type: "message",
		message: { role: "user", content: "Read the ferry logs." },
	},
	{
		type: "message",
		message: {
			role: "assistant",
			stopReason: "stop",
			content: [{ type: "text", text: "Read." }],
		},
	},
	{
		type: "message",
		message: { role: "user", content: "and the tide tables" },
	},
];

/** A message of the session's that ended as `stopReason` says. */
const ended = (stopReason: string) => ({
	type: "message",
	message: {
		role: "assistant",
		stopReason,
		content: [{ type: "text", text: "The tide tables are read." }],
	},
});

describe("a session a cell asked for that the person typed a line in", () => {
	it("ends as its asker's where that line had its finished reply", async () => {
		onQuest();
		record("asker: HARBOR\n");
		const { end } = await ending(HARBORS, [...TYPED, ended("stop")]);

		const said = await end();

		expect(said).not.toMatch(/their say|no row is written/u);
		expect(toldTheirs(flowFolder(), session, QUEST)).toBeUndefined();
	});

	it("is held where that line's run was cut short, and is told so", async () => {
		onQuest();
		record("asker: HARBOR\n");
		const { end, fire, quits } = await ending(HARBORS, [
			...TYPED,
			ended("aborted"),
		]);

		const said = await end();

		expect(said).toMatch(
			/^Nothing ended: a cell asked for this hypha's work, but the newest line the person typed in this session has no finished reply: /u,
		);
		expect(toldTheirs(flowFolder(), session, QUEST)?.held).toBe("line");
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});
});
