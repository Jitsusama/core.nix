/**
 * What a machine's root-only file keeps read-only to every fenced
 * command: which git folders, files and whole folders are taken from
 * it, that an entry the fence can't keep is left out and said while the
 * rest stand, and that a store's missing code and a kept folder that
 * isn't there are made before any command could make them.
 */

import {
	lstatSync,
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
	keepsFor,
	keptPaths,
	keptPathsFor,
	MACHINE_KEEPS,
	machineKeeps,
	madeFirst,
	NO_KEEPS,
} from "../../../../lib/internal/fence/fence-machine-keeps.ts";
import type {
	GrantDisk,
	GrantStat,
} from "../../../../lib/internal/sandbox/machine-grants.ts";
import { madeHome } from "./support/fenced-home.ts";

const ROOTS_FILE: GrantStat = { uid: 0, mode: 0o100644, kind: "file" };
const ROOTS_FOLDER: GrantStat = { uid: 0, mode: 0o40755, kind: "folder" };
const A_FOLDER: GrantStat = { uid: 1001, mode: 0o40755, kind: "folder" };
const A_FILE: GrantStat = { uid: 1001, mode: 0o100644, kind: "file" };
const A_LINK: GrantStat = { uid: 1001, mode: 0o120777, kind: "link" };

/** The session the keeps are read for. */
const PLACE = { home: "/home/worker", runtimeDir: "/run/user/1001" };

/** A shared store in these cases, and a settings file beside the trees. */
const STORE = "/srv/store.git";
const SETTINGS = "/srv/trees/.settings/gitconfig";

/** A folder a program outside every fence reads, kept whole. */
const VIEWS = "/srv/tideline/views";

/**
 * A disk whose keeps file says `keeps`, with the file's own folder
 * root's, `STORE`, `VIEWS` and the folders to `SETTINGS` an account's,
 * and `others` as given.
 */
function disk(
	keeps: unknown,
	others: Readonly<Record<string, GrantStat | undefined>> = {},
): GrantDisk & { said: string[] } {
	const said: string[] = [];
	const stood: Readonly<Record<string, GrantStat>> = {
		"/etc/pi-sandbox": ROOTS_FOLDER,
		[MACHINE_KEEPS]: ROOTS_FILE,
		"/srv": ROOTS_FOLDER,
		[STORE]: A_FOLDER,
		[`${STORE}/config`]: A_FILE,
		[`${STORE}/hooks`]: A_FOLDER,
		"/srv/trees": A_FOLDER,
		"/srv/trees/.settings": A_FOLDER,
		[SETTINGS]: A_FILE,
		"/srv/tideline": A_FOLDER,
		[VIEWS]: A_FOLDER,
	};
	return {
		said,
		lstat: (path) => (path in others ? others[path] : stood[path]),
		read: (path) =>
			path === MACHINE_KEEPS ? JSON.stringify(keeps) : undefined,
		say: (why) => said.push(why),
		rootSeenAs: () => 0,
		searchable: () => true,
	};
}

/** The keeps read from a file saying `keeps`, and what was said of it. */
function read(
	keeps: unknown,
	others?: Readonly<Record<string, GrantStat | undefined>>,
) {
	const on = disk(keeps, others);
	return { keeps: machineKeeps(PLACE, MACHINE_KEEPS, on), said: on.said };
}

describe("what a machine's file keeps", () => {
	it("is /etc/pi-sandbox/fence-keeps.json", () => {
		expect(MACHINE_KEEPS).toBe("/etc/pi-sandbox/fence-keeps.json");
	});

	it("takes the git folders, the files and the folders it names", () => {
		const named = { gitFolders: [STORE], files: [SETTINGS], folders: [VIEWS] };
		const { keeps, said } = read(named);
		expect(keeps).toEqual(named);
		expect(said).toEqual([]);
	});

	it("takes a file that names only one of the three", () => {
		expect(read({ files: [SETTINGS] }).keeps).toEqual({
			...NO_KEEPS,
			files: [SETTINGS],
		});
		expect(read({ gitFolders: [STORE] }).keeps).toEqual({
			...NO_KEEPS,
			gitFolders: [STORE],
		});
		expect(read({ folders: [VIEWS] }).keeps).toEqual({
			...NO_KEEPS,
			folders: [VIEWS],
		});
	});

	it("keeps nothing, without a word, on a machine with no file", () => {
		const on = disk({});
		expect(machineKeeps(PLACE, "/etc/pi-sandbox/absent.json", on)).toEqual(
			NO_KEEPS,
		);
		expect(on.said).toEqual([]);
	});

	it("reads nothing from a file another account could have written", () => {
		const { keeps, said } = read(
			{ gitFolders: [STORE] },
			{ [MACHINE_KEEPS]: { uid: 1001, mode: 0o100644, kind: "file" } },
		);
		expect(keeps).toEqual(NO_KEEPS);
		expect(said.join()).toContain("isn't root's");
	});

	it("reads nothing from a file in a folder a group may write", () => {
		const { keeps, said } = read(
			{ gitFolders: [STORE] },
			{ "/etc/pi-sandbox": { uid: 0, mode: 0o40775, kind: "folder" } },
		);
		expect(keeps).toEqual(NO_KEEPS);
		expect(said.join()).toContain("writable by more than root");
	});

	it.each([
		["a list", []],
		["git folders that are no list", { gitFolders: STORE }],
		["folders that are no list", { folders: VIEWS }],
		["a file that is no text", { files: [7] }],
	])("takes nothing from a file that is %s", (_what, given) => {
		const { keeps, said } = read(given);
		expect(keeps).toEqual(NO_KEEPS);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain(MACHINE_KEEPS);
	});

	// Until 18 December 2026 a file naming a key its reader didn't know
	// was read as of another shape, and kept nothing: one new word in it
	// opened every store it kept to each pi older than the word.
	it("passes over a key it doesn't know, says so once, and keeps what the others name", () => {
		const { keeps, said } = read({
			gitFolders: [STORE],
			later: { any: "shape" },
			files: [SETTINGS],
		});
		expect(keeps).toEqual({
			...NO_KEEPS,
			gitFolders: [STORE],
			files: [SETTINGS],
		});
		expect(said).toEqual([
			`this machine's ${MACHINE_KEEPS} names "later", a key this pi's harness doesn't read, so nothing is kept under it here, though what gitFolders, files and folders name is. A harness that reads it is newer than this session's: tell the person.`,
		]);
	});

	it("says each key it doesn't know, and still refuses a list of another shape", () => {
		const both = read({ later: [], later2: [], folders: [VIEWS] });
		expect(both.keeps).toEqual({ ...NO_KEEPS, folders: [VIEWS] });
		expect(both.said).toHaveLength(2);
		const wrong = read({ later: [], folders: VIEWS });
		expect(wrong.keeps).toEqual(NO_KEEPS);
		expect(wrong.said.join()).toContain("it isn't {");
	});

	it("skips what isn't on this machine's disk without a word", () => {
		const { keeps, said } = read({
			gitFolders: [STORE, "/srv/later.git"],
			files: ["/srv/trees/.settings/later"],
			folders: ["/srv/tideline/later"],
		});
		expect(keeps.gitFolders).toEqual([STORE, "/srv/later.git"]);
		expect(keeps.folders).toEqual(["/srv/tideline/later"]);
		expect(said).toEqual([]);
	});
});

describe("an entry the fence can't keep", () => {
	it.each([
		["relative", "srv/store.git"],
		["not in its plainest form", "/srv/trees/../store.git"],
		["ended with a slash", "/srv/store.git/"],
		["the disk's top", "/"],
		["in a home", "/home/worker/store.git"],
		["in another account's home", "/home/other/store.git"],
		["in a runtime folder", "/run/user/1001/store.git"],
		["in another account's runtime folder", "/run/user/1000/store.git"],
		// The fence covers a lender's folder there after its grants, and a
		// bind laid last would bring back what the cover hid.
		["in /run, where the fence covers folders", "/run/tideline-lender"],
		["among the devices", "/dev/store.git"],
		["in /proc", "/proc/1/cwd"],
		["in the shared temporary folder", "/tmp/store.git"],
		["a folder the system needs whole", "/etc"],
	])("is left out when it is %s, and the rest are kept", (_what, entry) => {
		const { keeps, said } = read({
			gitFolders: [entry, STORE],
			files: [entry, SETTINGS],
			folders: [entry, VIEWS],
		});
		expect(keeps).toEqual({
			gitFolders: [STORE],
			files: [SETTINGS],
			folders: [VIEWS],
		});
		expect(said).toHaveLength(3);
		expect(said.join()).toContain(JSON.stringify(entry));
	});

	it("is left out where a link lies on its way", () => {
		const { keeps, said } = read(
			{ gitFolders: [STORE], files: [SETTINGS] },
			{ "/srv/trees/.settings": A_LINK },
		);
		expect(keeps).toEqual({ ...NO_KEEPS, gitFolders: [STORE] });
		expect(said.join()).toContain("link");
	});

	// bubblewrap binds where a link leads, and a link can be swapped.
	it("is left out where a folder kept whole is a link, or lies past one", () => {
		const deeper = `${VIEWS}/deeper`;
		const { keeps, said } = read(
			{ folders: [VIEWS, deeper] },
			{ [VIEWS]: A_LINK, [deeper]: A_FOLDER },
		);
		expect(keeps.folders).toEqual([]);
		expect(said).toHaveLength(2);
		expect(said.join()).toContain("link");
	});

	it("is left out where a folder kept whole is a file", () => {
		const { keeps, said } = read({ folders: [SETTINGS, VIEWS] });
		expect(keeps.folders).toEqual([VIEWS]);
		expect(said).toEqual([
			`this machine's ${MACHINE_KEEPS} names "${SETTINGS}" under folders, which is no folder, so no fence keeps it from a command. Only root writes that file, so tell the person.`,
		]);
	});

	it("says which key takes a folder, where files names one", () => {
		const { keeps, said } = read({ files: [VIEWS] });
		expect(keeps.files).toEqual([]);
		expect(said.join()).toContain(
			"is a folder, where files names a single file, folders a folder kept whole and gitFolders a git folder",
		);
	});

	it("is left out where it is a file named a link", () => {
		const { keeps } = read({ files: [SETTINGS] }, { [SETTINGS]: A_LINK });
		expect(keeps.files).toEqual([]);
	});

	// Leaving the folder out for one link would open its settings to
	// whoever laid the link.
	it("is kept where a git folder's hooks are a link, and the link said", () => {
		const { keeps, said } = read(
			{ gitFolders: [STORE] },
			{ [`${STORE}/hooks`]: A_LINK },
		);
		expect(keeps.gitFolders).toEqual([STORE]);
		expect(said.join()).toContain("holds hooks as a link");
	});

	it("is left out where a git folder is a file, or a file a folder", () => {
		const { keeps, said } = read(
			{ gitFolders: [SETTINGS], files: [STORE] },
			{},
		);
		expect(keeps).toEqual(NO_KEEPS);
		expect(said).toHaveLength(2);
	});

	it("is said with the machine first and a way to take last", () => {
		const { said } = read({ files: ["/home/worker/.gitconfig"] });
		expect(said).toEqual([
			`this machine's ${MACHINE_KEEPS} names "/home/worker/.gitconfig" under files, which is, holds or lies in a home (/home/*), so no fence keeps it from a command. Only root writes that file, so tell the person.`,
		]);
	});
});

describe("the paths a machine's keeps close", () => {
	it("are what makes git run code in each git folder, and each file", () => {
		const keeps = { ...NO_KEEPS, gitFolders: [STORE], files: [SETTINGS] };
		expect(keptPaths(keeps)).toEqual([
			`${STORE}/config`,
			`${STORE}/config.worktree`,
			`${STORE}/hooks`,
			`${STORE}/info`,
			SETTINGS,
		]);
	});

	// The folder itself, so all it holds or comes to hold is closed with it.
	it("are each folder kept whole, by its own path", () => {
		const keeps = { ...NO_KEEPS, files: [SETTINGS], folders: [VIEWS] };
		expect(keptPaths(keeps)).toEqual([SETTINGS, VIEWS]);
	});

	it("are never a git folder's objects, refs or logs", () => {
		const kept = keptPaths({ ...NO_KEEPS, gitFolders: [STORE] });
		for (const name of ["objects", "refs", "logs", "worktrees", "HEAD"]) {
			expect(kept).not.toContain(`${STORE}/${name}`);
		}
	});

	it("are a place's own where it hands them, and no file is read", () => {
		const keeps = { ...NO_KEEPS, files: [SETTINGS] };
		const read = () => {
			throw new Error("the machine's file was read");
		};
		expect(keptPathsFor({ ...PLACE, keeps }, read)).toEqual([SETTINGS]);
	});

	it("are the machine's where a place hands none", () => {
		const read = () => ({ ...NO_KEEPS, files: [SETTINGS] });
		expect(keptPathsFor(PLACE, read)).toEqual([SETTINGS]);
	});
});

// bubblewrap binds only what is there, so a store with no hooks folder
// would leave a command free to make one, and git outside to run it.
describe("a kept git folder's missing code", () => {
	let base: string;
	let store: string;
	beforeEach(() => {
		base = madeHome("keeps-");
		store = join(base, "store.git");
		mkdirSync(store);
		writeFileSync(join(store, "config"), "[core]\n\tbare = true\n");
	});
	afterEach(() => rmSync(base, { recursive: true, force: true }));

	it("is made empty before the fence, so no command makes it", () => {
		madeFirst({ ...NO_KEEPS, gitFolders: [store] });
		const folders = ["hooks", "info"].filter((name) =>
			lstatSync(join(store, name)).isDirectory(),
		);
		expect(folders).toEqual(["hooks", "info"]);
		expect(readFileSync(join(store, "config.worktree"), "utf8")).toBe("");
	});

	it("leaves what is there as it was", () => {
		mkdirSync(join(store, "hooks"));
		writeFileSync(join(store, "hooks", "pre-push"), "#!/bin/sh\n");
		writeFileSync(join(store, "config.worktree"), "[core]\n");
		madeFirst({ ...NO_KEEPS, gitFolders: [store] });
		expect(readFileSync(join(store, "hooks", "pre-push"), "utf8")).toBe(
			"#!/bin/sh\n",
		);
		expect(readFileSync(join(store, "config.worktree"), "utf8")).toBe(
			"[core]\n",
		);
		expect(readFileSync(join(store, "config"), "utf8")).toContain("bare");
	});

	it("makes nothing in a folder that holds no git settings yet", () => {
		const later = join(base, "later.git");
		mkdirSync(later);
		madeFirst({
			...NO_KEEPS,
			gitFolders: [later, join(base, "absent.git")],
		});
		expect(readdirSync(later), "what the folder holds").toEqual([]);
		expect(readdirSync(base).sort(), "what lies beside it").toEqual([
			"later.git",
			"store.git",
		]);
	});

	it("never makes a named file", () => {
		const file = join(base, "settings");
		madeFirst({ ...NO_KEEPS, files: [file] });
		expect(readdirSync(base), "what lies beside the store").toEqual([
			"store.git",
		]);
	});
});

// bubblewrap binds only what is there, so a kept folder that isn't would
// leave a command free to make it, filled as the command likes.
describe("a folder kept whole that isn't there", () => {
	let base: string;
	beforeEach(() => {
		base = madeHome("keeps-folder-");
	});
	afterEach(() => rmSync(base, { recursive: true, force: true }));

	it("is made empty before the fence, so no command makes it", () => {
		const views = join(base, "views");
		madeFirst({ ...NO_KEEPS, folders: [views] });
		expect(lstatSync(views).isDirectory(), "a folder stands").toBe(true);
		expect(readdirSync(views), "what it holds").toEqual([]);
	});

	it("leaves one that stands, and what it holds, as it was", () => {
		const views = join(base, "views");
		mkdirSync(views);
		writeFileSync(join(views, "current"), "a view\n");
		madeFirst({ ...NO_KEEPS, folders: [views] });
		expect(readFileSync(join(views, "current"), "utf8")).toBe("a view\n");
	});

	// Whoever lays a fence reads its keeps through here, so none is laid
	// before the folder stands.
	it("is made as the keeps are read for a place, before any fence", () => {
		const views = join(base, "views");
		const kept = keepsFor({ home: "/home/worker" }, () => ({
			...NO_KEEPS,
			folders: [views],
		}));
		expect(kept.folders).toEqual([views]);
		expect(lstatSync(views).isDirectory(), "a folder stands").toBe(true);
	});

	// A cloud room keeps every hypha's scratch in its node's cache, and
	// a command whose caller named another store writes nothing there.
	it("is kept beside each store of scratches the sandbox reads as no root of its own", () => {
		const views = join(base, "views");
		const store = join(base, "node-cache", "quest-workspace");
		const file = () => ({ ...NO_KEEPS, folders: [views] });
		expect(
			keepsFor({ home: "/home/worker" }, file, () => [store]).folders,
		).toEqual([views, store]);
		expect(
			keepsFor({ home: "/home/worker" }, file, () => []).folders,
			"where the sandbox reads them all as its root",
		).toEqual([views]);
		expect(
			keepsFor({ home: "/home/worker", keeps: NO_KEEPS }, file, () => [store]),
			"keeps handed with the place stand alone",
		).toBe(NO_KEEPS);
	});

	// A link above it may lead anywhere, so nothing is made through one.
	it("makes none where the folder that holds it is a link", () => {
		mkdirSync(join(base, "real"));
		symlinkSync(join(base, "real"), join(base, "led"));
		madeFirst({ ...NO_KEEPS, folders: [join(base, "led", "views")] });
		expect(readdirSync(join(base, "real")), "where it leads").toEqual([]);
	});

	// Only the folder named: one above it is the machine's to make.
	it("makes none where the folder that holds it isn't there either", () => {
		madeFirst({ ...NO_KEEPS, folders: [join(base, "absent", "views")] });
		expect(readdirSync(base), "what the base holds").toEqual([]);
	});

	it("makes none over a file or a link that stands at its name", () => {
		const file = join(base, "a-file");
		const link = join(base, "a-link");
		writeFileSync(file, "text\n");
		symlinkSync(join(base, "nowhere"), link);
		madeFirst({ ...NO_KEEPS, folders: [file, link] });
		expect(readFileSync(file, "utf8")).toBe("text\n");
		expect(lstatSync(link).isSymbolicLink(), "still a link").toBe(true);
		expect(readdirSync(base).sort()).toEqual(["a-file", "a-link"]);
	});
});
