/**
 * A settle of a whole carry writes this machine's record of the
 * session that left it and says one line of it last
 * (lib/internal/carry/settle-recorded.ts): from what a worker said
 * home of its landing, from a word handed in, and with none; and a
 * settle of one tree writes no record.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { leftRecordAt } from "../../../../lib/internal/carry/left-record.ts";
import type { SettleLine } from "../../../../lib/internal/carry/settle.ts";
import {
	type RecordedAsked,
	settledRecorded,
} from "../../../../lib/internal/carry/settle-recorded.ts";
import { exec, folder, lies, removeAll } from "./support/machines.ts";
import { carriedAway, SESSION, worktreeIn } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const HYPHA = "QEST-20261218-LEFT02";

/** The names a machine of these tests reads for itself: its node goes by kestrel. */
const NAMES = {
	hostname: "kestrel",
	recordAt: "/state/mycelium/machine",
	keptAt: "/kept/name",
	kept: "kestrel",
};

/** What a settle and its record said, in order. */
type Line = Parameters<RecordedAsked["say"]>[0];

/**
 * A carry of one worktree from kestrel whose hypha's scratch held
 * nothing but its handover, and what a settle of it is asked with.
 */
async function carried() {
	const home = folder(made, "home");
	const workspaces = folder(made, "scratch");
	const scratch = join(workspaces, HYPHA);
	const from = join(scratch, "handover", "kestrel");
	const tree = await worktreeIn(made, home);
	mkdirSync(scratch, { recursive: true });
	await carriedAway({ home, from }, HYPHA, [tree], scratch);
	const lines: Line[] = [];
	const asked: RecordedAsked = {
		exec,
		home,
		workspaces,
		hypha: HYPHA,
		session: SESSION,
		say: (line) => lines.push(line),
		self: process.pid,
		names: NAMES,
		state: join(folder(made, "state"), "carry-settle"),
	};
	return { asked, scratch, from, tree, lines };
}

/** What `worker` said of the session's arrival, stamped now, but for `over`. */
const arrival = (over: Record<string, unknown> = {}) => ({
	session: SESSION,
	at: new Date().toISOString(),
	whole: true,
	scratch: { laid: true, files: 0, bytes: 0, stayed: [], stayedNeeded: 0 },
	...over,
});

/** Lays what tern said home of the session's arrival in `scratch`. */
function saidHome(scratch: string, word: Record<string, unknown>): void {
	const taken = join(scratch, "outbox.from-tern");
	mkdirSync(taken, { recursive: true });
	writeFileSync(join(taken, `${SESSION}.arrival.json`), JSON.stringify(word));
}

/** The record on disk for the session in `from`. */
const recordIn = (from: string) =>
	JSON.parse(readFileSync(leftRecordAt(from, SESSION), "utf8"));

describe("a settle of a whole carry records how its session left", () => {
	it("writes a whole record by what a worker said home, and says it last", async () => {
		const { asked, scratch, from, tree, lines } = await carried();
		saidHome(scratch, arrival());

		const code = await settledRecorded(asked);

		expect(code, "the settle's own code").toBe(0);
		expect(lies(tree), "the tree the carry left is let go").toBe("gone");
		expect(lines.slice(-2)).toEqual([
			{ kind: "settled", session: SESSION, let: 1 },
			{ kind: "record", session: SESSION, to: "tern", whole: true },
		]);
		expect(recordIn(from)).toMatchObject({
			session: SESSION,
			hypha: HYPHA,
			to: "tern",
			went: { files: 0, bytes: 0 },
			trees: { went: 1, left: [] },
			whole: true,
			lacks: [],
		});
	});

	it("takes a landing's word handed in before any said home", async () => {
		const { asked, scratch, from, lines } = await carried();
		saidHome(scratch, arrival({ whole: false, why: "its tree wasn't laid" }));

		await settledRecorded({
			...asked,
			landing: { on: "osprey", arrival: arrival() },
		});

		expect(lines.at(-1)).toEqual({
			kind: "record",
			session: SESSION,
			to: "osprey",
			whole: true,
		});
		expect(recordIn(from).to).toBe("osprey");
	});

	it("settles as it would and records why not whole where no landing's word is here", async () => {
		const { asked, from, lines } = await carried();

		const code = await settledRecorded(asked);

		expect(code).toBe(0);
		expect(lines.at(-1)).toEqual({
			kind: "record",
			session: SESSION,
			whole: false,
			lacks: ["No word of its landing has reached this machine."],
		});
		expect(recordIn(from).whole, "the record kept says not whole").toBe(false);
	});

	it("names in the record what the session laid under the scratch's own handover", async () => {
		const { asked, scratch, lines } = await carried();
		saidHome(scratch, arrival());
		mkdirSync(join(scratch, "handover", "lane-helpers"));
		writeFileSync(join(scratch, "handover", "lane-helpers", "run.sh"), "12345");

		await settledRecorded(asked);

		expect(lines.at(-1)).toEqual({
			kind: "record",
			session: SESSION,
			to: "tern",
			whole: false,
			lacks: [
				"2 entries (5 bytes) lie under its scratch's own handover, which no carry takes: lane-helpers/",
			],
		});
	});

	it("records a tree the settle kept, and that the carry isn't settled", async () => {
		const { asked, scratch, tree, lines } = await carried();
		saidHome(scratch, arrival());
		writeFileSync(join(tree, "since.txt"), "written since the carry\n");

		const code = await settledRecorded(asked);

		expect(code, "the settle keeps the tree").toBe(1);
		const last = lines.at(-1);
		expect(last).toMatchObject({ kind: "record", whole: false });
		const lacks = (last as { lacks?: string[] }).lacks ?? [];
		expect(lacks[0]).toMatch(/^The tree ~\/trees\/app-topic is kept here: /);
		expect(lacks[1]).toMatch(/^Its carry isn't settled here: 1 of session /);
	});

	it("writes no record for a settle asked of one tree", async () => {
		const { asked, scratch, from, tree, lines } = await carried();
		saidHome(scratch, arrival());

		const code = await settledRecorded({ ...asked, tree });

		expect(code).toBe(0);
		expect(
			lines.filter((line) => line.kind === "record"),
			"one tree says nothing of the carry",
		).toEqual([]);
		expect(lies(leftRecordAt(from, SESSION))).toBe("gone");
	});

	it("writes none where no done file names the session", async () => {
		const { asked, from, lines } = await carried();

		const code = await settledRecorded({ ...asked, session: "s-unknown" });

		expect(code).toBe(1);
		expect((lines as SettleLine[]).map((line) => line.kind)).toEqual([
			"failed",
		]);
		expect(lies(leftRecordAt(from, "s-unknown"))).toBe("gone");
	});
});
