/**
 * Where a cloud room's sessions keep the work tool's trees and the
 * folders every session seated on one shares, on a room whose layout
 * the cases tell themselves, so none reads the machine's.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { stateDir } from "../../../../lib/internal/paths.ts";
import type { RoomLayout } from "../../../../lib/internal/room/layout.ts";
import {
	MACHINE_DISK,
	type RoomDisk,
	roomScratches,
	roomShared,
	treesFellHome,
	workDir,
} from "../../../../lib/internal/room/place.ts";
import {
	cutTreeDir,
	treeRecordDir,
} from "../../../../lib/internal/work-records.ts";

/** A room's layout of the cases' own. */
const ATOLL: RoomLayout = {
	root: "/atoll",
	store: "reef.git",
	repositories: [],
};

// PUR3W9, 2 December: on rooms before c60k a lane's home is memory,
// and the trees and unpushed commits it kept there went with it.
describe("workDir", () => {
	const kept = {
		home: process.env.HOME,
		state: process.env.XDG_STATE_HOME,
		named: process.env.PI_WORK_ROOT,
		realm: process.env.MYCELIUM_REALM,
		sandbox: process.env.PI_SANDBOX,
	};
	let home = "";

	// A home of the test's own, its state folder where a room's own
	// session keeps it: never the real one, whose lane id a live lane on
	// a room names its trees by (1OGSE7's round 000005 on #2660, B).
	beforeEach(() => {
		home = mkdtempSync(join(tmpdir(), "work-dir-home-"));
		process.env.HOME = home;
		process.env.XDG_STATE_HOME = join(home, ".local", "state");
		delete process.env.PI_WORK_ROOT;
		delete process.env.MYCELIUM_REALM;
		// A room's own sessions run in the fence, which covers the work folder.
		process.env.PI_SANDBOX = "fence";
	});

	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
		for (const [name, value] of [
			["PI_SANDBOX", kept.sandbox],
			["HOME", kept.home],
			["XDG_STATE_HOME", kept.state],
			["PI_WORK_ROOT", kept.named],
			["MYCELIUM_REALM", kept.realm],
		] as const) {
			if (value === undefined) delete process.env[name];
			else process.env[name] = value;
		}
	});

	/**
	 * A room whose folders all stand, its home on device `home`, with
	 * links at `links`, for the lane whose id is `id`.
	 */
	const room = (
		home: number,
		folders = true,
		links: readonly string[] = [],
		id = "lane-a",
	): RoomDisk => ({
		deviceOf: (path) =>
			path === "/atoll" ? 2064 : path === homedir() ? home : undefined,
		isFolder: (path) =>
			folders &&
			["/atoll", "/atoll/reef.git/objects", "/atoll/trees"].includes(path),
		stands: (path) => links.includes(path),
		laneId: () => id,
	});
	const lane = "/atoll/trees/.pi-work/lane-a";
	/** The work tool's own folder in the test's home. */
	const own = () =>
		join(homedir(), ".local", "state", "pi", "agentic-harness.pi", "work");

	it("keeps the work tool's own on a room's disk when the home lies off it", () => {
		expect(workDir(room(2050), 1001, ATOLL)).toBe(lane);
	});

	it("gives each lane a folder of its own, so no lane is handed another's tree", () => {
		expect(workDir(room(2050, true, [], "lane-b"), 1001, ATOLL)).toBe(
			"/atoll/trees/.pi-work/lane-b",
		);
	});

	it("keeps the lane's id in its home, the same at every ask", () => {
		const disk = { ...room(2050), laneId: MACHINE_DISK.laneId };
		const first = workDir(disk, 1001, ATOLL);

		expect(first).toMatch(/^\/atoll\/trees\/\.pi-work\/[0-9a-f-]{36}$/);
		expect(workDir(disk, 1001, ATOLL), "the same id again").toBe(first);
		expect(
			readFileSync(join(stateDir("work"), "lane-id"), "utf8").trim(),
			"kept beside the records",
		).toBe(first.split("/").at(-1));
		expect(stateDir("work").startsWith(`${home}/`), "in the test's home").toBe(
			true,
		);
	});

	it("keeps it at home when the lane has no id to name its folder by", () => {
		expect(
			workDir({ ...room(2050), laneId: () => undefined }, 1001, ATOLL),
		).toBe(own());
	});

	it("keeps it at home where a link stands for the work folder, the lane's or its trees", () => {
		for (const link of ["/atoll/trees/.pi-work", lane, join(lane, "trees")]) {
			expect(workDir(room(2050, true, [link]), 1001, ATOLL), link).toBe(own());
		}
	});

	it("moves only the trees, leaving their records where the fence lays them read-only", () => {
		process.env.PI_WORK_ROOT = "/named/work";
		expect(cutTreeDir()).toBe(join("/named/work", "trees"));
		expect(treeRecordDir()).toBe(join(own(), "cut"));
	});

	it("keeps it at home where the home is on the room's disk, or off a room", () => {
		expect(
			workDir(room(2064), 1001, ATOLL),
			"c60k's home on the room's disk",
		).toBe(own());
		expect(workDir(room(2050, false), 1001, ATOLL), "no room").toBe(own());
		expect(workDir(room(2050), 0, ATOLL), "root").toBe(own());
	});

	it("keeps them at home for a session no fence of bubblewrap's covers", () => {
		// Landlock only grants, so a machine's grant of the trees folder
		// would reach every lane's trees (round 000008 on #2660, A).
		for (const sandbox of ["strict", "off"]) {
			process.env.PI_SANDBOX = sandbox;
			expect(workDir(room(2050), 1001, ATOLL), sandbox).toBe(own());
			expect(
				treesFellHome({ ...room(2050), laneId: () => undefined }, 1001, ATOLL),
				`${sandbox}: kept home by design`,
			).toBe(false);
		}
		delete process.env.PI_SANDBOX;
		expect(workDir(room(2050), 1001, ATOLL), "none asked").toBe(own());
	});

	it("replaces a torn lane id with a whole one", () => {
		// A full memory home once left an empty id, which named no folder
		// for good (round 000008 on #2660, F10).
		mkdirSync(stateDir("work"), { recursive: true });
		writeFileSync(join(stateDir("work"), "lane-id"), "");
		const id = MACHINE_DISK.laneId();

		expect(id).toMatch(/^[0-9a-f-]{36}$/);
		expect(MACHINE_DISK.laneId(), "kept").toBe(id);
		expect(readdirSync(stateDir("work")), "nothing left beside it").toEqual([
			"lane-id",
		]);
	});

	it.skipIf(process.getuid?.() === 0)(
		"judges a room marker it can't read a folder, so the room stays one",
		() => {
			// Read as no room, every fence would leave the work folder
			// writable (round 000008 on #2660, C).
			const shut = join(home, "shut");
			mkdirSync(join(shut, "inside"), { recursive: true });
			chmodSync(shut, 0o000);
			try {
				expect(
					MACHINE_DISK.isFolder(join(shut, "inside")),
					"a folder inside a shut one still reads as a folder",
				).toBe(true);
			} finally {
				chmodSync(shut, 0o700);
			}
			expect(MACHINE_DISK.isFolder(join(home, "none")), "not there").toBe(
				false,
			);
		},
	);

	it("says the trees fell home only where they belong in the work folder", () => {
		const noId = { ...room(2050), laneId: () => undefined };
		expect(
			treesFellHome(noId, 1001, ATOLL),
			"kept home for want of an id",
		).toBe(true);
		expect(
			treesFellHome(room(2050, true, [lane]), 1001, ATOLL),
			"kept home by a link",
		).toBe(true);
		expect(treesFellHome(room(2050), 1001, ATOLL), "in the work folder").toBe(
			false,
		);
		expect(treesFellHome(room(2064), 1001, ATOLL), "c60k, home by design").toBe(
			false,
		);
		expect(treesFellHome(noId, 0, ATOLL), "root").toBe(false);
		process.env.PI_WORK_ROOT = "/named/work";
		expect(treesFellHome(noId, 1001, ATOLL), "a folder the machine named").toBe(
			false,
		);
	});

	// Read as no room, its trees would be granted from home on a room
	// whose work folder they belong in (round 000008 on #2660, C).
	it("fails closed where the disk can't say whose the home is", () => {
		const unread = { ...room(2050), deviceOf: () => undefined };

		expect(workDir(unread, 1001, ATOLL), "cut at home").toBe(own());
		expect(treesFellHome(unread, 1001, ATOLL), "and granted none").toBe(true);
	});

	// Before c60k a room's trees folder was root's, and every cut in a
	// work folder the worker couldn't make failed (round 000008, F15).
	it("keeps them at home, granted, where the worker can't make its work folder", () => {
		const made: string[] = [];
		const shut = {
			...room(2050),
			makesIn: (folder: string) => {
				made.push(folder);
				return false;
			},
		};

		expect(workDir(shut, 1001, ATOLL)).toBe(own());
		expect(treesFellHome(shut, 1001, ATOLL), "home by design").toBe(false);
		expect(made, "asked where the work folder goes").toContain("/atoll/trees");
		expect(
			workDir({ ...room(2050), makesIn: () => true }, 1001, ATOLL),
			"made where it may be",
		).toBe(lane);
	});

	it("keeps apart where a folder of its own is named", () => {
		process.env.PI_WORK_ROOT = "/named/work";
		expect(workDir(room(2050), 1001, ATOLL), "named first").toBe("/named/work");
		delete process.env.PI_WORK_ROOT;
		process.env.XDG_STATE_HOME = "/a/test/of/its/own";
		expect(workDir(room(2050), 1001, ATOLL), "a state folder of its own").toBe(
			join("/a/test/of/its/own", "pi", "agentic-harness.pi", "work"),
		);
	});
});

describe("where a room's node keeps every hypha's scratch", () => {
	const SCRATCHES = "/atoll/node/cache/pi/agentic-harness.pi/quest-workspace";

	const MARKS = [ATOLL.root, "/atoll/reef.git/objects", "/atoll/trees"];

	// Whether the store stands is not asked: the folders above it lie in
	// ground a fenced command writes, and one moved aside would have the
	// next run read the machine as no room and keep nothing.
	it("is the cache's own workspaces in the node's cache under the room's root, standing or not", () => {
		expect(
			roomScratches({ isFolder: (path) => MARKS.includes(path) }, ATOLL),
		).toBe(SCRATCHES);
	});

	it.each(MARKS)("is nothing on a disk without %s", (missing) => {
		expect(
			roomScratches({ isFolder: (path) => path !== missing }, ATOLL),
		).toBeUndefined();
	});

	it("is nothing by the suite's own layout, on the machine's own disk", () => {
		expect(roomScratches()).toBeUndefined();
	});
});

describe("the folders a room's sessions share", () => {
	const STORE = "/atoll/reef.git/objects";
	const TREES = "/atoll/trees";

	it("are its trees folder, its bare repository and where its arrivals make trees and put a returning session's earlier one aside, on a disk that holds both", () => {
		expect(
			roomShared(
				{ isFolder: (path) => [ATOLL.root, STORE, TREES].includes(path) },
				ATOLL,
			),
		).toEqual({
			trees: TREES,
			store: "/atoll/reef.git",
			making: "/atoll/trees/.pi-work/.arriving",
			aside: "/atoll/trees/.pi-work/.returned",
		});
	});

	// The root too: one reached by a link is no folder, and a fenced
	// command that could swap it would move what every fence keeps.
	it.each([ATOLL.root, STORE, TREES])(
		"are none on a disk without %s",
		(missing) => {
			expect(
				roomShared({ isFolder: (path) => path !== missing }, ATOLL),
			).toBeUndefined();
		},
	);
});
