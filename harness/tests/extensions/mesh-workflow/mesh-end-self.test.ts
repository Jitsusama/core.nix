/**
 * mesh_end on a session's own address, over a real mesh folder: its
 * remains reach the cell live on its mission, it ends once that cell
 * answers, and the person's row is laid first where the work is theirs.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { flowFile, flowFolder } from "../../../lib/mesh/own-flow.ts";
import { isRemainsSaid } from "../../../lib/mesh/remains.ts";
import { waitingOf } from "../../../lib/mesh/waiting.ts";
import {
	fixture,
	fromElsewhere,
	onQuest,
	peer,
	sentOut,
	session,
	startSession,
} from "./support/mesh.ts";

const QUEST = "QEST-20261021-7M6JKG";

/** The session on its quest, what waits on the person kept, and its mesh_end. */
async function ending() {
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const quits: number[] = [];
	const started = await startSession();
	const ctx = {
		shutdown: () => quits.push(Date.now()),
		sessionManager: { getSessionId: () => session },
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
		peer("session-a", ["5GV2AH"], ["#quest/5gv2ah"]);
		peer("session-o", ["OTHER1"], ["#quest/other1"]);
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
		const kept = readFileSync(
			flowFile(flowFolder(), new Date().toISOString()),
			"utf8",
		)
			.trim()
			.split("\n")
			.map((line) => JSON.parse(line));
		expect(kept.at(-1)).toMatchObject({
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
				"ends-unfinished",
				"The ferry timetable page you asked for is not live.",
				{ by: "person" },
			],
		]);
		expect(await end()).toMatch(/still waits on the person/u);
		expect(sentOut().filter((one) => isRemainsSaid(one.text))).toEqual([]);
		await fire("agent_end");
		expect(quits).toEqual([]);
	});
});
