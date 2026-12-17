/**
 * The folder a spawn made for a session going at that session's end
 * for good, and at the settle of its carry: only a session asked to
 * end for good takes it, so a park, a reload and a quit by hand leave
 * it, and each keeps its capture in the record of the hypha the
 * folder was made for.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	laneAtSettle,
	laneEndsWithSession,
} from "../../../../extensions/quest-workflow/sessions/lane-ends.ts";
import {
	elseStoodIn,
	type MachineReads,
} from "../../../../extensions/quest-workflow/verbs/tree-stood-in.ts";
import {
	laneMadeFor,
	roomLaneFor,
} from "../../../../lib/internal/room/lane.ts";
import type { LaneGoing } from "../../../../lib/internal/room/lane-goes.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { endsForGood } from "../../../../lib/internal/session/ended-for-good.ts";
import {
	exec,
	folder,
	removeAll,
} from "../../../lib/internal/carry/support/machines.ts";

const made: string[] = [];
const backs: (() => void)[] = [];
afterEach(() => {
	for (const back of backs.splice(0)) back();
	removeAll(made);
});

/** Whether anything lies at `path`, said so a failed expect names which. */
const lies = (path: string) => (existsSync(path) ? "there" : "gone");

const SESSION = "01a28593-3178-728d-8d7b-8dfb74670931";
const HYPHA = "QEST-20261217-MMPFVF";

/** A room with the lane a spawn made for SESSION, and its hypha's record under a root of records. */
function room() {
	const layout = { ...ROOM_BEFORE, root: folder(made, "room") };
	const trees = join(layout.root, "trees");
	mkdirSync(trees);
	const lane = roomLaneFor(HYPHA, SESSION, layout);
	mkdirSync(lane);
	writeFileSync(join(lane, "notes.md"), "only here\n");
	const questsRoot = folder(made, "quests");
	const record = join(questsRoot, HYPHA);
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const lines: string[] = [];
	const over: Partial<LaneGoing> = {
		exec,
		trees,
		made: (one) => laneMadeFor(one, SESSION, layout),
		machine: "kestrel",
		standsIn: async () => undefined,
		held: () => [],
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
	};
	return { layout, trees, lane, questsRoot, record, lines, over };
}

/** Notes that SESSION ends for good, taken back once the case is over. */
function asked(how = "it ended itself with mesh_end"): () => void {
	const back = endsForGood(SESSION, how);
	backs.push(back);
	return back;
}

describe("a session's lane as the session shuts down", () => {
	it("goes where the session was asked to end for good, its capture in the record it has loaded", async () => {
		const at = room();
		asked();

		const went = await laneEndsWithSession(
			{ session: SESSION, cwd: at.lane, record: at.record, questsRoot: "" },
			at.over,
		);

		const capture = join(at.record, "attachments", "lanes", basename(at.lane));
		expect(went).toEqual({ kind: "went", capture });
		expect(lies(at.lane)).toBe("gone");
		expect(
			Buffer.from(
				readFileSync(join(capture, "0001-001.b64"), "utf8"),
				"base64",
			).toString(),
		).toBe("only here\n");
		expect(at.lines[0]).toContain("it ended itself with mesh_end");
	});

	it("keeps its capture in the record of the hypha it was made for, where the session has none loaded", async () => {
		const at = room();
		asked();

		const went = await laneEndsWithSession(
			{
				session: SESSION,
				cwd: at.lane,
				record: undefined,
				questsRoot: at.questsRoot,
			},
			at.over,
		);

		expect(went).toMatchObject({ kind: "went" });
		expect(
			lies(join(at.record, "attachments", "lanes", basename(at.lane))),
		).toBe("there");
	});

	it("stays where the session only parks, reloads or is quit by hand: none is asked to end for good", async () => {
		const at = room();

		const went = await laneEndsWithSession(
			{ session: SESSION, cwd: at.lane, record: at.record, questsRoot: "" },
			at.over,
		);

		expect(went).toBeUndefined();
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
		expect(at.lines).toEqual([]);
	});

	it("stays where the close that would have ended it failed", async () => {
		const at = room();
		asked()();

		const went = await laneEndsWithSession(
			{ session: SESSION, cwd: at.lane, record: at.record, questsRoot: "" },
			at.over,
		);

		expect(went).toBeUndefined();
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});

	it("stays, and never throws, where taking it fails", async () => {
		const at = room();
		asked();

		const went = await laneEndsWithSession(
			{ session: SESSION, cwd: at.lane, record: at.record, questsRoot: "" },
			{
				...at.over,
				standsIn: async () => {
					throw new Error("the machine couldn't be read");
				},
			},
		);

		expect(went).toMatchObject({ kind: "stays" });
		expect(went?.kind === "stays" && went.why).toContain(
			"the machine couldn't be read",
		);
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});

	it("leaves the folder of a session that began in none a spawn made", async () => {
		const at = room();
		const home = folder(made, "home");
		asked();

		const went = await laneEndsWithSession(
			{ session: SESSION, cwd: home, record: at.record, questsRoot: "" },
			at.over,
		);

		expect(went).toEqual({ kind: "none" });
		expect(lies(home)).toBe("there");
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});
});

describe("a carried session's lane at the settle of its carry", () => {
	it("goes, its capture in the record of the hypha it was carried for, and says so as a line", async () => {
		const at = room();
		const lane = laneAtSettle(async () => at.questsRoot, at.over);

		const line = await lane({
			folder: at.lane,
			session: SESSION,
			quest: HYPHA,
		});

		expect(line).toEqual({
			kind: "lane",
			path: at.lane,
			did: "let go",
			capture: join(at.record, "attachments", "lanes", basename(at.lane)),
		});
		expect(lies(at.lane)).toBe("gone");
		expect(at.lines[0]).toContain("it was carried to another machine");
	});

	it("stays, said with why, where a living session stands in it", async () => {
		const at = room();
		const lane = laneAtSettle(async () => at.questsRoot, {
			...at.over,
			standsIn: async () => "session sess-2 stands in it",
		});

		const line = await lane({
			folder: at.lane,
			session: SESSION,
			quest: HYPHA,
		});

		expect(line).toEqual({
			kind: "lane",
			path: at.lane,
			did: "stays",
			why: "session sess-2 stands in it",
		});
		expect(lies(join(at.lane, "notes.md"))).toBe("there");
	});

	it("says nothing of a folder no spawn made for the session", async () => {
		const at = room();
		const home = folder(made, "home");
		const lane = laneAtSettle(async () => at.questsRoot, at.over);

		expect(
			await lane({ folder: home, session: SESSION, quest: HYPHA }),
		).toBeUndefined();
		expect(lies(home)).toBe("there");
	});
});

describe("who else stands within a folder its asker stands in", () => {
	const TREE = "/room/trees/mmpfvf-1217195545-74670931";

	/** An error as the kernel's reads throw it for what isn't there. */
	const gone = () => Object.assign(new Error("ENOENT"), { code: "ENOENT" });

	/** A machine with no records and no rosters, whose mesh shows `present`, read from a pid namespace of its own. */
	function machine(
		present: readonly { session: string; cwd: string }[],
	): MachineReads {
		return {
			registries: [],
			unlisted: undefined,
			rosters: [],
			present: async () => present,
			readdir: async () => {
				throw gone();
			},
			readFile: async () => {
				throw gone();
			},
			readlink: async (path) => {
				if (path === "/proc/self/ns/pid") return "pid:[4026532000]";
				throw gone();
			},
			now: () => Date.parse("2026-12-17T20:00:00Z"),
			booted: () => undefined,
		};
	}

	it("names the asker as any session where nobody is passed over", async () => {
		const reads = machine([{ session: "sess-self", cwd: TREE }]);

		expect(await elseStoodIn(TREE, reads)).toMatchObject({ live: true });
	});

	it("passes over the asker, so only what can't be seen of the processes is said", async () => {
		const reads = machine([{ session: "sess-self", cwd: TREE }]);

		expect(
			await elseStoodIn(TREE, reads, undefined, "sess-self"),
		).toMatchObject({ live: false, unseen: true });
	});

	it("still names another session that stands there", async () => {
		const reads = machine([
			{ session: "sess-self", cwd: TREE },
			{ session: "sess-other", cwd: `${TREE}/src` },
		]);

		const said = await elseStoodIn(TREE, reads, undefined, "sess-self");

		expect(said).toMatchObject({ live: true });
		expect(said?.why).toContain("session sess-other");
		expect(said?.why).not.toContain("sess-self");
	});
});
