/**
 * A session told by its own end that the person has their say first
 * is not freed by a line it writes into its own record: only by what
 * it did not write. On 18 December 2026 one told so wrote an `asker`
 * line 52 seconds on, and its next call closed it with no row laid.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type OwnEnding,
	ownEnd,
	theirsBy,
} from "../../../extensions/mesh-workflow/tools/end-self.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import { rowLaid, rowLaidOn, toldTheirs } from "../../../lib/mesh/remains.ts";

const NOW = Date.parse("2026-12-18T02:42:33Z");
const SESSION = "skiff-session";
const QUEST = "QEST-20261214-SKIFF1";

const reading = (asker: OwnReading["asker"]): OwnReading => ({
	asker,
	open: 0,
	landed: { reached: 0, mergedOnly: 0, unknown: 0 },
	unanswered: [],
	waits: 0,
});

const THEIRS = reading({ by: "person" });
const NOBODYS = reading({ by: "nobody" });
/** The record once the session wrote `asker: HARBOR` into it. */
const REWRITTEN = reading({ by: "cell", address: "HARBOR" });

/** Why nothing but the record says a cell asked, as the wiring says it. */
const NO_CELL =
	"its node names no cell as who asked this session's start, which they may then have asked";

let dir = "";
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "end-told-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** What a test saw the ending cell do. */
interface Seen {
	rows: string[];
	closed: string[];
	journal: string[];
	judged: number;
}

/** A cell with no web on a hypha whose record reads as `over` gives it. */
function cell(over: Partial<OwnEnding>): { own: OwnEnding; seen: Seen } {
	const seen: Seen = { rows: [], closed: [], journal: [], judged: 0 };
	const own: OwnEnding = {
		session: SESSION,
		cell: "SKIFF1",
		aliases: (address) => [address],
		quest: QUEST,
		reading: THEIRS,
		open: undefined,
		web: [],
		mayBeTheirs: async () => NO_CELL,
		whose: async () => {
			seen.judged += 1;
			return { whose: "person", serves: false };
		},
		dir,
		now: () => NOW,
		messagesSince: () => [],
		put: async () => ({ id: "1797400000001-abcd1234", reached: ["TERN22"] }),
		row: {
			side: "laid",
			state: () => "waits",
			lay: async (undelivered) => {
				seen.rows.push(undelivered);
				return { written: true, said: "It is on their list." };
			},
			settle: () => {
				// No case here takes a row back.
			},
		},
		journal: (line) => {
			seen.journal.push(line);
			return true;
		},
		close: (by) => seen.closed.push(by),
		stay: () => {
			// No case here ends twice in a turn.
		},
		...over,
	};
	return { own, seen };
}

describe("a session told the person has their say first", () => {
	it("is not freed by an asker line it then writes into its own record", async () => {
		const { own, seen } = cell({});
		const told = await ownEnd(own, {});
		expect(told).toContain("Call mesh_end again with `undelivered`");

		const again = await ownEnd({ ...own, reading: REWRITTEN }, {});

		expect(again).toMatch(
			/^Nothing ended: this session was told at 02:42Z that the person has their say first, when its hypha's record named the person\. /u,
		);
		expect(again).toContain(
			"An `asker` line written since frees nothing alone, since it is this session's own to write",
		);
		expect(again).toContain(NO_CELL);
		expect(again).toContain("Call mesh_end again with `undelivered`");
		expect(seen.closed, "nothing closes").toEqual([]);
		expect(seen.judged, "the first answer stands").toBe(1);
	});

	it("lays the row under who its record named when it was told", async () => {
		const { own, seen } = cell({ reading: NOBODYS });
		await ownEnd(own, {});

		const said = await ownEnd(
			{ ...own, reading: REWRITTEN },
			{ undelivered: "The ferry timetable page is not live." },
		);

		expect(said).toMatch(/^Nothing ended: the person has their say first/u);
		expect(seen.rows).toEqual(["The ferry timetable page is not live."]);
		expect(rowLaid(dir, SESSION)).toBeDefined();
		expect(rowLaidOn(dir, SESSION), "not the cell written since").toBe(
			"nobody",
		);
		expect(seen.closed).toEqual([]);
	});

	it("goes by the cell's road where what it did not write says a cell asked", async () => {
		const { own, seen } = cell({ reading: NOBODYS });
		await ownEnd(own, {});
		const freed = {
			...own,
			reading: REWRITTEN,
			mayBeTheirs: async () => undefined,
		};

		const said = await ownEnd(freed, {});

		expect(said).toMatch(
			/^No row is laid for the say this session was told at 02:42Z is the person's: /u,
		);
		expect(said).toContain("Its end goes by the cell's road.");
		expect(said).toContain("closes once this turn ends");
		expect(seen.rows).toEqual([]);
		expect(seen.closed).toHaveLength(1);
		expect(seen.journal[0]).toContain("goes by the cell's road");
		expect(toldTheirs(dir, SESSION, QUEST), "it is told no longer").toBe(
			undefined,
		);
	});

	it("is not freed by a line that names no cell by its address", async () => {
		const { own, seen } = cell({});
		await ownEnd(own, {});
		const named = {
			...own,
			reading: reading({ by: "cell" }),
			mayBeTheirs: async () => undefined,
		};

		const said = await ownEnd(named, {});

		expect(said).toContain("the line names no cell by its address");
		expect(seen.closed).toEqual([]);
	});

	it("stays told where it says it carries on, and is marked as carrying on", async () => {
		const { own, seen } = cell({});
		await ownEnd(own, {});

		await ownEnd(own, { carryOn: true });
		const again = await ownEnd({ ...own, reading: REWRITTEN }, {});

		expect(toldTheirs(dir, SESSION, QUEST)).toMatchObject({
			named: "person",
			carried: true,
		});
		expect(again).toContain("frees nothing alone");
		expect(seen.closed).toEqual([]);
	});

	it("is read as never told on another hypha", async () => {
		const { own } = cell({});
		await ownEnd(own, {});

		expect(toldTheirs(dir, SESSION, "QEST-20261214-TERN22")).toBeUndefined();
	});
});

describe("the first answer a session's own end gives", () => {
	it("ends a hypha a cell asked for freely, with the judge saying so, and tells it nothing", async () => {
		const { own, seen } = cell({
			reading: REWRITTEN,
			whose: async () => ({ whose: "cell", serves: false }),
		});

		const said = await ownEnd(own, {});

		expect(said).toContain("closes once this turn ends");
		expect(seen.closed).toHaveLength(1);
		expect(toldTheirs(dir, SESSION, QUEST)).toBeUndefined();
	});

	it("ends a hypha that names nobody freely where the judge reads it as a cell's", async () => {
		const { own, seen } = cell({
			reading: NOBODYS,
			whose: async () => ({ whose: "cell", serves: true }),
		});

		await ownEnd(own, {});

		expect(seen.closed).toHaveLength(1);
		expect(seen.rows).toEqual([]);
	});

	it("holds a cell's hypha for a line of the person's with no finished reply, counts it by its case and says so in the row", async () => {
		const { own, seen } = cell({
			reading: REWRITTEN,
			title: "Calm Water",
			whose: async () => ({ whose: "person", serves: false, held: "line" }),
		});

		const said = await ownEnd(own, {});

		expect(said).toMatch(
			/^Nothing ended: a cell asked for this hypha's work, but the newest line the person typed in this session has no finished reply: /u,
		);
		expect(said).toContain("Call mesh_end again with `undelivered`");
		expect(toldTheirs(dir, SESSION, QUEST)).toMatchObject({
			named: "cell",
			held: "line",
		});
		expect(seen.journal).toEqual([
			"Its cell SKIFF1 is held for an unanswered line of the person's: «Calm Water».",
		]);
		expect(seen.closed).toEqual([]);

		await ownEnd(own, { undelivered: "The ferry timetable is not checked." });

		expect(seen.rows).toEqual([
			"The newest line you typed in this session got no finished reply: its run failed, was cut short or never began. The ferry timetable is not checked.",
		]);
	});

	it("counts no hold again that the close of its hypha counted first", async () => {
		const asked: string[] = [];
		const { own, seen } = cell({
			reading: REWRITTEN,
			title: "Calm Water",
			whose: async () => ({ whose: "person", serves: false, held: "line" }),
			counted: (line) => {
				asked.push(line);
				return true;
			},
		});

		await ownEnd(own, {});

		expect(asked).toEqual([
			"Its cell SKIFF1 is held for an unanswered line of the person's: «Calm Water».",
		]);
		expect(seen.journal).toEqual([]);
		expect(toldTheirs(dir, SESSION, QUEST)?.held).toBe("line");
	});

	it("holds a hypha split from a cell its node does not name, and counts it by its case", async () => {
		const { own, seen } = cell({
			reading: REWRITTEN,
			whose: async () => ({ whose: "person", serves: false, held: "start" }),
		});

		const said = await ownEnd(own, {});

		expect(said).toMatch(
			/^Nothing ended: this hypha's record names a cell only as the one its work split from, and its node names no cell as who asked this session's start/u,
		);
		expect(seen.journal).toEqual([
			"Its cell SKIFF1 is held for a split with no cell named by its node.",
		]);
		expect(toldTheirs(dir, SESSION, QUEST)?.held).toBe("start");
	});

	it("writes no row and ends nothing where nothing shows who asked", async () => {
		const { own, seen } = cell({
			reading: NOBODYS,
			whose: async () => ({ whose: "nobody", serves: false }),
		});

		const said = await ownEnd(own, { undelivered: "The page is not live." });

		expect(said).toMatch(/^Nothing ended, and no row is written: /u);
		expect(seen.rows).toEqual([]);
		expect(toldTheirs(dir, SESSION, QUEST)).toBeUndefined();
	});

	it("asks no judge of a record that names nobody with a cell live to answer for it", async () => {
		const { own, seen } = cell({ reading: NOBODYS, web: ["HARBOR"] });

		const said = await ownEnd(own, {});

		expect(said).toMatch(/^Nothing ended yet: its remains are put to /u);
		expect(seen.judged).toBe(0);
	});
});

describe("what says a session's work may be the person's", () => {
	const names = (cell?: string) => async () => cell;
	const SOCKET = "/run/node.sock";

	it("is their words in its log, or a log that can't be read, before any node", async () => {
		const wrote = "the person wrote in this session";

		expect(await theirsBy(wrote, SOCKET, names("HARBOR"))).toBe(wrote);
		expect(await theirsBy(wrote, SOCKET, names(), async () => "cell")).toBe(
			wrote,
		);
	});

	it("is a node that names no cell as who asked the session's start", async () => {
		expect(await theirsBy(undefined, SOCKET, names())).toBe(NO_CELL);
	});

	it("is a machine with no node to ask, where the record alone names a cell", async () => {
		expect(await theirsBy(undefined, undefined, names())).toContain(
			"this machine has no node to say who asked this session's start",
		);
	});

	it("is nothing where its node names a cell", async () => {
		expect(await theirsBy(undefined, SOCKET, names("HARBOR"))).toBeUndefined();
	});

	it("is nothing where no node names a cell and something else it did not write says one asked", async () => {
		const says = async () => "cell" as const;

		expect(await theirsBy(undefined, SOCKET, names(), says)).toBeUndefined();
		expect(await theirsBy(undefined, undefined, names(), says)).toBeUndefined();
	});

	it("says the road left to the session where the named cell's yes would still free it", async () => {
		const ask = async () => "ask" as const;
		const way =
			"put it to that cell as a question, to its address alone, whether it did: its answer under that question, opening with yes, frees this end at the next call of mesh_end";

		const noNode = await theirsBy(undefined, undefined, names(), ask);
		const noCell = await theirsBy(undefined, SOCKET, names(), ask);

		expect(noNode).toContain(
			"this machine has no node to say who asked this session's start, and the cell its record names has not said yes by address",
		);
		expect(noNode).toContain(way);
		expect(noCell).toContain(`${NO_CELL}, and the cell its record names`);
		expect(noCell).toContain(way);
	});

	it("says no such road where its node says the work is theirs", async () => {
		const theirs = async () => "theirs" as const;

		expect(await theirsBy(undefined, SOCKET, names(), theirs)).toBe(NO_CELL);
	});
});
