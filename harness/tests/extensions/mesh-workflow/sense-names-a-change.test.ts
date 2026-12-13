/**
 * mesh_sense's wait and records the node wrote again: once a cell was
 * told anything of a want, only a record naming a change is word.
 */
import { describe, expect, it } from "vitest";
import type { TrayAnswer } from "../../../lib/mesh/sensed.ts";
import { until } from "../../support/until.ts";
import {
	cell,
	FIRST,
	holding,
	record,
	taken,
	UNIT,
	useCells,
} from "./support/sense.ts";

useCells();

/** A wait's answer a test gives when it chooses. */
function later() {
	let change: (answer: TrayAnswer) => void = () => {};
	const wait = new Promise<TrayAnswer>((resolve) => {
		change = resolve;
	});
	return { wait, change };
}

/** Let what is already settled run on, as a wait's own callbacks. */
const settled = () => new Promise((resolve) => setImmediate(resolve));

describe("a record the node wrote again", () => {
	// 8VBQXO, 459de5e1: the node writes a record again as it reads a
	// unit again, naming nothing as changed, and each such record woke
	// the cell for a turn though nothing it named had moved.
	it("waits past a record read before that the node wrote again naming no change", async () => {
		const { wait, change } = later();
		const again = (seq: number, at: string) =>
			record({
				seq,
				told: [
					{ unit: UNIT, at, changed: [], fields: { checks: ["passing"] } },
				],
			});
		const { call, waited, finished } = cell({
			read: holding(again(8, "2026-12-04T23:52:00Z")),
			waits: [holding(again(9, "2026-12-04T23:54:00Z")), wait],
		});
		await call({ action: "want", said: UNIT });
		await call({ action: "read" });

		await call({ action: "wait", seconds: 60 });
		await settled();
		expect(finished, "no change named, so no word").toEqual([]);
		change(
			holding(
				record({
					seq: 10,
					told: [
						{
							unit: UNIT,
							at: "2026-12-04T23:56:00Z",
							changed: ["checks"],
							fields: { checks: ["failing"] },
						},
					],
				}),
			),
		);
		await until("the wait's word", () => finished.length > 0);

		expect(waited()).toEqual([
			["wait", 60, 8],
			["wait", 60, 9],
		]);
		expect(finished[0]?.summary).toContain("checks=failing");
	});

	// What a want is first told, how its unit stands, names nothing as
	// changed (ea11cf64), and is word all the same, after a record that
	// said nothing yet as before it.
	it("says a want's first telling, though it names no change", async () => {
		const first = record({
			seq: 5,
			told: [
				{
					unit: UNIT,
					at: "2026-12-04T23:52:00Z",
					changed: [],
					fields: { checks: ["pending"] },
				},
			],
		});
		const { call, finished } = cell({
			read: holding(taken(3)),
			waits: [holding(first)],
		});
		await call({ action: "want", said: UNIT });
		await call({ action: "read" });

		await call({ action: "wait", seconds: 60 });
		await until("the wait's word", () => finished.length > 0);

		expect(finished[0]?.summary).toContain("checks=pending");
	});

	// The same rewriting, read before a wait began, ended it at once.
	it("begins a wait past a record standing again with no change named", async () => {
		const { call, waited, finished } = cell(
			{
				read: holding(
					record({
						seq: 9,
						told: [
							{
								unit: UNIT,
								at: "2026-12-04T23:54:00Z",
								changed: [],
								fields: { checks: ["passing"] },
							},
						],
					}),
				),
			},
			{ seen: { [FIRST]: "7/taken/1/0/2026-12-04T23:50:00Z" } },
		);
		await call({ action: "want", said: UNIT });

		await call({ action: "wait", seconds: 60 });
		await until("the wait's end", () => finished.length > 0);

		expect(waited()).toEqual([["wait", 60, 9]]);
		expect(finished[0]?.summary).toMatch(/^No word in 60 seconds/);
	});
});
