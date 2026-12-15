/**
 * A wait for word as another machine takes it up: what it leaves for
 * one holds nothing of what this machine's node read, since a node
 * counts its records by numbers of its own and tells a want it newly
 * took how its unit stands, naming no change. A wait run again from
 * another node's reading would take that first word for one it had
 * read, and a change made while its session was carried would never
 * be said.
 */
import { describe, expect, it } from "vitest";
import { takeUpWait } from "../../../extensions/mesh-workflow/tools/sense.ts";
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

/** Let what is already settled run on, as a wait's own callbacks. */
const settled = () => new Promise((resolve) => setImmediate(resolve));

/** A record that tells how the unit stands and names nothing as changed. */
const stands = (seq: number) =>
	record({
		seq,
		told: [
			{
				unit: UNIT,
				at: "2026-12-04T23:39:00Z",
				changed: [],
				fields: { checks: ["passing"] },
			},
		],
	});

describe("a wait for word, as another machine takes it up", () => {
	it("leaves when it ends, its cell and its own senses, and nothing its node read", async () => {
		const { call, carries, peer } = cell({
			read: holding(taken(7)),
			waits: [new Promise(() => {})],
		});
		await call({ action: "want", said: UNIT });
		await call({ action: "wait", seconds: 120 });
		await settled();

		expect(carries[0]?.what(), "a move here keeps what was read").toEqual(
			expect.objectContaining({ seen: { [FIRST]: "7/taken/0/0/" } }),
		);
		expect(carries[0]?.anywhere?.()).toEqual({
			kind: "mesh-sense-wait",
			until: Date.parse("2026-12-04T23:42:00.000Z"),
			cell: peer.signature,
			own: [FIRST],
		});
	});

	it("ends where it lands on the node's first word there, of how the unit stands", async () => {
		const { finished, sensing, start, carries } = cell({
			read: holding(stands(2)),
		});
		const work = {
			kind: "mesh-sense-wait",
			until: Date.parse("2026-12-04T23:41:30.000Z"),
			cell: "7M6JKG",
			own: [FIRST],
		};

		const taking = takeUpWait(work, sensing);
		taking?.start(start());
		await until("the landed wait's word", () => finished.length > 0);

		expect(finished[0]?.summary).toContain("checks=passing");
		expect(carries, "it holds no job of its own making").toEqual([]);
		expect(taking?.carry?.anywhere?.(), "ended, it leaves nothing").toBe(
			undefined,
		);
	});

	it("leaves the same from where it landed, for the machine after", async () => {
		const { sensing, start } = cell({
			read: holding(taken(2)),
			waits: [new Promise(() => {})],
		});
		const work = {
			kind: "mesh-sense-wait",
			until: Date.parse("2026-12-04T23:41:30.000Z"),
			cell: "7M6JKG",
			seen: { [FIRST]: "7/taken/1/0/2026-12-04T23:39:00Z" },
		};

		const taking = takeUpWait(work, sensing);
		taking?.start(start());
		await settled();

		expect(taking?.carry?.anywhere?.()).toEqual({
			kind: "mesh-sense-wait",
			until: work.until,
			cell: "7M6JKG",
		});
	});
});
