/**
 * A session asks its node whether its start is a rehearsal, and reads
 * the node's word and nothing beside it.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { rehearsalIn, startRehearsal } from "../../../lib/mesh/started-own.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

/** What a node answers of a kept start that says `more`. */
const kept = (more: object = {}) => ({
	Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: 40, ...more } },
});

/** What a node answers of a start still going. */
const going = (more: object = {}) => ({
	Ok: { StartedOwn: { held: "hold-7", by: "unknown", ...more } },
});

describe("whether a start is a rehearsal, as a node's answer says", () => {
	it("is one where the node says so, beside whatever else it says", () => {
		expect(rehearsalIn(kept({ rehearsal: true })), "the word said").toBe(true);
		expect(
			rehearsalIn(kept({ rehearsal: true, unattended: true })),
			"both said",
		).toBe(true);
	});

	it.each([
		["the node leaves the word out", kept()],
		["it says false", kept({ rehearsal: false })],
		["it says a word that is not true", kept({ rehearsal: "true" })],
		["the word is inside who asked", kept({ asked: { rehearsal: true } })],
		["the word is outside the start", { rehearsal: true, ...kept() }],
		["the node refuses the ask", { Err: "unknown" }],
		["the answer is no record", "rehearsal"],
	])("is none where %s", (_why, answer) => {
		expect(rehearsalIn(answer), "a start like any other").toBe(false);
	});
});

describe("asking a node whether this session's start is a rehearsal", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("asks the start's own ask and reads the node's word", async () => {
		const heard = await node(() => [JSON.stringify(kept({ rehearsal: true }))]);

		expect(await startRehearsal(socket()), "the node's word").toBe(true);
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
		]);
	});

	// A node says the word from the start's kept line, which it keeps a
	// moment after the start's program runs: an answer with no line yet
	// says nothing of the word, so it is asked of again.
	it("asks again of a start still going, and is one where its kept line says so", async () => {
		let asked = 0;
		const heard = await node(() => {
			asked += 1;
			return [JSON.stringify(asked < 3 ? going() : kept({ rehearsal: true }))];
		});

		expect(
			await startRehearsal(socket(), 2_000, 10, 2_000),
			"said once its line was kept",
		).toBe(true);
		expect(heard.connections.length).toBe(3);
	});

	it("is none where a start still going says nothing of it when its time is up", async () => {
		const heard = await node(() => [JSON.stringify(going())]);

		expect(
			await startRehearsal(socket(), 2_000, 20, 90),
			"a start like any other",
		).toBe(false);
		expect(heard.connections.length, "asked of more than once").toBeGreaterThan(
			1,
		);
	});

	it("is none at once by a kept start that doesn't say so", async () => {
		const heard = await node(() => [JSON.stringify(kept())]);

		expect(await startRehearsal(socket()), "a start like any other").toBe(
			false,
		);
		expect(heard.connections.length).toBe(1);
	});

	it("asks once of a start still going that says the word already", async () => {
		const heard = await node(() => [
			JSON.stringify(going({ rehearsal: true })),
		]);

		expect(await startRehearsal(socket()), "said early").toBe(true);
		expect(heard.connections.length).toBe(1);
	});

	it.each([
		["a kept start that doesn't say so", () => [JSON.stringify(kept())]],
		["a node from before it said this", () => ['{"Err":"unknown"}']],
	])("is none by %s", async (_why, answer) => {
		await node(answer);

		expect(
			await startRehearsal(socket(), 150, 20),
			"a start like any other",
		).toBe(false);
	});

	// No answer is no word either way: the asker may ask again.
	it("says nothing where nothing listens", async () => {
		expect(await startRehearsal(socket()), "unasked").toBeUndefined();
	});

	it("says nothing where the node answers what doesn't read", async () => {
		await node(() => ["rehearsal: true"]);

		expect(await startRehearsal(socket(), 150, 20)).toBeUndefined();
	});
});
