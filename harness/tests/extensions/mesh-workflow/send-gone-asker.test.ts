/**
 * An answer to an asker a node let go from a linked machine says what
 * became of the cell, and is not lost where the cell lives on.
 *
 * By 18 December 2026 such an answer was refused in one sentence, «it
 * was told from MACHINE, which no longer tells of it, so what is
 * written to it is read by nobody», five times in four sessions in a
 * day, once minutes after the cell had sealed its hypha and ended. The
 * sender couldn't tell an end from a machine gone quiet or a session
 * carried elsewhere, and its words were gone.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { clock } from "../../../lib/mesh/message.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { hypha } from "./support/known-cell.ts";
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

/**
 * The node's record that osprey's session `s-gone` went five minutes
 * ago, past the grace a presence that blinks is given, with what its
 * last presence said beside its addresses.
 */
function letGo(now: number, said: Record<string, unknown> = {}) {
	const claims = join(fixture.root, "claims");
	fixture.paths = { ...fixture.paths, claims };
	mkdirSync(claims, { recursive: true });
	writeFileSync(
		join(claims, "osprey.gone"),
		JSON.stringify({
			"s-gone": {
				at: now - 5 * 60 * 1000,
				presence: {
					addresses: ["ZQ7K2M", "0A1B2C3D"],
					machine: "osprey",
					...said,
				},
			},
		}),
	);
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

const WAY_BY_NEED =
	"mesh_send to need, with about saying what the send is about, finds the live cell that works on it.";

describe("an answer to an asker a node let go from a linked machine", () => {
	it("says the end its session said, when and on which machine, its hypha sealed and who asked for it", async () => {
		const now = Date.now();
		const ended = new Date(now - 6 * 60 * 1000).toISOString();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded", asker: "XP2B6K" });
		letGo(now, { ended });
		const { tools } = await startSession();
		const id = asked(now);

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: id });

		expect(answer?.content[0]?.text).toContain(
			`Not sent: osprey, the machine ZQ7K2M was last on, said at ${clock({ at: ended })} that its session ended: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is autolysed with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and ${WAY_BY_NEED} Its hypha's record names XP2B6K as the cell that asked for it: send it there where it is that cell's to have.`,
		);
		expect(answersTo(id)).toEqual([]);
	});

	it("says its hypha left open where its session said its end", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M");
		letGo(now, { ended: new Date(now - 6 * 60 * 1000).toISOString() });
		const { tools } = await startSession();

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: asked(now) });

		expect(answer?.content[0]?.text).toContain(
			"that its session ended: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it:",
		);
	});

	it("names the cell the node says started it where no hypha's record is here", async () => {
		const now = Date.now();
		letGo(now, {
			ended: new Date(now - 6 * 60 * 1000).toISOString(),
			startedByAs: "XP2B6K",
		});
		const { tools } = await startSession();

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: asked(now) });

		expect(answer?.content[0]?.text).toContain(
			`its cell ended. No hypha's record here is its own: ${WAY_BY_NEED} Its machine's node names XP2B6K as the cell that started it: send it there where it is that cell's to have.`,
		);
	});

	it("goes to its session where that shows a presence under another address", async () => {
		const now = Date.now();
		letGo(now);
		peer("s-gone", ["0A1B2C3D"], []);
		const { tools } = await startSession();
		const id = asked(now);

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: id });

		const text = answer?.content[0]?.text;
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
		const { tools } = await startSession();
		const id = asked(now);

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: id });

		const text = answer?.content[0]?.text;
		expect(text).toMatch(/^Sent as /);
		expect(text).toContain(
			"It is written to ZQ7K2M, which sent what this answers but shows no presence here now",
		);
		expect(text).toContain(
			`osprey, the machine ZQ7K2M was last on, went out of reach at ${clock({ at: new Date(dropped).toISOString() })}, and no session here goes by ZQ7K2M. Its session said no end, so this is written and kept for it rather than refused: mesh_read says when ZQ7K2M has it, and what can't wait goes to a live peer.`,
		);
		expect(answersTo(id)).toEqual([["@ZQ7K2M"]]);
	});

	it("is refused where its machine went out of reach and its hypha is sealed", async () => {
		const now = Date.now();
		hypha("QEST-20261217-ZQ7K2M", { status: "concluded" });
		letGo(now, { unreachableSince: now - 6 * 60 * 1000 });
		const { tools } = await startSession();
		const id = asked(now);

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: id });

		expect(answer?.content[0]?.text).toContain(
			"Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address: its cell ended.",
		);
		expect(answersTo(id)).toEqual([]);
	});

	it("says so where no record tells what became of it", async () => {
		const now = Date.now();
		letGo(now);
		const { tools } = await startSession();
		const id = asked(now);

		const answer = await tools
			.get("mesh_send")
			?.execute("call-1", { intent: "fyi", text: "yes", re: id });

		expect(answer?.content[0]?.text).toContain(
			`Not sent: osprey, the machine ZQ7K2M was last on, tells of no session by that address here, and no record says why: its cell ended, or osprey is stopped or out of reach. No hypha's record here is its own: ${WAY_BY_NEED}`,
		);
		expect(answersTo(id)).toEqual([]);
	});
});
