/**
 * mesh_end on a session's own address, over a real mesh folder: its
 * remains reach the cell live on its mission, it ends once that cell
 * answers, and the person's row is laid first where the work is theirs.
 */

import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { settledText } from "../../../extensions/mesh-workflow/wait.ts";
import { flowFile, flowFolder } from "../../../lib/mesh/own-flow.ts";
import { isRemainsSaid } from "../../../lib/mesh/remains.ts";
import { settleWaiting, waitingOf } from "../../../lib/mesh/waiting.ts";
import {
	cellIn,
	fixture,
	fromElsewhere,
	onQuest,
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
 * mesh_end. `log` holds the entries of its branch, and `pending`
 * says whether words wait to be read once its turn ends.
 */
async function ending(env?: Parameters<typeof startSession>[0]) {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const quits: number[] = [];
	const log: unknown[] = [];
	const words = { pending: false };
	const started = await startSession(env);
	const ctx = {
		shutdown: () => quits.push(Date.now()),
		hasPendingMessages: () => words.pending,
		sessionManager: { getSessionId: () => session, getBranch: () => log },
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
	return { ...started, end, quits, log, words };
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

	it("lays one row for the person's say where no cell is live on its mission, and puts nothing yet", async () => {
		onQuest();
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
		onQuest();
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"], { gone: true });
		const { end } = await ending();

		// Nobody is there to take its remains, so the person has their say.
		expect(await end()).toContain("`undelivered`");
		expect(sentOut().filter((one) => isRemainsSaid(one.text))).toEqual([]);
	});

	it("takes the row's going as their say only once it is told they settled it", async () => {
		onQuest();
		// A node that knows this cell alone: its need is asked, and lost.
		const { end, fire, quits, log } = await ending(await node([asker], []));
		const undelivered = "The ferry timetable page you asked for is not live.";
		await end({ undelivered });
		const row = waitingOf(fixture.paths.waiting ?? "", QUEST);

		// The row goes by a hand the session hears nothing of: no say.
		settleWaiting(fixture.paths.waiting ?? "", QUEST, ROW);
		expect(await end()).toMatch(/^Nothing ended: the row .* is gone/u);
		await end({ undelivered });

		// It goes again, and this time the session is told they cleared it.
		settleWaiting(fixture.paths.waiting ?? "", QUEST, ROW);
		log.push({
			type: "custom_message",
			customType: "mesh",
			timestamp: new Date().toISOString(),
			content: settledText(row),
		});
		const last = await end();

		// No cell is live and no cell works on its quest's title: its
		// Journey holds what it left.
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
	});

	it("carries on where words reached it before its turn was over, and says so", async () => {
		onQuest();
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"]);
		const { end, fire, quits, words } = await ending();
		await end();
		const put = sentOut().find((one) => isRemainsSaid(one.text));
		fromElsewhere({
			from: "5GV2AH",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Taken.",
			re: put?.id ?? "",
		});
		await end();

		words.pending = true;
		await fire("agent_end");

		await expect
			.poll(() => fallow().map((line) => line.kind))
			.toEqual(["end", "carried-on"]);
		expect(quits, "a session with words to read never quits").toEqual([]);
		expect(journey()).toContain("did not end after all");
	});

	it("says it carried on where its close failed", async () => {
		onQuest();
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"]);
		const { end, fire, quits } = await ending();
		await end();
		const put = sentOut().find((one) => isRemainsSaid(one.text));
		fromElsewhere({
			from: "5GV2AH",
			to: ["@7M6JKG"],
			intent: "fyi",
			text: "Taken.",
			re: put?.id ?? "",
		});
		await end();

		quits.push = () => {
			throw new Error("this pi can't quit");
		};
		await fire("agent_end");

		await expect
			.poll(() => fallow().at(-1))
			.toMatchObject({ kind: "carried-on", why: "its close failed" });
	});
});
