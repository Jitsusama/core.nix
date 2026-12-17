/**
 * A send to an address no presence holds, which the records know as a
 * cell's, is refused with what stands and never as mistyped.
 *
 * On 17 December 2026 a send to a cell whose machine had stopped was
 * refused as to an address nobody in the realm goes by, «a mistyped
 * address reaches nobody», while that cell's hypha stood in the
 * records beside the sender. The same refusal was counted five times
 * in four sessions in a day. So the sender was told a cell it knew
 * never was, and nothing of where it went or whom to ask in its place.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { fixture, goneFrom, send, startSession } from "./support/mesh.ts";

/** The hypha an address is the tag of, as its record lies in the folder. */
function hypha(
	id: string,
	over: { status?: string; machine?: string; title?: string } = {},
) {
	const sessions =
		over.machine === undefined
			? []
			: [
					"sessions:",
					"  - id: 01a240a3-81ec-77c3-9fe3-870ec8cb498c",
					"    started: 2026-12-17T09:00:00.000Z",
					"    status: detached",
					"    process:",
					`      hostId: ${over.machine}`,
					"      pid: 2",
					"      startToken: Thu Dec 17 09:00:00 2026",
				];
	mkdirSync(join(fixture.paths.quests, id), { recursive: true });
	writeFileSync(
		join(fixture.paths.quests, id, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${over.status ?? "active"}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-17",
			"updated: 2026-12-17",
			...sessions,
			"---",
			`# ${over.title ?? "Count the Sends Refused"}`,
			"",
		].join("\n"),
	);
}

/** A live cell on a hypha, as its presence says it. */
function cellOn(quest: string, address: string) {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: `session-${address}`,
		addresses: [address],
		groups: [],
		quest,
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date().toISOString(),
	});
}

const written = () =>
	folderTransport(join(fixture.paths.mesh, "messages")).ids();

describe("a send to an address no presence holds that a hypha's record knows", () => {
	it("is refused with the hypha, its status and the way, never as mistyped", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).not.toContain("mistyped");
		expect(answer).not.toContain("no session in this realm goes by");
		expect(answer).toContain(
			"Not sent: kestrel, the machine the newest session on its hypha ran on, tells of no session by ZQ7K2M: its cell ended, or the machine it was on is stopped or out of reach. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.",
		);
		expect(written()).toEqual([]);
	});

	it("names the live cell on that hypha as the way", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		cellOn("QEST-20261217-ZQ7K2M", "XP2B6K");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing and XP2B6K shows a presence on it: send it to XP2B6K.",
		);
		expect(answer).not.toContain("mistyped");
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
			"Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address here",
		);
	});

	it("says so of a record that names no machine", async () => {
		hypha("QEST-20261217-ZQ7K2M");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m", "fyi", "the line");

		expect(answer).toContain(
			"Not sent: no session goes by ZQ7K2M, and no record here names the machine it was on. Its hypha QEST-20261217-ZQ7K2M",
		);
	});

	it("is left out and said where the send goes to a live peer too", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
		cellOn("QEST-20261021-5GV2AH", "P9R1KI");
		const { tools } = await startSession();

		const answer = await send(tools, "zq7k2m, p9r1ki", "fyi", "the line");

		expect(answer).toContain("Sent as");
		expect(answer).toContain(
			"Not written to @ZQ7K2M: kestrel, the machine the newest session on its hypha ran on,",
		);
		expect(answer).not.toContain("mistyped");
	});

	it("starts no turn anywhere for a question", async () => {
		hypha("QEST-20261217-ZQ7K2M", { machine: "kestrel" });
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
			"Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address here: its cell ended, or osprey is stopped or out of reach. No hypha's record here is its own: mesh_send to need, with about saying what the send is about, finds the live cell that works on it.",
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
