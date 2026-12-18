/**
 * mesh_end on a session's own address on a worker machine, where the
 * row for the person's say is written and said in the session's
 * presence and nothing confirms it is at their side: the call says
 * so, holds the session on nobody, ends nothing and leaves the row
 * standing for their own answer. On 17 December two sessions on worker
 * machines were each answered «one row for it is laid … It holds this
 * session» on the strength of a line to the person's steward, one for
 * 75 minutes, with no row at the person's side.
 *
 * The row reads as laid at their side only once their machine's to-do
 * daemon has said the word `laid` for it (lib/mesh/steer-laid.ts):
 * marked, a later call answers as at home; unmarked, it answers by
 * whether the session was told at the two-minute bound that the word
 * has not come, and so wrote its ask. And a hypha whose
 * record names nobody, where nothing shows the person asked for its
 * work, has no row written at all.
 */

import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { answerToDo } from "../../../extensions/mesh-workflow/wait.ts";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { saidAt } from "../../../lib/mesh/remains.ts";
import { waitingOf } from "../../../lib/mesh/waiting.ts";
import {
	takeLaid,
	UNLAID_AFTER_MS,
	unlaidToTell,
} from "../../../lib/mesh/waiting-laid.ts";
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
	ownPresence,
	session,
	startSession,
	stewarded,
} from "./support/mesh.ts";

useStandInNode();

// Every test's session goes by one id, and the record is kept by it.
beforeEach(() => rmSync(flowFolder(), { recursive: true, force: true }));

const QUEST = "QEST-20261021-7M6JKG";

/** The row the fixture's session lays for the person's say. */
const ROW = "ends-unfinished-7m6jkg";

const UNDELIVERED = "The ferry timetable page you asked for is not live.";

/** What every answer on a worker machine says of a row it wrote. */
const UNCONFIRMED = "Nothing confirms it is at the person's side";

/** The fixture's hypha as one whose record names the person as its asker. */
function askedByPerson(): void {
	writeFileSync(
		join(fixture.paths.quests, QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nparent: QEST-20261021-5GV2AH\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\nasker: person\n---\n# ${QUEST}\n`,
	);
}

/**
 * The session on its hypha with what waits on the person kept, and
 * its mesh_end: on a worker machine, or at home where `home` says so.
 * Its log can't be read, and so may hold the person's words, unless
 * `log` gives its entries.
 */
async function ending(home = false, log?: readonly unknown[]) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	if (!home) await node(agreed());
	const quits: number[] = [];
	const started = await startSession(
		home
			? noNode()
			: { ...noNode(), MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock") },
	);
	const ctx = {
		shutdown: () => quits.push(Date.now()),
		hasPendingMessages: () => false,
		hasUI: true,
		ui: { getEditorText: () => "", notify: () => undefined },
		sessionManager: {
			getSessionId: () => session,
			getBranch: () => [],
			...(log === undefined ? {} : { getEntries: () => log }),
		},
	};
	const end = async (params: Record<string, unknown> = {}) =>
		(
			await started.tools
				.get("mesh_end")
				?.execute(
					"end",
					{ peer: "7M6JKG", ...params },
					undefined,
					undefined,
					ctx,
				)
		)?.content[0]?.text ?? "";
	return { ...started, end, quits };
}

/** The row as the machine's folder holds it, where it stands. */
const rowNow = () =>
	waitingOf(fixture.paths.waiting ?? "", QUEST).find((one) => one.id === ROW);

/** What waits on the person as the fixture's session holds it. */
const own = () => ({
	folder: fixture.paths.waiting ?? "",
	quest: () => QUEST,
	window: () => undefined,
	owner: () => ({ session, address: "7M6JKG" }),
});

/** The machine's word that the item `id` is laid, for its saying `raised`. */
const saidLaid = (id: string, raised: number | undefined) =>
	takeLaid(own(), { want: `to-do:${QUEST}:${id}`, raised });

/** The session told, at the bound, that the word has not come for its row. */
const toldUnlaid = async () =>
	unlaidToTell(own(), true, (rowNow()?.said ?? 0) + UNLAID_AFTER_MS);

/** The names of the to-dos the session's presence says. */
const inPresence = () => ownPresence()?.toDos?.map((one) => one.id) ?? [];

describe("a session on a worker machine ending itself on the person's ask", () => {
	it("says the row it wrote is unconfirmed at their side and holds it on nobody, its steward told", async () => {
		stewarded();
		askedByPerson();
		const { end, fire, quits } = await ending();

		const said = await end({ undelivered: UNDELIVERED });

		expect(said).toMatch(/^Nothing ended: the person has their say first\. /u);
		expect(said).toContain(
			"A row for it is written on this machine and said in this session's presence, and the person's steward was told of it.",
		);
		expect(said).toContain(UNCONFIRMED);
		expect(said).toContain("this session is not held on it");
		expect(said, "kept is said of nothing unconfirmed").not.toMatch(
			/\bkept\b|\bis laid\b|holds this session/iu,
		);
		expect(said, "it would reach them by no road").not.toContain(
			"ask them nothing more",
		);
		// What silence means: their machine's daemon says the word once
		// the row stands at their side, and the next call reads it.
		expect(said).toContain(
			"Their machine's to-do daemon says the word `laid` to this session once the row stands at their side, and the next call of mesh_end reads whether it has.",
		);
		// One row for one hold: once theirs is laid, an ask in its reply
		// would be a second.
		expect(said).toContain(
			"Write no `Needs you:` line for it now: once the row stands at their side, such a line would be a second row for one hold.",
		);
		expect(said, "it is told to write none").not.toContain("end this reply on");
		expect(said).toContain("End the turn and rest");
		expect(said).toContain(
			"with carryOn: true if it carries on, which takes its own row back",
		);
		expect(rowNow()?.why).toBe(UNDELIVERED);
		expect(inPresence()).toEqual([ROW]);
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("leaves a row its steward was told nothing of standing, and takes their own answer to it", async () => {
		onQuest();
		askedByPerson();
		const { end, fire, quits } = await ending();

		const said = await end({ undelivered: UNDELIVERED });

		// The steward's line failing is a clause, never why nothing ended.
		expect(said).toMatch(/^Nothing ended: the person has their say first\. /u);
		expect(said).toContain(
			"said in this session's presence, and the person's steward was told nothing of it.",
		);
		expect(said).toContain(UNCONFIRMED);
		// Their to-do daemon may read it from the presence: it stands.
		expect(rowNow(), "the row is not taken back").toBeDefined();
		expect(inPresence()).toEqual([ROW]);

		const theirs = {
			folder: fixture.paths.waiting ?? "",
			quest: () => QUEST,
			window: () => undefined,
			owner: () => ({ session, address: "7M6JKG" }),
		};
		const taken = answerToDo(theirs, {
			want: `to-do:${QUEST}:${ROW}`,
			given: { value: "done" },
			raised: rowNow()?.said,
			from: "joel",
		});

		expect(taken, "their own answer is taken").toBe(true);
		expect(
			saidAt(flowFolder(), session),
			"and kept as their say",
		).toBeDefined();
		expect(await end(), "the call goes on past their say").not.toMatch(
			/the person's say|has their say/u,
		);
		await fire("agent_end");
		expect(quits).toEqual([]);
	});

	it("answers a later call, once told the word has not come, that the ask it wrote stands, holding it on nobody still", async () => {
		stewarded();
		askedByPerson();
		const { end, fire, quits } = await ending();
		await end({ undelivered: UNDELIVERED });
		expect((await toldUnlaid())?.id, "told at the bound").toBe(ROW);

		const again = await end();

		expect(again).toMatch(
			/^Nothing ended: the row written for the person's say is still unanswered\. /u,
		);
		expect(again).toContain(UNCONFIRMED);
		// One notice for one hold: the ask it wrote stands, said no second time.
		expect(again).toContain(
			"The ask this session already wrote for it stands: end this reply on that `Needs you:` line word for word, never in other words.",
		);
		expect(again, "it is told to write none anew").not.toContain(
			"end this reply on a `Needs you:` line",
		);
		expect(again).toContain(
			"an end comes on their plain yes where the harness reads one, or once the row is answered at their side",
		);
		expect(again).not.toMatch(/\bkept\b|\blaid\b|holds this session/iu);
		expect(rowNow(), "one row for one hold").toBeDefined();
		await fire("agent_end");
		expect(quits).toEqual([]);
	});

	it("answers a later call as at home once their machine's daemon said the row is laid", async () => {
		stewarded();
		askedByPerson();
		const { end, fire, quits } = await ending();
		await end({ undelivered: UNDELIVERED });

		expect(saidLaid(ROW, rowNow()?.said), "the word is taken").toBe(true);
		const again = await end();

		expect(again).toMatch(
			/^Nothing ended: the row laid for the person's say at \d\d:\d\dZ still waits on the person, and it holds this session\. /u,
		);
		expect(again).toContain("Ask them nothing more");
		expect(again).not.toContain(UNCONFIRMED);
		expect(again).not.toContain("`Needs you:`");
		await fire("agent_end");
		expect(quits).toEqual([]);
	});

	it("answers a later call by the word for an earlier saying as unconfirmed still", async () => {
		stewarded();
		askedByPerson();
		const { end } = await ending();
		await end({ undelivered: UNDELIVERED });

		saidLaid(ROW, (rowNow()?.said ?? 0) - 1);
		const again = await end();

		expect(again).toContain(UNCONFIRMED);
		expect(again).not.toMatch(/holds this session/u);
	});

	it("answers a later call, before it is told the word has not come, that it is not confirmed yet, and asks for no line", async () => {
		stewarded();
		askedByPerson();
		const { end, fire, quits } = await ending();
		await end({ undelivered: UNDELIVERED });

		const again = await end();

		expect(again).toMatch(
			/^Nothing ended: the row written for the person's say is still unanswered\. /u,
		);
		expect(again).toContain(UNCONFIRMED);
		expect(again).toContain(
			"Their machine's to-do daemon has not said the word `laid` for this row, so it is not confirmed at their side yet.",
		);
		expect(again).toContain(
			"Write no `Needs you:` line for it now: this session is told if the word has not come two minutes after the row was written.",
		);
		expect(again, "no ask is written or said again").not.toMatch(
			/end this reply on|already wrote/u,
		);
		expect(again).toContain("Rest");
		expect(again).not.toMatch(/\bkept\b|\bis laid\b|holds this session/iu);
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("takes its own row back where it carries on", async () => {
		stewarded();
		askedByPerson();
		const { end } = await ending();
		await end({ undelivered: UNDELIVERED });

		const said = await end({ carryOn: true });

		expect(said).toContain("the row laid for the person's say is taken back");
		expect(rowNow()).toBeUndefined();
		expect(inPresence()).toEqual([]);
	});
});

describe("a session on a worker machine ending itself on a hypha whose record names nobody", () => {
	it("writes no row where nothing shows the person asked, and says what to do instead", async () => {
		onQuest(false);
		const { end, fire, quits } = await ending(false, []);

		const said = await end({ undelivered: UNDELIVERED });

		expect(said).toBe(
			"Nothing ended, and no row is written: nothing shows who asked for this hypha's work. Its record names nobody, the person wrote nothing in this session, and its node doesn't say they asked its start, so nobody is rung. Where a cell asked for this work, write `asker: ADDRESS`, with that cell's address, in the front matter of the hypha's README with your edit tool, and call mesh_end again, which then goes by the cell's road. Where you can't tell who asked, say what is open to the cell that started this session, or to need, and rest.",
		);
		expect(rowNow(), "no row").toBeUndefined();
		expect(inPresence()).toEqual([]);
		await fire("agent_end");
		expect(quits, "nothing ends").toEqual([]);
	});

	it("writes the row where its log may hold the person's words", async () => {
		onQuest(false);
		const { end } = await ending();

		const said = await end({ undelivered: UNDELIVERED });

		expect(said).toMatch(/^Nothing ended: the person has their say first\. /u);
		expect(rowNow()?.why).toBe(UNDELIVERED);
	});
});

describe("a session at home ending itself on the person's ask", () => {
	it("is held by the row the launcher reads, as before", async () => {
		onQuest();
		askedByPerson();
		const { end } = await ending(true);

		const said = await end({ undelivered: UNDELIVERED });

		expect(said).toMatch(/^Nothing ended: the person has their say first/u);
		expect(said).toContain("one row for it is laid");
		expect(said).toContain("It holds this session");
		expect(said).not.toContain(UNCONFIRMED);
		expect(await end()).toMatch(/still waits on the person/u);
	});
});
