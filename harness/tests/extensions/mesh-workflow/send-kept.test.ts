/**
 * A send by address to a cell no presence holds is written and kept
 * where no record says the cell ended, and refused only where one
 * does.
 *
 * On 18 December 2026 five sends by address from one session were
 * refused in a day, each to a live cell: «the machine it was last on
 * tells of no session by that address here: its cell ended, or the
 * machine is stopped or out of reach. Its hypha is growing with no
 * other live cell on it». That session's machine had changed the link
 * it hears the others over, its node had written the 411 sessions the
 * old link told of as out of reach in one minute, and none had ended:
 * each answered a line that reached it another way minutes later. So
 * one machine's not telling of an address was read as its cell gone,
 * and the sender's words were dropped.
 */

import { describe, expect, it } from "vitest";
import { clock } from "../../../lib/mesh/message.ts";
import { cellOn, hypha, letGo } from "./support/known-cell.ts";
import { goneFrom, send, sentOut, startSession } from "./support/mesh.ts";

const KEPT =
	"No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it.";

const wentTo = () => sentOut().map((one) => one.to);

describe("a send by address to a cell no presence holds and no record says ended", () => {
	it("is written and said as kept where its machine went out of reach", async () => {
		const now = Date.now();
		const dropped = now - 6 * 60 * 1000;
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		letGo(now, { unreachableSince: dropped });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "question", "where is it?");

		expect(answer).toMatch(/^Sent as /);
		expect(answer).toContain(
			`osprey, the machine ZQ7K2M was last on, went out of reach at ${clock({ at: new Date(dropped).toISOString() })}, and no session here goes by ZQ7K2M. ${KEPT} mesh_read says when ZQ7K2M has it, and what can't wait has another way. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it:`,
		);
		expect(answer).not.toContain("No peer goes by");
		expect(answer).not.toContain("Not written");
		expect(wentTo()).toEqual([["@ZQ7K2M"]]);
	});

	it("is written where its machine stands and tells of no such session", async () => {
		letGo(Date.now());
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toMatch(/^Sent as /);
		expect(answer).toContain(
			`osprey, the machine ZQ7K2M was last on, tells of no session by that address here. ${KEPT}`,
		);
		expect(wentTo()).toEqual([["@ZQ7K2M"]]);
	});

	it("is written where only its hypha's record knows it, and names the live cell on that hypha", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toMatch(/^Sent as /);
		expect(answer).toContain(
			`kestrel, the machine the newest session on its hypha ran on, tells of no session by ZQ7K2M. ${KEPT} mesh_read says when ZQ7K2M has it, and what can't wait has another way. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing and XP2B6K shows a presence on it: send it to XP2B6K.`,
		);
		expect(wentTo()).toEqual([["@ZQ7K2M"]]);
	});

	it("is written while its cell is being carried", async () => {
		const since = new Date(Date.now() - 60_000).toISOString();
		hypha("QEST-20261217-ZQ7K2M");
		goneFrom("kestrel", "ZQ7K2M", Date.parse(since), {
			state: "carrying",
			to: "osprey",
			at: since,
			since,
		});
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toMatch(/^Sent as /);
		expect(answer).toContain(
			`ZQ7K2M is being carried from kestrel to osprey, since ${clock({ at: since })}: kestrel tells of its session no more, and osprey tells of it once it lands there. ${KEPT}`,
		);
		expect(wentTo()).toEqual([["@ZQ7K2M"]]);
	});

	it("is written as a finding too, which then goes on nowhere by itself", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "finding", "a tree is left");

		expect(answer).toMatch(/^Sent as /);
		expect(answer).not.toContain("went on by itself");
		expect(wentTo()).toEqual([["@ZQ7K2M"]]);
	});
});

describe("a send by address to a cell a record says ended", () => {
	it("is refused where its session said its end", async () => {
		const now = Date.now();
		const ended = new Date(now - 6 * 60 * 1000).toISOString();
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		letGo(now, { ended });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			`Not sent: osprey, the machine ZQ7K2M was last on, said at ${clock({ at: ended })} that its session ended: its cell ended.`,
		);
		expect(wentTo()).toEqual([]);
	});

	it("is refused where its hypha is sealed, though its machine only went out of reach", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded" });
		letGo(now, { unreachableSince: now - 6 * 60 * 1000 });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address: its cell ended.",
		);
		expect(wentTo()).toEqual([]);
	});
});
