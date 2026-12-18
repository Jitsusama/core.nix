/**
 * What a machine's file keeps, as the agent fence lays it: a kept git
 * folder's settings, hooks and `info`, each kept file and each folder
 * kept whole bound read-only, last of what is bound, with the folders
 * above them pinned; a kept git folder's top read-only with what a
 * commit writes bound back; the same paths, and all a kept folder
 * holds, refused to pi's own file tools, there yet or not; and what
 * real git does in a kept store through a real bubblewrap, each thing
 * it is refused among it.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	type FencePlace,
	fenceArgs,
	fenceRefusesWrite,
} from "../../../../lib/internal/fence/fence.ts";
import { madeFirst } from "../../../../lib/internal/fence/fence-machine-keeps.ts";
import { mountsOf } from "../../../../lib/internal/fence/fence-pins.ts";
import { diskOf } from "./support/disk-of.ts";
import { madeHome, ranFenced } from "./support/fenced-home.ts";
import { asGit, type KeptStore, laidStore } from "./support/kept-store.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

const HOME = "/home/someone";
const STORE = "/srv/store.git";
const SETTINGS = "/srv/trees/.settings/gitconfig";
const VIEWS = "/srv/tideline/views";

/**
 * A store with all its code, what a commit writes, a settings file
 * beside trees, and a folder of views with one in it.
 */
const disk = diskOf([
	`${HOME}/`,
	`${STORE}/config`,
	`${STORE}/config.worktree`,
	`${STORE}/hooks/`,
	`${STORE}/info/`,
	`${STORE}/objects/`,
	`${STORE}/refs/`,
	`${STORE}/logs/`,
	`${STORE}/HEAD`,
	SETTINGS,
	"/srv/trees/a-tree/",
	`${VIEWS}/current/asked.txt`,
	"/srv/tideline/other",
]);

const place: FencePlace = {
	home: HOME,
	runtimeDir: "/run/user/1000",
	hidden: [],
	tempCaches: [],
	compileRoots: [],
	keeps: { gitFolders: [STORE], files: [SETTINGS], folders: [VIEWS] },
};

/** The mounts of `args` that land at `path`, by their option. */
const laidAt = (args: readonly string[], path: string) =>
	mountsOf(args)
		.filter((mount) => mount.to === path)
		.map((mount) => mount.option);

describe("what a machine keeps, in the fence's mounts", () => {
	const args = fenceArgs(place, disk);

	it.each([
		`${STORE}/config`,
		`${STORE}/config.worktree`,
		`${STORE}/hooks`,
		`${STORE}/info`,
		SETTINGS,
	])("binds %s read-only over itself", (kept) => {
		const at = mountsOf(args).filter((mount) => mount.to === kept);
		expect(at.map((mount) => mount.option)).toEqual(["--ro-bind"]);
		expect(at[0]?.from).toBe(kept);
	});

	it.each(["objects", "refs", "logs"])(
		"binds the store's %s back writable, so a commit still writes it",
		(name) => {
			expect(laidAt(args, `${STORE}/${name}`)).toEqual(["--bind"]);
		},
	);

	it("binds the store's top read-only, and nothing back over its HEAD", () => {
		expect(laidAt(args, STORE)).toEqual(["--ro-bind"]);
		expect(laidAt(args, `${STORE}/HEAD`)).toEqual([]);
	});

	it("never binds the trees' folder read-only whole", () => {
		for (const folder of ["/srv/trees", "/srv/trees/.settings"]) {
			expect(laidAt(args, folder)).not.toContain("--ro-bind");
		}
	});

	// A mount can't be moved; a folder above one can, taking the bind
	// with it and leaving the name free for a folder of the command's.
	it.each(["/srv/trees/.settings", "/srv/trees", "/srv"])(
		"pins %s, a folder above one, so no command moves it aside",
		(folder) => {
			expect(laidAt(args, folder)).toEqual(["--bind"]);
		},
	);

	it("lays each pin before the bind it holds", () => {
		const mounts = mountsOf(args);
		const at = (path: string) => mounts.findIndex((mount) => mount.to === path);
		expect(at(STORE)).toBeLessThan(at(`${STORE}/hooks`));
		expect(at("/srv/trees/.settings")).toBeLessThan(at(SETTINGS));
	});

	it("binds only what is there, since bubblewrap refuses a path that isn't", () => {
		const bare = diskOf([`${HOME}/`, `${STORE}/config`, `${STORE}/objects/`]);
		const laid = mountsOf(fenceArgs(place, bare)).map((mount) => mount.to);
		expect(laid).toContain(`${STORE}/config`);
		expect(laid).not.toContain(`${STORE}/hooks`);
		expect(laid).not.toContain(SETTINGS);
	});

	it("binds over no link, which bubblewrap would follow", () => {
		const linked = diskOf(
			[`${HOME}/`, `${STORE}/config`, SETTINGS],
			[`${STORE}/hooks`],
		);
		const laid = mountsOf(fenceArgs(place, linked)).map((mount) => mount.to);
		expect(laid).not.toContain(`${STORE}/hooks`);
	});

	it("lays them after a writable bind that holds them, which would open them again", () => {
		const own = "/srv/trees/a-tree";
		const held = {
			...place,
			keeps: { gitFolders: [], files: [`${own}/kept`], folders: [] },
		};
		const on = diskOf([`${HOME}/`, `${own}/kept`]);
		const scratch = { root: "/srv/trees", own };
		const mounts = mountsOf(fenceArgs({ ...held, scratch }, on));
		const last = (path: string) =>
			mounts.map((mount) => mount.to).lastIndexOf(path);
		expect(last(`${own}/kept`)).toBeGreaterThan(last(own));
	});

	it("keeps nothing where the machine names nothing", () => {
		const none = {
			...place,
			keeps: { gitFolders: [], files: [], folders: [] },
		};
		const laid = mountsOf(fenceArgs(none, disk)).map((mount) => mount.to);
		expect(laid.filter((to) => to?.startsWith("/srv"))).toEqual([]);
	});
});

describe("a folder a machine keeps whole, in the fence's mounts", () => {
	const args = fenceArgs(place, disk);

	it("is bound read-only over itself, and nothing in it apart", () => {
		const at = mountsOf(args).filter((mount) => mount.to === VIEWS);
		expect(at.map((mount) => mount.option)).toEqual(["--ro-bind"]);
		expect(at[0]?.from).toBe(VIEWS);
		expect(laidAt(args, `${VIEWS}/current`)).toEqual([]);
	});

	it.each(["/srv/tideline", "/srv"])(
		"has %s, a folder above it, pinned so no command moves it aside",
		(folder) => {
			expect(laidAt(args, folder)).toEqual(["--bind"]);
		},
	);

	it("is bound only where it is there, and never over a link", () => {
		const absent = diskOf([`${HOME}/`, "/srv/tideline/other"]);
		const linked = diskOf([`${HOME}/`, "/srv/tideline/other"], [VIEWS]);
		for (const on of [absent, linked]) {
			const laid = mountsOf(fenceArgs(place, on)).map((mount) => mount.to);
			expect(laid).not.toContain(VIEWS);
		}
	});

	it("is laid after a writable bind inside it, which would open it again", () => {
		const own = `${VIEWS}/a-session`;
		const on = diskOf([`${HOME}/`, `${own}/`]);
		const scratch = { root: VIEWS, own };
		const mounts = mountsOf(fenceArgs({ ...place, scratch }, on));
		const last = (path: string) =>
			mounts.map((mount) => mount.to).lastIndexOf(path);
		expect(mounts[last(VIEWS)]?.option).toBe("--ro-bind");
		expect(last(VIEWS)).toBeGreaterThan(last(own));
	});

	// A pin is a writable bind: one laid in a kept folder after it, for a
	// kept file there, would open the folder it binds.
	it("has no writable bind laid inside it once it is bound", () => {
		const inside = `${VIEWS}/current/asked.txt`;
		for (const files of [[inside], []]) {
			const keeps = { gitFolders: [], files, folders: [VIEWS] };
			const mounts = mountsOf(fenceArgs({ ...place, keeps }, disk));
			const bound = mounts.map((mount) => mount.to).lastIndexOf(VIEWS);
			const opened = mounts
				.slice(bound + 1)
				.filter((mount) => mount.to?.startsWith(`${VIEWS}/`))
				.filter((mount) => mount.option !== "--ro-bind");
			expect(mounts[bound]?.option).toBe("--ro-bind");
			expect(opened).toEqual([]);
		}
	});
});

describe("what a machine keeps, to pi's own file tools", () => {
	it.each([
		`${STORE}/config`,
		`${STORE}/config.worktree`,
		`${STORE}/hooks/pre-commit`,
		`${STORE}/hooks`,
		`${STORE}/info/attributes`,
		`${STORE}/commondir`,
		`${STORE}/worktrees/a-tree/commondir`,
		SETTINGS,
		VIEWS,
		`${VIEWS}/current/asked.txt`,
		`${VIEWS}/a-new-view/deeper/file`,
	])("refuses a write to %s", (path) => {
		expect(fenceRefusesWrite(path, place, disk), `refused at ${path}`).toBe(
			true,
		);
	});

	it("refuses one that isn't there yet, which a tool could else make", () => {
		const bare = diskOf([`${HOME}/`, `${STORE}/config`]);
		const hook = `${STORE}/hooks/pre-commit`;
		expect(fenceRefusesWrite(hook, place, bare), `refused at ${hook}`).toBe(
			true,
		);
	});

	it("refuses one in a kept folder that isn't there yet", () => {
		const bare = diskOf([`${HOME}/`]);
		const file = `${VIEWS}/current/asked.txt`;
		expect(fenceRefusesWrite(file, place, bare), `refused at ${file}`).toBe(
			true,
		);
	});

	it.each([
		"/srv/tideline/other",
		"/srv/tideline/views-beside/file",
		`${STORE}/objects/ab/cdef`,
		`${STORE}/refs/heads/main`,
		`${STORE}/logs/HEAD`,
		`${STORE}/worktrees/a-tree/index`,
		"/srv/trees/a-tree/file",
		"/srv/trees/.settings/other",
	])("lets a write to %s through", (path) => {
		expect(fenceRefusesWrite(path, place, disk), `refused at ${path}`).toBe(
			false,
		);
	});
});

describe.skipIf(bwrap === undefined)(
	"what a machine keeps, in a real bubblewrap",
	() => {
		let base: string;
		let home: string;
		let store: string;
		let settings: string;
		let views: string;
		let fenced: FencePlace;
		const ran = (script: string) =>
			ranFenced(bwrap, fenced, script) ? "passes" : "refused";
		beforeAll(() => {
			base = madeHome("keeps-laid-");
			home = join(base, "home");
			store = join(base, "shared", "store.git");
			settings = join(base, "trees", ".settings", "gitconfig");
			for (const folder of ["hooks", "info", "objects", "refs"]) {
				mkdirSync(join(store, folder), { recursive: true });
			}
			mkdirSync(home);
			mkdirSync(join(base, "trees", ".settings"), { recursive: true });
			writeFileSync(join(store, "config"), "[core]\n\tbare = true\n");
			writeFileSync(join(store, "config.worktree"), "");
			writeFileSync(settings, "[user]\n\tname = someone\n");
			views = join(base, "tideline", "views");
			mkdirSync(join(views, "current"), { recursive: true });
			writeFileSync(join(views, "current", "asked.txt"), "a view\n");
			fenced = {
				home,
				runtimeDir: undefined,
				hidden: [],
				tempCaches: [],
				compileRoots: [],
				keeps: { gitFolders: [store], files: [settings], folders: [views] },
			};
		});
		afterAll(() => rmSync(base, { recursive: true, force: true }));

		it("refuses a write to the store's settings", () => {
			expect(ran(`echo '[x]' >> ${store}/config`)).toBe("refused");
			expect(ran(`echo '[x]' >> ${store}/config.worktree`)).toBe("refused");
		});

		it("refuses a new hook, and a file among the store's attributes", () => {
			expect(ran(`touch ${store}/hooks/pre-commit`)).toBe("refused");
			expect(ran(`touch ${store}/info/attributes`)).toBe("refused");
		});

		it("refuses a write to the named file, and its taking away", () => {
			expect(ran(`echo '[x]' >> ${settings}`)).toBe("refused");
			expect(ran(`rm ${settings}`)).toBe("refused");
			const mine = `${settings}.new`;
			expect(ran(`echo '[mine]' > ${mine}`), "a file beside it").toBe("passes");
			expect(ran(`mv ${mine} ${settings}`)).toBe("refused");
		});

		it("refuses to move a folder above one aside and lay its own there", () => {
			const folder = join(base, "trees", ".settings");
			expect(ran(`mv ${folder} ${folder}.aside`)).toBe("refused");
			expect(ran(`mv ${store} ${store}.aside`)).toBe("refused");
			expect(ran(`mv ${store}/hooks ${store}/hooks.aside`)).toBe("refused");
		});

		it("lets a write under the store's objects and refs pass, and one beside the file", () => {
			expect(ran(`touch ${store}/objects/pack-1 ${store}/refs/main`)).toBe(
				"passes",
			);
			expect(ran(`touch ${join(base, "trees", ".settings", "other")}`)).toBe(
				"passes",
			);
			expect(ran(`mkdir ${join(base, "trees", "a-tree")}`)).toBe("passes");
		});

		it("refuses a new file, a new folder and a link in a folder kept whole", () => {
			expect(ran(`touch ${views}/planted`)).toBe("refused");
			expect(ran(`mkdir ${views}/a-new-view`)).toBe("refused");
			expect(ran(`ln -s /elsewhere ${views}/tools`)).toBe("refused");
			expect(ran(`touch ${views}/current/planted`)).toBe("refused");
			expect(readdirSync(views), "what the folder holds after").toEqual([
				"current",
			]);
		});

		it("refuses an open for append on a file in it, and its taking away", () => {
			const asked = join(views, "current", "asked.txt");
			expect(ran(`echo more >> ${asked}`)).toBe("refused");
			expect(ran(`rm ${asked}`)).toBe("refused");
			expect(ran(`mv ${views}/current ${views}/aside`)).toBe("refused");
			expect(ran(`test "$(cat ${asked})" = 'a view'`), "read as it was").toBe(
				"passes",
			);
		});

		it("refuses to move it, or a folder above it, aside", () => {
			const above = join(base, "tideline");
			expect(ran(`mv ${views} ${views}.aside`)).toBe("refused");
			expect(ran(`mv ${above} ${above}.aside`)).toBe("refused");
			expect(ran(`touch ${above}/beside`), "a file beside it").toBe("passes");
		});
	},
);

describe.skipIf(bwrap === undefined)(
	"git in a store a machine keeps, in a real bubblewrap",
	() => {
		let base: string;
		let at: KeptStore;
		let fenced: FencePlace;
		const ran = (script: string) =>
			ranFenced(bwrap, fenced, asGit(script)) ? "passes" : "refused";
		/** The git folder of the store's own worktree `name`. */
		const own = (name: string) => join(at.store, "worktrees", name);
		beforeAll(() => {
			base = madeHome("keeps-git-");
			mkdirSync(join(base, "home"));
			at = laidStore(base);
			const gitFolders = [at.store, join(at.clone, ".git")];
			fenced = {
				home: join(base, "home"),
				runtimeDir: undefined,
				hidden: [],
				tempCaches: [],
				compileRoots: [],
				keeps: madeFirst({ gitFolders, files: [], folders: [] }),
			};
		});
		afterAll(() => rmSync(base, { recursive: true, force: true }));

		// The hole: git outside reads the settings and hooks of whatever
		// folder a `commondir` in a git folder's top names.
		it("refuses a commondir in a kept git folder's top, and any other new name", () => {
			expect(ran(`echo /tmp > ${at.store}/commondir`)).toBe("refused");
			expect(ran(`echo /tmp > ${at.clone}/.git/commondir`)).toBe("refused");
			expect(ran(`touch ${at.store}/any-name`)).toBe("refused");
			expect(ran(`mkdir ${at.store}/modules`)).toBe("refused");
		});

		it.each(["commondir", "gitdir", "config.worktree"])(
			"refuses a change to a worktree's %s, and its taking away",
			(name) => {
				const link = join(own("mine"), name);
				expect(ran(`echo /tmp > ${link}`)).toBe("refused");
				expect(ran(`rm ${link}`)).toBe("refused");
				expect(ran(`echo /tmp > ${link}.new && mv ${link}.new ${link}`)).toBe(
					"refused",
				);
			},
		);

		it("refuses to move a worktree's git folder aside and lay its own there", () => {
			expect(ran(`mv ${own("mine")} ${own("mine")}.aside`)).toBe("refused");
			expect(ran(`mv ${at.store}/worktrees ${at.store}/aside`)).toBe("refused");
		});

		it("lets a commit and a fetch pass from a worktree", () => {
			const git = `git -C ${at.trees}/mine`;
			expect(ran(`${git} commit -q --allow-empty -m third`)).toBe("passes");
			expect(ran(`${git} fetch -q ${at.remote} main`)).toBe("passes");
			expect(ran(`${git} branch fetched FETCH_HEAD`)).toBe("passes");
		});

		it("lets a worktree be cut from a worktree, and removed by the command that cut it", () => {
			const git = `git -C ${at.trees}/mine`;
			const cut = (name: string) =>
				`${git} worktree add -q -b ${name} ${at.trees}/${name}`;
			expect(ran(cut("new"))).toBe("passes");
			expect(ran(`git -C ${at.trees}/new commit -q --allow-empty -m n`)).toBe(
				"passes",
			);
			expect(
				ran(`${cut("brief")} && ${git} worktree remove ${at.trees}/brief`),
			).toBe("passes");
		});

		// What a read-only top costs, each shown so none is met by surprise:
		// git writes a file of the top by a new `.lock` renamed over it. Each
		// is run once, since some leave their work half done, and held to
		// the fence's own refusal, so none passes for a git that failed
		// another way.
		const REFUSAL = /Read-only file system|Device or resource busy/;
		const ended = (script: string) =>
			spawnSync(
				bwrap ?? "bwrap",
				["--unshare-user", ...fenceArgs(fenced), "sh", "-c", asGit(script)],
				{ encoding: "utf8" },
			);
		it.each([
			["a fetch run in the store itself", "store", "fetch -q REMOTE main"],
			[
				"a commit in a clone's main checkout",
				"clone",
				"commit -q --allow-empty -m x",
			],
			["packing refs", "mine", "pack-refs --all"],
			["deleting a packed branch", "mine", "branch -D packed"],
			["deleting a branch that isn't packed", "mine", "branch -D loose"],
			[
				"moving a worktree that was there",
				"mine",
				"worktree move TREES/third TREES/moved",
			],
			[
				"removing a worktree that was there",
				"mine",
				"worktree remove TREES/other",
			],
		])("refuses %s", (_what, where, asked) => {
			const folder =
				where === "mine"
					? `${at.trees}/mine`
					: where === "store"
						? at.store
						: at.clone;
			const git = asked
				.replace("REMOTE", at.remote)
				.replaceAll("TREES", at.trees);
			const { status, stderr } = ended(`git -C ${folder} ${git}`);
			expect(stderr).toMatch(REFUSAL);
			expect(status).not.toBe(0);
		});
	},
);
