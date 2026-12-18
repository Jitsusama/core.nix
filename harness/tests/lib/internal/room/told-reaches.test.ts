/**
 * A layout a config tells reaches what decides by it with nothing
 * handed in: the folder every fence on a room keeps, the folders its
 * sessions share, where a tree is confined, the folder a start names
 * for a lane, and the repositories pi's git accepts. Each is asked as
 * the package asks it, leaving the layout unsaid, under a home folder
 * whose own config tells one.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	folderFor,
	roomFolderFor,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import { roomLaneFor } from "../../../../lib/internal/room/lane.ts";
import {
	roomConfinement,
	roomShared,
	roomWorkFolder,
	treesFellHome,
	workDir,
} from "../../../../lib/internal/room/place.ts";
import { gitRun } from "../../../../lib/internal/sandbox/tree-git.ts";
import { ownConfigPath } from "../../../../lib/internal/workplace/own-config.ts";
import { freshRepo, git } from "../../../support/git-fixture.ts";

describe("a layout a machine's config tells, with none handed in", () => {
	const kept = {
		HOME: process.env.HOME,
		XDG_STATE_HOME: process.env.XDG_STATE_HOME,
		PI_SANDBOX: process.env.PI_SANDBOX,
		PI_WORK_ROOT: process.env.PI_WORK_ROOT,
		MYCELIUM_REALM: process.env.MYCELIUM_REALM,
	};
	let home: string;
	let root: string;

	beforeAll(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), "told-layout-home-")));
		root = join(home, "atoll");
		const config = ownConfigPath(home);
		mkdirSync(dirname(config), { recursive: true });
		const room = { root, store: "reef.git", repositories: ["holm"] };
		writeFileSync(
			config,
			JSON.stringify({ version: 1, sections: { workplace: { room } } }),
		);
		process.env.HOME = home;
		// A room's own session: its state in its own home, in the fence
		// that covers the work folder, with no folder named for its trees.
		process.env.XDG_STATE_HOME = join(home, ".local", "state");
		process.env.PI_SANDBOX = "fence";
		delete process.env.PI_WORK_ROOT;
		delete process.env.MYCELIUM_REALM;
	});

	afterAll(() => {
		for (const [name, value] of Object.entries(kept)) {
			if (value === undefined) delete process.env[name];
			else process.env[name] = value;
		}
		rmSync(home, { recursive: true, force: true });
	});

	/** A disk on which only the told room's root and two marks are folders. */
	const told = {
		isFolder: (path: string) =>
			[root, join(root, "reef.git", "objects"), join(root, "trees")].includes(
				path,
			),
	};

	it("is the room whose work folder every fence keeps", () => {
		expect(roomWorkFolder(told)).toBe(join(root, "trees", ".pi-work"));
	});

	it("is the room whose folders its sessions share", () => {
		expect(roomShared(told)).toEqual({
			trees: join(root, "trees"),
			store: join(root, "reef.git"),
			making: join(root, "trees", ".pi-work", ".arriving"),
			aside: join(root, "trees", ".pi-work", ".returned"),
		});
	});

	it("confines a tree in its work folder to its trees, and no other path", () => {
		expect(roomConfinement(join(root, "trees", ".pi-work", "lane", "t"))).toBe(
			join(root, "trees"),
		);
		expect(roomConfinement(join(root, "trees", "lane"))).toBeUndefined();
	});

	it("is where a lane's trees go when its home lies off the room's disk", () => {
		const disk = {
			...told,
			deviceOf: (path: string) =>
				path === root ? 2064 : path === home ? 2050 : undefined,
			stands: () => false,
			laneId: () => "lane-a",
		};
		expect(workDir(disk, 1001)).toBe(join(root, "trees", ".pi-work", "lane-a"));
		expect(
			treesFellHome({ ...disk, laneId: () => undefined }, 1001),
			"and they fell home for want of an id",
		).toBe(true);
	});

	it("is where a start names a lane's own folder", () => {
		expect(roomLaneFor("", "")).toBe(join(root, "trees", "lane"));
	});

	it("is where a start names a repository's checkout, and a folder of the room's as it is", () => {
		const checkout = join(root, "src", "skiff");
		expect(
			roomFolderFor(join(home, "src", "skiff"), home, () => undefined),
		).toBe(checkout);
		expect(folderFor(checkout, "/home/someone", false)).toBe(checkout);
	});

	it("is where pi's git accepts a repository under a fence, in a folder it tells", async () => {
		mkdirSync(join(root, "reef.git", "objects"), { recursive: true });
		const repository = join(root, "holm", "skiff");
		mkdirSync(dirname(repository), { recursive: true });
		renameSync(await freshRepo(), repository);
		const rules = {
			home,
			fenced: true,
			trees: join(home, ".local", "state", "work", "trees"),
		};
		const lane = join(root, "trees", "lane", "src");
		mkdirSync(dirname(lane), { recursive: true });
		await git(repository, "worktree", "add", "-q", "--detach", lane);
		expect(
			"refused" in gitRun(repository, ["status"], rules),
			"a repository in the told folder is run in",
		).toBe(false);
		expect(
			"refused" in gitRun(lane, ["status"], rules),
			"and so is a tree of it under the room's trees",
		).toBe(false);
		rmSync(join(root, "reef.git"), { recursive: true });
		expect(
			"refused" in gitRun(repository, ["status"], rules),
			"the repository is refused once the told mark is gone",
		).toBe(true);
		expect(
			"refused" in gitRun(lane, ["status"], rules),
			"and its tree with it",
		).toBe(true);
	});
});
