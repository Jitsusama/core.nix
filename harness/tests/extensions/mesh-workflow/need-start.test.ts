/**
 * A need no live cell holds starting a cell of its own: what the node
 * is asked, what is written down of it, what its asker is told, and the
 * needs that start none.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import { needRead } from "../../../extensions/mesh-workflow/tools/need.ts";
import {
	hasADoorToStartAt,
	type NeedStartAsked,
	type NeedStarted,
	type NeedStarting,
	START_GRANTS_NOTHING,
	startCellFor,
	startSaid,
	startsAtAWorkersDoor,
	TAKES_NO_NEED,
} from "../../../extensions/mesh-workflow/tools/need-start.ts";
import type { NeedRecord } from "../../../lib/mesh/need-route.ts";
import {
	keepNeedStart,
	NEED_CELL_ENTRY,
	NEED_STARTS_AN_ASKER,
	needKey,
	needStartsFile,
} from "../../../lib/mesh/need-start.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { BEFORE_ASKER } from "../../../lib/mesh/sprout.ts";
import {
	STARTED as AT_ITS_OWN_NODE,
	answering,
} from "../../lib/mesh/support/sprout.ts";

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

/** A worker's session's environment: its node's door for it, and no own socket. */
const workersEnv = (): NodeJS.ProcessEnv => ({
	MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
	MYCELIUM_REALM: "work",
	XDG_RUNTIME_DIR: dir,
});

/** A session's environment at a node's own socket, which stands. */
const ownEnv = (): NodeJS.ProcessEnv => {
	mkdirSync(join(dir, "mycelium"), { recursive: true });
	writeFileSync(join(dir, "mycelium", "work.sock"), "");
	return { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: dir };
};

/** A start asked for the fonts' need from the reef, of `node`. */
const startFonts = (node: { run: NeedStarting["run"] }): Promise<NeedStarted> =>
	startCellFor(fonts(), { dir, cwd: "/work/reef", run: node.run });

describe("starting a cell for a need", () => {
	it("asks the node to sprout it as a worker's session does, naming no cell, with the need's words as its seed", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: workersEnv(),
			mints: () => undefined,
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
		expect(asked?.args[4]).toMatch(
			/ ⟦launcher fonts⟧ ⟦Who keeps the launcher's fonts\?⟧$/,
		);
	});

	it("names the id its cell's hypha is made under at a worker's door, so the lane is handed its seed and its model copies no words", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: workersEnv(),
			mints: () => "QEST-20261216-AB12CD",
		});

		expect(came.went, "a cell began").toBe("started");
		const [asked] = node.asked;
		expect(asked?.args.slice(0, 5)).toEqual([
			"sprout",
			"-o",
			"json",
			"--quest-as=QEST-20261216-AB12CD",
			"--",
		]);
		expect(asked?.args[5]).toMatch(
			/^A need no live cell holds started this session \(need 8XK2PQ\/mxp1\.abc\), /,
		);
	});

	it("mints an id of its own for that cell where it is handed none to mint with", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: workersEnv(),
		});

		expect(node.asked[0]?.args[3]).toMatch(
			/^--quest-as=QEST-\d{8}-[A-Z0-9]{6}$/,
		);
	});

	it("names no id at a node's own socket, whose sprout is handed its seed without one", async () => {
		const node = answering({ code: 0, stdout: AT_ITS_OWN_NODE, stderr: "" });

		await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: ownEnv(),
			mints: () => "QEST-20261216-AB12CD",
		});

		expect(
			node.asked[0]?.args.filter((word) => word.startsWith("--quest-as")),
		).toEqual([]);
	});

	it("names its asker and asks for a cloud machine at a node's own socket, so the cell is told a cell asked and begins on no machine its asker sits at", async () => {
		const node = answering({ code: 0, stdout: AT_ITS_OWN_NODE, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: ownEnv(),
		});

		expect(came.went, "a cell began").toBe("started");
		const [asked] = node.asked;
		expect(asked?.args.slice(0, 6)).toEqual([
			"sprout",
			"-o",
			"json",
			"--asker=8XK2PQ",
			"--need=cloud",
			"--",
		]);
		expect(asked?.args[6]).toMatch(
			/^A need no live cell holds started this session \(need 8XK2PQ\/mxp1\.abc\), with nobody's word/,
		);
	});

	it("starts none where this machine's mycelium takes no need on a sprout, and never asks without the word", async () => {
		const node = answering({
			code: 2,
			stdout: "",
			stderr:
				"error: unexpected argument '--need' found\n\nUsage: mycelium sprout [OPTIONS] [WORDS]...\n",
		});

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: ownEnv(),
		});

		expect(came).toEqual({ went: "unstarted", reason: TAKES_NO_NEED });
		expect(TAKES_NO_NEED).toBe(
			"this machine's mycelium takes no need on a sprout, so nothing was started: a need's cell begins on a cloud machine or not at all, never on the machine its asker sits at. Ask again once this machine's mycelium takes --need",
		);
		expect(node.asked, "asked once, with the word").toHaveLength(1);
		const [, last] = keptLines();
		expect(last?.unstarted).toBe(TAKES_NO_NEED);
	});

	it("starts none where no cloud machine takes it, in the node's words, and asks once", async () => {
		const nowhere =
			"nowhere: osprey isn't a cloud machine; and no provider offers a machine";
		const node = answering({
			code: 1,
			stdout: `${JSON.stringify({ Err: nowhere })}\n`,
			stderr: "",
		});

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			env: ownEnv(),
		});

		expect(came.went).toBe("unstarted");
		expect(came).toHaveProperty("reason", expect.stringContaining(nowhere));
		expect(node.asked.map((one) => one.args.includes("--need=cloud"))).toEqual([
			true,
		]);
	});

	it.each([
		[
			"a mycelium from before a sprout named its asker",
			{
				code: 64,
				stdout: "",
				stderr: "mycelium: unexpected argument '--asker' found\n",
			},
		],
		[
			"a node from before it",
			{
				code: 1,
				stdout: JSON.stringify({
					Err: "not a request: unknown field `asker`, expected one of `words`, `folder`",
				}),
				stderr: "",
			},
		],
	])(
		"starts none at %s, and never asks again without the word",
		async (_, ran) => {
			const node = answering(ran);

			const came = await startCellFor(fonts(), {
				dir,
				cwd: "/work/reef",
				run: node.run,
				env: ownEnv(),
			});

			expect(came).toEqual({ went: "unstarted", reason: BEFORE_ASKER });
			expect(node.asked, "asked once, with the word").toHaveLength(1);
			const [, last] = keptLines();
			expect(last?.unstarted).toMatch(/from before a sprout could say/);
		},
	);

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

	it("starts one cell where two sessions ask the same words at once, whichever wrote first", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const how = { dir, cwd: "/work/reef", run: node.run };

		const came = await Promise.all([
			startCellFor(fonts({ at: AT + 5 }), how),
			startCellFor(fonts({ need: "5HJZ8Z/mxp2.def", asker: "5HJZ8Z" }), how),
		]);

		expect(came.map((one) => one.went).sort()).toEqual(["begun", "started"]);
		expect(node.asked).toHaveLength(1);
	});

	it("gives way to a line written before its own though stamped after it", async () => {
		await keepNeedStart(dir, {
			need: "5HJZ8Z/mxp2.def",
			asker: "5HJZ8Z",
			key: needKey(["launcher", "fonts"]),
			at: AT + 400,
			asking: true,
		});
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startFonts(node);

		expect(came.went).toBe("begun");
		expect(node.asked).toEqual([]);
	});

	it("starts none from a cell a need itself started, and writes nothing down", async () => {
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startCellFor(fonts(), {
			dir,
			cwd: "/work/reef",
			run: node.run,
			log: () => [
				{
					type: "custom",
					customType: NEED_CELL_ENTRY,
					data: { need: "7M6JKG/mxp0.xyz", asker: "7M6JKG" },
				},
			],
		});

		expect(came).toEqual({
			went: "unstarted",
			reason:
				"this cell was itself started for a need, and a need's cell starts none for a need of its own",
		});
		expect(node.asked).toEqual([]);
		expect(
			existsSync(needStartsFile(dir, AT)),
			"no start is kept where none was asked",
		).toBe(false);
	});

	it("starts none where the starts kept can't be read, since none could be counted", async () => {
		mkdirSync(needStartsFile(dir, AT), { recursive: true });
		const node = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const came = await startFonts(node);

		expect(came).toEqual({
			went: "unstarted",
			reason:
				"the starts kept on this machine couldn't be read, and none is made that can't be counted",
		});
		expect(node.asked).toEqual([]);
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

		const came = await startFonts(node);

		expect(came).toEqual({ went: "held", by: "asker" });
		expect(node.asked).toEqual([]);
	});

	it("keeps why the node began none, so the need counts toward no number", async () => {
		const refused = JSON.stringify({
			Err: "agents' starts are stopped on this machine",
		});
		const node = answering({ code: 1, stdout: refused, stderr: "" });

		const came = await startFonts(node);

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

		const came = await startFonts(node);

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

describe("whether a session's start would be asked at a worker's door", () => {
	const door = "/run/mycelium/work-worker.sock";

	it("is so where a worker socket is named and no node's own socket stands", () => {
		const env = {
			MYCELIUM_WORKER_SOCKET: door,
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: dir,
		};

		expect(startsAtAWorkersDoor(env), "a worker's door alone").toBe(true);
	});

	it("is not where a node's own socket stands beside it, which the node's program would ask", () => {
		mkdirSync(join(dir, "mycelium"));
		writeFileSync(join(dir, "mycelium", "work.sock"), "");
		const env = {
			MYCELIUM_WORKER_SOCKET: door,
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: dir,
		};

		expect(startsAtAWorkersDoor(env), "a node's own socket stands").toBe(false);
	});

	it("is not where no worker socket is named", () => {
		const env = { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: dir };

		expect(startsAtAWorkersDoor(env), "no worker's door named").toBe(false);
	});

	it("has a door to start at where either stands, and none where neither does", () => {
		const none = { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: dir };
		expect(hasADoorToStartAt(none), "no socket at all").toBe(false);
		expect(hasADoorToStartAt(workersEnv()), "a worker's door").toBe(true);
		expect(hasADoorToStartAt(ownEnv()), "a node's own socket").toBe(true);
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
			"It may spend at most $40, and is one of at most 3 cells an hour this peer's needs may start and 12 this machine's.",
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

	it("says a cell only asked for as asked for, never as started, and when to ask again", () => {
		const begun = {
			need: "5HJZ8Z/1",
			asker: "5HJZ8Z",
			key: "k",
			at: AT - 2 * 60_000,
		};

		expect(
			startSaid(
				{ went: "begun", begun: { ...begun, asking: true } },
				"8XK2PQ",
				AT,
			).said,
		).toBe(
			" A cell is being asked for these words now, for a need of 5HJZ8Z's put 2 min ago, so no second was asked for. Ask again in a few minutes: this need then reaches that cell, or starts one if none began.",
		);
		expect(
			startSaid(
				{ went: "begun", begun: { ...begun, mayHave: "no answer" } },
				"8XK2PQ",
				AT,
			).said,
		).toBe(
			" A cell was asked for these words 2 min ago, for a need of 5HJZ8Z's, and may have started, so no second was asked for. Once it is on the mesh, this need asked again reaches it. If none answers within the hour, ask again then.",
		);
	});

	it("says which number held it back, and leaves the asker to ask on", () => {
		expect(startSaid({ went: "held", by: "asker" }, "8XK2PQ", AT)).toEqual({
			holds: false,
			said: " No cell was started for it: this peer's needs have started 3 cells in the last hour, the most they may.",
		});
		expect(startSaid({ went: "held", by: "machine" }, "8XK2PQ", AT).said).toBe(
			" No cell was started for it: needs on this machine have started 12 cells in the last hour, the most they may.",
		);
		expect(startSaid({ went: "held", by: "day" }, "8XK2PQ", AT).said).toBe(
			" No cell was started for it: needs on this machine have started 36 cells in the last day, the most they may.",
		);
	});

	it("says why the node began none, and what a cell started another way would be", () => {
		expect(
			startSaid(
				{ went: "unstarted", reason: "starts are stopped" },
				"8XK2PQ",
				AT,
			),
		).toEqual({
			holds: false,
			said: " A cell was asked for it and none started: starts are stopped. A cell started for it any other way is no need's cell: nothing counts it here or bounds what it spends.",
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
	it("starts a cell from its own words where no listed cell works on any of them, and tells its asker to wait for it and ask nobody above", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ words: [] }), start));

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
			/^Not sent to a live cell: no word of its about is one any cell works on\. So a cell was started for it, with nobody's word: a lane of its own on skiff/,
		);
		expect(said).not.toMatch(/Not knowing who|ask the cell above|mesh_groups/);
		expect(said).not.toContain("passed to nobody");
	});

	it("starts one for a finding too", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await answered(holding(lost({ words: [] }), start), { intent: "finding" });

		expect(start).toHaveBeenCalledTimes(1);
	});

	it("starts none for an fyi, which wants nothing", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ words: [] }), start), {
			intent: "fyi",
		});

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

	it("starts none where a listed cell works on a word of it, out of reach or with no presence here, and is refused as it was", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const beyond = await answered(holding(lost(), start));
		const ended = await answered(holding(lost({ ended: ["J7XHQN"] }), start));

		expect(start).not.toHaveBeenCalled();
		expect(beyond).toMatch(
			/^Not sent: no live cell within three ties that hears this peer works on fonts\. It is counted as lost and passed to nobody in its place\. Name the peers it is for by address\./,
		);
		expect(ended).toMatch(
			/^Not sent: no live cell within three ties that hears this peer works on fonts\. J7XHQN works on it but has ended, so it was passed over\. It is counted as lost and passed to nobody in its place\./,
		);
	});

	it("starts none round a cell that works on it and stopped this peer", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		const said = await answered(holding(lost({ stopped: ["5HJZ8Z"] }), start));

		expect(start).not.toHaveBeenCalled();
		expect(said).toContain("5HJZ8Z works on it but stopped this peer");
	});

	it("starts none where the cell working on most of it has ended and a live one fell short", async () => {
		const start = vi.fn().mockResolvedValue(STARTED);

		await answered(
			holding(lost({ fellShort: "5HJZ8Z", ended: ["J7XHQN"] }), start),
		);

		expect(start).not.toHaveBeenCalled();
	});

	it("says which number held a start back, and still how to find an owner", async () => {
		const start = vi.fn().mockResolvedValue({ went: "held", by: "asker" });

		const said = await answered(holding(lost({ words: [] }), start));

		expect(said).toContain(
			"so it is counted as lost and passed to nobody in its place. No cell was started for it: this peer's needs have started 3 cells in the last hour, the most they may. Say it in other words of the work, or name the peers it is for by address.",
		);
	});

	it("is refused as before where this peer may start no cell", async () => {
		const said = await answered(holding(lost({ words: [] })));

		expect(said).toMatch(
			/^Not sent: no word of its about is one any cell works on, so it is counted as lost and passed to nobody in its place\. Say it in other words of the work, or name the peers it is for by address\./,
		);
	});
});
