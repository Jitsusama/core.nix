/**
 * A cell ending itself unfinished: the person's say first where the
 * work was theirs, its remains put to its web and waited on, a need
 * where it has no web, and only then its end.
 */

import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type OwnEnding,
	ownEnd,
	theirsBy,
} from "../../../extensions/mesh-workflow/tools/end-self.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { flowFile } from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import {
	REMAINS_GOOD_MS,
	remainsKept,
	rowLaid,
} from "../../../lib/mesh/remains.ts";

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
	/** Where the person's row stands, as the session's rows and log say. */
	row: "waits" | "settled" | "gone";
	stayed: number;
	/** Whether its quest's Journey can be written. */
	journals: boolean;
}

/** Every line the fallow record holds of `NOW`'s day, oldest first. */
function record(): Record<string, unknown>[] {
	return readFileSync(flowFile(dir, new Date(NOW).toISOString()), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line) as Record<string, unknown>);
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
		row: "waits",
		stayed: 0,
		journals: true,
	};
	const own: OwnEnding = {
		session: "skiff-session",
		cell: "SKIFF1",
		aliases: (address) => [address],
		quest: "QEST-20261215-SKIFF1",
		reading: ASKED_BY_CELL,
		open: { planUnchecked: 3, liveChildren: 0, changes: 1, waiting: 0 },
		web: ["HARBOR", "KESTRL", "OSPREY", "TERN22"],
		mayBeTheirs: async () => undefined,
		showsNoAsk: async () => false,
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
			side: "laid",
			state: () => seen.row,
			lay: async (undelivered) => {
				seen.rows.push(undelivered);
				seen.row = "waits";
				return { written: true, said: "It is on their list." };
			},
			settle: () => {
				seen.settled += 1;
				// Gone by the session's own hand, which is no say of theirs.
				seen.row = "gone";
			},
		},
		journal: (line) => {
			if (seen.journals) seen.journal.push(line);
			return seen.journals;
		},
		close: (by) => seen.closed.push(by),
		stay: () => {
			seen.stayed += 1;
		},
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
		await ownEnd(own, { undone: ["Item 4 stands half written."] });
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));

		const said = await ownEnd(own, { undone: ["Item 4 stands half written."] });

		expect(seen.put).toHaveLength(1);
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
		expect(seen.stayed).toBe(0);
	});

	it("takes no answer from a cell its remains were not put to", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		// TERN22 is on its mission, and was not one of the three asked.
		seen.messages.push(answered(id, "TERN22"), answered(id, "STRANGR"));

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: no cell has answered/u);
		expect(seen.closed).toEqual([]);
	});

	it("puts its remains anew where the call brings words those it put don't hold", async () => {
		const { own, seen } = cell();
		await ownEnd(own, { undone: ["Item 4 stands half written."] });
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));

		// It worked on after that answer, and now leaves something else.
		const said = await ownEnd(own, { undone: ["Item 9 is not begun."] });

		expect(said).toMatch(/^Nothing ended yet: /u);
		expect(seen.put).toHaveLength(2);
		expect(seen.put[1]?.text).toContain("Item 9 is not begun.");
		expect(seen.closed).toEqual([]);
	});

	it("puts its remains anew once those it kept are a day old, whoever answered them", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));

		const said = await ownEnd({ ...own, now: () => NOW + REMAINS_GOOD_MS }, {});

		expect(said).toMatch(/^Nothing ended yet: /u);
		expect(seen.put).toHaveLength(2);
		expect(seen.closed).toEqual([]);
	});

	it("puts nothing where this machine can't keep that it did", async () => {
		const { own, seen } = cell({ dir: "/dev/null/nowhere" });

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended: this machine can't keep/u);
		expect(seen.put).toEqual([]);
	});

	it("goes to the network at once where none it was put to was there to read it", async () => {
		const { own, seen } = cell({
			put: async (to, text) => {
				seen.put.push({ to, text });
				return { id: "1797400000009-abcd1234", reached: [] };
			},
		});

		await ownEnd(own, {});

		expect(seen.put.map((one) => one.to)).toEqual([
			["HARBOR", "KESTRL", "OSPREY"],
			"need",
		]);
		expect(seen.closed).toHaveLength(1);
	});

	it("ends nothing where the line of its end can't be kept", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));
		// A folder stands where the day's file would, so no line is kept.
		mkdirSync(flowFile(dir, new Date(NOW).toISOString()));

		const said = await ownEnd(own, {});

		expect(said).toMatch(
			/^Nothing ended: the line of its end could not be kept/u,
		);
		expect(seen.closed).toEqual([]);
		expect(seen.journal).toEqual([]);
	});

	it("takes back an end made earlier in the turn where it then says it carries on", async () => {
		const { own, seen } = cell();
		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "KESTRL"));
		await ownEnd(own, {});

		const said = await ownEnd(
			{ ...own, now: () => NOW + 60_000 },
			{
				carryOn: true,
			},
		);

		expect(said).toMatch(/^Nothing ended: /u);
		expect(seen.stayed).toBe(1);
		expect(record().map((line) => line.kind)).toEqual(["end", "carried-on"]);
		expect(seen.journal.at(-1)).toContain("did not end after all");
	});

	it("puts them to the network as a need after two hours unanswered, then ends", async () => {
		const { own, seen } = cell();
		await ownEnd(own, { undone: ["Item 4 stands half written."] });

		// The later call says nothing again: the need is the remains it put.
		const said = await ownEnd(
			{ ...own, now: () => NOW + 2 * 60 * 60_000 + 1 },
			{},
		);

		expect(seen.put.map((one) => one.to)).toEqual([
			["HARBOR", "KESTRL", "OSPREY"],
			"need",
		]);
		expect(seen.put[1]?.text).toBe(seen.put[0]?.text);
		expect(seen.put[1]?.text).toContain("Item 4 stands half written.");
		expect(seen.closed).toHaveLength(1);
		expect(said).toContain(
			"put to HARBOR, KESTRL and OSPREY, and none answered in two hours",
		);
		expect(said).toContain("as a need");
		// No cell took them, so its quest's Journey holds its words.
		expect(seen.journal.at(-1)).toContain("Item 4 stands half written.");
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

	it("ends at once on no hypha, where no record holds anything of it", async () => {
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
		seen.row = "settled";

		await ownEnd(own, {});
		const id = remainsKept(dir, "skiff-session")?.id ?? "";
		seen.messages.push(answered(id, "HARBOR"));
		await ownEnd(own, {});

		expect(seen.rows).toHaveLength(1);
		expect(seen.put).toHaveLength(1);
		expect(seen.closed).toHaveLength(1);
		expect(record()).toMatchObject([{ asker: "person", his_say: 1 }]);
	});

	it("takes a row that is gone with no word they settled it as no say, and lays it anew", async () => {
		const { own, seen } = cell(HIS);
		await ownEnd(own, { undelivered: "The page is not live." });
		// The session settled it itself, or another on its quest did.
		seen.row = "gone";

		const asked = await ownEnd(own, {});
		const laid = await ownEnd(own, { undelivered: "The page is not live." });

		expect(asked).toMatch(/^Nothing ended: the row .* is gone/u);
		expect(asked).toContain("`undelivered`");
		expect(laid).toMatch(/^Nothing ended: the person has their say first/u);
		expect(seen.rows).toHaveLength(2);
		expect(seen.put).toEqual([]);
		expect(seen.closed).toEqual([]);
	});

	it("holds to a row once laid, whatever cells have come live on its mission since", async () => {
		// A record naming nobody is theirs only while no cell is live.
		const nobody: Partial<OwnEnding> = {
			reading: { ...ASKED_BY_CELL, asker: { by: "nobody" } },
			web: [],
		};
		const { own, seen } = cell(nobody);
		await ownEnd(own, { undelivered: "The page is not live." });
		expect(rowLaid(dir, "skiff-session")).toBeDefined();

		const said = await ownEnd({ ...own, web: ["HARBOR"] }, {});

		expect(said).toMatch(/still waits on the person/u);
		expect(seen.put).toEqual([]);
	});

	it("ends nothing where no cell took its remains and its Journey can't be written", async () => {
		const { own, seen } = cell({ web: [] });
		seen.journals = false;

		const said = await ownEnd(own, {});

		expect(said).toMatch(
			/^Nothing ended: its hypha's Journey could not be written/u,
		);
		expect(seen.closed).toEqual([]);
		// The record holds the end and that it was not made after all.
		expect(record().map((line) => line.kind)).toEqual(["end", "carried-on"]);
	});

	it("takes the row back where it carries on", async () => {
		const { own, seen } = cell(HIS);
		await ownEnd(own, { undelivered: "The page is not live." });

		await ownEnd(own, { carryOn: true });

		expect(seen.settled).toBe(1);
	});

	it("ends nothing where the row could not be written", async () => {
		const { own, seen } = cell({
			...HIS,
			row: {
				side: "laid",
				state: () => "gone",
				lay: async () => ({ written: false, said: "no folder is kept here" }),
				settle: () => {},
			},
		});

		const said = await ownEnd(own, { undelivered: "The page is not live." });

		expect(said).toContain("no folder is kept here");
		expect(seen.closed).toEqual([]);
		expect(seen.put).toEqual([]);
	});
});

describe("what says a session's work may be the person's", () => {
	const names = (cell?: string) => async () => cell;

	it("is their words in its log, or a log that can't be read, before any node", async () => {
		const wrote = "the person wrote in this session";

		expect(await theirsBy(wrote, "/run/node.sock", names("HARBOR"))).toBe(
			wrote,
		);
	});

	it("is a node that names no cell as who asked the session's start", async () => {
		expect(await theirsBy(undefined, "/run/node.sock", names())).toContain(
			"its node names no cell as who asked this session's start",
		);
	});

	it("is nothing where its node names a cell, or the machine names no node to ask", async () => {
		expect(
			await theirsBy(undefined, "/run/node.sock", names("HARBOR")),
		).toBeUndefined();
		expect(await theirsBy(undefined, undefined, names())).toBeUndefined();
	});
});

describe("a cell whose record names a cell once its row is laid", () => {
	/** A record that names nobody, with no cell live: read as the person's. */
	const NOBODYS: Partial<OwnEnding> = {
		reading: { ...ASKED_BY_CELL, asker: { by: "nobody" } },
		web: [],
	};
	const UNDELIVERED = { undelivered: "The page is not live." };
	/** Their own words stand in the session's log. */
	const WROTE = async () => "the person wrote in this session";
	/** A record that names the person. */
	const THEIRS: Partial<OwnEnding> = {
		reading: { ...ASKED_BY_CELL, asker: { by: "person" } },
	};

	/** `own` once its record names a cell, taking its row back by `settle`. */
	const settling = (own: OwnEnding, settle: () => void): OwnEnding => ({
		...own,
		reading: ASKED_BY_CELL,
		row: { ...own.row, settle },
	});

	/**
	 * What `own` answers once its record names a cell, with a cell live
	 * on its mission: its remains then wait on that cell, so nothing but
	 * the row's own road forgets the row.
	 */
	const endsToItsWeb = (own: OwnEnding) =>
		ownEnd({ ...own, reading: ASKED_BY_CELL, web: ["HARBOR"] }, {});

	/** The row holds the session: `said` says so, and nothing went. */
	function holds(said: string, seen: Seen): void {
		expect(said).toMatch(/still waits on the person/u);
		expect(said).not.toContain("taken back");
		expect(seen.settled).toBe(0);
		expect(rowLaid(dir, "skiff-session")).toBeDefined();
		expect(seen.put).toEqual([]);
		expect(seen.closed).toEqual([]);
	}

	/** The cell with its row laid while its record named nobody. */
	async function laid(over: Partial<OwnEnding> = NOBODYS) {
		const made = cell(over);
		await ownEnd(made.own, UNDELIVERED);
		expect(rowLaid(dir, "skiff-session")).toBeDefined();
		return made;
	}

	it("takes its own row back, forgets it and ends by the cell's road", async () => {
		const { own, seen } = await laid();

		// An `asker` line naming a cell was added once the row stood.
		const said = await ownEnd({ ...own, reading: ASKED_BY_CELL }, {});

		expect(seen.settled).toBe(1);
		expect(said).toMatch(
			/^The row laid for the person's say at 06:00Z is taken back: /u,
		);
		expect(said).toContain("the work was a cell's ask");
		expect(said).toContain("nothing of the person's was closed");
		expect(seen.rows, "no row is laid anew").toHaveLength(1);
		expect(seen.put.map((one) => one.to)).toEqual(["need"]);
		expect(seen.closed).toHaveLength(1);
		expect(record()).toMatchObject([
			{ kind: "end", asker: "cell", his_say: 0 },
		]);
		expect(seen.journal[0]).toContain("took back the row");
	});

	it("says so too where its remains then wait on its web", async () => {
		const { own, seen } = await laid();

		const said = await endsToItsWeb(own);

		expect(said).toMatch(/^The row laid .* is taken back: /u);
		expect(said).toContain("Nothing ended yet: its remains are put to HARBOR");
		expect(seen.settled).toBe(1);
		expect(seen.closed).toEqual([]);
		// The next call holds no row and says nothing more of one.
		expect(await ownEnd({ ...own, reading: ASKED_BY_CELL }, {})).toMatch(
			/^Nothing ended: no cell has answered/u,
		);
	});

	it("lays no row anew where the one it laid went by another hand", async () => {
		const { own, seen } = await laid();
		seen.row = "gone";

		const said = await endsToItsWeb(own);

		expect(said).toMatch(/^The row laid .* is gone and is not laid anew: /u);
		expect(seen.settled, "nothing is left to take back").toBe(0);
		expect(seen.rows).toHaveLength(1);
		expect(rowLaid(dir, "skiff-session")).toBeUndefined();
		expect(seen.journal.at(-1)).toContain("laid no row anew");
		expect(seen.closed).toEqual([]);
	});

	it("says where its Journey could not keep the line of it", async () => {
		const { own, seen } = await laid();
		seen.journals = false;

		expect(await endsToItsWeb(own)).toMatch(
			/^The row laid .* is taken back: .* Its hypha's Journey could not be written/u,
		);
	});

	it("leaves a row they settled as their say", async () => {
		const { own, seen } = await laid();
		seen.row = "settled";

		const said = await ownEnd({ ...own, reading: ASKED_BY_CELL }, {});

		expect(said, "nothing is said of the row").toMatch(/^This session closes/u);
		expect(seen.settled).toBe(0);
		expect(seen.closed).toHaveLength(1);
		expect(record()).toMatchObject([{ asker: "cell", his_say: 1 }]);
	});

	it("takes as their say an answer found kept once its row is read again", async () => {
		const { own, seen } = await laid();
		// Their answer was kept and its row still listed: read again once
		// the row is gone, it says they settled it.
		const answered = settling(own, () => {
			seen.row = "settled";
		});

		const said = await ownEnd(answered, {});

		expect(said).toMatch(/^This session closes/u);
		expect(seen.journal.join("\n")).not.toContain("took back the row");
		expect(record()).toMatchObject([{ asker: "cell", his_say: 1 }]);
	});

	it("holds to its row where the record's asker names no address", async () => {
		const { own, seen } = await laid();

		// A line such as `asker: Joel` reads as no cell that could ask.
		const named = { ...ASKED_BY_CELL, asker: { by: "cell" } as const };
		holds(await ownEnd({ ...own, reading: named }, {}), seen);
	});

	it("holds to the row of a hypha the person asked for", async () => {
		const { own, seen } = await laid(THEIRS);

		holds(await ownEnd(own, {}), seen);
	});

	it("holds to its row where the person wrote in the session", async () => {
		const { own, seen } = await laid();

		// The record names a cell since, but their own words are in its log.
		const theirs = { ...own, reading: ASKED_BY_CELL, mayBeTheirs: WROTE };
		const said = await ownEnd(theirs, {});

		holds(said, seen);
		expect(said).toContain("but the person wrote in this session, so");
	});

	it("lays its row anew where the person wrote in the session and it went by another hand", async () => {
		const { own, seen } = await laid();
		seen.row = "gone";

		const theirs = { ...own, reading: ASKED_BY_CELL, mayBeTheirs: WROTE };
		const said = await ownEnd(theirs, UNDELIVERED);

		expect(said).toMatch(/^Nothing ended: the person has their say first/u);
		expect(seen.rows, "the row is laid anew").toHaveLength(2);
		expect(seen.settled).toBe(0);
		expect(seen.put).toEqual([]);
		expect(seen.closed).toEqual([]);
	});

	it("holds to a row laid while its record named the person, whatever it names since", async () => {
		const { own, seen } = await laid(THEIRS);

		// The line that said the person was rewritten to a cell's address.
		const said = await ownEnd({ ...own, reading: ASKED_BY_CELL }, {});

		holds(said, seen);
		expect(said).toContain("its record named the person when the row was laid");
	});

	it("holds to a row whose mark keeps no word of who its record named", async () => {
		const { own, seen } = await laid();
		// A mark from before the name was kept holds a time alone.
		await writeFile(
			join(dir, "remains", "skiff-session.json.row"),
			`${rowLaid(dir, "skiff-session")}\n`,
		);

		holds(await ownEnd({ ...own, reading: ASKED_BY_CELL }, {}), seen);
	});

	it("holds to the row of a record that still names nobody", async () => {
		const { own, seen } = await laid();
		seen.row = "gone";

		// A cell come live on its mission makes the work no cell's ask.
		const said = await ownEnd({ ...own, web: ["HARBOR"] }, {});

		expect(said).toMatch(/^Nothing ended: the row .* is gone/u);
		expect(said).toContain("laid anew");
		expect(seen.settled).toBe(0);
		expect(seen.put).toEqual([]);
	});

	it("ends nothing where its row could not be taken back", async () => {
		const { own, seen } = await laid();
		// Rows that can't be written: the row still stands.
		const stuck = settling(own, () => {
			throw new Error("ENOSPC: no space left on device");
		});
		const before = seen.journal.length;

		const said = await ownEnd(stuck, {});

		expect(said).toMatch(
			/^Nothing ended: the row laid .* could not be taken back/u,
		);
		expect(said).toContain("End the turn");
		expect(seen.journal, "no line says it was").toHaveLength(before);
		expect(rowLaid(dir, "skiff-session")).toBeDefined();
		expect(seen.put).toEqual([]);
		expect(seen.closed).toEqual([]);
	});
});
