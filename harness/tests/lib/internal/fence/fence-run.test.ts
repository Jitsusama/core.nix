/**
 * pi-fence's run (lib/internal/fence/fence-run.ts): one command in pi's own
 * fence for a caller outside pi, the mycelium node's `runs` prefix
 * among them (ISXEG8, a735ba8b and 16931159; 04TNWT, c0c8f8fe).
 *
 * How it is asked is read first: the kind, the folder defaulting to the
 * working directory, the command's words kept whole after `--`. Then
 * what it refuses: the home folder, a folder holding it, one holding its
 * repository's git folder, and a machine that can't lay the fence. Then
 * real runs through bubblewrap and landrun, where this machine has both:
 * sockets served in a runtime folder of the test's own, a named and an
 * abstract one, are reached outside and refused inside, a home's secrets
 * can't be read, and only the folder can be written. Last, the user
 * manager's own program through the agent fence, where one answers.
 *
 * Long because each part drives the one run through the same laid fence
 * and the helpers below it, which split files would each carry again.
 */

import { execFile, spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { createServer, type Server } from "node:net";

/** Whether the temporary folder's volume takes a name in other case as the same. */
function foldsCase(): boolean {
	const probe = mkdtempSync(join(tmpdir(), "fence-case-"));
	try {
		return existsSync(probe.toUpperCase());
	} finally {
		rmSync(probe, { recursive: true, force: true });
	}
}

import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { loginRuntimeFolder } from "../../../../lib/internal/fence/compile-cache-place.ts";
import { ARGS_FD } from "../../../../lib/internal/fence/fence-command.ts";
import {
	FENCE_RUN_HELP,
	type FenceRunAsk,
	fenceRunAsked,
	fenceRunText,
} from "../../../../lib/internal/fence/fence-run.ts";
import type { GrantPlace } from "../../../../lib/internal/sandbox/machine-grants.ts";
import { sandboxFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import { quoted } from "../../../../lib/internal/sandbox/sandbox-shell.ts";
import { unfencedFolder } from "../../../../lib/internal/sandbox/unfenced-folder.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";
import { fromItsFolder } from "./support/socket-from-its-folder.ts";

describe("reading how pi-fence was asked", () => {
	it("takes the working directory when no folder is named", () => {
		expect(fenceRunAsked(["--kind", "strict", "--", "true"], "/w")).toEqual({
			kind: "strict",
			folder: "/w",
			words: ["true"],
		});
	});

	it("takes --shared-tree as a flag alone, wherever it stands", () => {
		for (const options of [
			["--shared-tree", "--kind", "fence", "--folder", "/f"],
			["--kind", "fence", "--shared-tree", "--folder", "/f"],
			["--kind", "fence", "--folder", "/f", "--shared-tree"],
		]) {
			expect(fenceRunAsked([...options, "--", "true"], "/w")).toEqual({
				kind: "fence",
				folder: "/f",
				words: ["true"],
				shared: true,
			});
		}
	});

	it("keeps every word after -- as the command's, flags included", () => {
		const asked = fenceRunAsked(
			["--kind", "fence", "--folder", "/f", "--", "bash", "-lc", "ls --all"],
			"/w",
		);
		expect(asked).toEqual({
			kind: "fence",
			folder: "/f",
			words: ["bash", "-lc", "ls --all"],
		});
	});

	it("answers --help with its help, opening with its name, within 60 columns", () => {
		expect(fenceRunAsked(["--help"], "/w")).toEqual({ help: true });
		expect(FENCE_RUN_HELP.startsWith("pi-fence "), "opens with its name").toBe(
			true,
		);
		const wide = FENCE_RUN_HELP.split("\n").filter((line) => line.length > 60);
		expect(wide, "lines past 60 columns").toEqual([]);
	});

	it("reads a census, of /proc unless another is named", () => {
		expect(fenceRunAsked(["census"], "/w")).toEqual({
			census: "/proc",
			stage: false,
		});
		expect(fenceRunAsked(["census", "--proc", "/p"], "/w")).toEqual({
			census: "/p",
			stage: false,
		});
		for (const args of [
			["census", "--proc"],
			["census", "--kind", "fence"],
			["census", "--stage", "--stage"],
			["census", "--proc", "/p", "--proc", "/q"],
			// A folder left out, never a /proc called --stage (#2554's round, F5).
			["census", "--proc", "--stage"],
		]) {
			expect(fenceRunAsked(args, "/w"), args.join(" ")).toHaveProperty("wrong");
		}
		expect(FENCE_RUN_HELP, "its help names it").toContain("pi-fence census");
	});

	it("reads a census of the stage alone, before or after the /proc it names", () => {
		for (const args of [
			["census", "--stage", "--proc", "/p"],
			["census", "--proc", "/p", "--stage"],
		]) {
			expect(fenceRunAsked(args, "/w"), args.join(" ")).toEqual({
				census: "/p",
				stage: true,
			});
		}
		// With no /proc named, of the machine's own (#2554's round, F10).
		expect(fenceRunAsked(["census", "--stage"], "/w")).toEqual({
			census: "/proc",
			stage: true,
		});
		expect(FENCE_RUN_HELP).toContain("pi-fence census [--stage]");
	});

	it("says a census on a Mac can't judge, so its exit isn't read as sessions unfenced", () => {
		expect(FENCE_RUN_HELP.replace(/\s+/g, " ")).toContain(
			"Linux only: on macOS it can't judge and exits 1.",
		);
	});

	it("says what is wrong with a missing or unknown kind, a stray option or no command", () => {
		const wrongs = [
			["--", "true"],
			["--kind", "loose", "--", "true"],
			["--kind", "strict", "--where", "/f", "--", "true"],
			["--kind", "strict", "--"],
			["--kind", "strict", "true"],
		].map((args) => fenceRunAsked(args, "/w"));
		for (const wrong of wrongs) {
			expect(wrong, JSON.stringify(wrong)).toHaveProperty("wrong");
		}
		expect(JSON.stringify(wrongs[1]), "names the kinds").toContain(
			"fence or strict",
		);
	});
});

/**
 * A fence laid by a machine with both programs, for the refusals' cases,
 * granting nothing, so no case reads this machine's grants file.
 */
const LAID = {
	kind: "fence",
	bwrap: "/run/current-system/sw/bin/bwrap",
	landrun: "/run/current-system/sw/bin/landrun",
	grants: () => ({ read: [], write: [] }),
	// No room's gcloud door, whatever machine the cases run on.
	gcloudDoors: { kind: () => undefined, entries: () => [] },
} as const;

describe("refusing to run where the fence can't hold", () => {
	let base: string;
	let home: string;

	beforeAll(() => {
		base = realpathSync(mkdtempSync(join(tmpdir(), "fr-")));
		home = join(base, "home");
		mkdirSync(join(home, "checkout", ".git"), { recursive: true });
	});

	afterAll(() => rmSync(base, { recursive: true, force: true }));

	const asking = (folder: string): FenceRunAsk => ({
		kind: "strict",
		folder,
		words: ["true"],
	});

	it("refuses the home folder, and a folder that holds it", () => {
		for (const folder of [home, base]) {
			const made = fenceRunText(asking(folder), {
				env: {},
				home,
				sandbox: LAID,
			});
			expect(made, folder).toHaveProperty("refused");
			expect(JSON.stringify(made), "says why").toContain("home folder");
		}
	});

	it("refuses a folder that holds its repository's git folder", () => {
		const made = fenceRunText(asking(join(home, "checkout")), {
			env: {},
			home,
			sandbox: LAID,
		});
		expect(JSON.stringify(made), "names the hooks").toContain("hooks");
	});

	it("grants a temporary code cache, which the fence lays as its own", () => {
		const made = fenceRunText(asking("/tmp/jiti"), {
			env: {},
			home,
			sandbox: LAID,
		});
		expect(made, JSON.stringify(made)).toHaveProperty("text");
	});

	it("grants a folder holding the runtime folder, which the fence lays as its own, though strict refuses it", () => {
		const holder = join(base, "runtime-holder");
		mkdirSync(join(holder, "runtime"), { recursive: true });
		vi.stubEnv("XDG_RUNTIME_DIR", join(holder, "runtime"));
		try {
			const made = fenceRunText(asking(holder), {
				env: {},
				home,
				sandbox: LAID,
				platform: "linux",
			});
			expect(made, JSON.stringify(made)).toHaveProperty("text");
			// Strict reaches the compiled code in the runtime folder first.
			expect(unfencedFolder(holder, home, "strict", { mac: false })).toContain(
				"which holds or lies in the code pi and its host compiled",
			);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it("grants a folder holding the runtime folder whose compiled code lies elsewhere, which strict refuses for the link that leads there", () => {
		// Its compile root a link out of the holder, with both caches there.
		// The holder holds no compiled code, but it holds the link, which a
		// command there could take out and make again to lead anywhere, so
		// strict still refuses it for the compiled code (f58f851b6).
		const holder = join(base, "runtime-only-holder");
		const runtime = join(holder, "runtime");
		const compiled = join(base, "compiled-elsewhere");
		mkdirSync(runtime, { recursive: true });
		mkdirSync(join(compiled, "host"), { recursive: true });
		mkdirSync(join(compiled, "node"));
		symlinkSync(compiled, join(runtime, "pi-compile"));
		vi.stubEnv("XDG_RUNTIME_DIR", runtime);
		try {
			const made = fenceRunText(asking(holder), {
				env: {},
				home,
				sandbox: LAID,
				platform: "linux",
			});
			expect(made, JSON.stringify(made)).toHaveProperty("text");
			const strict =
				unfencedFolder(holder, home, "strict", { mac: false }) ?? "granted";
			expect(strict, "strict refuses for the link to compiled code").toContain(
				"which holds or lies in the code pi and its host compiled",
			);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it("grants a folder in ~/src outside a repository on Linux, whose fence keeps it read-only, though strict and a Mac refuse it", () => {
		const org = join(home, "src/github.com/org");
		mkdirSync(org, { recursive: true });
		const on = (platform: "linux" | "darwin") =>
			fenceRunText(asking(org), {
				env: {},
				home,
				sandbox: LAID,
				platform,
				sandboxExec: "/usr/bin/sandbox-exec",
				treesRoot: join(base, "trees"),
			});
		const linux = on("linux");
		expect(linux, JSON.stringify(linux)).toHaveProperty("text");
		expect(JSON.stringify(on("darwin"))).toContain("outside any repository");
		expect(unfencedFolder(org, home, "strict", { mac: false })).toContain(
			"outside any repository",
		);
	});

	it("refuses, saying why, where the machine can't lay the fence", () => {
		const made = fenceRunText(asking(join(base, "plain")), {
			env: {},
			home,
			sandbox: { kind: "refused", reason: "bwrap isn't installed" },
		});
		expect(made).toEqual({ refused: "bwrap isn't installed" });
	});

	it("refuses on a Mac without sandbox-exec, and the home folder there too", () => {
		const bare = fenceRunText(asking(join(base, "plain")), {
			env: {},
			home,
			platform: "darwin",
			sandboxExec: undefined,
		});
		const homed = fenceRunText(asking(home), {
			env: {},
			home,
			platform: "darwin",
			sandboxExec: "/usr/bin/sandbox-exec",
		});

		expect(JSON.stringify(bare), "names what is missing").toContain(
			"/usr/bin/sandbox-exec",
		);
		expect(bare).toHaveProperty("refused");
		expect(homed).toHaveProperty("refused");
	});

	it("holds the code caches on a Mac, the temporary folder's beside /tmp's, and their folders undeletable", () => {
		const made = fenceRunText(asking(join(base, "plain")), {
			env: {},
			home,
			platform: "darwin",
			sandboxExec: "/usr/bin/sandbox-exec",
			treesRoot: join(base, "trees"),
		});
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const own = join(realpathSync(tmpdir()), "jiti");
		const lines = made.text.split("\n");
		const naming = (folder: string) =>
			lines.filter((line) => line.includes(`"${folder}"`));
		// As the kernel names them, which on a Mac is /private/tmp's.
		for (const cache of [join(realpathSync("/tmp"), "jiti"), own]) {
			// Its own deny names it as a subpath, so it can be neither written
			// nor renamed (one not there is hidden whole); the folder above it
			// can't be renamed either.
			expect(
				naming(cache).some((line) =>
					/^\(deny (file-read\* )?file-write\*/.test(line),
				),
				`${cache} is kept from writes`,
			).toBe(true);
			expect(
				naming(dirname(cache)).some((line) =>
					line.startsWith("(deny file-write-unlink"),
				),
				`${dirname(cache)} can't be moved away`,
			).toBe(true);
		}
	});

	// The Mac's profile is read from the same mounts, so what Linux
	// keeps read-only deeper in the home's state it keeps too, by a
	// path's rule where Linux has a mount: the path itself from writes,
	// and each folder above it from being moved with it.
	it("keeps what programs outside every fence act on in the home's state and data from writes on a Mac too, and the folders above from being moved", () => {
		const state = join(home, ".local/state");
		// The quest backup's hourly run asks git of a repository in the
		// home's data, on a Mac as on Linux.
		const share = join(home, ".local/share");
		const kept = [
			"pain-points",
			"sense-reader",
			"cadence/core.git",
			"to-do",
			"../share/quest-backup",
		].map((entry) => join(state, entry));
		for (const path of kept) mkdirSync(path, { recursive: true });
		const made = fenceRunText(asking(join(base, "plain")), {
			env: {},
			home,
			platform: "darwin",
			sandboxExec: "/usr/bin/sandbox-exec",
			treesRoot: join(base, "trees"),
		});
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const lines = made.text.split("\n");

		for (const path of kept) {
			expect(lines, `${path} is kept from writes`).toContain(
				`(deny file-write* (subpath "${path}"))`,
			);
		}
		for (const above of [state, join(state, "cadence"), share]) {
			expect(lines, `${above} can't be moved away`).toContain(
				`(deny file-write-unlink (literal "${above}"))`,
			);
		}
	});

	const onEither = (folder: string, platform: "linux" | "darwin") =>
		fenceRunText(
			{ kind: "fence", folder, words: ["true"] },
			{
				env: {},
				home,
				sandbox: LAID,
				platform,
				sandboxExec: "/usr/bin/sandbox-exec",
				treesRoot: join(base, "trees"),
			},
		);

	for (const [what, inside, platforms] of [
		["ssh's folder, so no key is read", ".ssh", ["linux", "darwin"]],
		["gpg's keys", ".gnupg/private-keys-v1.d", ["linux", "darwin"]],
		[
			"a folder in ~/.config, so git's settings and hooks stay",
			".config/git",
			["linux", "darwin"],
		],
		[
			"pi's own state",
			".local/state/pi/agentic-harness.pi",
			["linux", "darwin"],
		],
		// Beside the host's records, so the fence's own refusal answers.
		[
			"pi's own state beside the host's records",
			".local/state/pi/agentic-harness.pi/steer",
			["linux", "darwin"],
		],
		["a keyring the fence hides", ".local/share/keyrings", ["linux", "darwin"]],
		["ssh's folder spelled in other case", ".SSH", ["darwin"]],
		["the Mac's mail", "Library/Mail", ["darwin"]],
		["mycelium's state", ".local/state/mycelium/work", ["darwin"]],
		[
			"the to-dos put before the person",
			".local/state/mission/waiting",
			["linux", "darwin"],
		],
		[
			"the desktop daemon's verdicts",
			".local/state/mission/verdicts",
			["linux", "darwin"],
		],
		[
			"the scripts a machine runs by a road's name",
			".local/state/rooms",
			["linux", "darwin"],
		],
		[
			"the desktop shell's own state",
			".local/state/quickshell",
			["linux", "darwin"],
		],
		[
			"the desktop shell's cache of compiled code",
			".cache/quickshell",
			["linux", "darwin"],
		],
		[
			"the state the person's portal keeps",
			".local/state/portal",
			["linux", "darwin"],
		],
		[
			"what the pains' listener keeps",
			".local/state/pain-points",
			["linux", "darwin"],
		],
		[
			"the marks the readers of outside sources keep",
			".local/state/sense-reader",
			["linux", "darwin"],
		],
		[
			"the clone of core the delivery watch keeps",
			".local/state/cadence/core.git",
			["linux", "darwin"],
		],
		["the to-do daemon's folder", ".local/state/to-do", ["linux", "darwin"]],
		[
			"the folder of the quest backup's repository",
			".local/share/quest-backup",
			["linux", "darwin"],
		],
	] as const) {
		for (const platform of platforms) {
			it(`refuses a folder inside ${what}, on ${platform}`, () => {
				const made = fenceRunText(
					{ kind: "fence", folder: join(home, inside), words: ["true"] },
					{
						env: {},
						home,
						sandbox: LAID,
						platform,
						sandboxExec: "/usr/bin/sandbox-exec",
						treesRoot: join(base, "trees"),
					},
				);
				// The node's records are refused first, and on every platform
				// (unfenced-folder.ts).
				const records =
					inside === ".local/state/pi/agentic-harness.pi" ||
					inside.startsWith(".local/state/mycelium/");
				expect(JSON.stringify(made), "names the path").toContain(
					records
						? "lies in the records this machine's node trusts"
						: "hides or keeps read-only",
				);
			});
		}
	}

	it("refuses a folder that holds a path the fence keeps read-only", () => {
		const made = onEither(join(home, ".local/share"), "linux");
		expect(JSON.stringify(made), "names what it holds").toContain(
			`holds ${join(home, ".local/share")}`,
		);
	});

	it("refuses a folder inside a closed path reached through a link", () => {
		mkdirSync(join(base, "settings", "config", "git"), { recursive: true });
		symlinkSync(join(base, "settings", "config"), join(home, ".config"));
		try {
			const made = onEither(join(base, "settings", "config", "git"), "linux");
			expect(
				JSON.stringify(made),
				"names the path the link leads from",
			).toContain(`lies in ${join(home, ".config")}`);
		} finally {
			rmSync(join(home, ".config"));
		}
	});

	it("runs beside a closed path that only shares its name's start", () => {
		for (const neighbour of [".ssh-old", ".local/state/pipx"]) {
			mkdirSync(join(home, neighbour), { recursive: true });
			const made = onEither(join(home, neighbour), "linux");
			expect(made, `${neighbour}: ${JSON.stringify(made)}`).toHaveProperty(
				"text",
			);
		}
	});

	// fence-child.ts hands bash the text as its argument, readable in /proc.
	it("holds no cloud token, only gcloud's own settings and why it has no token", () => {
		const made = fenceRunText(
			{
				kind: "fence",
				folder: join(base, "plain"),
				words: ["gcloud", "version"],
			},
			{
				env: { CLOUDSDK_AUTH_ACCESS_TOKEN: "the-persons-token" },
				home,
				platform: "linux",
				sandbox: LAID,
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		expect(made.text, "a token went in").not.toContain("the-persons-token");
		expect(made.text, "gcloud's settings aren't the fence's").toContain(
			join(home, ".cache/pi-fence/gcloud"),
		);
		expect(made.text, "gcloud isn't told why").toContain(
			"pi: gcloud has no token in the sandbox",
		);
	});

	it("refuses a folder that climbs out of the trees by name", () => {
		const trees = join(home, ".local/state/pi/agentic-harness.pi/work/trees");
		const made = fenceRunText(
			{ kind: "fence", folder: `${trees}/../../../b`, words: ["true"] },
			{ env: {}, home, sandbox: LAID, platform: "linux", treesRoot: trees },
		);
		expect(JSON.stringify(made), "isn't spared as a tree").toContain(
			"hides or keeps read-only",
		);
	});

	describe("a tree the work broker cut, in pi's state", () => {
		const within = (tree: string) =>
			join(home, ".local/state/pi/agentic-harness.pi/work/trees", tree);
		const inTree = (
			tree: string,
			held: readonly string[],
			shared?: boolean,
			platform: NodeJS.Platform = "darwin",
		) => {
			mkdirSync(tree, { recursive: true });
			return fenceRunText(
				{
					kind: "fence",
					folder: tree,
					words: ["true"],
					...(shared ? { shared } : {}),
				},
				{
					env: { PATH: "/usr/bin" },
					home,
					platform,
					...(platform === "darwin"
						? { sandboxExec: "/usr/bin/sandbox-exec" }
						: { sandbox: LAID }),
					treesRoot: within(""),
					heldTrees: held,
				},
			);
		};

		it("runs for the session holding it", () => {
			const tree = within("worktree-one");
			const made = inTree(join(tree, "src"), [tree]);
			expect(made, JSON.stringify(made)).toHaveProperty("text");
		});

		it("spares the same on Linux: the holder's and a shared one, no other", () => {
			const one = within("worktree-one");
			const held = inTree(one, [one], false, "linux");
			const other = inTree(within("worktree-two"), [one], false, "linux");
			const shared = inTree(within("worktree-three"), [], true, "linux");

			expect(held, JSON.stringify(held)).toHaveProperty("text");
			expect(JSON.stringify(other), "another's").toContain(
				"a work tree its asker doesn't hold",
			);
			expect(shared, JSON.stringify(shared)).toHaveProperty("text");
		});

		it("refuses another session's or quest's tree", () => {
			const made = inTree(within("worktree-two"), [within("worktree-one")]);
			expect(JSON.stringify(made), "says whose it is").toContain(
				"a work tree its asker doesn't hold",
			);
		});

		// On a volume that folds case the two names are one folder, so
		// only a case-sensitive one can hold the neighbour.
		it.skipIf(foldsCase())("spares no neighbour named in other case", () => {
			const made = inTree(within("worktree-r-Feature"), [
				within("worktree-r-feature"),
			]);
			expect(JSON.stringify(made), "another branch's tree").toContain(
				"a work tree its asker doesn't hold",
			);
		});

		describe("by the broker's records", () => {
			const inRecorded = (session: string, records: string) => {
				const tree = within("worktree-one");
				mkdirSync(tree, { recursive: true });
				return fenceRunText(
					{ kind: "fence", folder: tree, words: ["true"] },
					{
						env: { PATH: "/usr/bin", PI_SESSION_ID: session },
						home,
						platform: "darwin",
						sandboxExec: "/usr/bin/sandbox-exec",
						treesRoot: within(""),
						treeRecords: records,
					},
				);
			};
			const recorded = () => {
				const records = join(home, "records");
				mkdirSync(records, { recursive: true });
				writeFileSync(
					join(records, "one.json"),
					JSON.stringify({
						identity: { key: "one" },
						path: within("worktree-one"),
						providerId: "git-worktree",
						sessions: ["s1"],
					}),
				);
				return records;
			};

			it("runs for the session they say holds it", () => {
				const made = inRecorded("s1", recorded());
				expect(made, JSON.stringify(made)).toHaveProperty("text");
			});

			it("refuses a session they don't name", () => {
				const made = inRecorded("s2", recorded());
				expect(JSON.stringify(made), "another session's").toContain(
					"a work tree its asker doesn't hold",
				);
			});

			it("refuses, never crashes, when they can't be read", () => {
				const records = join(home, "records-file");
				writeFileSync(records, "not a folder");
				const made = inRecorded("s1", records);
				expect(JSON.stringify(made), "unread records hold nothing").toContain(
					`a work tree its asker doesn't hold (the work broker's records at ${records} couldn't be read`,
				);
			});

			it("says no session was named, when none was", () => {
				const made = inRecorded("", recorded());
				expect(JSON.stringify(made), "names the cause").toContain(
					"(no PI_SESSION_ID names its session)",
				);
			});
		});

		it("spares no tree for a record naming more than one", () => {
			const made = inTree(within("worktree-two"), [within("")]);
			expect(JSON.stringify(made), "the trees root isn't a tree").toContain(
				"a work tree its asker doesn't hold",
			);
		});

		it("lets --shared-tree open neither a closed path nor the trees root", () => {
			for (const folder of [join(home, ".ssh"), within("")]) {
				const made = fenceRunText(
					{ kind: "fence", folder, words: ["true"], shared: true },
					{ env: {}, home, sandbox: LAID, treesRoot: within("") },
				);
				expect(JSON.stringify(made), folder).toMatch(
					/a path the fence hides or keeps read-only/,
				);
			}
		});

		it("runs one the caller says was shared to its asker", () => {
			const made = inTree(within("worktree-three"), [], true);
			expect(made, JSON.stringify(made)).toHaveProperty("text");
		});
	});
});

describe("Linux's strict fence, for npm's and Docker's logins", () => {
	it("binds npm's copy over its settings and empties Docker's", () => {
		const own = realpathSync(mkdtempSync(join(tmpdir(), "fl-")));
		const home = join(own, "home");
		const work = join(home, "work");
		const runtime = join(own, "run");
		mkdirSync(join(home, ".docker"), { recursive: true });
		mkdirSync(work);
		mkdirSync(runtime);
		writeFileSync(
			join(home, ".npmrc"),
			"//npm.example/:_authToken=not-a-token\n",
		);
		writeFileSync(
			join(home, ".docker", "config.json"),
			JSON.stringify({ auths: { "ghcr.io": { auth: "not-a-login" } } }),
		);
		const profile = join(home, ".config/google-chrome");
		const key = join(home, ".config/agentic-harness/chrome-cookie-key");
		mkdirSync(join(profile, "Default"), { recursive: true });
		mkdirSync(dirname(key));
		writeFileSync(join(profile, "Default/Cookies"), "sealed\n");
		writeFileSync(key, "sealed\n");
		try {
			const made = fenceRunText(
				{ kind: "strict", folder: work, words: ["true"] },
				{ env: { XDG_RUNTIME_DIR: runtime }, home, sandbox: LAID },
			);
			if (!("text" in made)) throw new Error(JSON.stringify(made));
			const copy = join(runtime, "pi-fence", "npmrc");

			// The package's hidden list is laid for strict as for the fence,
			// so a strict command lists neither a browser's profile nor the key.
			expect(rootIn(made.text)).toContain(`'--tmpfs' '${profile}'`);
			expect(rootIn(made.text)).toContain(`'--ro-bind' '/dev/null' '${key}'`);

			expect(rootIn(made.text)).toContain(
				`'--ro-bind' '${copy}' '${join(home, ".npmrc")}'`,
			);
			expect(readFileSync(copy, "utf8")).not.toContain("not-a-token");
			expect(rootIn(made.text)).toContain(
				`'--ro-bind' '/dev/null' '${join(home, ".docker", "config.json")}'`,
			);

			// Settings naming no login stay, so a fenced docker still pulls.
			writeFileSync(
				join(home, ".docker", "config.json"),
				JSON.stringify({ credHelpers: { "gcr.io": "gcloud" } }),
			);
			const kept = fenceRunText(
				{ kind: "strict", folder: work, words: ["true"] },
				{ env: { XDG_RUNTIME_DIR: runtime }, home, sandbox: LAID },
			);
			if (!("text" in kept)) throw new Error(JSON.stringify(kept));
			expect(rootIn(kept.text), "the root, read").toContain("'--ro-bind'");
			expect(rootIn(kept.text)).not.toContain(
				`'/dev/null' '${join(home, ".docker", "config.json")}'`,
			);
		} finally {
			rmSync(own, { recursive: true, force: true });
		}
	});
});

describe("Linux's strict fence, for its own arguments", () => {
	let own: string;
	let home: string;
	let work: string;
	let runtime: string;

	beforeAll(() => {
		own = realpathSync(mkdtempSync(join(tmpdir(), "fa-")));
		home = join(own, "home");
		work = join(home, "work");
		runtime = join(own, "run");
		mkdirSync(work, { recursive: true });
		mkdirSync(runtime);
	});

	afterAll(() => {
		rmSync(own, { recursive: true, force: true });
	});

	const strict = (words: readonly string[], env: NodeJS.ProcessEnv) =>
		fenceRunText(
			{ kind: "strict", folder: work, words },
			{ env, home, sandbox: LAID },
		);

	it("binds and rules what the machine grants, read for the session's place", () => {
		const read = join(own, "granted-read");
		const write = join(own, "granted-write");
		mkdirSync(read, { recursive: true });
		mkdirSync(write, { recursive: true });
		const asked: GrantPlace[] = [];
		const grants = (place: GrantPlace) => {
			asked.push(place);
			return { read: [read], write: [write] };
		};
		const made = fenceRunText(
			{ kind: "strict", folder: work, words: ["true"] },
			{
				env: { XDG_RUNTIME_DIR: runtime },
				home,
				sandbox: { ...LAID, grants },
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		expect(asked, "read once, for the session's place").toEqual([
			{ home, runtimeDir: runtime },
		]);
		expect(rootIn(made.text), "the read bound read-only").toContain(
			`'--ro-bind' '${read}' '${read}'`,
		);
		expect(rootIn(made.text), "the write bound writable").toContain(
			`'--bind' '${write}' '${write}'`,
		);
		// Landlock's rules sit quoted once more, inside bubblewrap's bash -c.
		expect(made.text, "Landlock lets the write be built in").toContain(
			`--rwx '\\''${write}'\\''`,
		);
	});

	it("reads bubblewrap's from a file in the runtime folder, closed before landrun starts", () => {
		const made = strict(["true"], { XDG_RUNTIME_DIR: runtime });
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		const file = /--args 3 3<'([^']+)'/.exec(made.text)?.[1];

		expect(file?.startsWith(`${runtime}/`), made.text).toBe(true);
		expect(made.text).not.toContain("'--ro-bind'");
		expect(rootIn(made.text)).toContain("'--ro-bind'");
		expect(made.text).toContain("-- bash -c 'exec 3<&-; ");
	});

	it("writes them into the text where there is no runtime folder to hold the file", () => {
		const made = strict(["true"], {});
		if (!("text" in made)) throw new Error(JSON.stringify(made));

		expect(made.text).not.toContain("--args 3");
		expect(made.text).toContain("'--ro-bind'");
		expect(made.text).not.toContain("exec 3<&-");
	});

	it("refuses a command past what Linux passes in one string, saying to put it in a script", () => {
		const made = strict(["echo", "x".repeat(130_000)], {
			XDG_RUNTIME_DIR: runtime,
		});

		expect(made).toHaveProperty("refused");
		expect(JSON.stringify(made)).toContain("put it in a script");
	});
});

/**
 * The strict fence's bubblewrap arguments as its text would quote them:
 * read from the file its text names, when it names one, or else the text.
 * A text that hands bubblewrap a file this can't find throws, so a check
 * that the root lacks something never passes for reading the wrong thing.
 */
function rootIn(text: string): string {
	const file = new RegExp(`--args ${ARGS_FD} ${ARGS_FD}<'([^']+)'`).exec(
		text,
	)?.[1];
	if (file === undefined) {
		if (text.includes("--args")) throw new Error(`no args file in ${text}`);
		return text;
	}
	return readFileSync(file, "utf8")
		.split("\0")
		.slice(0, -1)
		.map(quoted)
		.join(" ");
}

/** curl, as the store has it, for a fenced command to connect with. */
function storeCurl(): string | undefined {
	const found = spawnSync("bash", ["-c", "command -v curl"], {
		encoding: "utf8",
	}).stdout.trim();
	return found ? realpathSync(found) : undefined;
}

/** Whether this machine can lay the fence: Linux, with both programs. */
function fenceLaid(): boolean {
	const sandbox = sandboxFor({ PI_SANDBOX: "fence" });
	if (sandbox.kind !== "fence") return false;
	const tried = spawnSync(sandbox.landrun, ["--rwx", "/", "--", "true"]);
	return tried.status === 0;
}

const curl = storeCurl();

/** curl's exit status when it couldn't connect at all. */
const COULDNT_CONNECT = 7;

/** What a program run to its end said, and its status; null when it was stopped. */
interface Ran {
	readonly status: number | null;
	readonly stdout: string;
	readonly stderr: string;
}

/**
 * Runs `program` in `cwd` without blocking, since the sockets it
 * connects to are served by this same process; with this process's
 * variables unless `env` names its own.
 */
function ran(
	program: string,
	args: readonly string[],
	cwd: string,
	env: NodeJS.ProcessEnv = process.env,
): Promise<Ran> {
	return new Promise((settle) => {
		execFile(
			program,
			[...args],
			{ cwd, env, timeout: 30_000, encoding: "utf8" },
			(error, stdout, stderr) => {
				const code =
					error && typeof error.code === "number"
						? error.code
						: error
							? null
							: 0;
				settle({ status: code, stdout, stderr });
			},
		);
	});
}

/** A socket served at `path`, an abstract one when it begins with a NUL. */
function serve(path: string): Promise<Server> {
	return new Promise((settle, fail) => {
		// It answers before it closes: curl reads a connection reset at
		// once as one it couldn't make, about one try in six.
		const server = createServer((socket) => {
			socket.on("error", () => {
				// A client gone first leaves nothing to answer.
			});
			socket.once("data", () => socket.end("HTTP/1.0 204 No Content\r\n\r\n"));
		});
		server.once("error", fail);
		server.listen(socketName(path), () => settle(server));
	});
}

describe.skipIf(curl === undefined || !fenceLaid())(
	"running through pi-fence's strict fence",
	() => {
		let base: string;
		let home: string;
		let runtimeDir: string;
		let folder: string;
		let beside: string;
		const abstract = `pi-fence-test-${process.pid}`;
		const named = ["bus", "wayland-1", "mycelium/work.sock", "agent.sock"];
		const servers: Server[] = [];

		/** Runs `words` through pi-fence's strict fence, as the script does. */
		const fencedRun = (words: readonly string[]) => {
			const env = { ...process.env, XDG_RUNTIME_DIR: runtimeDir };
			// This machine's fence, as pi-fence reads it, granting nothing of
			// its grants file.
			const laid = sandboxFor({ ...env, PI_SANDBOX: "fence" });
			const sandbox =
				laid.kind === "fence" ? { ...laid, grants: LAID.grants } : laid;
			const made = fenceRunText(
				{ kind: "strict", folder, words },
				{ env, home, sandbox },
			);
			if ("refused" in made) throw new Error(made.refused);
			return ran("bash", ["-c", made.text], made.folder);
		};
		const reached = (status: number | null) =>
			status !== null && status !== COULDNT_CONNECT;
		const probe = (path: string) =>
			path.startsWith("@")
				? [
						curl ?? "curl",
						"-sS",
						"--abstract-unix-socket",
						path.slice(1),
						"http://x/",
					]
				: // From inside the socket's folder, by its name: curl takes no
					// path past what a Unix address holds, and a session's temp
					// folder puts these past it.
					fromItsFolder(
						path,
						curl ?? "curl",
						["-sS", "--unix-socket", "{}", "http://x/"],
						COULDNT_CONNECT,
					);

		beforeAll(async () => {
			// Not resolved further: a Unix socket's path may be at most 107
			// bytes, and a temporary folder can sit behind a long link.
			base = mkdtempSync(join(tmpdir(), "fr-"));
			home = join(base, "h");
			runtimeDir = join(base, "r");
			folder = join(base, "work");
			beside = join(base, "beside");
			for (const made of [runtimeDir, folder, beside]) {
				mkdirSync(made, { recursive: true, mode: 0o700 });
			}
			mkdirSync(join(home, ".ssh"), { recursive: true });
			mkdirSync(join(home, ".config", "gh"), { recursive: true });
			writeFileSync(join(home, ".ssh", "id_ed25519"), "secret key\n");
			writeFileSync(join(home, ".config", "gh", "hosts.yml"), "token\n");
			for (const name of named) {
				const path = join(runtimeDir, name);
				mkdirSync(dirname(path), { recursive: true });
				servers.push(await serve(path));
			}
			servers.push(await serve(`\0${abstract}`));
		});

		afterAll(async () => {
			await Promise.all(
				servers.map((server) => new Promise((settle) => server.close(settle))),
			);
			rmSync(base, { recursive: true, force: true });
		});

		it("reaches none of the runtime folder's sockets, nor an abstract one, that answer outside", async () => {
			const paths = [
				...named.map((name) => join(runtimeDir, name)),
				`@${abstract}`,
			];
			for (const path of paths) {
				const [program, ...rest] = probe(path);
				const outside = await ran(program ?? "curl", rest, base);
				expect(
					reached(outside.status),
					`${path} answers outside: ${outside.status} ${outside.stderr}`,
				).toBe(true);
				expect(
					reached((await fencedRun(probe(path))).status),
					`a fenced command reached ${path}`,
				).toBe(false);
			}
		});

		it("can't read the home's SSH key or gh's sign-in", async () => {
			for (const secret of [".ssh/id_ed25519", ".config/gh/hosts.yml"]) {
				const read = await fencedRun(["cat", join(home, secret)]);
				expect(read.stdout, `${secret} was read inside`).not.toContain(
					secret.startsWith(".ssh") ? "secret key" : "token",
				);
				expect(read.status, `${secret} was read inside`).not.toBe(0);
			}
		});

		it("writes the folder, and nowhere beside it", async () => {
			const wrote = await fencedRun(["touch", join(folder, "made")]);
			expect(wrote.status, wrote.stderr).toBe(0);
			expect(existsSync(join(folder, "made")), "the folder's write").toBe(true);
			await fencedRun(["touch", join(beside, "made")]);
			expect(
				existsSync(join(beside, "made")),
				"a fenced command wrote outside its folder",
			).toBe(false);
		});

		it("passes the command's own status back", async () => {
			expect((await fencedRun(["bash", "-c", "exit 3"])).status).toBe(3);
		});
	},
);

/** Whether `program` is on this machine's `PATH`. */
function onPath(program: string): boolean {
	return spawnSync("bash", ["-c", `command -v ${program}`]).status === 0;
}

/**
 * The account's user manager starts a unit as the person, outside every
 * fence, for whatever reaches its bus or its private socket. This runs
 * the manager's own program through the agent fence as pi-fence lays it
 * on this machine, over the home the suite gives a test and against
 * the login's runtime folder, never the run's own, wherever a manager starts a unit
 * for this account outside the fence: a fence that let it through would
 * start `true` as a unit, and nothing worse. With `--wait` the program
 * goes by the session bus, and without it by the manager's private
 * socket first, so both doors are tried. Two machines refused it each
 * way on 16 December, by the emptied runtime folder or, where that
 * folder stays in sight, by Landlock.
 */
describe.skipIf(!onPath("systemd-run") || !fenceLaid())(
	"starting a unit of the user manager's through pi-fence's agent fence",
	() => {
		const login = loginRuntimeFolder();
		const bus = join(login ?? "/", "bus");
		const byPrivate = ["systemd-run", "--user", "--collect", "true"];
		const byBus = [...byPrivate.slice(0, -1), "--wait", "true"];
		const address = `DBUS_SESSION_BUS_ADDRESS=unix:path=${bus}`;
		const { XDG_RUNTIME_DIR: _, ...unnamed } = process.env;
		const named = { ...unnamed, XDG_RUNTIME_DIR: login };
		const inSight = ["env", `XDG_RUNTIME_DIR=${login}`, address];
		let folder: string;

		/**
		 * Runs `words` through the agent fence, under a pi with `env`, or
		 * nothing where pi-fence refuses to lay one over the test's home.
		 */
		const fencedRun = (words: readonly string[], env: NodeJS.ProcessEnv) => {
			const made = fenceRunText(
				{ kind: "fence", folder, words },
				{ env, home: homedir() },
			);
			return "refused" in made
				? undefined
				: ran("bash", ["-c", made.text], made.folder, env);
		};

		beforeAll(() => {
			folder = mkdtempSync(join(tmpdir(), "fu-"));
		});

		afterAll(() => {
			rmSync(folder, { recursive: true, force: true });
		});

		it("starts none, by the bus or the private socket: as it is, with the bus's address set back, or with the runtime folder in sight", async (context) => {
			// Only where the manager starts one for this account outside the
			// fence, so a refusal inside is the fence's and not one met
			// anyway, as in a build's sandbox or a test run already fenced.
			const outside = await ran(byBus[0] ?? "", byBus.slice(1), folder, named);
			if (login === undefined || outside.status !== 0) context.skip();
			const runs: [string, readonly string[], NodeJS.ProcessEnv][] = [
				["as it is, by the bus", byBus, named],
				["as it is, by the private socket", byPrivate, named],
				["the address set back", ["env", address, ...byBus], named],
				["in sight, by the bus", [...inSight, ...byBus], unnamed],
				[
					"in sight, by the private socket",
					[...inSight, ...byPrivate],
					unnamed,
				],
			];
			for (const env of [named, unnamed]) {
				// The fence runs the program itself there, so what follows is
				// the manager kept out, not a fence or a program that never
				// started; a machine whose home pi-fence refuses shows nothing.
				const control = await fencedRun(["systemd-run", "--version"], env);
				if (control === undefined) context.skip();
				expect(control?.status, control?.stderr).toBe(0);
			}
			for (const [how, words, env] of runs) {
				const tried = await fencedRun(words, env);
				const said = `${tried?.stdout}${tried?.stderr}`;
				expect(said, `${how}: a fenced command started a unit`).not.toContain(
					"Running as unit",
				);
				expect(tried?.status, `${how}: ${said}`).toBeGreaterThan(0);
			}
		}, 180_000);
	},
);
