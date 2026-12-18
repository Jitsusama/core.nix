/**
 * A seat's ask to be started again at once, refused by its node's
 * pacing of a newly laid harness: the refusal carries a mark beside
 * its sentence, and the mark is what is read. Apart from laid.test.ts,
 * which is at its length.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { askAgain } from "../../../../lib/internal/reload/laid.ts";
import {
	LAY_MARK,
	LAY_STOPPED,
	LAY_WAITING,
	layMarkOf,
} from "../../../../lib/internal/reload/lay-mark.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

const COMMAND = ["pi", "--session", "01a24583-8364-767f-b626-0b2e14c90f66"];

describe("a node's refusal to start a hold again at once", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("is read as a wait where its node marks it so", async () => {
		await node(() => [
			'{"Err":"kestrel: another hold goes first","lay":"waiting"}',
		]);

		expect(await askAgain(socket(), COMMAND)).toEqual({
			ok: false,
			why: "kestrel: another hold goes first",
			lay: LAY_WAITING,
		});
	});

	it("is read as a lay stopped where its node marks it so", async () => {
		await node(() => [
			'{"Err":"kestrel: the first never came back","lay":"stopped"}',
		]);

		expect(await askAgain(socket(), COMMAND)).toEqual({
			ok: false,
			why: "kestrel: the first never came back",
			lay: LAY_STOPPED,
		});
	});

	// A node from before the mark says a sentence alone, and a sentence
	// that reads like a mark is a sentence all the same.
	it("carries no mark where its node said none, whatever its sentence says", async () => {
		await node(() => ['{"Err":"waiting: stopped, so ask again shortly"}']);

		const answer = await askAgain(socket(), COMMAND);

		expect(answer).toEqual({
			ok: false,
			why: "waiting: stopped, so ask again shortly",
		});
		expect(answer).not.toHaveProperty("lay");
	});

	it.each([
		["a word this harness doesn't know", '"paused"'],
		["a word in another case", '"Waiting"'],
		["no word at all", "7"],
		["nothing", "null"],
	])("carries no mark where its node's mark is %s", async (_what, mark) => {
		await node(() => [`{"Err":"kestrel: not now","lay":${mark}}`]);

		const answer = await askAgain(socket(), COMMAND);

		expect(answer).toEqual({ ok: false, why: "kestrel: not now" });
		expect(answer).not.toHaveProperty("lay");
	});

	it("reads no mark off a yes", async () => {
		await node(() => ['{"Ok":{"Named":{"held":"hold-7"}},"lay":"waiting"}']);

		expect(await askAgain(socket(), COMMAND)).toEqual({
			ok: true,
			held: "hold-7",
		});
	});
});

describe("the mark a node's pacing puts on a refusal", () => {
	it("is the field and the two words the node's side says", () => {
		// Held here to the wire as 6NG37X's node writes it: a change to
		// either side's word is a change to both.
		expect([LAY_MARK, LAY_WAITING, LAY_STOPPED]).toEqual([
			"lay",
			"waiting",
			"stopped",
		]);
	});

	it.each([
		["a line that is no record", "waiting"],
		["a list", ["waiting"]],
		["nothing", undefined],
	])("reads none from %s", (_what, said) => {
		expect(layMarkOf(said)).toBeUndefined();
	});
});
