/**
 * A need no live cell holds starting a cell of its own: what the node
 * is asked, what is written down of it, what its asker is told, and the
 * needs that start none.
 */

import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { needRead } from "../../../extensions/mesh-workflow/tools/need.ts";
import {
	type NeedStartAsked,
	type NeedStarted,
	START_GRANTS_NOTHING,
	startCellFor,
	startSaid,
} from "../../../extensions/mesh-workflow/tools/need-start.ts";
import type { NeedRecord } from "../../../lib/mesh/need-route.ts";
import {
	keepNeedStart,
	NEED_STARTS_AN_ASKER,
	needKey,
	needStartsFile,
} from "../../../lib/mesh/need-start.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { answering } from "../../lib/mesh/support/sprout.ts";

/** The moment every need here is asked at. */
const AT = Date.UTC(2026, 11, 16, 12, 0, 0);

/** What a worker's sprout answers: the lane's hold and its machine. */
const SPROUTED = JSON.stringify({
	Ok: { Sprouted: { held: "221afaaf", machine: "skiff" } },
});

/** A need about the launcher's fonts, asked by 8XK2PQ. */
const fonts = (over: Partial<NeedStartAsked> = {}): NeedStartAsked => ({
	need: "8XK2PQ/mxp1.abc",
	asker: "8XK2PQ",
	words: ["launcher", "fonts"],
	about: "launcher fonts",
	text: "Who keeps the launcher's fonts?",
	intent: "question",
	at: AT,
	...over,
});

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "need-start-tool-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** The lines kept of the day's starts, as written. */
const keptLines = (): Record<string, unknown>[] =>
	readFileSync(needStartsFile(dir, AT), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line));

describe("starting a cell for a need", () => {
	it("asks the node to sprout it as a worker's session does, naming no cell, with the need's words as its seed", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
		});

		expect(came).toEqual({
			went: "started",
			machine: "skiff",
			held: "221afaaf",
		});
		expect(node.asked).toHaveLength(1);
		const [asked] = node.asked;
		expect(asked?.program).toBe("mycelium");
		expect(asked?.cwd).toBe("/work/reef");
		expect(asked?.args.slice(0, 4)).toEqual(["sprout", "-o", "json", "--"]);
		expect(asked?.args[4]).toMatch(
			/^A need no live cell holds started this session \(need 8XK2PQ\/mxp1\.abc\), with nobody's word: 8XK2PQ put it to the network/,
		);
		expect(asked?.args[4]).toMatch(/⟦Who keeps the launcher's fonts\?⟧$/);
	});

	it("writes it down before the node is asked and again as it ends, never the need's words", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		await startCellFor(fonts(), { dir, cwd: "/work/reef", run: node.run });

		const key = needKey(["launcher", "fonts"]);
		const line = { need: "8XK2PQ/mxp1.abc", asker: "8XK2PQ", key, at: AT };
		expect(keptLines()).toEqual([
			{ ...line, asking: true },
			{ ...line, started: { machine: "skiff", held: "221afaaf" } },
		]);
		expect(readFileSync(needStartsFile(dir, AT), "utf8")).not.toMatch(
			/fonts|launcher/,
		);
	});

	it("starts none from a session with no folder for it to begin in, and writes nothing down", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: undefined,
			run: node.run,
		});

		expect(came).toEqual({
			went: "unstarted",
			reason: "this session has no folder yet for the cell to begin in",
		});
		expect(node.asked).toEqual([]);
		expect(
			existsSync(needStartsFile(dir, AT)),
			"no start is kept where none was asked",
		).toBe(false);
	});

	it("starts no second cell for the same words within the hour, and asks the node nothing", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		await startCellFor(fonts(), { dir, cwd: "/work/reef", run: node.run });

		const again = await startCellFor(
			fonts({ need: "5HJZ8Z/mxp2.def", asker: "5HJZ8Z", at: AT + 60_000 }),
			{ dir, cwd: "/work/reef", run: node.run },
		);

		expect(again.went).toBe("begun");
		expect(node.asked).toHaveLength(1);
		expect(keptLines()).toHaveLength(2);
	});

	it("starts none past an asker's number an hour, and asks the node nothing", async () => {
		for (let at = 0; at < NEED_STARTS_AN_ASKER; at++) {
			await keepNeedStart(dir, {
				need: `8XK2PQ/${at}`,
				asker: "8XK2PQ",
				key: needKey([`subject${at}`]),
				at: AT - 60_000,
				started: { machine: "skiff", held: `held${at}` },
			});
		}
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
		});

		expect(came).toEqual({ went: "held", by: "asker" });
		expect(node.asked).toEqual([]);
	});

	it("keeps why the node began none, so the need counts toward no number", async () => {
		const refused = JSON.stringify({
			Err: "agents' starts are stopped on this machine",
		});
		const node = answering({ code: 1, stdout: refused, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
		});

		expect(came.went).toBe("unstarted");
		const [, last] = keptLines();
		expect(last?.unstarted).toMatch(/agents' starts are stopped/);
		expect(last).not.toHaveProperty("started");
	});

	it("keeps one that may have begun as begun, since no answer said it didn't", async () => {
		const node = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
		});

		expect(came.went).toBe("may-have");
		expect(keptLines()[1]).toHaveProperty("mayHave");
	});

	it("starts none where the start can't be written down", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir: "/dev/null/no-folder",
			cwd: "/work/reef",
			run: node.run,
		});

		expect(came.went).toBe("unstarted");
		expect(node.asked).toEqual([]);
	});
});

describe("what a need's asker is told of its cell", () => {
	it("says where it began, who it answers, what bounds it and that it grants nothing", () => {
		const told = startSaid(
			{ went: "started", machine: "skiff", held: "221afaaf" },
			"8XK2PQ",
			AT,
		);

		expect(told).toMatchObject({ holds: true });
		expect(told.said).toMatch(
			/^ So a cell was started for it, with nobody's word: a lane of its own on skiff, held there as 221afaaf\./,
		);
		expect(told.said).toContain("answers 8XK2PQ on the mesh once it stands");
		expect(told.said).toContain("as data");
		expect(told.said).toContain(
			"It may spend at most $40, and is one of at most 8 cells an hour this peer's needs may start and 32 this machine's.",
		);
		expect(told.said.slice(-START_GRANTS_NOTHING.length)).toBe(
			START_GRANTS_NOTHING,
		);
	});

	it("says a cell begun for the same words, how long ago and for whom", () => {
		const told = startSaid(
			{
				went: "begun",
				begun: {
					need: "5HJZ8Z/1",
					asker: "5HJZ8Z",
					key: "k",
					at: AT - 7 * 60_000,
					started: { machine: "skiff", held: "221afaaf" },
				},
			},
			"8XK2PQ",
			AT,
		);

		expect(told).toMatchObject({ holds: true });
		expect(told.said).toBe(
			" A cell was started for these words 7 min ago, for a need of 5HJZ8Z's, a lane on skiff held there as 221afaaf, so no second was started. Once it is on the mesh, this need asked again reaches it.",
		);
	});

	it("says which number held it back, and leaves the asker to ask on", () => {
		expect(startSaid({ went: "held", by: "asker" }, "8XK2PQ", AT)).toEqual({
			holds: false,
			said: " No cell was started for it: this peer's needs have started 8 cells in the last hour, the most they may.",
		});
		expect(startSaid({ went: "held", by: "machine" }, "8XK2PQ", AT).said).toBe(
			" No cell was started for it: needs on this machine have started 32 cells in the last hour, the most they may.",
		);
	});

	it("says why the node began none", () => {
		expect(
			startSaid(
				{ went: "unstarted", reason: "starts are stopped" },
				"8XK2PQ",
				AT,
			),
		).toEqual({
			holds: false,
			said: " A cell was asked for it and none started: starts are stopped.",
		});
	});
});

/** The presence of the peer below, on no quest, so nothing is above it. */
const ON_NO_QUEST: Presence = {
	session: "session-s",
	addresses: ["8XK2PQ"],
	groups: [],
	joined: [],
	worksOn: "",
	owns: [],
	busy: false,
	at: new Date().toISOString(),
};

/** A need's record as routing leaves one nothing was found for. */
const lost = (over: Partial<NeedRecord> = {}): NeedRecord => ({
	need: "8XK2PQ/1",
	asker: "8XK2PQ",
	words: ["fonts"],
	path: [],
	fit: null,
	at: AT,
	cells: 3,
	...over,
});

/** A peer that routing answers `found`, with `start` to ask a cell by. */
function holding(
	found: NeedRecord,
	start?: (asked: NeedStartAsked) => Promise<NeedStarted>,
): Local {
	return {
		peer: { session: "session-s", addresses: ["8XK2PQ"] },
		presences: { all: () => [ON_NO_QUEST] },
		need: vi.fn().mockResolvedValue(found),
		...(start ? { startForNeed: start } : {}),
	} as unknown as Local;
}

/** What a need about fonts was answered, sent as `params` say. */
async function answered(
	at: Local,
	params: { intent?: string; about?: string } = {},
): Promise<string> {
	const read = await needRead(
		at,
		{
			to: "need",
			intent: (params.intent ?? "question") as "question",
			text: "Who keeps the launcher's fonts?",
			...("about" in params ? { about: params.about } : { about: "fonts" }),
		},
		AT,
	);
	return "refused" in read ? (read.refused.content[0]?.text ?? "") : "";
}

const STARTED: NeedStarted = {
	went: "started",
	machine: "skiff",
	held: "221afaaf",
};

describe("a need no live cell holds", () => {
	it("starts a cell from its own words, and tells its asker to wait for it and ask nobody above", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost(), start));

		expect(start).toHaveBeenCalledWith({
			need: expect.stringMatching(/^8XK2PQ\//),
			asker: "8XK2PQ",
			words: ["fonts"],
			about: "fonts",
			text: "Who keeps the launcher's fonts?",
			intent: "question",
			at: AT,
		});
		expect(said).toMatch(
			/^Not sent to a live cell: no live cell within three ties that hears this peer works on fonts\. So a cell was started for it, with nobody's word: a lane of its own on skiff/,
		);
		expect(said).not.toMatch(/Not knowing who|ask the cell above|mesh_groups/);
		expect(said).not.toContain("passed to nobody");
	});

	it("starts one where no cell works on any word of what it is about", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ words: [] }), start));

		expect(start).toHaveBeenCalledTimes(1);
		expect(said).toMatch(
			/^Not sent to a live cell: no word of its about is one any cell works on\. So a cell was started for it/,
		);
	});

	it("starts one for a finding too", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await answered(holding(lost(), start), { intent: "finding" });

		expect(start).toHaveBeenCalledTimes(1);
	});

	it("starts none for an fyi, which wants nothing", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost(), start), { intent: "fyi" });

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain("counted as lost and passed to nobody");
	});

	it("starts none for a need that says only a text, whose words may be anything", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ words: [] }), start), {
			about: undefined,
		});

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain("Say what it is about in about");
	});

	it("starts none beside a live cell that works on it beyond the ties walked, and names that cell to ask", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ far: ["5HJZ8Z"] }), start));

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain(
			"5HJZ8Z works on it and is live, further than three ties from this peer, so no cell was started for it: send it to 5HJZ8Z by address.",
		);
	});

	it("starts none round a cell that works on it and stopped this peer", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ stopped: ["5HJZ8Z"] }), start));

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain("5HJZ8Z works on it but stopped this peer");
	});

	it("starts none where the owner has only ended, which a resend reaches", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await answered(
			holding(lost({ fellShort: "5HJZ8Z", ended: ["J7XHQN"] }), start),
		);

		expect(start).not.toHaveBeenCalled();
	});

	it("says which number held a start back, and still how to find an owner", async () => {
		const start = vi.fn().mockResolvedValue({ went: "held", by: "asker" });

		const said = await answered(holding(lost(), start));

		expect(said).toContain(
			"It is counted as lost and passed to nobody in its place. No cell was started for it: this peer's needs have started 8 cells in the last hour, the most they may. Name the peers it is for by address.",
		);
	});

	it("is refused as before where this peer may start no cell", async () => {
		const said = await answered(holding(lost()));

		expect(said).toMatch(
			/^Not sent: no live cell within three ties that hears this peer works on fonts\. It is counted as lost and passed to nobody in its place\. Name the peers it is for by address\./,
		);
	});
});
