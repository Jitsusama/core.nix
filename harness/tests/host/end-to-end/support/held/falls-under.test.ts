/**
 * The rule reload-frees reads a reloaded host again by, replayed on
 * readings: the case itself runs only in test:host, so what it waits
 * on and when it stops is held here. The readings named as a host's are
 * the megabytes one gave on 9 December, when the case still read its
 * heap, with the bound set under zero so that it read every time; the
 * rest are made up, as are the marks. The case reads a count of scripts
 * now, against a mark of one, and the rule is the same. What the case
 * judges a count by, a copy kept or let go, is held in
 * kept-copy.test.ts, so nothing here reads a size.
 */

import { describe, expect, it } from "vitest";
import { readUntilUnder } from "./falls-under.ts";

const MB = 1024 * 1024;

/**
 * A reader answering `readings` in order, the last one from then on,
 * which keeps what was done in the order it ended: a rest ends a turn
 * of the loop after it began, so one not waited on ends after the
 * reading that should have followed it.
 */
function reading(readings: number[]) {
	const did: string[] = [];
	let asked = 0;
	return {
		read: async () => {
			const at = Math.min(asked, readings.length - 1);
			asked += 1;
			did.push("read");
			return (readings[at] ?? 0) * MB;
		},
		rest: async () => {
			await new Promise<void>((ended) => setImmediate(ended));
			did.push("rest");
		},
		did: () => did.join(" "),
	};
}

describe("a reading made again while it stands over its mark", () => {
	it("is made once where the first is under the mark", async () => {
		const heap = reading([148.3]);
		const read = await readUntilUnder(heap.read, 155.5 * MB, {
			most: 10,
			rest: heap.rest,
		});
		expect(read).toEqual([148.3 * MB]);
		expect(heap.did()).toBe("read");
	});

	it("is made again, a rest ended before each, until one is under", async () => {
		// A host's third reload, three seconds apart: the fourth reading
		// stood three MB under the third, and the six after it with it.
		const heap = reading([149.7, 149.8, 149.8, 146.7, 146.7]);
		const read = await readUntilUnder(heap.read, 148 * MB, {
			most: 10,
			rest: heap.rest,
		});
		expect(read).toEqual([149.7 * MB, 149.8 * MB, 149.8 * MB, 146.7 * MB]);
		expect(heap.did()).toBe("read rest read rest read rest read");
	});

	it("stops at the most readings where none falls under", async () => {
		const heap = reading([163.1]);
		const read = await readUntilUnder(heap.read, 155.5 * MB, {
			most: 4,
			rest: heap.rest,
		});
		expect(read).toEqual([163.1 * MB, 163.1 * MB, 163.1 * MB, 163.1 * MB]);
		expect(heap.did(), "no rest after the last reading").toBe(
			"read rest read rest read rest read",
		);
	});

	it("takes a reading standing at the mark as over it", async () => {
		const heap = reading([155.5, 155.4]);
		const read = await readUntilUnder(heap.read, 155.5 * MB, {
			most: 10,
			rest: heap.rest,
		});
		expect(read).toEqual([155.5 * MB, 155.4 * MB]);
	});

	it("is made once where no mark is set yet", async () => {
		const heap = reading([147.5]);
		const read = await readUntilUnder(heap.read, Number.POSITIVE_INFINITY, {
			most: 10,
			rest: heap.rest,
		});
		expect(read).toEqual([147.5 * MB]);
	});

	it("counts again until nothing is counted, as a copy still being let go is", async () => {
		// Scripts a replaced version holds: its whole copy, then none.
		const held = reading([2544 / MB, 2544 / MB, 0]);
		const read = await readUntilUnder(held.read, 1, {
			most: 4,
			rest: held.rest,
		});
		expect(read).toEqual([2544, 2544, 0]);
		expect(held.did()).toBe("read rest read rest read");
	});

	it("makes one reading where the most asked is none", async () => {
		const heap = reading([163.1]);
		const read = await readUntilUnder(heap.read, 155.5 * MB, {
			most: 0,
			rest: heap.rest,
		});
		expect(read).toEqual([163.1 * MB]);
	});
});
