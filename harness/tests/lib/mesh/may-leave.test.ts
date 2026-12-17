/**
 * What a node says of whether a message bearing a typed line may leave
 * its machine, as a session reads it: the node's own record of the
 * message alone answers, and anything else is the node saying nothing.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { askMayLeaveAt, mayLeaveFrom } from "../../../lib/mesh/may-leave.ts";
import { type MarkingNode, markingNode } from "./support/marking-node.ts";

const MESSAGE = "1797501456143-0SPR3Y-1-a98515d7";

/** A node's answer to a `get`, holding `records`. */
const answer = (records: unknown[]) => JSON.stringify({ id: 2, records });

/** The node's record of what its judge answered of `message`. */
const record = (message: string, leaves: unknown) => ({
	key: `leaves:${message}`,
	kind: "leaves",
	heard: 1_797_501_456_200,
	message,
	leaves,
});

describe("what a node's answer says of a message", () => {
	it("is that it may leave where the node's record of it says so", () => {
		expect(mayLeaveFrom(answer([record(MESSAGE, true)]), MESSAGE)).toBe(
			"leaves",
		);
	});

	it("is that it stays where the node's record of it says so", () => {
		expect(mayLeaveFrom(answer([record(MESSAGE, false)]), MESSAGE)).toBe(
			"stays",
		);
	});

	it.each([
		["no node answered", undefined],
		["the node holds no record of it", answer([])],
		["the node knows no such ask", '{"id":2,"error":{"code":"unknown-ask"}}'],
		["the answer is no JSON", "not an answer"],
		[
			"the record is another message's",
			answer([record("1797501456143-0SPR3Y-1-00000000", true)]),
		],
		["the record says neither", answer([record(MESSAGE, "yes")])],
		[
			"the record is of another kind",
			answer([{ ...record(MESSAGE, true), kind: "message" }]),
		],
	])("is nothing where %s", (_what, line) => {
		expect(mayLeaveFrom(line, MESSAGE)).toBe("unsaid");
	});
});

describe("a node asked of a message", () => {
	let root = "";
	let node: MarkingNode | undefined;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "may-leave-"));
	});
	afterEach(async () => {
		await node?.close();
		node = undefined;
		rmSync(root, { recursive: true, force: true });
	});

	it("is asked for the message's own record, in the daemon interface", async () => {
		node = await markingNode(join(root, "node.sock"), (asked) =>
			asked.ask === "hello"
				? JSON.stringify({ id: asked.id, version: 1 })
				: JSON.stringify({ id: asked.id, records: [record(MESSAGE, false)] }),
		);

		const said = await askMayLeaveAt(join(root, "node.sock"), MESSAGE);

		expect(said).toBe("stays");
		expect(node.heard).toEqual([
			[
				{ id: 1, ask: "hello" },
				{ id: 2, ask: "get", keys: [`leaves:${MESSAGE}`] },
			],
		]);
	});

	it("says nothing where no node is there", async () => {
		expect(await askMayLeaveAt(join(root, "none.sock"), MESSAGE)).toBe(
			"unsaid",
		);
	});
});
