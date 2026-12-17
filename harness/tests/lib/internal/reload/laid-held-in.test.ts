/**
 * A room's seat asking its node where its hold was begun: the one word
 * it has, inside its fence, of where a start made again would begin.
 * Apart from laid.test.ts, which is at its length.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { askHeldIn } from "../../../../lib/internal/reload/laid.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

describe("asking a node where a seat's hold was begun", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");
	/** A hold as the node says its own: its words and where it was begun. */
	const held = (folder: unknown, words = "pi") =>
		JSON.stringify({
			Ok: { HeldOwn: { id: "hold-7", command: [words], folder } },
		});

	it("asks of its own hold, on a connection of its own, and says the folder", async () => {
		const heard = await node(() => [held("/trees/a-tree")]);

		expect(await askHeldIn(socket())).toBe("/trees/a-tree");
		expect(heard.connections.map((on) => on.said)).toEqual([[{ HeldOwn: {} }]]);
	});

	// A sprout's hold is started with its whole brief, which the node
	// says back: 5 KB for the session that wrote this, and more for some.
	it("reads a hold whose words are a whole brief", async () => {
		await node(() => [held("/trees/a-tree", "w".repeat(100_000))]);

		expect(await askHeldIn(socket())).toBe("/trees/a-tree");
	});

	it.each([
		["a node from before the ask", '{"Err":"not asked of a worker"}'],
		["a hold with no folder", held(undefined)],
		["a folder that is no whole path", held("a-tree")],
		["a line that doesn't read", "{"],
	])("says none for %s", async (_what, line) => {
		await node(() => [line]);

		expect(await askHeldIn(socket())).toBeUndefined();
	});

	it("says none where its node doesn't answer in time", async () => {
		await node(() => []);

		expect(await askHeldIn(socket(), 100)).toBeUndefined();
	});

	it("says none where there is no node to ask", async () => {
		expect(await askHeldIn(socket())).toBeUndefined();
	});
});
