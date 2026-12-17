/**
 * A plain yes the person types in a session's window is their «done»
 * on the hold that session's own end laid for their say.
 *
 * On 17 December a session that meant to end with the person's ask
 * unfinished laid its row, and the person answered by typing a yes in
 * its window in place of pressing the row: mesh_end still answered
 * «Nothing ended», since their say was read only from the mark their
 * press writes. An answer of theirs that nothing followed.
 *
 * So a line they type there that the harness's own judge reads as a
 * plain yes, as their first line after the reply that told them the
 * hold stands, is written where their press writes it: the row leaves
 * the folder and the session's presence at once, they are told what
 * their yes takes, and mesh_end goes on. Any other line takes nothing
 * and changes nothing: the row stands as it was for their press. Each
 * is written in the session's log with their line whole. The same at
 * home as on a worker machine.
 */

import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	forgetTypedSay,
	TYPED_UNREAD,
	TYPED_YES,
	yesAwaitedOn,
} from "../../../extensions/mesh-workflow/tools/end-typed.ts";
import {
	forgetTypedLines,
	keepTypedLine,
} from "../../../lib/guardian/typed-lines.ts";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { saidAt } from "../../../lib/mesh/remains.ts";
import { YES_AWAITED } from "../../../lib/mesh/typed-say.ts";
import { waitingOf } from "../../../lib/mesh/waiting.ts";
import {
	UNLAID_AFTER_MS,
	unlaidTold,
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

const QUEST = "QEST-20261021-7M6JKG";

/** The row the fixture's session lays for the person's say. */
const ROW = "ends-unfinished-7m6jkg";

const UNDELIVERED = "The ferry timetable page you asked for is not live.";

/** What the person is told their yes takes. */
const TAKES = `Your yes takes: the end of this session with your ask unfinished (${UNDELIVERED}).`;

/** The fixture's hypha as one whose record names the person as its asker. */
function askedByPerson(): void {
	writeFileSync(
		join(fixture.paths.quests, QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nparent: QEST-20261021-5GV2AH\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\nasker: person\n---\n# ${QUEST}\n`,
	);
}

/** The session's window, as pi gives it to what hears a typed line. */
function windowOf() {
	const told: string[] = [];
	const ctx = {
		shutdown: () => undefined,
		hasPendingMessages: () => false,
		hasUI: true,
		ui: {
			getEditorText: () => "",
			notify: (text: string) => told.push(text),
		},
		sessionManager: { getSessionId: () => session, getBranch: () => [] },
	};
	return { ctx, told };
}

// Every test's session goes by one id, and what it heard is kept by it.
beforeEach(() => {
	rmSync(flowFolder(), { recursive: true, force: true });
	const { ctx } = windowOf();
	forgetTypedLines(ctx as never);
	forgetTypedSay(ctx as never);
});

/**
 * The session on the person's hypha, its row for their say laid by
 * mesh_end and its run ended on a reply: on a worker machine, or at
 * home where `home` says so.
 */
async function held(home: boolean) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	if (home) onQuest();
	else stewarded();
	askedByPerson();
	if (!home) await node(agreed());
	const started = await startSession(
		home
			? noNode()
			: { ...noNode(), MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock") },
	);
	const { ctx, told } = windowOf();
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
	/** The run under way ends: on a reply, unless `stopReason` says how else. */
	const runEnds = (stopReason = "stop", text = "A row waits on you.") =>
		started.fire(
			"agent_end",
			{
				messages: [
					{ role: "user", content: "carry on" },
					{
						role: "assistant",
						stopReason,
						content: text === "" ? [] : [{ type: "text", text }],
					},
				],
			},
			ctx,
		);
	/** The person types `text` in the session's window, as its hearing keeps it. */
	const types = (text: string, into = false) =>
		keepTypedLine(ctx as never, text, Date.now(), into);
	const laid = await end({ undelivered: UNDELIVERED });
	return { ...started, end, runEnds, types, told, laid };
}

/** The row as the machine's folder holds it, where it stands. */
const rowNow = () =>
	waitingOf(fixture.paths.waiting ?? "", QUEST).find((one) => one.id === ROW);

/** The names of the to-dos the session's presence says. */
const inPresence = () => ownPresence()?.toDos?.map((one) => one.id) ?? [];

/** What the log holds of the kind `type`. */
const logged = (
	entries: readonly { type: string; data: unknown }[],
	type: string,
) => entries.filter((one) => one.type === type).map((one) => one.data);

describe.each([
	["at home", true],
	["on a worker machine", false],
])("a session %s whose end is held for the person's say", (_where, home) => {
	it("is told to say that a plain yes as their next line ends it", async () => {
		const { laid } = await held(home);

		expect(laid).toMatch(/^Nothing ended: the person has their say first/u);
		expect(laid).toContain(
			"a plain yes typed here as their next line is taken as their done on the row",
		);
		expect(laid, "the harness reads the yes, never the session").toContain(
			"never take a yes on this session's own reading",
		);
	});

	it("takes their plain yes, typed as their first line after its reply, as their done on the row", async () => {
		const { types, runEnds, told, entries, sent, end } = await held(home);
		const row = rowNow();
		await runEnds();

		types("Yes.");

		expect(rowNow(), "the row leaves the folder").toBeUndefined();
		expect(inPresence(), "and the session's presence").toEqual([]);
		expect(saidAt(flowFolder(), session), "kept as their say").toBeDefined();
		expect(told).toEqual([TAKES]);
		expect(logged(entries, TYPED_YES)).toEqual([
			{
				line: "Yes.",
				row: ROW,
				quest: QUEST,
				since: row?.raisedAt,
				at: expect.stringMatching(/^\d{4}-\d\d-\d\dT/u),
			},
		]);
		expect(logged(entries, TYPED_UNREAD)).toEqual([]);
		expect(
			sent.map((one) => one.message.content).join("\n"),
			"its session is told to go on",
		).toContain("Call mesh_end on its own address again");
		expect(await end(), "mesh_end goes on past their say").not.toMatch(
			/the person's say|has their say/u,
		);
	});

	it("takes nothing by any other line of theirs, and leaves the row as it was for their press", async () => {
		const { types, runEnds, told, entries, sent, end } = await held(home);
		const row = rowNow();
		await runEnds();

		types("what is left undone?");

		expect(rowNow(), "its since, its saying and its words stand").toEqual(row);
		expect(inPresence()).toEqual([ROW]);
		expect(saidAt(flowFolder(), session), "no say is kept").toBeUndefined();
		expect(told, "nothing rings or is said in their window").toEqual([]);
		expect(logged(entries, TYPED_YES)).toEqual([]);
		expect(logged(entries, TYPED_UNREAD)).toEqual([
			{
				line: "what is left undone?",
				row: ROW,
				quest: QUEST,
				since: row?.raisedAt,
				at: expect.stringMatching(/^\d{4}-\d\d-\d\dT/u),
				read: "no-yes",
			},
		]);
		const note = sent.at(-1);
		expect(note?.options).toEqual({ deliverAs: "nextTurn" });
		expect(note?.message.content).toContain(
			"it takes nothing and changes nothing, and the row stands as it was for their press",
		);
		expect(note?.message.content).toContain(
			"say in one plain line what each press does",
		);
		expect(note?.message.content).toContain("Ask them to type nothing");

		// Called again inside the run their line began, it awaits no yes.
		const again = await end();
		expect(again).toMatch(/^Nothing ended: /u);
		expect(again).toContain(
			"The person typed a line here while the row stood, and it was not read as their yes",
		);
		expect(again).toContain("Ask them to type nothing");
		expect(again).not.toContain("as their next line");
		expect(rowNow(), "raised no second time").toEqual(row);
		await runEnds();

		types("ok");

		expect(rowNow(), "a yes after that reply is guessed of none").toEqual(row);
		expect(logged(entries, TYPED_UNREAD).at(-1)).toMatchObject({
			line: "ok",
			read: "not-awaited",
		});
	});

	it.each([
		["they stopped", "aborted", "A row wai"],
		["failed", "error", ""],
		["was cut short", "length", "A row waits"],
		["ended on no words", "stop", ""],
	])("takes no yes after a run that %s", async (_how, stopReason, text) => {
		const { types, runEnds, told, entries } = await held(home);
		const row = rowNow();
		await runEnds(stopReason, text);

		types("go ahead");

		expect(rowNow()).toEqual(row);
		expect(told).toEqual([]);
		expect(logged(entries, TYPED_UNREAD)).toMatchObject([
			{ line: "go ahead", read: "not-awaited" },
		]);
	});

	it("takes no yes typed into the run that tells them, and takes it as their next line", async () => {
		const { types, runEnds, entries, sent } = await held(home);
		const row = rowNow();
		const before = sent.length;

		types("yes", true);

		expect(rowNow()).toEqual(row);
		expect(logged(entries, TYPED_UNREAD)).toMatchObject([
			{ line: "yes", read: "into-a-run" },
		]);
		expect(sent.length, "a run under way is told nothing more").toBe(before);
		await runEnds();

		types("yes");

		expect(rowNow()).toBeUndefined();
	});
});

describe("a session whose end no row holds", () => {
	it("hears a typed yes as no word on its end", async () => {
		fixture.paths = {
			...fixture.paths,
			waiting: join(fixture.root, "waiting"),
		};
		onQuest();
		askedByPerson();
		const { entries, fire } = await startSession(noNode());
		const { ctx, told } = windowOf();
		await fire("agent_end", { messages: [] }, ctx);

		keepTypedLine(ctx as never, "yes", Date.now(), false);

		expect(told).toEqual([]);
		expect(logged(entries, TYPED_YES)).toEqual([]);
		expect(logged(entries, TYPED_UNREAD)).toEqual([]);
	});
});

describe("a session on a worker machine whose ask for their say stands", () => {
	it("is told an end comes on their plain yes, and its standing ask offers none", async () => {
		const { end } = await held(false);
		// Told, at the bound, that the word has not come for its row.
		await unlaidToTell(
			{
				folder: fixture.paths.waiting ?? "",
				quest: () => QUEST,
				owner: () => ({ session, address: "7M6JKG" }),
			},
			true,
			(rowNow()?.said ?? 0) + UNLAID_AFTER_MS,
		);

		const again = await end();

		// The ask stands word for word through later replies, where a yes
		// is awaited no longer: the yes is said apart, and once.
		expect(again).toContain(
			"it says nothing of a yes typed there, which is said to them apart and once",
		);
		expect(again).toContain(
			"an end comes on their plain yes where the harness reads one, or once the row is answered at their side",
		);
		expect(again).toContain(
			"a plain yes typed here as their next line is taken as their done on the row",
		);
		expect(again).not.toMatch(/cannot end on a word typed there/u);
	});

	it("awaits their yes from the end of the run the telling at the bound begins", async () => {
		const { runEnds, types } = await held(false);
		await runEnds();
		const { ctx } = windowOf();

		// Two minutes on, the session is told its row stands unconfirmed.
		const awaited = yesAwaitedOn(ctx as never);

		expect(awaited, "their yes is awaited from that run's end").toBe(true);
		expect(unlaidTold(ROW, awaited)).toContain(YES_AWAITED);
		expect(unlaidTold(ROW, false)).not.toContain("plain yes");
		expect(
			yesAwaitedOn({ ...ctx, hasUI: false } as never),
			"none is awaited where no window stands",
		).toBe(false);
		await runEnds();

		types("yes");

		expect(
			rowNow(),
			"their yes after that reply takes the row",
		).toBeUndefined();
	});

	it("says of a line that took nothing that the row is pressed only once at their side", async () => {
		const { end, runEnds, types } = await held(false);
		await runEnds();
		types("hm");

		const again = await end();

		expect(again).toContain(
			"marking the row done, once it stands at their side, lets this session stop",
		);
		expect(again).not.toContain("for their press");
	});
});
