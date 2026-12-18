/**
 * What the agent fence lays in a git folder a machine keeps: its top
 * read-only with what git writes bound back, each worktree's links
 * read-only with its folder pinned, what is made first so a bind can
 * hold it, and what pi's own file tools are refused there.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type FencePlace,
	fenceArgs,
} from "../../../../lib/internal/fence/fence.ts";
import {
	keptGitArgs,
	keptGitRefusesWrite,
	MOST_WORKTREES,
	worktreesMadeFirst,
} from "../../../../lib/internal/fence/fence-kept-git.ts";
import { mountsOf } from "../../../../lib/internal/fence/fence-pins.ts";
import { diskOf } from "./support/disk-of.ts";
import { madeHome } from "./support/fenced-home.ts";

const STORE = "/srv/store.git";
const TREES = `${STORE}/worktrees`;

/** A store with a finished worktree, one git didn't finish, and what a commit writes. */
const disk = diskOf([
	"/home/someone/",
	`${STORE}/config`,
	`${STORE}/HEAD`,
	`${STORE}/packed-refs`,
	`${STORE}/hooks/`,
	`${STORE}/objects/`,
	`${STORE}/refs/`,
	`${STORE}/logs/`,
	`${TREES}/mine/commondir`,
	`${TREES}/mine/gitdir`,
	`${TREES}/mine/config.worktree`,
	`${TREES}/mine/HEAD`,
	`${TREES}/mine/logs/`,
	`${TREES}/bare/commondir`,
	`${TREES}/bare/gitdir`,
	`${TREES}/begun/HEAD`,
]);

/** The mounts of `args`, each as its option and where it lands. */
const laid = (args: readonly string[]) =>
	mountsOf(args).map((mount) => `${mount.option} ${mount.to}`);

describe("what the fence lays in a kept git folder", () => {
	const args = keptGitArgs([STORE], disk, ["--bind", "/", "/"]);

	it("binds its top read-only first, so no new name is made in it", () => {
		expect(laid(args)[0]).toBe(`--ro-bind ${STORE}`);
	});

	it("binds back writable what a commit and a fetch write, and its worktrees", () => {
		expect(laid(args).slice(1, 5)).toEqual([
			`--bind ${STORE}/objects`,
			`--bind ${STORE}/refs`,
			`--bind ${STORE}/logs`,
			`--bind ${TREES}`,
		]);
	});

	// A mount can't be moved; a folder above one can, taking its binds
	// with it and leaving the name free for a git folder of the command's.
	it.each(["mine", "bare"])(
		"pins the finished worktree %s before its links, so no command moves it aside",
		(name) => {
			const pin = laid(args).indexOf(`--bind ${TREES}/${name}`);
			expect(pin).toBeGreaterThan(laid(args).indexOf(`--bind ${TREES}`));
			expect(laid(args)[pin + 1]).toBe(`--ro-bind ${TREES}/${name}/commondir`);
		},
	);

	it.each(["HEAD", "packed-refs", "config", "hooks"])(
		"binds nothing back over its %s",
		(name) => {
			expect(laid(args)).not.toContain(`--bind ${STORE}/${name}`);
		},
	);

	it("binds what sends each finished worktree's git elsewhere read-only", () => {
		expect(laid(args)).toEqual(
			expect.arrayContaining([
				`--ro-bind ${TREES}/mine/commondir`,
				`--ro-bind ${TREES}/mine/gitdir`,
				`--ro-bind ${TREES}/mine/config.worktree`,
				`--ro-bind ${TREES}/bare/commondir`,
				`--ro-bind ${TREES}/bare/gitdir`,
			]),
		);
	});

	it("leaves the rest of a finished worktree's git folder as it was", () => {
		const within = laid(args).filter((mount) =>
			mount.includes(`${TREES}/mine/`),
		);
		expect(within).toHaveLength(3);
	});

	it("binds no worktree's link that isn't there, which bubblewrap refuses", () => {
		expect(laid(args)).not.toContain(`--ro-bind ${TREES}/bare/config.worktree`);
	});

	it("binds a worktree's git folder git didn't finish read-only whole", () => {
		expect(laid(args)).toContain(`--ro-bind ${TREES}/begun`);
	});

	it("binds one whose link is a link read-only whole, since none binds over it", () => {
		const odd = diskOf(
			[`${STORE}/config`, `${TREES}/odd/commondir`, `${TREES}/odd/HEAD`],
			[`${TREES}/odd/gitdir`],
		);
		expect(laid(keptGitArgs([STORE], odd, []))).toEqual([
			`--ro-bind ${STORE}`,
			`--bind ${TREES}`,
			`--ro-bind ${TREES}/odd`,
		]);
	});

	it("lays nothing for a git folder that isn't there", () => {
		expect(keptGitArgs(["/srv/absent.git"], disk, [])).toEqual([]);
	});

	it("leaves one an earlier mount closes as that keeps it, which is no wider", () => {
		const closed = ["--bind", "/", "/", "--ro-bind", "/srv", "/srv"];
		expect(keptGitArgs([STORE], disk, closed)).toEqual([]);
	});

	// A repository home's layer closes the top and binds `worktrees` back
	// where the machine grants it: the links in it are then a command's.
	it("keeps the links of one an earlier mount closed with its worktrees open", () => {
		const granted = ["--ro-bind", STORE, STORE, "--bind", TREES, TREES];
		expect(laid(keptGitArgs([STORE], disk, granted))).toEqual([
			`--bind ${TREES}/mine`,
			`--ro-bind ${TREES}/mine/commondir`,
			`--ro-bind ${TREES}/mine/gitdir`,
			`--ro-bind ${TREES}/mine/config.worktree`,
			`--bind ${TREES}/bare`,
			`--ro-bind ${TREES}/bare/commondir`,
			`--ro-bind ${TREES}/bare/gitdir`,
			`--ro-bind ${TREES}/begun`,
		]);
	});

	it("keeps the links of the one worktree an earlier mount opened, and opens no other", () => {
		const one = [
			"--ro-bind",
			STORE,
			STORE,
			"--bind",
			`${TREES}/mine`,
			`${TREES}/mine`,
		];
		expect(laid(keptGitArgs([STORE], disk, one))).toEqual([
			`--bind ${TREES}/mine`,
			`--ro-bind ${TREES}/mine/commondir`,
			`--ro-bind ${TREES}/mine/gitdir`,
			`--ro-bind ${TREES}/mine/config.worktree`,
		]);
	});

	describe("with more worktrees than bubblewrap's arguments have room for", () => {
		const many = diskOf([
			`${STORE}/objects/`,
			...Array.from({ length: MOST_WORKTREES + 1 }, (_, at) => [
				`${TREES}/tree-${at}/commondir`,
				`${TREES}/tree-${at}/gitdir`,
			]).flat(),
		]);

		it("leaves its worktrees read-only with the top, binding none of them", () => {
			expect(laid(keptGitArgs([STORE], many, []))).toEqual([
				`--ro-bind ${STORE}`,
				`--bind ${STORE}/objects`,
			]);
		});

		it("closes the worktrees an earlier mount opened, whole", () => {
			const granted = ["--ro-bind", STORE, STORE, "--bind", TREES, TREES];
			expect(laid(keptGitArgs([STORE], many, granted))).toEqual([
				`--ro-bind ${TREES}`,
			]);
		});
	});

	it("lays one a writable bind opened again after it was closed", () => {
		const opened = ["--ro-bind", "/srv", "/srv", "--bind", STORE, STORE];
		expect(laid(keptGitArgs([STORE], disk, opened))[0]).toBe(
			`--ro-bind ${STORE}`,
		);
	});
});

describe("a kept git folder, in the whole fence", () => {
	const place: FencePlace = {
		home: "/home/someone",
		runtimeDir: "/run/user/1000",
		hidden: [],
		tempCaches: [],
		compileRoots: [],
		keeps: { gitFolders: [STORE], files: [], folders: [] },
	};
	const mounts = mountsOf(fenceArgs(place, disk));
	const at = (option: string, path: string) =>
		mounts.findIndex((mount) => mount.option === option && mount.to === path);

	it("binds each worktree's pin once, and nothing over its links after", () => {
		const own = `${TREES}/mine`;
		const binds = mounts.filter((mount) => mount.to === own);
		expect(binds.map((mount) => mount.option)).toEqual(["--bind"]);
		expect(at("--bind", own)).toBeLessThan(at("--ro-bind", `${own}/commondir`));
	});

	it("pins the folder above the store, though the store is no longer a pin", () => {
		expect(at("--bind", "/srv")).toBeGreaterThan(-1);
		expect(at("--bind", "/srv")).toBeLessThan(at("--ro-bind", STORE));
		expect(at("--bind", STORE)).toBe(-1);
	});

	it("lays the store's settings after its top, and nothing writable over them", () => {
		const config = at("--ro-bind", `${STORE}/config`);
		expect(config).toBeGreaterThan(at("--ro-bind", STORE));
		const after = mounts
			.slice(config)
			.filter(({ option }) => option === "--bind");
		expect(after.map((mount) => mount.to)).not.toContain(STORE);
	});
});

describe("what is made first in a kept git folder", () => {
	let store: string;
	const own = (name: string) => join(store, "worktrees", name);

	beforeEach(() => {
		store = join(madeHome("kept-git-"), "store.git");
		mkdirSync(own("mine"), { recursive: true });
		writeFileSync(join(own("mine"), "commondir"), "../..\n");
		writeFileSync(join(own("mine"), "gitdir"), "/srv/trees/mine/.git\n");
		mkdirSync(own("begun"));
	});
	afterEach(() => rmSync(join(store, ".."), { recursive: true, force: true }));

	it("makes a finished worktree's settings empty, which read to git as none", () => {
		worktreesMadeFirst(store);
		expect(readFileSync(join(own("mine"), "config.worktree"), "utf8")).toBe("");
	});

	it("makes none in a folder git didn't finish, which is bound whole", () => {
		worktreesMadeFirst(store);
		expect(readdirSync(own("begun"))).toEqual([]);
	});

	it("leaves a worktree's settings that are there as they were", () => {
		writeFileSync(join(own("mine"), "config.worktree"), "[core]\n");
		worktreesMadeFirst(store);
		expect(readFileSync(join(own("mine"), "config.worktree"), "utf8")).toBe(
			"[core]\n",
		);
	});

	it("makes the folders git makes in the top at need, which is read-only inside", () => {
		rmSync(join(store, "worktrees"), { recursive: true });
		worktreesMadeFirst(store);
		expect(readdirSync(store).sort()).toEqual(["logs", "worktrees"]);
	});

	it("makes nothing through a worktrees folder that is a link", () => {
		const elsewhere = join(store, "..", "elsewhere");
		mkdirSync(join(elsewhere, "theirs"), { recursive: true });
		writeFileSync(join(elsewhere, "theirs", "commondir"), "../..\n");
		writeFileSync(join(elsewhere, "theirs", "gitdir"), "/srv/x/.git\n");
		rmSync(join(store, "worktrees"), { recursive: true });
		symlinkSync(elsewhere, join(store, "worktrees"));
		worktreesMadeFirst(store);
		expect(readdirSync(join(elsewhere, "theirs")).sort()).toEqual([
			"commondir",
			"gitdir",
		]);
	});
});

describe("what pi's own file tools are refused in a kept git folder", () => {
	it.each([
		STORE,
		`${STORE}/commondir`,
		`${STORE}/gitdir`,
		`${STORE}/HEAD`,
		`${STORE}/packed-refs.lock`,
		`${STORE}/modules/sub/config`,
		`${STORE}/lfs/objects/ab`,
		`${STORE}/rr-cache/ab/preimage`,
		`${STORE}/reftable/tables.list`,
		`${TREES}/mine/commondir`,
		`${TREES}/mine/gitdir`,
		`${TREES}/mine/config.worktree`,
		`${TREES}/not-yet/commondir`,
	])("refuses a write to %s", (path) => {
		expect(keptGitRefusesWrite(path, STORE), `refused at ${path}`).toBe(true);
	});

	it.each([
		`${STORE}/objects/ab/cdef`,
		`${STORE}/refs/heads/main`,
		`${STORE}/logs/HEAD`,
		`${TREES}/mine/HEAD`,
		`${TREES}/mine/index.lock`,
		`${TREES}/mine/logs/commondir`,
		"/srv/store.git.aside/commondir",
		"/srv/trees/a-tree/file",
	])("lets a write to %s through", (path) => {
		expect(keptGitRefusesWrite(path, STORE), `refused at ${path}`).toBe(false);
	});
});
