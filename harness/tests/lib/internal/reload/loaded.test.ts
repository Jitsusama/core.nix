import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	commitNamed,
	describeLoaded,
	homely,
	isSwapped,
	lastingPath,
	mirrorOf,
	readLoaded,
	runsOf,
} from "../../../../lib/internal/reload/loaded.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { watchSpawns } from "../../../support/spawns.ts";

const NAME = "agentic-harness.pi";
const SHA = "0123456789abcdef0123456789abcdef01234567";

describe("saying which code runs", () => {
	it("says the install, with its commit, when that is what runs", () => {
		const text = describeLoaded(NAME, {
			root: "/opt/harness",
			install: "/opt/harness",
			head: SHA,
			uncommitted: 0,
		});
		expect(text).toBe(
			"agentic-harness.pi runs its install, /opt/harness at 0123456789ab.",
		);
	});

	it("says a tree is not the install, and where the install is", () => {
		const text = describeLoaded(NAME, {
			root: "/src/tree",
			install: "/opt/harness",
			head: SHA,
			uncommitted: 3,
		});
		expect(text).toBe(
			"agentic-harness.pi runs /src/tree at 0123456789ab, with 3 uncommitted changes, not its install: the install is /opt/harness.",
		);
	});

	it("counts one change as one", () => {
		expect(
			describeLoaded(NAME, {
				root: "/t",
				install: "/i",
				head: SHA,
				uncommitted: 1,
			}),
		).toContain("with 1 uncommitted change,");
	});

	it("says when no settings name an install at all", () => {
		expect(describeLoaded(NAME, { root: "/src/tree" })).toContain(
			"pi's settings name no install of it",
		);
		expect(
			isSwapped({ root: "/src/tree" }),
			"a load with no install named counts as swapped",
		).toBe(true);
	});

	it("counts a version the install's link has left as the install, behind it", () => {
		const versions = "/p/github.com/Jitsusama/agentic-harness.pi/versions";
		expect(
			isSwapped({ root: `${versions}/aaa`, install: `${versions}/bbb` }),
			"a version the link has left counts as the install",
		).toBe(false);
		expect(
			isSwapped({ root: "/src/tree", install: `${versions}/bbb` }),
			"a tree outside the install counts as swapped",
		).toBe(true);
		expect(
			isSwapped({
				root: "/p/github.com/Jitsusama/neovim.pi/versions/aaa",
				install: `${versions}/bbb`,
			}),
			"another package's version counts as swapped",
		).toBe(true);
	});

	it("counts a version in the former releases/ folder as the install too", () => {
		const install = "/p/github.com/Jitsusama/agentic-harness.pi";
		expect(
			isSwapped({
				root: `${install}/releases/aaa`,
				install: `${install}/versions/bbb`,
			}),
			"a version in releases/ counts as the install",
		).toBe(false);
	});

	it("writes the home directory as ~", () => {
		expect(homely("/home/joel/src/x", "/home/joel")).toBe("~/src/x");
		expect(homely("/home/joelle/x", "/home/joel")).toBe("/home/joelle/x");
	});
});

describe("the version that runs, in one word", () => {
	it("is a checkout's commit, whole", () => {
		expect(runsOf({ root: "/work/harness", head: SHA })).toBe(SHA);
	});

	it("is the name of the folder it was loaded from where it is no checkout, as an install names a version by its commit", () => {
		expect(runsOf({ root: `/opt/harness/versions/${SHA}` })).toBe(SHA);
	});

	// A reader at home counts who runs what by a commit's first letters
	// (K205V7 49500c06): a rebuild's name whole read as another code.
	it("is the commit alone for a rebuild of a version, whose folder's name adds when it was made", () => {
		expect(runsOf({ root: `/opt/harness/versions/${SHA}+1795740138` })).toBe(
			SHA,
		);
	});

	it("is the folder's name whole where that names no commit, and no commit made of it", () => {
		expect(runsOf({ root: "/srv/kestrel/harness" })).toBe("harness");
		expect(
			runsOf({ root: `/srv/kestrel/harness-0.1.0-${SHA.slice(0, 8)}` }),
		).toBe(`harness-0.1.0-${SHA.slice(0, 8)}`);
		expect(runsOf({ root: "/srv/kestrel/built+1795740138" })).toBe(
			"built+1795740138",
		);
	});
});

// A machine that lays the harness as a build of its own, a folder named
// for the build and not for a commit, has the build say the commit it
// was made from in a file. On 16 December every session on such a
// machine said its folder's name as its version: 183 of the 228
// presences one machine held, beside 36 that said a commit.
describe("the commit a build says it was made from", () => {
	const FILE = join("share", "agentic-harness", "commit");
	const made: string[] = [];
	let repo: string | undefined;
	afterEach(() => {
		for (const dir of made.splice(0))
			rmSync(dir, { recursive: true, force: true });
		if (repo) disposeRepo(repo);
		repo = undefined;
	});

	/** A folder of its own, named as a build is and not by a commit. */
	function folder(): string {
		const dir = mkdtempSync(join(tmpdir(), "harness-0.1.0-"));
		made.push(dir);
		return dir;
	}

	/** A build whose file holds `text`. */
	function buildSaying(text: string): string {
		const build = folder();
		mkdirSync(join(build, "share", "agentic-harness"), { recursive: true });
		writeFileSync(join(build, FILE), text);
		return build;
	}

	it("is read from the build's own file, whole, and said as the version and where the code is said", async () => {
		const build = buildSaying(`${SHA}\n`);

		const loaded = await readLoaded(build, undefined);

		expect(runsOf(loaded), "the version it says it runs").toBe(SHA);
		expect(describeLoaded(NAME, loaded)).toBe(
			`${NAME} runs ${homely(build)} at ${SHA.slice(0, 12)}, not its install: pi's settings name no install of it.`,
		);
		expect(loaded.head, "no checkout's HEAD is made of it").toBeUndefined();
		expect(loaded.uncommitted).toBeUndefined();
	});

	it("is read with no line's end after it, and through a link onto the build", async () => {
		const build = buildSaying(SHA);
		const link = join(folder(), "node-harness");
		symlinkSync(build, link);

		expect(runsOf(await readLoaded(build, undefined))).toBe(SHA);
		expect(runsOf(await readLoaded(link, link)), "through the link").toBe(SHA);
	});

	it("is nothing where the file holds less or more than a commit whole", async () => {
		const said = [
			["nothing", ""],
			["a commit's start", `${SHA.slice(0, 12)}\n`],
			["one letter short", `${SHA.slice(1)}\n`],
			["one letter over", `${SHA}0\n`],
			["capitals", `${SHA.toUpperCase()}\n`],
			["a space before it", ` ${SHA}\n`],
			["a word after it", `${SHA} dirty\n`],
			["two line's ends", `${SHA}\n\n`],
			["a second line", `${SHA}\n${SHA}\n`],
			["a carriage return", `${SHA}\r\n`],
			// The node that lays a build takes forty letters and no longer name.
			["a commit of sixty-four letters", `${SHA}${SHA.slice(0, 24)}\n`],
		] as const;
		for (const [what, text] of said) {
			const build = buildSaying(text);
			const loaded = await readLoaded(build, undefined);
			expect(loaded, what).toEqual({ root: build });
			expect(runsOf(loaded), what).toBe(basename(build));
		}
	});

	it("is nothing where the build holds no such file, or a folder in its place", async () => {
		const none = folder();
		const asFolder = folder();
		mkdirSync(join(asFolder, FILE), { recursive: true });

		expect(await readLoaded(none, undefined)).toEqual({ root: none });
		expect(await readLoaded(asFolder, undefined)).toEqual({ root: asFolder });
		expect(await readLoaded(join(none, "gone"), undefined)).toEqual({
			root: join(none, "gone"),
		});
	});

	// What another may lay at the end of a link is never said as the
	// build's own word, as the node that lays a build reads its file.
	it("is nothing where the file's way ends outside the build", async () => {
		const outside = buildSaying(`${SHA}\n`);
		const byFile = folder();
		mkdirSync(join(byFile, "share", "agentic-harness"), { recursive: true });
		symlinkSync(join(outside, FILE), join(byFile, FILE));
		const byFolder = folder();
		symlinkSync(join(outside, "share"), join(byFolder, "share"));
		const nowhere = folder();
		mkdirSync(join(nowhere, "share", "agentic-harness"), { recursive: true });
		symlinkSync(join(nowhere, "gone"), join(nowhere, FILE));
		// A folder beside the build whose name begins with the build's own.
		const byName = folder();
		const beside = `${byName}-beside`;
		made.push(beside);
		mkdirSync(beside);
		writeFileSync(join(beside, "commit"), `${SHA}\n`);
		mkdirSync(join(byName, "share", "agentic-harness"), { recursive: true });
		symlinkSync(join(beside, "commit"), join(byName, FILE));

		expect(await readLoaded(byFile, undefined), "the file a link out").toEqual({
			root: byFile,
		});
		expect(
			await readLoaded(byFolder, undefined),
			"a folder on its way a link out",
		).toEqual({ root: byFolder });
		expect(await readLoaded(nowhere, undefined), "a link onto nothing").toEqual(
			{ root: nowhere },
		);
		expect(
			await readLoaded(byName, undefined),
			"a link out to a folder named as the build's begins",
		).toEqual({ root: byName });
	});

	// A pipe opened to read waits for a writer, and every conversation a
	// host starts asks this on the host's own loop.
	it("is nothing where a pipe lies in the file's place, and waits on none", async () => {
		const build = folder();
		mkdirSync(join(build, "share", "agentic-harness"), { recursive: true });
		execFileSync("mkfifo", [join(build, FILE)]);

		expect(await readLoaded(build, undefined)).toEqual({ root: build });
	});

	// The reading says what this load runs. A machine's store is trimmed
	// under its sessions (16 December), and one that then said its
	// folder's name would be counted as another code than it said before.
	it("is kept once read, so a file that goes after it leaves what was said", async () => {
		const build = buildSaying(`${SHA}\n`);
		expect(runsOf(await readLoaded(build, undefined))).toBe(SHA);

		rmSync(join(build, "share"), { recursive: true });

		expect(await readLoaded(build, build)).toEqual({
			root: build,
			install: build,
			built: SHA,
		});
	});

	// A read that failed as many sessions started at once must not leave
	// the folder's name for good.
	it("is asked again where the build said none, so no miss is kept", async () => {
		const build = folder();
		expect(await readLoaded(build, undefined)).toEqual({ root: build });

		mkdirSync(join(build, "share", "agentic-harness"), { recursive: true });
		writeFileSync(join(build, FILE), `${SHA}\n`);

		expect(runsOf(await readLoaded(build, undefined))).toBe(SHA);
	});

	it("is said before the commit its folder is named by, where both say one", async () => {
		const named = SHA.replaceAll("0", "f");
		const build = join(folder(), "versions", named);
		mkdirSync(join(build, "share", "agentic-harness"), { recursive: true });
		writeFileSync(join(build, FILE), `${SHA}\n`);

		expect(runsOf(await readLoaded(build, undefined))).toBe(SHA);
	});

	it("is read where the file's way ends at a file in the build itself", async () => {
		const build = folder();
		mkdirSync(join(build, "share", "agentic-harness"), { recursive: true });
		writeFileSync(join(build, "built-from"), `${SHA}\n`);
		symlinkSync(join(build, "built-from"), join(build, FILE));

		expect(runsOf(await readLoaded(build, undefined))).toBe(SHA);
	});

	it("is left unread in a checkout, which says its own HEAD", async () => {
		repo = await freshRepo();
		const within = join(repo, "harness");
		mkdirSync(join(within, "share", "agentic-harness"), { recursive: true });
		writeFileSync(join(within, FILE), `${SHA}\n`);
		const head = await git(repo, "rev-parse", "HEAD");

		const loaded = await readLoaded(within, undefined);

		expect(loaded.head).toBe(head);
		expect(loaded, "the file is not read").not.toHaveProperty("built");
		expect(runsOf(loaded), "the checkout's commit, not the file's").toBe(head);
	});
});

describe("the commit a version's folder is named by", () => {
	it("is its name, less what a rebuild adds", () => {
		expect(commitNamed(`/opt/h/versions/${SHA}`)).toBe(SHA);
		expect(commitNamed(`/opt/h/versions/${SHA}+1795740138`)).toBe(SHA);
		expect(commitNamed(`${SHA}+1795740138`)).toBe(SHA);
	});

	it("is nothing where the name is no commit's", () => {
		expect(commitNamed("/opt/h/versions/unread")).toBeUndefined();
		expect(commitNamed(`/opt/h/versions/${SHA.slice(0, 12)}`)).toBeUndefined();
		expect(commitNamed(`/opt/h/versions/${SHA}x`)).toBeUndefined();
		expect(commitNamed("/opt/h/current")).toBeUndefined();
	});
});

describe("the mirror an install keeps of its package's repository", () => {
	const made: string[] = [];
	afterEach(() => {
		for (const dir of made.splice(0))
			rmSync(dir, { recursive: true, force: true });
	});

	it("is the install's mirror.git, for a version in it", () => {
		const install = mkdtempSync(join(tmpdir(), "loaded-mirror-"));
		made.push(install);
		mkdirSync(join(install, "mirror.git"));
		writeFileSync(
			join(install, "mirror.git", "HEAD"),
			"ref: refs/heads/main\n",
		);

		expect(mirrorOf(join(install, "versions", SHA))).toBe(
			join(install, "mirror.git"),
		);
		expect(mirrorOf(join(install, "releases", SHA))).toBe(
			join(install, "mirror.git"),
		);
	});

	it("is nothing for a folder that is no version, or an install that keeps none", () => {
		const install = mkdtempSync(join(tmpdir(), "loaded-mirror-"));
		made.push(install);

		expect(mirrorOf(join(install, "versions", SHA)), "no mirror").toBe(
			undefined,
		);
		mkdirSync(join(install, "mirror.git"));
		expect(mirrorOf(join(install, "versions", SHA)), "an empty folder").toBe(
			undefined,
		);
		writeFileSync(
			join(install, "mirror.git", "HEAD"),
			"ref: refs/heads/main\n",
		);
		expect(mirrorOf(join(install, "current")), "the link").toBeUndefined();
		expect(mirrorOf(install), "the install itself").toBeUndefined();
	});
});

describe("reading what runs from git", () => {
	let repo: string | undefined;
	afterEach(() => {
		if (repo) disposeRepo(repo);
		repo = undefined;
	});

	it("reads the commit of the repository a package is one folder of, and counts only what differs in that folder", async () => {
		repo = await freshRepo();
		const within = join(repo, "harness");
		mkdirSync(within);
		writeFileSync(join(within, "package.json"), "{}\n");
		await git(repo, "add", "-A");
		await git(repo, "commit", "-qm", "the package");
		writeFileSync(join(repo, "elsewhere.txt"), "x");
		writeFileSync(join(within, "new.txt"), "x");

		const loaded = await readLoaded(within, undefined);

		expect(loaded.head).toBe(await git(repo, "rev-parse", "HEAD"));
		expect(loaded.uncommitted, "what differs in its folder alone").toBe(1);
	});

	it("reads the checkout's commit and counts what differs from it", async () => {
		repo = await freshRepo();
		writeFileSync(join(repo, "new.txt"), "x");
		const loaded = await readLoaded(repo, "/opt/harness");
		expect(loaded.head).toMatch(/^[0-9a-f]{40}$/);
		expect(loaded.uncommitted).toBe(1);
		expect(loaded.install).toBe("/opt/harness");
	});

	it("reads nothing from git where there is no checkout", async () => {
		const loaded = await readLoaded("/", undefined);
		expect(loaded).toEqual({ root: "/" });
	});

	// Every conversation a host starts or wakes asks which code runs, and
	// each git it started was forked from the loop the others wait on:
	// 459 ms of one turn in a soak of twelve (13 November).
	it("reads the commit from git's files, and asks git once a load what differs", async () => {
		repo = await freshRepo();
		const watch = watchSpawns();
		try {
			const first = await readLoaded(repo, undefined);
			const again = await readLoaded(repo, undefined);
			expect(again).toEqual(first);
		} finally {
			watch.stop();
		}
		expect(
			watch.started.map(({ how, program }) => `${how} ${program}`),
			"git asked only what differs, once",
		).toEqual(["execFile git"]);
		expect((await readLoaded(repo, undefined)).head).toBe(
			await git(repo, "rev-parse", "HEAD"),
		);
	});
});

describe("a path that outlives its version", () => {
	const OLD = "1111111111111111111111111111111111111111";
	const NEW = "2222222222222222222222222222222222222222";
	const SCRIPT = join("scripts", "host-join.ts");
	let install = "";

	/** An install holding `versions` in `folder`, each with the join script, its link at the last. */
	function installIn(folder: string, ...versions: readonly string[]): void {
		install = mkdtempSync(join(tmpdir(), "install-"));
		for (const version of versions) {
			mkdirSync(join(install, folder, version, "scripts"), {
				recursive: true,
			});
			writeFileSync(join(install, folder, version, SCRIPT), "");
		}
		symlinkSync(join(folder, versions.at(-1) ?? ""), join(install, "current"));
	}

	/** An install holding `versions` under versions/, its link at the last. */
	function installWith(...versions: readonly string[]): void {
		installIn("versions", ...versions);
	}

	afterEach(() => {
		if (install !== "") rmSync(install, { recursive: true, force: true });
		install = "";
	});

	it("still reaches the file once the version it was taken from is removed", () => {
		installWith(OLD, NEW);
		const lasting = lastingPath(join(install, "versions", OLD, SCRIPT));
		rmSync(join(install, "versions", OLD), { recursive: true });
		expect(
			existsSync(lasting),
			`the path ${lasting} names a file that outlived its version`,
		).toBe(true);
		expect(lasting, "it goes through the install's link").toBe(
			join(install, "current", SCRIPT),
		);
	});

	it("reaches the file through the link from the former releases/ folder too", () => {
		installIn("releases", OLD, NEW);
		expect(
			lastingPath(join(install, "releases", OLD, SCRIPT)),
			"it goes through the install's link",
		).toBe(join(install, "current", SCRIPT));
	});

	it("keeps the version's own path when the link's version lacks the file", () => {
		installWith(OLD, NEW);
		rmSync(join(install, "versions", NEW, SCRIPT));
		const file = join(install, "versions", OLD, SCRIPT);
		expect(lastingPath(file), "the file as it was").toBe(file);
	});

	it("keeps a path outside any install, as a checkout's", () => {
		const file = join("/src", "tree", SCRIPT);
		expect(
			lastingPath(file, () => true),
			"the checkout's own path",
		).toBe(file);
	});
});
