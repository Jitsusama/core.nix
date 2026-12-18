/**
 * A cell that ends itself once a cell answered its remains keeps who
 * carries them in its own hypha's record, before its close is asked,
 * and its Journey says what came of that.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type OwnEnding,
	ownEnd,
} from "../../../extensions/mesh-workflow/tools/end-self.ts";
import type { Message } from "../../../lib/mesh/message.ts";

const NOW = Date.parse("2026-12-18T19:01:00Z");
const PUT = "1797620400000-01d0913d";

let dir = "";
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "end-carried-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** What a test saw the ending cell do, in the order it did it. */
interface Seen {
	did: string[];
	journal: string[];
	messages: Message[];
}

/** An answer to the remains the cell put, from `from`. */
function answer(
	from: string,
	at: number,
	over: Partial<Message> = {},
): Message {
	return {
		v: 1,
		id: `${at}-${from.toLowerCase()}`,
		at: new Date(at).toISOString(),
		from,
		to: ["@SKIFF1"],
		intent: "fyi",
		text: "Taken.",
		pid: 1,
		re: PUT,
		...over,
	};
}

/**
 * A cell on a hypha a cell asked for, its web `web`, which says
 * `tie` of the tie it is asked to keep.
 */
function cell(
	web: readonly string[],
	tie = "Its record keeps the tie that says so.",
): { own: OwnEnding; seen: Seen } {
	const seen: Seen = { did: [], journal: [], messages: [] };
	const own: OwnEnding = {
		session: "skiff-session",
		cell: "SKIFF1",
		aliases: (address) => [address],
		quest: "QEST-20261216-SKIFF1",
		reading: {
			asker: { by: "cell", address: "HARBOR" },
			open: 1,
			landed: { reached: 0, mergedOnly: 0, unknown: 0 },
			unanswered: [],
			waits: 0,
		},
		open: { planUnchecked: 1, liveChildren: 0, changes: 0, waiting: 0 },
		web,
		mayBeTheirs: async () => undefined,
		whose: async () => ({ whose: "cell", serves: false }),
		dir,
		now: () => NOW,
		messagesSince: () => seen.messages,
		put: async (to) =>
			to === "need"
				? { lost: "no live cell works on it" }
				: { id: PUT, reached: [...to] },
		row: {
			side: "laid",
			state: () => "gone",
			lay: async () => ({ written: false, said: "" }),
			settle: () => {
				// No row is laid for a cell's ask.
			},
		},
		carried: (taker) => {
			seen.did.push(`tie ${taker}`);
			return tie;
		},
		journal: (line) => {
			seen.did.push("journal");
			seen.journal.push(line);
			return true;
		},
		close: () => seen.did.push("close"),
		stay: () => {
			// It never stays on this road.
		},
	};
	return { own, seen };
}

describe("a cell ending itself once a cell answered its remains", () => {
	it("keeps who carries them before it writes its Journey and asks its close", async () => {
		const { own, seen } = cell(["HARBOR"]);
		await ownEnd(own, {});
		seen.messages.push(answer("HARBOR", NOW));

		const said = await ownEnd(own, {});

		expect(seen.did).toEqual(["tie HARBOR", "journal", "close"]);
		expect(seen.journal).toEqual([
			"Its cell SKIFF1 ended itself with the work unfinished. HARBOR answered its remains [01d0913d] and holds them. Its record keeps the tie that says so.",
		]);
		expect(said).toContain(
			"HARBOR answered its remains [01d0913d] and holds them. Its record keeps the tie that says so.",
		);
	});

	it("ends all the same where the tie could not be written, its Journey saying so", async () => {
		const unwritten =
			"The tie that says so, that it draws from QEST-20261215-HARBOR, the hypha HARBOR extends, could not be written in its record (the lock is held).";
		const { own, seen } = cell(["HARBOR"], unwritten);
		await ownEnd(own, {});
		seen.messages.push(answer("HARBOR", NOW));

		const said = await ownEnd(own, {});

		expect(seen.did).toEqual(["tie HARBOR", "journal", "close"]);
		expect(seen.journal[0]).toContain(unwritten);
		expect(said).toContain("closes once this turn ends");
	});

	it("keeps one tie, to the first cell that answered, where a second answers too", async () => {
		const { own, seen } = cell(["HARBOR", "KESTRL"]);
		await ownEnd(own, {});
		seen.messages.push(
			answer("KESTRL", NOW - 2000, { proposes: true }),
			answer("HARBOR", NOW - 1000),
			answer("KESTRL", NOW),
		);

		await ownEnd(own, {});

		expect(seen.did).toEqual(["tie HARBOR", "journal", "close"]);
	});

	it("keeps none for an answer from a cell its remains were not put to", async () => {
		const { own, seen } = cell(["HARBOR"]);
		await ownEnd(own, {});
		seen.messages.push(answer("OSPREY", NOW));

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: no cell has answered its remains/u);
		expect(seen.did).toEqual([]);
	});

	it("keeps none where its remains went to the network as a need nobody answered", async () => {
		const { own, seen } = cell([]);

		const said = await ownEnd(own, {});

		expect(said).toContain("closes once this turn ends");
		expect(seen.did).toEqual(["journal", "close"]);
		expect(seen.journal[0]).not.toContain("tie");
	});

	it("ends as it did where nothing keeps ties for it", async () => {
		const { own, seen } = cell(["HARBOR"]);
		const { carried: _none, ...bare } = own;
		await ownEnd(bare, {});
		seen.messages.push(answer("HARBOR", NOW));

		await ownEnd(bare, {});

		expect(seen.journal).toEqual([
			"Its cell SKIFF1 ended itself with the work unfinished. HARBOR answered its remains [01d0913d] and holds them.",
		]);
	});
});
