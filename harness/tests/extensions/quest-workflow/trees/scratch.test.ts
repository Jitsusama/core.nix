/**
 * The loaded quest's TMPDIR: a short link to its workspace's tmp/, so
 * temporary files go at conclude and socket paths stay short.
 */

import {
	chmodSync,
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readlinkSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	dropTempLink,
	loadedQuestEnvironment,
	questCommandEnvironment,
	questTempDir,
	shortLinkRoot,
	TEMP_LINK_PREFIX,
} from "../../../../extensions/quest-workflow/scratch.ts";
import { removeQuestWorkspace } from "../../../../lib/core/internal/quest/workspace.ts";

const QUEST = "QEST-20261022-ABC123";
let root: string;
let workspaces: string;
let links: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-scratch-"));
	workspaces = join(root, "workspaces");
	links = join(root, "t");
	mkdirSync(links);
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

const tmpOf = () => join(workspaces, QUEST, "tmp");

describe("a quest's TMPDIR", () => {
	it("is a short link to the workspace's tmp/, made on first need", () => {
		const dir = questTempDir(workspaces, QUEST, links);

		expect(dir).toBe(join(links, `${TEMP_LINK_PREFIX}${QUEST}`));
		expect(readlinkSync(dir ?? "")).toBe(tmpOf());
		expect(lstatSync(tmpOf()).isDirectory(), `${tmpOf()} is a folder`).toBe(
			true,
		);
	});

	it("carries the name disk-guard leaves alone", () => {
		// disk-guard's temp pass takes a made-up name it finds idle, and
		// pi-QEST-<id> ends in a run with digits in it, so it read as
		// one. On 24 October it took eleven of these links under urgent
		// pressure, and a background job reading through one found no
		// such file until its session's next command made it again.
		// pi-quest- is the prefix disk-guard keeps for the harness.
		const dir = questTempDir(workspaces, QUEST, links) ?? "";

		expect(TEMP_LINK_PREFIX).toBe("pi-quest-");
		expect(dir.slice(links.length + 1)).toMatch(/^pi-quest-/);
	});

	it("keeps a socket path short enough wherever the workspace lives", () => {
		// The longest a Unix socket path may be is 107 characters, and
		// Python's multiprocessing adds 33 to TMPDIR for its own.
		const deep = join(workspaces, "a".repeat(80));

		const dir = questTempDir(deep, QUEST, "/tmp") ?? "";
		try {
			expect(dir.length + 33).toBeLessThan(107);
		} finally {
			rmSync(dir, { force: true });
		}
	});

	it("comes back after conclude clears tmp/", () => {
		const dir = questTempDir(workspaces, QUEST, links);
		rmSync(tmpOf(), { recursive: true });

		expect(questTempDir(workspaces, QUEST, links)).toBe(dir);
		expect(lstatSync(tmpOf()).isDirectory(), `${tmpOf()} is a folder`).toBe(
			true,
		);
	});

	it("repairs a link of ours that points somewhere else", () => {
		symlinkSync(
			join(root, "elsewhere"),
			join(links, `${TEMP_LINK_PREFIX}${QUEST}`),
		);

		const dir = questTempDir(workspaces, QUEST, links);

		expect(readlinkSync(dir ?? "")).toBe(tmpOf());
	});

	it("never replaces a file that is not a link, and uses tmp/ itself", () => {
		const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		try {
			writeFileSync(join(links, `${TEMP_LINK_PREFIX}${QUEST}`), "somebody's");

			expect(questTempDir(workspaces, QUEST, links)).toBe(tmpOf());
		} finally {
			said.mockRestore();
		}
	});

	it("says once that it is tmp/ itself, so a link that can't be made is seen", () => {
		const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		try {
			writeFileSync(join(links, `${TEMP_LINK_PREFIX}${QUEST}`), "somebody's");

			questTempDir(workspaces, QUEST, links);
			questTempDir(workspaces, QUEST, links);

			const lines = said.mock.calls
				.map(([line]) => String(line))
				.filter((line) => line.includes("couldn't be made"));
			expect(lines).toHaveLength(1);
			expect(lines[0]).toContain(tmpOf());
		} finally {
			said.mockRestore();
		}
	});

	// F13 and F17 on #2125: once for each link, and again for a failure
	// after the link was made, so a passing race can't hide a lasting one.
	it("says each link's failure once, and a failure after it was made again", () => {
		const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		try {
			const link = join(links, `${TEMP_LINK_PREFIX}${QUEST}`);
			const others = join(root, "u");
			mkdirSync(others);
			writeFileSync(link, "somebody's");
			writeFileSync(join(others, `${TEMP_LINK_PREFIX}${QUEST}`), "theirs");

			questTempDir(workspaces, QUEST, links);
			questTempDir(workspaces, QUEST, others);
			rmSync(link);
			questTempDir(workspaces, QUEST, links);
			rmSync(link);
			writeFileSync(link, "somebody's again");
			questTempDir(workspaces, QUEST, links);

			const lines = said.mock.calls
				.map(([line]) => String(line))
				.filter((line) => line.includes("couldn't be made"));
			expect(lines.map((line) => line.includes(others))).toEqual([
				false,
				true,
				false,
			]);
		} finally {
			said.mockRestore();
		}
	});

	it("is nothing without a quest", () => {
		expect(questTempDir(workspaces, null, links)).toBeUndefined();
	});
});

describe("a quest's TMPDIR where its scratch lies in a store a group writes", () => {
	// A cloud machine's node makes each scratch its group's to write, so
	// it can pack one at a carry, and passes that on to all made inside.
	// A program that asks who else may write its temporary folder, or any
	// folder above it, then refuses the scratch's own tmp/: 1,593 of one
	// crate's tests did, on 16 December, and passed on a laptop.
	const made: (
		workspaces: string,
		quest: string,
		links: string,
		folders: undefined,
		jiti: string | undefined,
		temps: string,
	) => string | undefined = questTempDir;
	const others = 0o022;
	let temps: string;

	beforeEach(() => {
		mkdirSync(join(workspaces, QUEST), { recursive: true });
		chmodSync(workspaces, 0o2770);
		chmodSync(join(workspaces, QUEST), 0o2770);
		temps = join(root, "cache", "quest-temp");
	});

	/** Each folder from `folder` up to the test's own root, with its mode. */
	const above = (folder: string): [string, number][] => {
		const top = realpathSync(root);
		const found: [string, number][] = [];
		for (let at = folder; at.length > top.length; at = dirname(at)) {
			found.push([at, lstatSync(at).mode & others]);
		}
		return found;
	};

	it("is a link to a folder no group or other can write, nor any folder above it", () => {
		const dir = made(workspaces, QUEST, links, undefined, undefined, temps);

		expect(dir).toBe(join(links, `${TEMP_LINK_PREFIX}${QUEST}`));
		const real = realpathSync(dir ?? "");
		expect(real).toBe(join(realpathSync(temps), QUEST));
		expect(above(real)).toEqual(above(real).map(([at]) => [at, 0]));
		expect(lstatSync(real).mode & 0o077, `${real} is the account's alone`).toBe(
			0,
		);
	});

	it("keeps what a command left in it for the next", () => {
		const dir = made(workspaces, QUEST, links, undefined, undefined, temps);
		writeFileSync(join(dir ?? "", "left"), "by a command\n");

		const next = made(workspaces, QUEST, links, undefined, undefined, temps);

		expect(next).toBe(dir);
		expect(readdirSync(next ?? "")).toContain("left");
	});

	// 17 December: a session begun before its TMPDIR came to lie apart
	// and begun again after met it empty, forty scripts left behind.
	it("holds what its scratch's tmp/ was left holding, from before it lay apart", () => {
		const before = join(workspaces, QUEST, "tmp");
		mkdirSync(before, { recursive: true });
		writeFileSync(join(before, "watch-heads.sh"), "echo heads\n");

		const dir = made(workspaces, QUEST, links, undefined, undefined, temps);

		expect(readdirSync(dir ?? "")).toContain("watch-heads.sh");
		expect(readdirSync(before)).not.toContain("watch-heads.sh");
	});

	it("closes a folder of its own found open to a group", () => {
		mkdirSync(join(temps, QUEST), { recursive: true });
		chmodSync(join(temps, QUEST), 0o2775);

		const dir = made(workspaces, QUEST, links, undefined, undefined, temps);

		expect(lstatSync(realpathSync(dir ?? "")).mode & others).toBe(0);
	});

	it("is the scratch's own tmp/, and says so once, where a link stands as its folder", () => {
		const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		try {
			// As a fenced command of another quest could leave one, to have
			// this quest's temporary files written wherever it leads.
			const elsewhere = join(root, "elsewhere");
			mkdirSync(elsewhere);
			mkdirSync(temps, { recursive: true });
			symlinkSync(elsewhere, join(temps, QUEST));

			const dir = made(workspaces, QUEST, links, undefined, undefined, temps);
			made(workspaces, QUEST, links, undefined, undefined, temps);

			expect(realpathSync(dir ?? "")).toBe(realpathSync(tmpOf()));
			expect(readdirSync(elsewhere)).toEqual([]);
			const lines = said.mock.calls
				.map(([line]) => String(line))
				.filter((line) => line.includes(join(temps, QUEST)));
			expect(lines).toHaveLength(1);
		} finally {
			said.mockRestore();
		}
	});

	it("shares the compiled TypeScript every pi shares", () => {
		const shared = join(root, "system", "jiti");

		const dir = made(workspaces, QUEST, links, undefined, shared, temps);

		expect(readlinkSync(join(dir ?? "", "jiti"))).toBe(shared);
	});

	it("is what its commands carry, with Go's caches still in its scratch", () => {
		const carried: (
			workspaces: string,
			quest: string,
			links: string,
			cache: undefined,
			temps: string,
		) => Record<string, string> | undefined = questCommandEnvironment;

		const env = carried(workspaces, QUEST, links, undefined, temps);

		expect(env).toEqual({
			PI_QUEST: QUEST,
			TMPDIR: join(links, `${TEMP_LINK_PREFIX}${QUEST}`),
			GOCACHE: join(workspaces, QUEST, "cache", "go-build"),
			GOMODCACHE: join(workspaces, QUEST, "cache", "go-mod"),
		});
		expect(realpathSync(env?.TMPDIR ?? "")).toBe(
			join(realpathSync(temps), QUEST),
		);
	});

	it("goes with the scratch when its quest is sealed, and stays while a process works in it", async () => {
		const removed: (
			root: string,
			quest: string,
			users: (dir: string) => number[],
			temps: string,
		) => Promise<unknown> = removeQuestWorkspace;
		made(workspaces, QUEST, links, undefined, undefined, temps);
		const folder = join(temps, QUEST);
		writeFileSync(join(folder, "left"), "by a command\n");
		const inTemp = (dir: string) => (dir === folder ? [1] : []);

		expect(await removed(workspaces, QUEST, inTemp, temps)).toEqual({
			removed: false,
			why: "in use",
		});
		expect(existsSync(join(workspaces, QUEST)), "the scratch stays").toBe(true);
		expect(existsSync(folder), "and its temporary folder").toBe(true);

		expect(await removed(workspaces, QUEST, () => [], temps)).toEqual({
			removed: true,
		});
		expect(existsSync(join(workspaces, QUEST)), "the scratch is gone").toBe(
			false,
		);
		expect(existsSync(folder), `${folder} is gone`).toBe(false);
		expect(existsSync(temps), "the other quests' root stays").toBe(true);
	});

	it("goes at a seal though the scratch went before it", async () => {
		const removed: (
			root: string,
			quest: string,
			users: (dir: string) => number[],
			temps: string,
		) => Promise<unknown> = removeQuestWorkspace;
		made(workspaces, QUEST, links, undefined, undefined, temps);
		rmSync(join(workspaces, QUEST), { recursive: true });

		expect(await removed(workspaces, QUEST, () => [], temps)).toEqual({
			removed: true,
		});
		expect(
			existsSync(join(temps, QUEST)),
			"the folder apart is gone though no scratch stood",
		).toBe(false);
	});
});

describe("where a quest's TMPDIR link lies", () => {
	afterEach(() => vi.unstubAllEnvs());

	// A Mac's fence closes its runtime folder whole, so its links stay in /tmp.
	it.skipIf(process.platform !== "linux")(
		"is the login's runtime folder when it is this account's alone, out of /tmp",
		() => {
			// /tmp is anybody's to empty: on 22 November a test suite run with
			// no TMPDIR took every name in it, the quests' links among them.
			const runtime = join(root, "run");
			mkdirSync(runtime, { mode: 0o700 });
			vi.stubEnv("XDG_RUNTIME_DIR", runtime);

			const dir = questTempDir(workspaces, QUEST) ?? "";

			expect(dir).toBe(join(runtime, `${TEMP_LINK_PREFIX}${QUEST}`));
			expect(readlinkSync(dir)).toBe(tmpOf());
		},
	);

	it.skipIf(process.platform !== "linux")(
		"is made again by the next command once the runtime folder is emptied",
		() => {
			// The user manager empties the runtime folder when it stops, so a
			// link made only as the quest loaded would leave TMPDIR dangling.
			const runtime = join(root, "run");
			mkdirSync(runtime, { mode: 0o700 });
			vi.stubEnv("XDG_RUNTIME_DIR", runtime);
			const link = join(runtime, `${TEMP_LINK_PREFIX}${QUEST}`);
			questCommandEnvironment(workspaces, QUEST);
			rmSync(link);

			const env = questCommandEnvironment(workspaces, QUEST);

			expect(env?.TMPDIR).toBe(link);
			expect(readlinkSync(link)).toBe(tmpOf());
		},
	);

	// F7 on #2125: a Mac's seatbelt closes its runtime folder whole, so a
	// TMPDIR there would leave its fenced commands with none.
	it("is the system temp directory on a Mac, even beside a private runtime folder", () => {
		const runtime = join(root, "run");
		mkdirSync(runtime, { mode: 0o700 });

		expect(shortLinkRoot({ XDG_RUNTIME_DIR: runtime }, "linux")).toBe(runtime);
		expect(shortLinkRoot({ XDG_RUNTIME_DIR: runtime }, "darwin")).toBe("/tmp");
	});

	// F4 and F9 on #2125: each of the privacy check's conditions.
	it("is the system temp directory when the runtime folder is a link, group-readable or unset", () => {
		const runtime = join(root, "run");
		mkdirSync(runtime, { mode: 0o700 });
		const linked = join(root, "run-link");
		symlinkSync(runtime, linked);
		const shared = join(root, "run-group");
		mkdirSync(shared);
		chmodSync(shared, 0o750);

		expect(shortLinkRoot({ XDG_RUNTIME_DIR: linked }, "linux")).toBe("/tmp");
		expect(shortLinkRoot({ XDG_RUNTIME_DIR: shared }, "linux")).toBe("/tmp");
		expect(shortLinkRoot({}, "linux")).toBe("/tmp");
		expect(
			shortLinkRoot({ XDG_RUNTIME_DIR: join(root, "gone") }, "linux"),
		).toBe("/tmp");
	});

	// F3 and F8 on #2125: conclude calls it with no roots, and an older
	// session's link still lies in /tmp.
	it.skipIf(process.platform !== "linux")(
		"is taken away from the runtime folder and from /tmp at conclude, and only its own",
		() => {
			const runtime = join(root, "run");
			mkdirSync(runtime, { mode: 0o700 });
			vi.stubEnv("XDG_RUNTIME_DIR", runtime);
			const own = process.pid.toString(36).toUpperCase().padStart(6, "0");
			const quest = `QEST-20260102-${own.slice(-6)}`;
			const other = `QEST-20260103-${own.slice(-6)}`;
			const made = questTempDir(workspaces, quest) ?? "";
			const kept = questTempDir(workspaces, other) ?? "";
			const older = join("/tmp", `${TEMP_LINK_PREFIX}${quest}`);
			symlinkSync(join(workspaces, quest, "tmp"), older);
			try {
				dropTempLink(quest);

				expect(existsSync(made), `${made} is gone`).toBe(false);
				expect(existsSync(older), `${older} is gone`).toBe(false);
				expect(readlinkSync(kept)).toBe(join(workspaces, other, "tmp"));
			} finally {
				rmSync(older, { force: true });
			}
		},
	);

	it("is the system temp directory when the runtime folder is open to others", () => {
		const runtime = join(root, "run");
		mkdirSync(runtime, { mode: 0o755 });
		vi.stubEnv("XDG_RUNTIME_DIR", runtime);
		// Its own id, as /tmp is shared with every other run on the machine.
		const own = process.pid.toString(36).toUpperCase().padStart(6, "0");
		const quest = `QEST-20260101-${own.slice(-6)}`;

		const dir = questTempDir(workspaces, quest) ?? "";
		try {
			expect(dir).toBe(join("/tmp", `${TEMP_LINK_PREFIX}${quest}`));
		} finally {
			dropTempLink(quest, ["/tmp"]);
		}
	});
});

describe("a quest's compiled TypeScript", () => {
	const shared = () => join(root, "system", "jiti");
	const cacheOf = () => join(tmpOf(), "jiti");
	const made = () =>
		questTempDir(workspaces, QUEST, links, undefined, shared());

	it("goes in the cache every pi shares, so a first start finds it compiled", () => {
		made();

		expect(
			lstatSync(cacheOf()).isSymbolicLink(),
			`${cacheOf()} is a link`,
		).toBe(true);
		expect(readlinkSync(cacheOf())).toBe(shared());
		expect(lstatSync(shared()).isDirectory(), `${shared()} is a folder`).toBe(
			true,
		);
	});

	it("replaces a quest's own copy with the link", async () => {
		mkdirSync(cacheOf(), { recursive: true });
		writeFileSync(join(cacheOf(), "a.1234abcd.mjs"), "export {}");

		made();

		expect(readlinkSync(cacheOf())).toBe(shared());
		await vi.waitFor(
			() =>
				expect(
					readdirSync(tmpOf()).filter((name) => name.startsWith("jiti.old-")),
				).toEqual([]),
			{ timeout: 5_000 },
		);
	});

	it("leaves the shared cache whole when the quest's scratch is removed", async () => {
		made();
		writeFileSync(join(shared(), "a.1234abcd.mjs"), "export {}");

		expect(await removeQuestWorkspace(workspaces, QUEST, () => [])).toEqual({
			removed: true,
		});
		expect(
			existsSync(join(shared(), "a.1234abcd.mjs")),
			`${join(shared(), "a.1234abcd.mjs")} is kept`,
		).toBe(true);
	});

	it("keeps its own when the pi itself runs inside the quest's TMPDIR", () => {
		questTempDir(workspaces, QUEST, links, undefined, cacheOf());

		expect(
			lstatSync(cacheOf()).isDirectory(),
			`${cacheOf()} is a folder of its own, not a link`,
		).toBe(true);
	});
});

describe("what a quest's commands carry", () => {
	// The machine shares CPU and disk by quest: what sorts a command
	// into its quest's cgroup reads the quest from its environment.
	it("names the quest, its TMPDIR and Go's caches in its scratch folder", () => {
		expect(questCommandEnvironment(workspaces, QUEST, links)).toEqual({
			PI_QUEST: QUEST,
			TMPDIR: join(links, `${TEMP_LINK_PREFIX}${QUEST}`),
			GOCACHE: join(workspaces, QUEST, "cache", "go-build"),
			GOMODCACHE: join(workspaces, QUEST, "cache", "go-mod"),
		});
	});

	it("names the quest even when its temp folder can't be made", () => {
		writeFileSync(workspaces, "not a folder");

		expect(questCommandEnvironment(workspaces, QUEST, links)).toEqual({
			PI_QUEST: QUEST,
		});
	});

	it("takes away its link once the scratch folder is gone, and only its own", () => {
		const link = questTempDir(workspaces, QUEST, links) ?? "";
		const other = "QEST-20260101-OTHERS";
		symlinkSync(
			join(workspaces, "elsewhere"),
			join(links, `${TEMP_LINK_PREFIX}${other}`),
		);

		dropTempLink(QUEST, [links]);
		dropTempLink("QEST-20260101-NOLINK", [links]);

		expect(existsSync(link), `${link} is removed`).toBe(false);
		expect(
			lstatSync(join(links, `${TEMP_LINK_PREFIX}${other}`)).isSymbolicLink(),
			`${join(links, `${TEMP_LINK_PREFIX}${other}`)} is still a link`,
		).toBe(true);
	});

	it("is nothing without a quest", () => {
		expect(questCommandEnvironment(workspaces, null, links)).toBeUndefined();
	});
});

describe("a quest's name under the cache's own workspaces", () => {
	// A session is told its scratch is under the cache, whatever root
	// the machine keeps scratches under.
	const named: (
		workspaces: string,
		quest: string,
		links: string,
		cache: string,
	) => unknown = questCommandEnvironment;
	const dropped: (
		quest: string,
		links: readonly string[],
		cache: string,
	) => void = dropTempLink;
	const linkAt = (at: string) =>
		lstatSync(at, { throwIfNoEntry: false })?.isSymbolicLink() === true;
	let cache: string;

	beforeEach(() => {
		cache = join(root, "cache");
	});

	it("is a link to its scratch where scratches lie under another root", () => {
		named(workspaces, QUEST, links, cache);

		const name = join(cache, QUEST);
		expect(linkAt(name), `${name} is a link`).toBe(true);
		expect(readlinkSync(name)).toBe(join(workspaces, QUEST));
	});

	it("takes the place of an empty folder, and leaves one that holds a file and the scratch itself", () => {
		const held = "QEST-20261022-HELD01";
		mkdirSync(join(cache, QUEST), { recursive: true });
		mkdirSync(join(cache, held));
		writeFileSync(join(cache, held, "notes.md"), "kept here\n");

		named(workspaces, QUEST, links, cache);
		named(workspaces, held, links, cache);
		named(workspaces, QUEST, links, workspaces);

		expect(linkAt(join(cache, QUEST)), "the empty one is a link").toBe(true);
		expect(readdirSync(join(cache, held))).toEqual(["notes.md"]);
		expect(linkAt(join(cache, held)), "the one holding a file").toBe(false);
		expect(linkAt(join(workspaces, QUEST)), "the scratch itself").toBe(false);
		expect(readdirSync(join(workspaces, QUEST))).toContain("tmp");
	});

	it("leaves a scratch that is itself a link, where scratches lie under the cache", () => {
		const kept = join(root, "kept-elsewhere");
		mkdirSync(kept);
		mkdirSync(workspaces, { recursive: true });
		symlinkSync(kept, join(workspaces, QUEST));

		named(workspaces, QUEST, links, workspaces);

		expect(readlinkSync(join(workspaces, QUEST))).toBe(kept);
		expect(readdirSync(kept)).toContain("tmp");
	});

	it("leaves a link there that leads elsewhere", () => {
		const elsewhere = join(root, "elsewhere");
		mkdirSync(elsewhere);
		mkdirSync(cache);
		symlinkSync(elsewhere, join(cache, QUEST));

		named(workspaces, QUEST, links, cache);

		expect(readlinkSync(join(cache, QUEST))).toBe(elsewhere);
	});

	it("takes the place of a link there that leads nowhere", () => {
		mkdirSync(cache);
		symlinkSync(join(root, "gone"), join(cache, QUEST));

		named(workspaces, QUEST, links, cache);

		expect(readlinkSync(join(cache, QUEST))).toBe(join(workspaces, QUEST));
	});

	it("leaves a link there whose end can't be read", () => {
		const name = join(cache, QUEST);
		mkdirSync(cache);
		symlinkSync(name, name);

		named(workspaces, QUEST, links, cache);

		expect(readlinkSync(name)).toBe(name);
	});

	it("is taken away once the scratch folder is gone, and only where it led there", () => {
		const other = "QEST-20260101-OTHERS";
		mkdirSync(cache);
		symlinkSync(join(workspaces, QUEST), join(cache, QUEST));
		symlinkSync(join(root, "elsewhere"), join(cache, other));

		dropped(QUEST, [links], cache);
		dropped(other, [links], cache);

		expect(linkAt(join(cache, QUEST)), "its own link").toBe(false);
		expect(linkAt(join(cache, other)), "one that led elsewhere").toBe(true);
	});
});

describe("what the session's loaded hypha gives its commands", () => {
	// A session often runs a command or two after it ends its own hypha.
	// On 18 December 2026 ten hyphae ended in 80 minutes on one cloud
	// machine each had an empty scratch and a temporary folder made
	// seconds after its end, after its node had asked for them to go, so
	// they stood.
	let cache: string;
	let temps: string;
	const given = (status: string | null) =>
		loadedQuestEnvironment(
			{ questId: QUEST, questStatus: status },
			workspaces,
			links,
			cache,
			temps,
		);

	beforeEach(() => {
		cache = join(root, "cache");
		temps = join(root, "quest-temp");
	});

	it("lays a live hypha its temporary folder, as its commands start", () => {
		const env = given("active");

		expect(env).toMatchObject({
			PI_QUEST: QUEST,
			TMPDIR: join(links, `${TEMP_LINK_PREFIX}${QUEST}`),
		});
		expect(readdirSync(temps)).toEqual([QUEST]);
	});

	it.each(["concluded", "retired"])(
		"names a %s hypha and lays it no scratch, temporary folder or link",
		(status) => {
			expect(given(status)).toEqual({ PI_QUEST: QUEST });

			expect(existsSync(workspaces), `${workspaces} is not made`).toBe(false);
			expect(existsSync(temps), `${temps} is not made`).toBe(false);
			expect(existsSync(cache), `${cache} is not made`).toBe(false);
			expect(readdirSync(links)).toEqual([]);
		},
	);

	it("leaves what an ended hypha's scratch still holds as it is", () => {
		const kept = join(workspaces, QUEST, "lab", "results.csv");
		mkdirSync(dirname(kept), { recursive: true });
		writeFileSync(kept, "x");

		expect(given("concluded")).toEqual({ PI_QUEST: QUEST });

		expect(readdirSync(join(workspaces, QUEST))).toEqual(["lab"]);
		expect(existsSync(kept), `${kept} stands`).toBe(true);
	});

	it("is nothing while no hypha is loaded", () => {
		expect(
			loadedQuestEnvironment({ questId: null }, workspaces, links),
		).toBeUndefined();
		expect(readdirSync(links)).toEqual([]);
	});
});
