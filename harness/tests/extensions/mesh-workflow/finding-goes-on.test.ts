/**
 * A finding for a cell no presence holds goes on by itself: to the
 * other cells showing a presence on its hypha, or with none, to a need
 * about that hypha.
 *
 * On 18 December 2026 a finding for a cell that had ended was refused
 * with the way to take, a need, and its sender paid a second call with
 * the same words to take it. One machine counted that refusal five
 * times in five sessions in a day.
 */

import { afterEach, describe, expect, it } from "vitest";
import { cellOn, hypha } from "./support/known-cell.ts";
import { goneFrom, peer, sentOut, startSession } from "./support/mesh.ts";
import { asker, sending, tiedTo } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

const ENDED = "QEST-20261217-ZQ7K2M";

/** A finding for ZQ7K2M, the tag of a hypha no session extends. */
const finding = (tools: Parameters<typeof sending>[0], to = "zq7k2m") =>
	sending(tools, { to, intent: "finding", text: "the sweep left a tree" });

/** The node's record that ZQ7K2M left kestrel in a carry to osprey just now. */
function carriedOff(): void {
	const since = new Date(Date.now() - 60_000).toISOString();
	const carry = { state: "carrying", to: "osprey", at: since, since };
	goneFrom("kestrel", "ZQ7K2M", Date.parse(since), carry);
}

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
		hypha(ENDED);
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

		const said = await finding(tools);

		expect(said).toContain(
			"Not sent: no session goes by ZQ7K2M: its cell ended. This finding went on by itself to need, about its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused», which no other live cell shows a presence on. Not sent: no word of its about",
		);
		expect(sentOut()).toEqual([]);
	});

	it("goes to a need as it was written where no hypha's record is its own", async () => {
		goneFrom("osprey", "ZQ7K2M", Date.now() - 10 * 60_000);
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

	it("goes on beside a live peer the same send was written to", async () => {
		hypha(ENDED);
		cellOn(ENDED, "XP2B6K");
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();

		const said = await finding(tools, "zq7k2m, p9r1ki");

		expect(said).toContain("Not written to @ZQ7K2M:");
		expect(said).toContain(
			"This finding went on by itself to XP2B6K, which shows a presence on its hypha",
		);
		expect(sentOut().map((one) => one.to)).toEqual([["@P9R1KI"], ["@XP2B6K"]]);
	});

	it("is written once to a cell on its hypha the send named too", async () => {
		hypha(ENDED);
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await finding(tools, "zq7k2m, xp2b6k");

		expect(said).not.toContain("went on by itself");
		expect(sentOut().map((one) => one.to)).toEqual([["@XP2B6K"]]);
	});

	it("goes on and still says an address no record knows beside it", async () => {
		hypha(ENDED);
		cellOn(ENDED, "XP2B6K");
		const { tools } = await startSession();

		const said = await finding(tools, "zq7k2m, 16v6f4");

		expect(said).toContain("Not written to ZQ7K2M:");
		expect(said).toContain(
			"As it was written: Not sent: no session goes by ZQ7K2M",
		);
		expect(said).toContain("no session in this realm goes by 16V6F4");
		expect(sentOut().map((one) => one.to)).toEqual([["@XP2B6K"]]);
	});

	it("stays refused while its cell is being carried", async () => {
		hypha(ENDED);
		cellOn(ENDED, "XP2B6K");
		carriedOff();
		const { tools } = await startSession();

		const said = await finding(tools);

		expect(said).toContain(
			"Not sent: ZQ7K2M is being carried from kestrel to osprey",
		);
		expect(sentOut()).toEqual([]);
	});

	it("stays refused as an fyi, which is for the one cell named", async () => {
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
