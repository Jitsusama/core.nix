/**
 * A send to an address no presence holds, which the records know as a
 * cell's, is said as what stands of that cell and never as mistyped:
 * written and kept where no record says the cell ended
 * (send-kept.test.ts), and refused where one does.
 *
 * On 17 December 2026 a send to a cell whose machine had stopped was
 * refused as to an address nobody in the realm goes by, «a mistyped
 * address reaches nobody», while that cell's hypha stood in the
 * records beside the sender. The same refusal was counted five times
 * in four sessions in a day. So the sender was told a cell it knew
 * never was, and nothing of where it went or whom to ask in its place.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { writeParked } from "../../../lib/internal/session/park.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { cellOn, hypha } from "./support/known-cell.ts";
import {
	endedFrom,
	fixture,
	goneFrom,
	send,
	startSession,
} from "./support/mesh.ts";

const written = () =>
	folderTransport(join(fixture.paths.mesh, "messages")).ids();

describe("a session parked here without a presence after a carry", () => {
	const session = "01a28891-27a3-72e8-8f1b-3ce54df0679e";
	const addresses = ["66PC3J", "4DF0679E"];
	function park(boot?: string, paused = false) {
		const wake = join(fixture.root, "wake");
		writeParked({
			session,
			sessionFile: join(fixture.root, "session.jsonl"),
			cwd: fixture.root,
			addresses,
			parkedAt: new Date().toISOString(),
			pid: process.pid + 1,
			wake,
			...(boot ? { boot } : {}),
			...(paused ? { paused: true as const } : {}),
		});
		return wake;
	}

	it.each(addresses)(
		"writes to %s and asks its holder to wake for that question",
		async (address) => {
			const since = new Date(Date.now() - 2 * 60 * 60_000).toISOString();
			goneFrom("kestrel", address, Date.parse(since), {
				state: "carrying",
				to: "osprey",
				at: since,
				since,
			});
			const { tools } = await startSession();
			const wake = park();

			const answer = await send(tools, address, "question", "did you land?");

			expect(answer).toMatch(/^Sent as /);
			expect(answer).not.toContain("left kestrel");
			expect(answer).toContain("It goes to 66PC3J");
			expect(written()).toHaveLength(1);
			expect(JSON.parse(readFileSync(wake, "utf8"))).toMatchObject({
				session,
				messageId: written()[0],
				byMessage: true,
			});
		},
	);

	it("refuses a sealed cell despite the marker it left", async () => {
		hypha("QEST-20261218-66PC3J", { status: "concluded" });
		const { tools } = await startSession();
		const wake = park();

		expect(await send(tools, "66PC3J", "question", "there?")).toContain(
			"Not sent",
		);
		expect(written()).toHaveLength(0);
		expect(existsSync(wake), "the cell ended").toBe(false);
	});

	it("takes an end after the park over its marker", async () => {
		endedFrom("kestrel", "4DF0679E", Date.now() + 1000);
		const { tools } = await startSession();
		const wake = park();

		expect(await send(tools, "4DF0679E", "question", "there?")).toContain(
			"Not sent",
		);
		expect(written()).toHaveLength(0);
		expect(existsSync(wake), "the session ended").toBe(false);
	});

	it("keeps a line without waking a park left before a later carry", async () => {
		const at = Date.now() + 1000;
		const since = new Date(at).toISOString();
		goneFrom("kestrel", "66PC3J", at, {
			state: "carrying",
			to: "osprey",
			at: since,
			since,
		});
		const { tools } = await startSession();
		const wake = park();

		expect(await send(tools, "66PC3J", "question", "there?")).toContain(
			"osprey",
		);
		expect(written()).toHaveLength(1);
		expect(existsSync(wake), "the session moved on").toBe(false);
	});

	it("keeps a question but never wakes a session parked paused", async () => {
		const { tools } = await startSession();
		const wake = park(undefined, true);
		expect(await send(tools, "66PC3J", "question", "awake?")).toMatch(
			/^Sent as /,
		);
		expect(written()).toHaveLength(1);
		expect(existsSync(wake), "a pause holds").toBe(false);
	});

	it("takes news for its address alone without waking it", async () => {
		const { tools } = await startSession();
		const wake = park();
		expect(await send(tools, "4DF0679E", "fyi", "news")).toMatch(/^Sent as /);
		expect(written()).toHaveLength(1);
		expect(existsSync(wake), "news asks for no turn").toBe(false);
	});

	it("does not send to an address only another boot's marker names", async () => {
		const { tools } = await startSession();
		const wake = park("another-boot");
		expect(await send(tools, "4DF0679E", "question", "awake?")).toContain(
			"Not sent",
		);
		expect(written()).toHaveLength(0);
		expect(existsSync(wake), "an old park is gone").toBe(false);
	});
});

describe("a send to an address no presence holds that a hypha's record knows", () => {
	it("is written and said as kept, never refused as mistyped", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).not.toContain("mistyped");
		expect(answer).not.toContain("no session in this realm goes by");
		expect(answer).toContain(
			"kestrel, the machine the newest session on its hypha ran on, tells of no session by ZQ7K2M. No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it. mesh_read says when ZQ7K2M has it, and what can't wait has another way. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.",
		);
		expect(written()).toHaveLength(1);
	});

	it("names the live cell on that hypha as the way", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"what can't wait has another way. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing and XP2B6K shows a presence on it: send it to XP2B6K.",
		);
		expect(answer).not.toContain("mistyped");
	});

	it("names the live cell on a sealed hypha as the one to send to", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel", status: "concluded" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is autolysed and XP2B6K shows a presence on it: send it to XP2B6K.",
		);
	});

	it("says the cell ended where its hypha is sealed", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel", status: "concluded" });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"Not sent: kestrel, the machine the newest session on its hypha ran on, tells of no session by ZQ7K2M: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is autolysed with no other live cell on it:",
		);
	});

	it("says the machine the node was told it went from, over the record's", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		goneFrom("osprey", "ZQ7K2M", Date.now() - 10 * 60_000);
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"osprey, the machine ZQ7K2M was last on, tells of no session by that address here. No record says its cell ended,",
		);
	});

	it("says so of a record that names no machine", async () => {
		hypha("QEST-20261217-ZQ7K2M");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"no session goes by ZQ7K2M, and no record here names the machine it was on. No record says its cell ended,",
		);
	});

	it("is left out and said, where a record says it ended and the send goes to a live peer too", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel", status: "concluded" });
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m, p9r1ki", "fyi", "the line");

		expect(answer).toContain("Sent as");
		expect(answer).toContain(
			"Not written to @ZQ7K2M: kestrel, the machine the newest session on its hypha ran on,",
		);
		expect(answer).not.toContain("mistyped");
	});

	it("starts no turn anywhere for a question to a cell a record says ended", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel", status: "concluded" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "question", "where is it?");

		expect(answer).toContain("Not sent:");
		expect(written()).toEqual([]);
	});
});

describe("a send to an address the node let go that no hypha's record knows", () => {
	it("says the machine it went from, and the way", async () => {
		goneFrom("osprey", "ZQ7K2M", Date.now() - 10 * 60_000);
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"osprey, the machine ZQ7K2M was last on, tells of no session by that address here. No record says its cell ended, so this is written and kept rather than refused:",
		);
		expect(answer).not.toContain("mistyped");
	});
});

describe("a send to an address no record knows", () => {
	it("keeps the refusal it had, beside a known cell's", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m, 16v6f4", "fyi", "the line");

		expect(answer).toContain(
			"no session in this realm goes by 16V6F4, there or ended. Realms are kept apart, so a session in another realm can't be reached from here, and a mistyped address reaches nobody. mesh_groups lists who is here; tell the person in your reply what it was for if it is meant for another realm.",
		);
		expect(answer).toContain(
			"kestrel, the machine the newest session on its hypha ran on,",
		);
		expect(answer).not.toContain("goes by ZQ7K2M, there or ended");
	});
});
