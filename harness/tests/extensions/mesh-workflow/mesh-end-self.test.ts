/**
 * mesh_end on a session's own address, over a real mesh folder: its
 * remains reach the cell live on its mission, it ends once that cell
 * answers, and the person's row is laid first where the work is theirs.
 */

import {
	existsSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { answerToDo } from "../../../extensions/mesh-workflow/wait.ts";
import {
	endedForGood,
	endsForGood,
} from "../../../lib/internal/session/ended-for-good.ts";
import { flowFile, flowFolder } from "../../../lib/mesh/own-flow.ts";
import { isRemainsSaid } from "../../../lib/mesh/remains.ts";
import {
	addWaiting,
	settleWaiting,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import {
	cellIn,
	fixture,
	fromElsewhere,
	onQuest,
	ownPresence,
	send,
	sentOut,
	session,
	startSession,
} from "./support/mesh.ts";
import { asker } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

// Every test's session goes by one id, and the record is kept by it.
beforeEach(() => rmSync(flowFolder(), { recursive: true, force: true }));
afterEach(closeNodes);

const QUEST = "QEST-20261021-7M6JKG";

/** The row the fixture's session lays for the person's say. */
const ROW = "ends-unfinished-7m6jkg";

/**
 * The session on its quest, what waits on the person kept, and its
 * mesh_end. `log` holds the entries of its branch, which can't be
 * read while `words.unread` is set, and `pending` says whether words
 * wait to be read once its turn ends.
 */
async function ending(env?: Parameters<typeof startSession>[0]) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const quits: number[] = [];
	const log: unknown[] = [];
	const words = { pending: false, typed: "", unread: false };
	const started = await startSession(env);
	const ctx = {
		shutdown: () => quits.push(Date.now()),
		hasPendingMessages: () => words.pending,
		hasUI: true,
		ui: { getEditorText: () => words.typed, notify: () => undefined },
		sessionManager: {
			getSessionId: () => session,
			getBranch: () => log,
			getEntries: () => {
				if (words.unread) throw new Error("this session's log is gone");
				return log;
			},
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
	const wait = async (params: Record<string, unknown>) =>
		(await started.tools.get("mesh_wait")?.execute("wait", params))?.content[0]
			?.text ?? "";
	return { ...started, end, wait, quits, log, words };
}

/**
 * The session with its remains put to the cell live above its quest
 * and answered by it: its next mesh_end ends it. The cell's presence
 * names the hypha it extends where `quest` is given.
 */
async function answered(quest?: string) {
	onQuest();
	cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"], quest ? { quest } : {});
	const started = await ending();
	await started.end();
	const put = sentOut().find((one) => isRemainsSaid(one.text));
	fromElsewhere({
		from: "5GV2AH",
		to: ["@7M6JKG"],
		intent: "fyi",
		text: "Taken.",
		re: put?.id ?? "",
	});
	return started;
}

/** The rows that wait on the person from the session's hypha, by name. */
const rows = () =>
	waitingOf(fixture.paths.waiting ?? "", QUEST).map((one) => one.id);

/**
 * The session with its row laid while its record named no asker, and
 * the record then saying the cell that sprouted it.
 */
async function heldThenSplit() {
	onQuest(false);
	const started = await ending(await node([asker], []));
	await started.end({ undelivered: "The ferry timetable page is not live." });
	const readme = join(fixture.paths.quests, QUEST, "README.md");
	writeFileSync(
		readme,
		readFileSync(readme, "utf8").replace(
			"\n---\n#",
			"\nsplit-from: HARBR1\n---\n#",
		),
	);
	return started;
}

/** Every line the machine's fallow record holds of today. */
function fallow(): Record<string, unknown>[] {
	return readFileSync(flowFile(flowFolder(), new Date().toISOString()), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line) as Record<string, unknown>);
}

/** Every line of the quest's Journey this machine wrote, as one text. */
function journey(): string {
	const dir = join(fixture.paths.quests, QUEST, "attachments", "journey");
	if (!existsSync(dir)) return "";
	return readdirSync(dir, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => readFileSync(join(entry.parentPath, entry.name), "utf8"))
		.join("\n");
}

describe("a session ending itself over the mesh", () => {
	it("puts its remains to the cell live above its quest, and ends once that cell answers", async () => {
		onQuest();
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"]);
		cellIn("session-o", "OTHER1", ["#quest/other1"]);
		const { end, fire, quits } = await ending();

		const first = await end({ undone: ["Item 4 stands half written."] });

		expect(first).toMatch(/^Nothing ended yet: its remains are put to 5GV2AH/u);
		const put = sentOut().find((one) => isRemainsSaid(one.text));
		expect(put).toMatchObject({ intent: "question", to: ["@5GV2AH"] });
		expect(put?.text).toContain(QUEST);
		expect(put?.text).toContain("Item 4 stands half written.");

		expect(await end()).toMatch(/^Nothing ended: no cell has answered/u);
		await fire("agent_end");
		expect(quits, "nothing quits while it waits").toEqual([]);

		fromElsewhere({
			from: "5GV2AH",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Taken: item 4 is mine from here.",
			re: put?.id ?? "",
		});
		const last = await end({ undone: ["Item 4 stands half written."] });

		expect(last).toContain("5GV2AH answered its remains");
		expect(last).toContain("closes once this turn ends");
		expect(quits, "nothing quits inside the turn that asked").toEqual([]);
		await fire("agent_end");
		await expect.poll(() => quits.length).toBe(1);
		expect(journey()).toContain("7M6JKG ended itself with the work unfinished");
		expect(journey()).toContain("Item 4 stands half written.");
		expect(fallow().at(-1)).toMatchObject({
			kind: "end",
			by: "itself",
			cell: "7M6JKG",
			quest: QUEST,
			taken_by: "5GV2AH",
			put_to: ["5GV2AH"],
			his_say: 0,
		});
	});

	it("keeps in its own record that it draws from the hypha of the cell that answered", async () => {
		const { end } = await answered("QEST-20261021-5GV2AH");

		const last = await end();

		const tie =
			"and holds them. Its record keeps the tie that says so: it draws from QEST-20261021-5GV2AH, the hypha 5GV2AH extends.";
		expect(last).toContain(tie);
		expect(journey()).toContain(tie);
		expect(
			readFileSync(join(fixture.paths.quests, QUEST, "README.md"), "utf8"),
		).toMatch(/^ties:\n {2}- cause: draws\n {4}to: QEST-20261021-5GV2AH$/mu);
	});

	it("keeps no tie for a cell that answered and extends no hypha, its Journey saying so", async () => {
		const { end } = await answered();

		await end();

		expect(journey()).toContain(
			"and holds them. 5GV2AH extends no hypha, so its record keeps no tie that says who carries them.",
		);
		expect(
			readFileSync(join(fixture.paths.quests, QUEST, "README.md"), "utf8"),
		).not.toContain("ties:");
	});

	it("lays one row for the person's say where no cell is live on its mission, and puts nothing yet", async () => {
		onQuest(false);
		const { end, fire, quits } = await ending();

		expect(await end()).toContain("`undelivered`");
		const said = await end({
			undelivered: "The ferry timetable page you asked for is not live.",
		});

		expect(said).toMatch(/^Nothing ended: the person has their say first/u);
		expect(
			waitingOf(fixture.paths.waiting ?? "", QUEST).map((item) => [
				item.id,
				item.why,
				item.doneWhen,
			]),
		).toEqual([
			[
				ROW,
				"The ferry timetable page you asked for is not live.",
				{ by: "person" },
			],
		]);
		expect(await end()).toMatch(/still waits on the person/u);
		expect(sentOut().filter((one) => isRemainsSaid(one.text))).toEqual([]);
		await fire("agent_end");
		expect(quits).toEqual([]);
	});

	it("takes a cell above whose process is gone as no cell live on its mission", async () => {
		onQuest(false);
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"], { gone: true });
		const { end } = await ending();

		// Nobody is there to take its remains, so the person has their say.
		expect(await end()).toContain("`undelivered`");
		expect(sentOut().filter((one) => isRemainsSaid(one.text))).toEqual([]);
	});

	// Their say stays on the hypha that leads it.
	it("lays no row for the person where another hypha leads its own, whose record names no asker", async () => {
		onQuest();
		const { end, quits } = await ending();

		const said = await end();

		expect(said).toMatch(
			/^Nothing ended: its remains could not be put to the network as a need/u,
		);
		expect(said).not.toContain("`undelivered`");
		expect(rows()).toEqual([]);
		expect(quits).toEqual([]);
	});

	it("takes only the person's own answer to the row as their say", async () => {
		onQuest(false);
		// A node that knows this cell alone: its need is asked, and lost.
		const { end, wait, fire, quits } = await ending(await node([asker], []));
		const folder = fixture.paths.waiting ?? "";
		const rowNow = () => waitingOf(folder, QUEST).find((one) => one.id === ROW);
		const undelivered = "The ferry timetable page you asked for is not live.";
		await end({ undelivered });

		// The row goes by a hand that is not theirs: no say.
		settleWaiting(folder, QUEST, ROW);
		expect(await end()).toMatch(/^Nothing ended: the row .* is gone/u);
		await end({ undelivered });

		// The session can't say the row again with a check that passes,
		// nor settle it by the tool: the name is the end's alone.
		const again = await wait({
			id: ROW,
			title: "A check of its own",
			why: "It would settle by itself",
			steps: ["Nothing"],
			doneWhen: { check: "true" },
		});
		expect(again).toMatch(/^Nothing was kept: /u);
		expect(await wait({ id: ROW, done: true })).toMatch(/^Nothing was kept: /u);
		expect(rowNow()?.doneWhen).toEqual({ by: "person" });
		expect(await end()).toMatch(/still waits on the person/u);

		// A machine's finding is no word of theirs on it.
		const theirs = {
			folder,
			quest: () => QUEST,
			window: () => undefined,
			owner: () => ({ session, address: "7M6JKG" }),
		};
		const answer = (from: string) =>
			answerToDo(theirs, {
				want: `to-do:${QUEST}:${ROW}`,
				given: { value: "done" },
				raised: rowNow()?.said,
				from,
			});
		expect(answer("machine"), "a machine settles no say").toBe(false);
		expect(answer("joel"), "their own answer is taken").toBe(true);
		expect(rowNow(), "their answer settled the row").toBeUndefined();

		const last = await end({ undone: ["The east route is unchecked."] });

		// No cell is live and no cell works on its quest's title: its
		// Journey holds what it left, in its own words.
		expect(last).toContain("closes once this turn ends");
		await fire("agent_end");
		await expect.poll(() => quits.length).toBe(1);
		expect(fallow().at(-1)).toMatchObject({
			kind: "end",
			put_by: "need",
			taken_by: null,
			his_say: 1,
		});
		expect(journey()).toContain("7M6JKG ended itself with the work unfinished");
		expect(journey()).toContain("The east route is unchecked.");
	});

	it("holds on its row where only its hypha's record has come to say a cell asked, and says the road left to it", async () => {
		const { end, quits } = await heldThenSplit();

		const said = await end({ undone: ["The east route is unchecked."] });

		expect(said).toMatch(/still waits on the person/u);
		expect(said).toContain(
			"this machine has no node to say who asked this session's start, and the cell its record names has not said yes by address",
		);
		expect(said, "the road that is its own to take").toContain(
			"put it to that cell as a question, to its address alone",
		);
		expect(rows(), "its row stands").toEqual([ROW]);
		expect(quits).toEqual([]);
		expect(journey()).not.toContain("took back the row");
	});

	it("takes back the row it laid once the cell its hypha's record names says yes by address", async () => {
		const { end, fire, quits, tools } = await heldThenSplit();
		cellIn("session-h", "HARBR1", ["#quest/harbr1"]);
		await send(tools, "HARBR1", "question", "Did you ask for this work?");
		const put = sentOut().find((one) => one.text.startsWith("Did you ask"));
		fromElsewhere({
			from: "HARBR1",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Yes: the ferry timetable was my ask.",
			re: put?.id ?? "",
		});
		// Another cell ending on the same hypha laid a row of its own.
		const folder = fixture.paths.waiting ?? "";
		const [own] = waitingOf(folder, QUEST);
		if (own) addWaiting(folder, { ...own, id: "ends-unfinished-other1" });
		expect(rows()).toEqual([ROW, "ends-unfinished-other1"]);

		const said = await end({ undone: ["The east route is unchecked."] });

		expect(said).toMatch(
			/^The row laid for the person's say at \d\d:\d\dZ is taken back: /u,
		);
		expect(rows(), "only its own row is in its reach").toEqual([
			"ends-unfinished-other1",
		]);
		// Its end goes by the cell's road: its remains to the cell that asked.
		expect(said).toContain("its remains are put to HARBR1");
		const remains = sentOut().find((one) => isRemainsSaid(one.text));
		fromElsewhere({
			from: "HARBR1",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Taken.",
			re: remains?.id ?? "",
		});
		const last = await end({ undone: ["The east route is unchecked."] });
		expect(last).toContain("closes once this turn ends");
		await fire("agent_end");
		await expect.poll(() => quits.length).toBe(1);
		expect(fallow().at(-1)).toMatchObject({
			kind: "end",
			asker: "cell",
			his_say: 0,
		});
		expect(journey()).toContain("took back the row");
	});

	// 18 December: a cell sprouted three days before was held twice by
	// «the person wrote in this session», of its own sprout's opening.
	it("takes back its row on that cell's yes where the one line its log holds under no header is its sprout's opening", async () => {
		const { end, log, tools } = await heldThenSplit();
		log.push({
			type: "message",
			timestamp: new Date().toISOString(),
			message: {
				role: "user",
				content:
					'The cell HARBR1 sprouted this session from its words: "check the east route".',
			},
		});
		cellIn("session-h", "HARBR1", ["#quest/harbr1"]);
		await send(tools, "HARBR1", "question", "Did you ask for this work?");
		const put = sentOut().find((one) => one.text.startsWith("Did you ask"));
		fromElsewhere({
			from: "HARBR1",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Yes: the east route was my ask.",
			re: put?.id ?? "",
		});

		const said = await end({ undone: ["The east route is unchecked."] });

		expect(said).not.toContain("the person wrote in this session");
		expect(said).toMatch(
			/^The row laid for the person's say at \d\d:\d\dZ is taken back: /u,
		);
		expect(rows(), "its row stood on").toEqual([]);
	});

	it("holds on its row where the person wrote in it, or its log can't be read, whatever its record has come to say", async () => {
		const { end, quits, log, words } = await heldThenSplit();

		// A log that can't be read may hold their words: the row holds it.
		words.unread = true;
		expect(await end()).toMatch(/still waits on the person/u);
		words.unread = false;
		// A line of their own, typed in the session whose work split off.
		log.push({
			type: "message",
			timestamp: new Date().toISOString(),
			message: { role: "user", content: "Is the east route checked yet?" },
		});
		const said = await end({ undone: ["The east route is unchecked."] });

		expect(said).toMatch(/still waits on the person/u);
		expect(said).toContain("the person wrote in this session");
		expect(rows(), "its row stands").toEqual([ROW]);
		expect(quits).toEqual([]);
		expect(journey()).not.toContain("took back the row");
	});

	it("takes back an end made earlier in the turn when it is asked again", async () => {
		const { end, fire, quits } = await answered();
		expect(await end()).toContain("closes once this turn ends");

		// Asked again before its turn is over, it answers anew, and the
		// close the earlier answer left is gone with it.
		expect(await end()).toMatch(/^Nothing ended yet: /u);
		await fire("agent_end");

		await expect
			.poll(() => fallow().map((line) => line.kind))
			.toEqual(["end", "carried-on"]);
		expect(quits, "an end taken back quits nothing").toEqual([]);
	});

	it("carries on where a line was being typed to it as its turn ended", async () => {
		const { end, fire, quits, words } = await answered();
		await end();

		words.typed = "wait, before you";
		await fire("agent_end");

		await expect
			.poll(() => fallow().at(-1))
			.toMatchObject({
				kind: "carried-on",
				why: "a line was being typed to it",
			});
		expect(quits, "a session being typed to never quits").toEqual([]);
	});

	it("carries on where words reached it before its turn was over, and says so", async () => {
		const { end, fire, quits, words } = await answered();
		await end();

		words.pending = true;
		await fire("agent_end");

		await expect
			.poll(() => fallow().map((line) => line.kind))
			.toEqual(["end", "carried-on"]);
		expect(quits, "a session with words to read never quits").toEqual([]);
		expect(journey()).toContain("did not end after all");
	});

	it("notes that it ends for good as it quits, so what it leaves here is taken", async () => {
		const { end, fire, quits } = await answered();
		await end();

		await fire("agent_end");

		await expect.poll(() => quits.length).toBe(1);
		expect(endedForGood(session)).toBe("it ended itself with mesh_end");
		endsForGood(session, "the case is over")();
	});

	it("says it carried on where its close failed", async () => {
		const { end, fire, quits } = await answered();
		await end();

		quits.push = () => {
			throw new Error("this pi can't quit");
		};
		await fire("agent_end");

		await expect
			.poll(() => fallow().at(-1))
			.toMatchObject({ kind: "carried-on", why: "its close failed" });
		expect(endedForGood(session), "a close that failed ends nothing").toBe(
			undefined,
		);
	});
});

describe("the to-dos a session's last presence says it still holds", () => {
	it("lack the row the person's yes settled, which it held while it waited on them", async () => {
		onQuest(false);
		const { end, fire, quits } = await ending(await node([asker], []));
		const folder = fixture.paths.waiting ?? "";
		await end({ undelivered: "The ferry timetable page is not live." });
		const waited = ownPresence()?.toDosHeld;

		// Their press, taken where it is given: the session says nothing.
		const [row] = waitingOf(folder, QUEST);
		answerToDo(
			{
				folder,
				quest: () => QUEST,
				window: () => undefined,
				owner: () => ({ session, address: "7M6JKG" }),
			},
			{
				want: `to-do:${QUEST}:${ROW}`,
				given: { value: "done" },
				raised: row?.said,
				from: "joel",
			},
		);
		await end({ undone: ["The east route is unchecked."] });
		await fire("agent_end");
		await expect.poll(() => quits.length).toBe(1);
		await fire("session_shutdown", { reason: "quit" });

		expect(waited, "held while it waited").toEqual([`${QUEST}:${ROW}`]);
		expect(ownPresence()?.ended, "it ended for good").toBeTypeOf("string");
		expect(ownPresence()?.toDosHeld).toEqual([]);
	});

	it("name a to-do that still stands as it quits", async () => {
		onQuest();
		const { wait, fire } = await ending();
		const kept = await wait({
			id: "eero-login",
			title: "Log in to eero",
			why: "Only they have the account",
			minutes: 2,
			steps: ["Open the app", "Sign in"],
			doneWhen: { by: "person" },
		});
		expect(kept).not.toMatch(/^Nothing was kept/u);

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.ended, "it ended for good").toBeTypeOf("string");
		expect(ownPresence()?.toDosHeld).toEqual([`${QUEST}:eero-login`]);
		expect(ownPresence()).not.toHaveProperty("toDos");
	});
});
