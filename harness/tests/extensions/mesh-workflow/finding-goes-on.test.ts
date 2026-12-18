/**
 * A finding for a cell no presence holds, which a record says ended,
 * goes on by itself: to the other cells showing a presence on its
 * hypha, or with none, to a need about that hypha. One for a cell no
 * record says ended is written to it and kept (send-kept.test.ts).
 *
 * On 18 December 2026 a finding for a cell that had ended was refused
 * with the way to take, a need, and its sender paid a second call with
 * the same words to take it. One machine counted that refusal five
 * times in five sessions in a day.
 *
 * An answer, an fyi or finding naming what it answers in `re`, goes on
 * the same way, and with no live cell on the hypha to the cell a record
 * names as starting the ended one: on the same day an answer owed was
 * refused so five times in five sessions on one machine.
 */

import { existsSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cellOn, hypha, letGo } from "./support/known-cell.ts";
import {
	endedFrom,
	fromElsewhere,
	peer,
	sentOut,
	startSession,
} from "./support/mesh.ts";
import { asker, sending, standInNode, tiedTo } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

const ENDED = "QEST-20261217-ZQ7K2M";

/** A finding for ZQ7K2M, the tag of a hypha no session extends. */
const finding = (tools: Parameters<typeof sending>[0], to = "zq7k2m") =>
	sending(tools, { to, intent: "finding", text: "the sweep left a tree" });

describe("a finding for a cell no presence holds", () => {
	it("goes to the live cell on its hypha, and says so", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await finding(tools);

		expect(said).toContain(
			"Not written to ZQ7K2M: no session goes by ZQ7K2M: its cell ended. This finding went on by itself to XP2B6K, which shows a presence on its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused». Sent as",
		);
		expect(said).not.toContain("Not sent");
		expect(sentOut()).toMatchObject([
			{
				to: ["@XP2B6K"],
				intent: "finding",
				text: "The mesh sent this finding on: it was addressed to ZQ7K2M, which no session goes by now, and its hypha is QEST-20261217-ZQ7K2M. the sweep left a tree",
			},
		]);
	});

	it("is no error of the tool's once it went on", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const answer = await tools.get("mesh_send")?.execute("call-1", {
			to: "zq7k2m",
			intent: "finding",
			text: "the sweep left a tree",
		});

		expect(answer).not.toHaveProperty("isError");
		expect(answer).toMatchObject({ details: { sent: true } });
	});

	it("goes to a need about its hypha where no live cell is on it", async () => {
		hypha(ENDED, { status: "concluded", title: "Carry a Session Whole" });
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node(
			[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
			[tiedTo("5HJZ8Z")],
		);
		const { tools } = await startSession(env);

		const said = await finding(tools);

		expect(said).toContain(
			"Not written to ZQ7K2M: no session goes by ZQ7K2M: its cell ended. This finding went on by itself to need, about its hypha QEST-20261217-ZQ7K2M «Carry a Session Whole», which no other live cell shows a presence on. Sent as",
		);
		expect(said).toContain("went to 5HJZ8Z, which works on it");
		expect(sentOut()).toMatchObject([{ to: ["@5HJZ8Z"], intent: "finding" }]);
	});

	it("is refused with both where the need finds no cell either", async () => {
		hypha(ENDED, { status: "concluded" });
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node(
			[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
			[tiedTo("5HJZ8Z")],
		);
		const { tools } = await startSession(env);

		const answer = await tools.get("mesh_send")?.execute("call-1", {
			to: "zq7k2m",
			intent: "finding",
			text: "the sweep left a tree",
		});

		expect(answer?.content[0]?.text).toContain(
			"Not sent: no session goes by ZQ7K2M: its cell ended. This finding went on by itself to need, about its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused», which no other live cell shows a presence on. Not sent: no word of its about",
		);
		expect(answer).toMatchObject({ isError: true, details: { sent: false } });
		expect(sentOut()).toEqual([]);
	});

	// A finding written to a cell long ended, as a landing line is, would
	// otherwise start a cell only to read it: its sender said no about.
	it("starts no cell for the need it puts, and says how one is started", async () => {
		hypha(ENDED, { status: "concluded" });
		const standIn = standInNode();
		const env = await node([asker], []);
		const { tools } = await startSession({ ...env, PATH: standIn.path });

		const said = await finding(tools);

		expect(said).toContain("Not sent: no session goes by ZQ7K2M");
		expect(said).toContain(
			"A need the mesh puts for a finding starts no cell: put one yourself, with about in your own words, where a cell should hold it.",
		);
		expect(said).not.toContain("a cell was started");
		expect(
			existsSync(standIn.asked),
			"the node's program was asked to start a cell",
		).toBe(false);
		expect(sentOut()).toEqual([]);
	});

	it("answers no question the cell it went on to asked its sender", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { sent, tools } = await startSession({}, { isIdle: () => true });
		fromElsewhere({
			from: "XP2B6K",
			intent: "question",
			to: ["@7M6JKG"],
			text: "which qemu?",
		});
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		const said = await finding(tools);

		expect(said).toContain("went on by itself to XP2B6K");
		expect(said).not.toContain("It answers [");
		expect(sentOut().at(-1)).not.toHaveProperty("re");
	});

	it("goes to a need as it was written where no hypha's record is its own", async () => {
		endedFrom("osprey", "ZQ7K2M", Date.now() - 10 * 60_000);
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node(
			[asker, { key: "cell:5HJZ8Z", title: "Sweep Trees" }],
			[tiedTo("5HJZ8Z")],
		);
		const { tools } = await startSession(env);

		const said = await finding(tools);

		expect(said).toContain(
			"This finding went on by itself to need, about its own words. Sent as",
		);
		expect(sentOut()).toMatchObject([
			{ to: ["@5HJZ8Z"], text: "the sweep left a tree" },
		]);
	});

	// What went on beside a send written elsewhere could reach one cell
	// twice, so such a send is answered as it was, the way said.
	it("stays as it was answered where the send was written to a live peer too", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();

		const said = await finding(tools, "zq7k2m, p9r1ki");

		expect(said).toContain("Not written to @ZQ7K2M:");
		expect(said).toContain("send it to XP2B6K.");
		expect(said).not.toContain("went on by itself");
		expect(sentOut().map((one) => one.to)).toEqual([["@P9R1KI"]]);
	});

	it("stays refused where the send left out a second address", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await finding(tools, "zq7k2m, 16v6f4");

		expect(said).toContain("Not sent: no session goes by ZQ7K2M");
		expect(said).toContain("no session in this realm goes by 16V6F4");
		expect(sentOut()).toEqual([]);
	});

	it("stays refused as one that replaces another, which is no finding of its own", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await sending(tools, {
			to: "zq7k2m",
			intent: "finding",
			text: "the sweep left a tree",
			supersedes: "0a1b2c3d",
		});

		expect(said).toContain("Not sent: no session goes by ZQ7K2M");
		expect(sentOut()).toEqual([]);
	});

	it.each(["question", "hold"])(
		"stays refused as a %s, though it names what it answers",
		async (intent) => {
			hypha(ENDED, { status: "concluded", asker: "P9R1KI" });
			cellOn(ENDED, "XP2B6K");
			const { tools } = await startSession();
			const asked = fromElsewhere({ to: ["@7M6JKG"], intent: "question" });

			const said = await sending(tools, {
				to: "zq7k2m",
				intent,
				text: "the sweep left a tree",
				re: asked.id,
			});

			expect(said).toContain("Not sent: no session goes by ZQ7K2M");
			expect(sentOut()).toEqual([]);
		},
	);

	it("stays refused as an fyi that answers nothing, which is for the one cell named", async () => {
		hypha(ENDED, { status: "concluded" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await sending(tools, {
			to: "zq7k2m",
			intent: "fyi",
			text: "the sweep left a tree",
		});

		expect(said).toContain("Not sent: no session goes by ZQ7K2M");
		expect(sentOut()).toEqual([]);
	});
});

describe("an answer written to a cell no presence holds, which a record says ended", () => {
	/** A question a live peer put this session, which the answer names. */
	const putHere = () =>
		fromElsewhere({
			from: "WCJQSG",
			to: ["@7M6JKG"],
			intent: "finding",
			text: "send it where the claim went",
		});

	it("goes to the live cell on its hypha, still answering what it names", async () => {
		hypha(ENDED, { status: "concluded", asker: "P9R1KI" });
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();
		const asked = putHere();

		const said = await sending(tools, {
			to: "zq7k2m",
			intent: "fyi",
			text: "the claim is closed",
			re: asked.id,
		});

		expect(said).toContain(
			"Not written to ZQ7K2M: no session goes by ZQ7K2M: its cell ended. This fyi went on by itself to XP2B6K, which shows a presence on its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused». Sent as",
		);
		expect(sentOut()).toMatchObject([
			{
				to: ["@XP2B6K"],
				intent: "fyi",
				re: asked.id,
				text: "The mesh sent this fyi on: it was addressed to ZQ7K2M, which no session goes by now, and its hypha is QEST-20261217-ZQ7K2M. the claim is closed",
			},
		]);
	});

	it("goes to the cell its record names as asking for it where no live cell is on its hypha", async () => {
		hypha(ENDED, { status: "concluded", asker: "P9R1KI" });
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();
		const asked = putHere();

		const answer = await tools.get("mesh_send")?.execute("call-1", {
			to: "zq7k2m",
			intent: "finding",
			text: "the claim is closed",
			re: asked.id,
		});

		expect(answer?.content[0]?.text).toContain(
			"Not written to ZQ7K2M: no session goes by ZQ7K2M: its cell ended. This finding went on by itself to P9R1KI, which its hypha's record names as the cell that asked for it. Sent as",
		);
		expect(answer).not.toHaveProperty("isError");
		expect(sentOut()).toMatchObject([
			{ to: ["@P9R1KI"], intent: "finding", re: asked.id },
		]);
	});

	it("goes to the cell its machine's node names as starting it, where no hypha's record is its own", async () => {
		letGo(Date.now(), {
			ended: new Date(Date.now() - 6 * 60_000).toISOString(),
			startedByAs: "P9R1KI",
		});
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();
		const asked = putHere();

		const said = await sending(tools, {
			to: "zq7k2m",
			intent: "fyi",
			text: "the claim is closed",
			re: asked.id,
		});

		expect(said).toContain(
			"that its session ended: its cell ended. This fyi went on by itself to P9R1KI, which its machine's node names as the cell that started it. Sent as",
		);
		expect(sentOut()).toMatchObject([{ to: ["@P9R1KI"], re: asked.id }]);
	});
});
