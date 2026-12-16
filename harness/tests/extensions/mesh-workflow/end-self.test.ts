/**
 * A cell ending itself unfinished: the person's say first where the
 * work was theirs, its remains put to its web and waited on, a need
 * where it has no web, and only then its end.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type OwnEnding,
	ownEnd,
} from "../../../extensions/mesh-workflow/tools/end-self.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { flowFile } from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import { remainsKept } from "../../../lib/mesh/remains.ts";

const NOW = Date.parse("2026-12-16T06:00:00Z");
const ASKED_BY_CELL: OwnReading = {
	asker: { by: "cell", address: "HARBOR" },
	open: 4,
	landed: { reached: 0, mergedOnly: 0, unknown: 0 },
	unanswered: [],
	waits: 0,
};

let dir = "";
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "end-self-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** What a test saw the ending cell do. */
interface Seen {
	put: { to: readonly string[] | "need"; text: string }[];
	rows: string[];
	settled: number;
	journal: string[];
	closed: string[];
	messages: Message[];
	rowWaits: boolean;
}

/** A cell on a quest a cell asked for, with `over` laid on it. */
function cell(over: Partial<OwnEnding> = {}): { own: OwnEnding; seen: Seen } {
	const seen: Seen = {
		put: [],
		rows: [],
		settled: 0,
		journal: [],
		closed: [],
		messages: [],
		rowWaits: true,
	};
	const own: OwnEnding = {
		session: "skiff-session",
		cell: "SKIFF1",
		addresses: ["SKIFF1"],
		quest: "QEST-20261215-SKIFF1",
		reading: ASKED_BY_CELL,
		open: { planUnchecked: 3, liveChildren: 0, changes: 1, waiting: 0 },
		web: ["HARBOR", "KESTRL", "OSPREY", "TERN22"],
		dir,
		now: () => NOW,
		messagesSince: () => seen.messages,
		put: async (to, text) => {
			seen.put.push({ to, text });
			return {
				id: `179740000000${seen.put.length}-abcd1234`,
				reached: to === "need" ? ["TERN22"] : [...to],
			};
		},
		row: {
			waits: () => seen.rowWaits,
			lay: async (undelivered) => {
				seen.rows.push(undelivered);
				return { kept: true, said: "It is on their list." };
			},
			settle: () => {
				seen.settled += 1;
			},
		},
		journal: (line) => {
			seen.journal.push(line);
			return true;
		},
		close: (by) => seen.closed.push(by),
		...over,
	};
	return { own, seen };
}

/** An answer to the remains `id` from `from`. */
const answered = (id: string, from: string): Message => ({
	v: 1,
	id: "1797400009999-ffff0000",
	at: "2026-12-16T06:10:00.000Z",
	from,
	to: ["@SKIFF1"],
	intent: "fyi",
	text: "Taken: item 4 is mine from here.",
	re: id,
	pid: 1,
});

describe("a cell with a web ending itself", () => {
	it("puts its remains to three cells of its web as one question and ends nothing", async () => {
		const { own, seen } = cell();

		const said = await ownEnd(own, {
			learnt: ["The tide table is cached a day."],
			undone: ["Item 4 stands half written."],
		});

		expect(said).toMatch(/^Nothing ended yet: /u);
		expect(said).toContain("HARBOR, KESTRL and OSPREY");
		expect(seen.put).toHaveLength(1);
		expect(seen.put[0]?.to).toEqual(["HARBOR", "KESTRL", "OSPREY"]);
		expect(seen.put[0]?.text).toContain("Item 4 stands half written.");
		expect(seen.closed).toEqual([]);
		expect(remainsKept(dir, "skiff-session")).toMatchObject({
			by: "web",
			to: ["HARBOR", "KESTRL", "OSPREY"],
		});
	});

	it("waits on an answer, putting nothing twice", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: no cell has answered/u);
		expect(said).toContain("08:00Z");
		expect(seen.put).toHaveLength(1);
		expect(seen.closed).toEqual([]);
	});

	it("ends once a cell of its web answered, keeping its end's line and a Journey line", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));

		const said = await ownEnd(own, { undone: ["Item 4 stands half written."] });

		expect(seen.closed).toEqual(["mesh_end from SKIFF1, of itself"]);
		expect(said).toContain("closes once this turn ends");
		expect(said).toContain(
			'necromass: {"learnt":[],"undone":["Item 4 stands half written."]}',
		);
		expect(seen.journal).toHaveLength(1);
		expect(seen.journal[0]).toContain("KESTRL");
		expect(remainsKept(dir, "skiff-session")).toBeUndefined();
		const line = JSON.parse(
			readFileSync(flowFile(dir, new Date(NOW).toISOString()), "utf8"),
		);
		expect(line).toMatchObject({
			kind: "end",
			by: "itself",
			cell: "SKIFF1",
			taken_by: "KESTRL",
			put_by: "web",
			his_say: 0,
		});
	});

	it("carries on where its web said so, forgetting the remains it put", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});

		const said = await ownEnd(own, { carryOn: true });

		expect(said).toMatch(/^Nothing ended: /u);
		expect(remainsKept(dir, "skiff-session")).toBeUndefined();
		expect(seen.closed).toEqual([]);
	});

	it("puts them to the network as a need after two hours unanswered, then ends", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});

		const said = await ownEnd(
			{ ...own, now: () => NOW + 2 * 60 * 60_000 + 1 },
			{},
		);

		expect(seen.put.map((one) => one.to)).toEqual([
			["HARBOR", "KESTRL", "OSPREY"],
			"need",
		]);
		expect(seen.closed).toHaveLength(1);
		expect(said).toContain(
			"put to HARBOR, KESTRL and OSPREY, and none answered in two hours",
		);
		expect(said).toContain("as a need");
	});

	it("ends nothing where its remains could not be sent", async () => {
		const { own, seen } = cell({
			put: async () => ({ unsent: "the mesh's folder can't be written" }),
		});

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: its remains could not be put/u);
		expect(said).toContain("the mesh's folder can't be written");
		expect(seen.closed).toEqual([]);
		expect(remainsKept(dir, "skiff-session")).toBeUndefined();
	});
});

describe("a cell with no web ending itself", () => {
	it("puts what it held to the network as a need before it goes", async () => {
		const { own, seen } = cell({ web: [] });

		const said = await ownEnd(own, { undone: ["Item 4 stands half written."] });

		expect(seen.put).toHaveLength(1);
		expect(seen.put[0]?.to).toBe("need");
		expect(seen.put[0]?.text).toContain("Item 4 stands half written.");
		expect(seen.closed).toHaveLength(1);
		expect(said).toContain("names no cell that is live on its mission");
		expect(said).toContain("TERN22");
	});

	it("still goes where the network counted its need and no cell works on it, the Journey holding the rest", async () => {
		const { own, seen } = cell({
			web: [],
			put: async () => ({ lost: "no live cell works on ferry timetable" }),
		});

		const said = await ownEnd(own, { undone: ["Item 4 stands half written."] });

		expect(seen.closed).toHaveLength(1);
		expect(said).toContain("which it counted and no live cell works on");
		expect(seen.journal[0]).toContain("Item 4 stands half written.");
		const line = JSON.parse(
			readFileSync(flowFile(dir, new Date(NOW).toISOString()), "utf8"),
		);
		expect(line).toMatchObject({
			remains: null,
			put_by: "need",
			put_to: [],
			taken_by: null,
		});
	});

	it("ends nothing where the need could not be put", async () => {
		const { own, seen } = cell({
			web: [],
			put: async () => ({ unsent: "no node answers" }),
		});

		expect(await ownEnd(own, {})).toMatch(
			/^Nothing ended: its remains could not be put/u,
		);
		expect(seen.closed).toEqual([]);
	});

	it("ends at once on no quest, where no record holds anything of it", async () => {
		const { own, seen } = cell({
			quest: undefined,
			open: undefined,
			web: [],
			reading: { ...ASKED_BY_CELL, asker: { by: "no-quest" }, open: 0 },
		});

		const said = await ownEnd(own, {});

		expect(seen.put).toEqual([]);
		expect(seen.closed).toHaveLength(1);
		expect(said).toContain("closes once this turn ends");
	});
});

describe("a cell on the person's own ask ending itself", () => {
	const HIS: Partial<OwnEnding> = {
		reading: { ...ASKED_BY_CELL, asker: { by: "person" } },
	};

	it("asks for what is undelivered in plain words before anything is laid", async () => {
		const { own, seen } = cell(HIS);

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: /u);
		expect(said).toContain("`undelivered`");
		expect(seen.rows).toEqual([]);
		expect(seen.put).toEqual([]);
	});

	it("lays one row for their say and waits, putting no remains yet", async () => {
		const { own, seen } = cell(HIS);

		const said = await ownEnd(own, {
			undelivered: "The ferry timetable page he asked for is not live.",
		});
		const again = await ownEnd(own, {
			undelivered: "The ferry timetable page he asked for is not live.",
		});

		expect(said).toMatch(/^Nothing ended: /u);
		expect(seen.rows).toEqual([
			"The ferry timetable page he asked for is not live.",
		]);
		expect(again).toMatch(
			/^Nothing ended: the row .* still waits on the person/u,
		);
		expect(seen.put).toEqual([]);
		expect(seen.closed).toEqual([]);
	});

	it("goes on to its remains once they settled the row, and says they had their say", async () => {
		const { own, seen } = cell(HIS);
		await ownEnd(own, { undelivered: "The page is not live." });
		seen.rowWaits = false;

		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "HARBOR"));
		await ownEnd(own, {});

		expect(seen.rows).toHaveLength(1);
		expect(seen.put).toHaveLength(1);
		expect(seen.closed).toHaveLength(1);
		const line = JSON.parse(
			readFileSync(flowFile(dir, new Date(NOW).toISOString()), "utf8"),
		);
		expect(line).toMatchObject({ asker: "person", his_say: 1 });
	});

	it("takes the row back where it carries on", async () => {
		const { own, seen } = cell(HIS);
		await ownEnd(own, { undelivered: "The page is not live." });

		await ownEnd(own, { carryOn: true });

		expect(seen.settled).toBe(1);
	});

	it("ends nothing where the row could not be kept", async () => {
		const { own, seen } = cell({
			...HIS,
			row: {
				waits: () => false,
				lay: async () => ({ kept: false, said: "no folder is kept here" }),
				settle: () => {},
			},
		});

		const said = await ownEnd(own, { undelivered: "The page is not live." });

		expect(said).toContain("no folder is kept here");
		expect(seen.closed).toEqual([]);
		expect(seen.put).toEqual([]);
	});
});
