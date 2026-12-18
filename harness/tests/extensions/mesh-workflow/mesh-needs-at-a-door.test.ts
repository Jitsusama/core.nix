/**
 * Sending to `need` on a worker machine: the session hands its routing
 * the door its node serves its sessions, so a need asked there is
 * found and kept, and one none of that door's ties reaches goes by its
 * list of cells.
 *
 * The routing is tested where it is made
 * (`tests/lib/mesh/need-at-a-workers-door.test.ts`); this drives a
 * session given only the door, since the routing reaching a session
 * is one line of wiring that nothing else would miss. So is the cell a
 * need lost there starts: asked of the session's own node, by the
 * program its own environment finds. Where the node's own socket is
 * the session's, the start names the cell that asks, since a node
 * asked there would otherwise tell the new session the person began it.
 */

import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { fixture, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	atADoor,
	expectLostToNobody,
	expectSentToNobody,
	keptNeedFile,
	standInNode,
	tiedTo,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/**
 * That a cell was started for a need, its asker named to the node's
 * program and a cloud machine asked for.
 */
function expectStartedForItsAsker(said: string, asked: string): void {
	expect(said).toMatch(
		/^Not sent to a live cell: no word of its about is one any cell works on\. So a cell was started for it, with nobody's word: a lane of its own on skiff, held there as 221afaaf\./,
	);
	const [, ...args] = readFileSync(asked, "utf8").split("\n");
	expect(args.slice(0, 6)).toEqual([
		"sprout",
		"-o",
		"json",
		"--asker=7M6JKG",
		"--need=cloud",
		"--",
	]);
	expect(args[6]).toMatch(
		/^A need no live cell holds started this session \(need 7M6JKG\//,
	);
	expectSentToNobody();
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

	it("goes to the live cell the door lists where none of its ties reaches one", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		const { tools } = await atADoor(
			[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
			[],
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
			byList: true,
		});
	});

	it("loses a need there whose only listed cell is not on the mesh, blaming no tie", async () => {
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
		expect(said).not.toContain("holds only the ties");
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
		expect(args.slice(0, 3)).toEqual(["sprout", "-o", "json"]);
		// The id its hypha is made under, so its lane is handed its seed.
		expect(args[3]).toMatch(/^--quest-as=HYPH-\d{8}-[A-Z0-9]{6}$/);
		expect(args[4]).toBe("--");
		expect(args[5]).toMatch(
			/^A need no live cell holds started this session \(need 7M6JKG\//,
		);
		expectSentToNobody();
	});
});

describe("sending to a need where the node's own socket is the session's", () => {
	// A node asked at its own socket tells a session the person sprouted
	// it unless its sprout names the cell that asks, which no need may
	// be said without.
	it("starts a cell for a need no cell works on, naming the cell that asks", async () => {
		const standIn = standInNode();
		const env = await node([asker], []);
		const { tools } = await startSession({ ...env, PATH: standIn.path });

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expectStartedForItsAsker(said, standIn.asked);
	});

	// The node's program asks the node's own socket wherever one stands,
	// whatever worker socket the session was told beside it, so the
	// asker is named there too.
	it("names the cell that asks where a worker socket is named beside it", async () => {
		const standIn = standInNode();
		const env = await node([asker], []);
		const door = join(env.XDG_RUNTIME_DIR ?? "", "mycelium", "work.sock");
		const { tools } = await startSession({
			...env,
			MYCELIUM_WORKER_SOCKET: door,
			PATH: standIn.path,
		});

		const said = await askingNeed(tools, "Who keeps the fonts?", "fonts");

		expectStartedForItsAsker(said, standIn.asked);
	});
});
