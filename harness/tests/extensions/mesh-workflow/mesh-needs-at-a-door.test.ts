/**
 * Sending to `need` on a worker machine: the session hands its routing
 * the door its node serves its sessions, so a need asked there is
 * found and kept, and one lost there says what that door can't see.
 *
 * The routing is tested where it is made
 * (`tests/lib/mesh/need-at-a-workers-door.test.ts`); this drives a
 * session given only the door, since the routing reaching a session
 * is one line of wiring that nothing else would miss. So is the cell a
 * need lost there starts: asked of the session's own node, by the
 * program its own environment finds, and nowhere a session has no door.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { fixture, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	expectLostToNobody,
	expectSentToNobody,
	keptNeedFile,
	tiedTo,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/**
 * A session on a machine whose node's own socket is not its to open:
 * it is given the door alone, which lists `cells` and `ties`.
 */
async function atADoor(
	cells: object[],
	ties: object[],
	over: NodeJS.ProcessEnv = {},
) {
	const env = await node(cells, ties);
	const door = join(env.XDG_RUNTIME_DIR ?? "", "mycelium", "work.sock");
	return startSession({ MYCELIUM_WORKER_SOCKET: door, ...over });
}

/**
 * A stand-in for the node's program, alone on a PATH: it keeps the
 * door it was run with and what it was asked, and answers that a lane
 * began. Answers the PATH and where it kept what it was asked.
 */
function standInNode(): { path: string; asked: string } {
	const bin = join(fixture.root, "stand-in-bin");
	const asked = join(bin, "asked");
	mkdirSync(bin, { recursive: true });
	writeFileSync(
		join(bin, "mycelium"),
		`#!/bin/sh\nprintf '%s\\n' "$MYCELIUM_WORKER_SOCKET" "$@" > '${asked}'\nprintf '%s' '{"Ok":{"Sprouted":{"held":"221afaaf","machine":"skiff"}}}'\n`,
	);
	chmodSync(join(bin, "mycelium"), 0o755);
	return { path: bin, asked };
}

describe("sending to a need on a worker machine", () => {
	it("goes to the cell found at the door, and its kept line names the door", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		const { tools } = await atADoor(
			[
				asker,
				{ key: "cell:5HJZ8Z", title: "Carry a Session", repo: "mycelium" },
			],
			[tiedTo("5HJZ8Z")],
		);

		const said = await askingNeed(
			tools,
			"Does a carry keep its tree's network?",
			"carry",
		);

		expect(said).toContain("went to 5HJZ8Z");
		expect(JSON.parse(keptNeedFile())).toMatchObject({
			fit: "5HJZ8Z",
			door: "worker",
		});
	});

	it("says, of a need lost there, that the door holds only its machine's ties", async () => {
		const { tools } = await atADoor(
			[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
			[tiedTo("5HJZ8Z")],
		);

		const said = await askingNeed(
			tools,
			"Does a carry keep its tree's network?",
			"carry",
		);

		expect(said).toContain("Not sent: no live cell within three ties");
		expect(said).toContain(
			"It was looked for at this machine's node, which holds only the ties this machine's messages make, so a cell tied to this one elsewhere may work on it.",
		);
		expectLostToNobody(said);
		expect(
			existsSync(join(fixture.paths.mesh, "needs", "started")),
			"a start was kept for a need a listed cell works on",
		).toBe(false);
	});

	// The PATH the session was given holds no node's program, and this
	// process's own, which may, is never the one searched.
	it("asks no program but the one its own environment finds for a cell", async () => {
		const empty = join(fixture.root, "empty-bin");
		mkdirSync(empty);
		const { tools } = await atADoor([asker], [], { PATH: empty });

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expect(said).toMatch(
			/^Not sent: no word of its about is one any cell works on, so it is counted as lost and passed to nobody in its place\. A cell was asked for it and none started: mycelium isn't installed here, so nothing can be sprouted\. /,
		);
	});

	it("starts a cell for a need no cell works on, through its own node's door", async () => {
		const standIn = standInNode();
		const { tools } = await atADoor([asker], [], { PATH: standIn.path });

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expect(said).toMatch(
			/^Not sent to a live cell: no word of its about is one any cell works on\. So a cell was started for it, with nobody's word: a lane of its own on skiff, held there as 221afaaf\./,
		);
		const [door, ...args] = readFileSync(standIn.asked, "utf8").split("\n");
		expect(door).toBe(join(fixture.root, "run", "mycelium", "work.sock"));
		expect(args.slice(0, 4)).toEqual(["sprout", "-o", "json", "--"]);
		expect(args[4]).toMatch(
			/^A need no live cell holds started this session \(need 7M6JKG\//,
		);
		expectSentToNobody();
	});
});

describe("sending to a need where the node's own socket is the session's", () => {
	// A node asked at its own socket tells a session the person sprouted
	// it, which no need may be said as.
	it("starts no cell for a need no cell works on, whatever program is there", async () => {
		const standIn = standInNode();
		const env = await node([asker], []);
		const { tools } = await startSession({ ...env, PATH: standIn.path });

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expect(said).toMatch(
			/^Not sent: no word of its about is one any cell works on, so it is counted as lost and passed to nobody in its place\. Say it in other words/,
		);
		expect(
			existsSync(standIn.asked),
			"the node's program was asked nothing",
		).toBe(false);
	});

	// The node's program asks the node's own socket wherever one stands,
	// whatever worker socket the session was told beside it.
	it("starts no cell where a worker socket is named beside it", async () => {
		const standIn = standInNode();
		const env = await node([asker], []);
		const door = join(env.XDG_RUNTIME_DIR ?? "", "mycelium", "work.sock");
		const { tools } = await startSession({
			...env,
			MYCELIUM_WORKER_SOCKET: door,
			PATH: standIn.path,
		});

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expect(said).toMatch(
			/^Not sent: no word of its about is one any cell works on, so it is counted as lost and passed to nobody in its place\. Say it in other words/,
		);
		expect(
			existsSync(standIn.asked),
			"the node's program was asked nothing",
		).toBe(false);
	});
});
