/**
 * An answer to an asker a node let go from a linked machine says what
 * became of the cell, and is not lost where the cell lives on.
 *
 * By 18 December 2026 such an answer was refused in one sentence, «it
 * was told from MACHINE, which no longer tells of it, so what is
 * written to it is read by nobody», five times in four sessions in a
 * day, once minutes after the cell had sealed its hypha and ended. The
 * sender couldn't tell an end from a machine gone quiet or a session
 * carried elsewhere, and its words were gone. An answer is refused
 * only where a record says the cell ended (send-kept.test.ts), and
 * then an fyi or finding goes on by itself to whoever holds the cell's
 * work (finding-goes-on.test.ts): what is refused, and said so, is a
 * question.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { clock } from "../../../lib/mesh/message.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { hypha, letGo } from "./support/known-cell.ts";
import { fixture, peer, startSession } from "./support/mesh.ts";

/** A question ZQ7K2M asked ten minutes ago, by its id. */
function asked(now: number): string {
	const at = now - 10 * 60 * 1000;
	const id = `${at}-ZQ7K2M-1-0a0b0c0d`;
	const dir = join(fixture.paths.mesh, "messages");
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, `${id}.json`),
		JSON.stringify({
			v: 1,
			id,
			at: new Date(at).toISOString(),
			from: "ZQ7K2M",
			to: ["@7M6JKG"],
			intent: "question",
			text: "ready?",
			pid: 1,
		}),
	);
	return id;
}

/** The answers written to the question `id`, each by where it went. */
function answersTo(id: string) {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	return transport
		.ids()
		.map((one) => transport.read(one))
		.filter((one) => one?.re === id)
		.map((one) => one?.to);
}

/**
 * A session here answering that question with an `intent` message:
 * the question's id, and what the session is told of its answer.
 */
async function answered(now: number, intent = "fyi") {
	const { tools } = await startSession();
	const id = asked(now);
	const answer = await tools
		.get("mesh_send")
		?.execute("call-1", { intent, text: "yes", re: id });
	return { id, text: answer?.content[0]?.text };
}

const WAY_BY_NEED =
	"mesh_send to need, with about saying what the send is about, finds the live cell that works on it.";

describe("an answer to an asker a node let go from a linked machine", () => {
	it("goes on as an fyi to the cell its hypha's record names as asking for it", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded", asker: "XP2B6K" });
		letGo(now, { ended: new Date(now - 6 * 60 * 1000).toISOString() });
		peer("s-asker", ["XP2B6K"], []);

		const { id, text } = await answered(now);

		expect(text).toContain(
			"Not written to ZQ7K2M: osprey, the machine ZQ7K2M was last on, said at ",
		);
		expect(text).toContain(
			"This fyi went on by itself to XP2B6K, which its hypha's record names as the cell that asked for it. Sent as",
		);
		expect(answersTo(id)).toEqual([["@XP2B6K"]]);
	});

	it("says the end its session said, when and on which machine, its hypha sealed and who asked for it", async () => {
		const now = Date.now();
		const ended = new Date(now - 6 * 60 * 1000).toISOString();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded", asker: "XP2B6K" });
		letGo(now, { ended });

		const { id, text } = await answered(now, "question");

		expect(text).toContain(
			`Not sent: osprey, the machine ZQ7K2M was last on, said at ${clock({ at: ended })} that its session ended: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is autolysed with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and ${WAY_BY_NEED} Its hypha's record names XP2B6K as the cell that asked for it: send it there where it is that cell's to have.`,
		);
		expect(answersTo(id)).toEqual([]);
	});

	it("says its hypha left open where its session said its end", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M");
		letGo(now, { ended: new Date(now - 6 * 60 * 1000).toISOString() });

		const { text } = await answered(now, "question");

		expect(text).toContain(
			"that its session ended: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it:",
		);
	});

	it("names the cell the node says started it where no hypha's record is here", async () => {
		const now = Date.now();
		letGo(now, {
			ended: new Date(now - 6 * 60 * 1000).toISOString(),
			startedByAs: "XP2B6K",
		});

		const { text } = await answered(now, "question");

		expect(text).toContain(
			`its cell ended. No hypha's record here is its own: ${WAY_BY_NEED} Its machine's node names XP2B6K as the cell that started it: send it there where it is that cell's to have.`,
		);
	});

	it("goes to its session where that shows a presence under another address", async () => {
		const now = Date.now();
		letGo(now);
		peer("s-gone", ["0A1B2C3D"], []);

		const { id, text } = await answered(now);

		expect(text).toMatch(/^Sent as /);
		expect(text).toContain("It goes to 0A1B2C3D;");
		expect(text).toContain(
			"osprey tells of ZQ7K2M no more, and its session shows a presence as 0A1B2C3D: this goes to 0A1B2C3D.",
		);
		expect(answersTo(id)).toEqual([["@0A1B2C3D"]]);
	});

	it("is written and kept where its machine went out of reach with no end said", async () => {
		const now = Date.now();
		const dropped = now - 6 * 60 * 1000;
		letGo(now, { unreachableSince: dropped });

		const { id, text } = await answered(now);

		expect(text).toMatch(/^Sent as /);
		expect(text).toContain(
			"It is written to ZQ7K2M, which sent what this answers but shows no presence here now",
		);
		expect(text).toContain(
			`osprey, the machine ZQ7K2M was last on, went out of reach at ${clock({ at: new Date(dropped).toISOString() })}, and no session here goes by ZQ7K2M. No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it. mesh_read says when ZQ7K2M has it, and what can't wait has another way. No hypha's record here is its own: ${WAY_BY_NEED}`,
		);
		expect(answersTo(id)).toEqual([["@ZQ7K2M"]]);
	});

	it("is refused where its machine went out of reach and its hypha is sealed", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded" });
		letGo(now, { unreachableSince: now - 6 * 60 * 1000 });

		const { id, text } = await answered(now, "question");

		expect(text).toContain(
			"Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address: its cell ended.",
		);
		expect(answersTo(id)).toEqual([]);
	});

	it("is written and kept where no record tells what became of it", async () => {
		const now = Date.now();
		letGo(now);

		const { id, text } = await answered(now);

		expect(text).toMatch(/^Sent as /);
		expect(text).toContain(
			"osprey, the machine ZQ7K2M was last on, tells of no session by that address here. No record says its cell ended, so this is written and kept rather than refused:",
		);
		expect(answersTo(id)).toEqual([["@ZQ7K2M"]]);
	});
});
