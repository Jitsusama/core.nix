/**
 * Every door that lays or judges a fence reads the places a machine
 * hides of its own from the home folder's own config, where nothing
 * hands it a reading. Each door has a case here that lays a config
 * file on the disk and hands in no reader, so a door whose default
 * stopped reading the machine's file, or read it and laid the
 * package's list alone, fails here; the suites beside this one hand
 * each door a reading of their own and couldn't tell. The cases that
 * do hand one here hold what a door does with it. The home is made up
 * wherever a door takes one. The census, the pre-flight's check and a
 * conversation's copy read this machine's own home, so for their
 * cases the made-up home is named as the process's own.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { loadPackageConfigSync } from "../../../../lib/internal/config/loader.ts";
import {
	fenceArgs,
	fenceRefusesRead,
} from "../../../../lib/internal/fence/fence.ts";
import { fenceCensus } from "../../../../lib/internal/fence/fence-census.ts";
import { censusHere } from "../../../../lib/internal/fence/fence-census-here.ts";
import {
	FENCE_HIDDEN,
	HiddenUntold,
	type MachineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import { foldersMadeFirst } from "../../../../lib/internal/fence/fence-home.ts";
import {
	hiddenToProbe,
	hiddenUnread,
	rowsRead,
} from "../../../../lib/internal/fence/fence-preflight-checks.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { roomLayout } from "../../../../lib/internal/room/layout.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { fileToolRefusal } from "../../../../lib/internal/sandbox/sandbox-files.ts";
import { quoted } from "../../../../lib/internal/sandbox/sandbox-shell.ts";
import { fenceReadRefusal } from "../../../../lib/internal/sandbox/session-file-fence.ts";
import {
	closedPaths,
	strictStartsIn,
} from "../../../../lib/internal/sandbox/unfenced-folder.ts";
import { deciding } from "./support/mac-profile.ts";

type Loader = typeof import("../../../../lib/internal/config/loader.ts");

// The loader as it is, each read of a config counted. Only a door
// loaded after this is laid reads by it: one loaded before this file
// ran holds the loader itself, so the case that counts loads its doors
// afresh.
vi.mock("../../../../lib/internal/config/loader.ts", async (original) => {
	const loader = await original<Loader>();
	return {
		...loader,
		loadPackageConfigSync: vi.fn(loader.loadPackageConfigSync),
	};
});

/** A config naming one folder for its machine to hide. */
const ROWS = JSON.stringify({
	sections: { workplace: { hidden: [{ home: ".local/state/tideline/" }] } },
});

/** A config that tried to say something and can't be read. */
const BROKEN = "{ half";

const FENCE: Sandbox = {
	kind: "fence",
	bwrap: "/bin/bwrap",
	landrun: "/bin/landrun",
	grants: () => ({ read: [], write: [] }),
};

let base: string;
let home: string;
let work: string;
/** The folder the made-up machine hides, and a file kept in it. */
let tool: string;
let login: string;

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "rows-from-home-")));
	home = join(base, "home");
	work = join(base, "work");
	tool = join(home, ".local/state/tideline");
	login = join(tool, "skiff/credentials.json");
	for (const folder of [
		work,
		join(home, "work"),
		join(home, ".local/state/pi"),
		dirname(login),
	]) {
		mkdirSync(folder, { recursive: true });
	}
	writeFileSync(login, "{}");
	writeFileSync(join(work, "notes.md"), "work\n");
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(base, { recursive: true, force: true });
});

/** Lay `text` as the made-up home's own config. */
function lay(text: string): void {
	const config = packageConfigPath({}, home);
	mkdirSync(dirname(config), { recursive: true });
	writeFileSync(config, text);
}

describe("a command a sandbox wraps, handed no reading", () => {
	const wrapped = (): string => {
		const wrap = wrapFor(FENCE, { cwd: work, env: { PATH: "/bin" } }, home);
		if (!wrap) throw new Error("no wrap for the sandbox");
		return wrap("true");
	};
	const emptied = () =>
		["--tmpfs", tool, "--remount-ro", tool].map(quoted).join(" ");

	it("finds emptied the folder its home's config names, and untouched where it names none", () => {
		const unnamed = wrapped();
		lay(ROWS);

		expect(wrapped(), "the config's row is laid").toContain(emptied());
		expect(unnamed, "no config, no hide").not.toContain("tideline");
	});

	// A row's folder not there yet is made as the fence is laid, so the
	// command finds it emptied and lays nothing at its name.
	it("finds emptied a folder its home's config names that wasn't there, made first", () => {
		const later = join(home, ".local/state/shoal");
		lay(
			JSON.stringify({
				sections: { workplace: { hidden: [{ home: ".local/state/shoal/" }] } },
			}),
		);

		expect(wrapped()).toContain(
			["--tmpfs", later, "--remount-ro", later].map(quoted).join(" "),
		);
	});

	// A command whose working folder lies in a place the fence hides
	// would start in the folder the fence emptied and find nothing of
	// its work, with no word of why. A folder that only holds such a
	// place is the ordinary one: the place is emptied within it.
	it("doesn't run in a working folder that lies in a place its home's config hides, and runs in one that holds it", () => {
		lay(ROWS);
		const inside = join(tool, "skiff");
		const wrapIn = (cwd: string) =>
			wrapFor(FENCE, { cwd, env: { PATH: "/bin" } }, home)?.("true") ?? "";

		const text = wrapIn(inside);

		expect(text, "it ends refused").toMatch(/exit 126$/);
		expect(text, "in words").toContain(
			`The fence runs no command in ${inside}, which lies in ${tool}, a place it hides: the command would find that folder empty. Start the session in the folder it works on.`,
		);
		expect(text, "no fence is laid").not.toContain("/bin/bwrap");
		expect(wrapIn(join(home, "work")), "a folder beside it").toContain(
			"/bin/bwrap",
		);
		expect(
			wrapIn(join(home, ".local/state")),
			"the folder holding it",
		).toContain("/bin/bwrap");
	});

	it("doesn't run where that config can't be read", () => {
		lay(BROKEN);
		const text = wrapped();

		expect(text, "it ends refused").toMatch(/exit 126$/);
		expect(text, "the reader's words").toContain("nothing fenced runs");
		expect(text, "no fence is laid").not.toContain("/bin/bwrap");
	});
});

describe("one of pi's file tools, handed no reading", () => {
	const read = (path: string) =>
		fileToolRefusal(
			{ toolName: "read", input: { path } },
			{
				cwd: work,
				env: { PI_SANDBOX: "fence" },
				home,
				grants: () => ({ read: [], write: [] }),
			},
		);

	it("reads nothing in the folder its home's config names, and reads there where it names none", () => {
		const unnamed = read(login);
		lay(ROWS);

		expect(read(login), "the config's row refuses it").toContain("didn't run");
		expect(unnamed, "no config, no refusal").toBeUndefined();
	});

	it("runs on no file where that config can't be read", () => {
		lay(BROKEN);

		expect(read(join(work, "notes.md"))).toContain(
			"PI_SANDBOX=fence didn't let read run: this machine's package config couldn't be read: it isn't JSON",
		);
	});
});

// Every door above hands the fence the rows it read, so what the
// fence does where a caller forgets them is held here alone: it reads
// the machine's config itself, and lays nothing by the package's list
// alone where that can't be read.
describe("the fence itself, handed no rows", () => {
	/** A folder within an entry the fence keeps read-only, made before one. */
	const WITHIN = ".local/state/pi/shoal/";
	const BOTH = JSON.stringify({
		sections: {
			workplace: {
				hidden: [{ home: ".local/state/tideline/" }, { home: WITHIN }],
			},
		},
	});
	const place = () => ({ home, runtimeDir: undefined });
	const told = () => ({
		emptied: fenceArgs(place()).includes(tool),
		refused: fenceRefusesRead(login, place()),
		madeFirst: foldersMadeFirst(home).includes(
			join(home, ".local/state/pi/shoal"),
		),
	});

	it("empties, refuses and makes first what its home's config names, and none of it where it names none", () => {
		const unnamed = told();
		lay(BOTH);

		expect({ unnamed, named: told() }).toEqual({
			unnamed: { emptied: false, refused: false, madeFirst: false },
			named: { emptied: true, refused: true, madeFirst: true },
		});
	});

	it.each([
		["lays no arguments", () => fenceArgs({ home, runtimeDir: undefined })],
		[
			"judges no read",
			() => fenceRefusesRead(login, { home, runtimeDir: undefined }),
		],
		["names no folder to make first", () => foldersMadeFirst(home)],
	])("%s where that config can't be read", (_what, asked) => {
		lay(BROKEN);

		expect(asked).toThrow(HiddenUntold);
	});
});

describe("a run pi-fence lays, handed no reading", () => {
	const made = () =>
		fenceRunText(
			{ kind: "fence", folder: join(home, "work"), words: ["true"] },
			{
				env: {},
				home,
				platform: "darwin",
				sandboxExec: "/usr/bin/sandbox-exec",
			},
		);
	const decided = (): string => {
		const run = made();
		if (!("text" in run)) throw new Error(JSON.stringify(run));
		return String(deciding(run.text, login, "file-read*"));
	};

	it("denies a read in the folder its home's config names, and none where it names none", () => {
		const unnamed = decided();
		lay(ROWS);

		expect(decided(), "the config's row is denied").toMatch(/^\(deny /);
		expect(unnamed, "no config, no rule of its own").not.toMatch(/^\(deny /);
	});

	it("isn't made where that config can't be read", () => {
		lay(BROKEN);

		expect(JSON.stringify(made())).toContain(
			"{\"refused\":\"this machine's package config couldn't be read: it isn't JSON",
		);
	});
});

describe("each door, handed no reading", () => {
	// A door that read its rows and then left a layer under it to read
	// them again by its own default would lay one fence by two readings,
	// which a count of a reader handed in can't show. A file tool under
	// the agent fence is the one door that judges path by path, and a
	// home reached through a link is judged by two fences, so both are
	// counted: a reading lost on the way down would be made again for
	// each path and each fence. The second of those fences stands at the
	// home with its links followed, so it would read the config by that
	// spelling, and the count for the linked home takes both.
	it("reads the home's config once for all it lays", async () => {
		lay(ROWS);
		const config = packageConfigPath({}, home);
		const linked = join(base, "linked");
		symlinkSync(home, linked);
		const throughLink = packageConfigPath({}, linked);
		// A cloud machine's layout is its own reading, made once for the
		// process by whichever asks first (`room/layout.ts`), and a fence
		// asks it for the folders it keeps. It is asked here, so what is
		// counted below is the fence's own reading of its rows.
		roomLayout(home);
		roomLayout(linked);
		vi.resetModules();
		const sandbox = await import("../../../../lib/internal/sandbox/sandbox.ts");
		const files = await import(
			"../../../../lib/internal/sandbox/sandbox-files.ts"
		);
		const run = await import("../../../../lib/internal/fence/fence-run.ts");
		const reads = (at: string) =>
			vi
				.mocked(loadPackageConfigSync)
				.mock.calls.filter(([path]) => path === at).length;
		const counted = (act: () => unknown, at = [config]): number => {
			const all = () => at.reduce((sum, one) => sum + reads(one), 0);
			const before = all();
			act();
			return all() - before;
		};
		const fenced = (toolName: string, input: object, as = home) =>
			files.fileToolRefusal(
				{ toolName, input },
				{
					cwd: work,
					env: { PI_SANDBOX: "fence" },
					home: as,
					grants: () => ({ read: [], write: [] }),
				},
			);

		expect({
			wrap: counted(() =>
				sandbox.wrapFor(
					FENCE,
					{ cwd: work, env: { PATH: "/bin" } },
					home,
				)?.("true"),
			),
			search: counted(() =>
				files.fileToolRefusal(
					{ toolName: "grep", input: { pattern: "x", path: "~" } },
					{
						cwd: work,
						env: { PI_SANDBOX: "strict" },
						home,
						grants: () => ({ read: [], write: [] }),
					},
				),
			),
			fencedSearch: counted(() => fenced("grep", { pattern: "x", path: work })),
			fencedWrite: counted(() =>
				fenced("write", { path: join(work, "notes.md"), content: "w" }),
			),
			throughLink: counted(
				() => fenced("grep", { pattern: "x", path: work }, linked),
				[throughLink, config],
			),
			run: counted(() =>
				run.fenceRunText(
					{ kind: "strict", folder: join(home, "work"), words: ["true"] },
					{
						env: {},
						home,
						platform: "darwin",
						sandboxExec: "/usr/bin/sandbox-exec",
					},
				),
			),
		}).toEqual({
			wrap: 1,
			search: 1,
			fencedSearch: 1,
			fencedWrite: 1,
			throughLink: 1,
			run: 1,
		});
	});
});

describe("what judges this machine's own fence, handed no reading", () => {
	/** Have the made-up home be this machine's, its config holding `text`. */
	const readingAs = (text: string): void => {
		lay(text);
		vi.stubEnv("HOME", home);
	};

	it("takes the census by the folder the config names", () => {
		readingAs(ROWS);
		let hidden: readonly string[] = [];

		censusHere(
			{ proc: join(base, "no-proc"), stage: false },
			() => undefined,
			undefined,
			(place) => {
				hidden = place.hidden ?? [];
				return fenceCensus(place);
			},
		);

		expect(hidden, "the machine's row").toContain(".local/state/tideline/");
		expect(hidden, "beside the package's own").toEqual(
			expect.arrayContaining([...FENCE_HIDDEN.home]),
		);
	});

	it("takes no census where the config can't be read", () => {
		readingAs(BROKEN);
		const said: string[] = [];

		const status = censusHere(
			{ proc: join(base, "no-proc"), stage: false },
			(text) => said.push(text),
		);
		const opening =
			"No census: this machine's package config couldn't be read: it isn't JSON (";

		expect({ status, said: said.join("").slice(0, opening.length) }).toEqual({
			status: 1,
			said: opening,
		});
	});
});

describe("what the pre-flight probes under a home", () => {
	const from = "/home/someone/.config/pi/tern/config.json";

	it("fails by the home's own config, handed no reading, where it can't be read", async () => {
		lay(BROKEN);
		vi.stubEnv("HOME", home);
		const opening =
			"this machine's package config couldn't be read: it isn't JSON (";

		const verdict = await hiddenUnread({
			session: "a-conversation",
			repo: work,
			scratch: base,
			heavy: false,
		});

		expect({
			outcome: verdict.outcome,
			said: verdict.said.slice(0, opening.length),
		}).toEqual({ outcome: "failed", said: opening });
	});

	it("holds the folder and the file a machine names of its own, where each is there to read", () => {
		const token = join(home, ".config/shoal/token");
		mkdirSync(dirname(token), { recursive: true });
		writeFileSync(token, "t");
		const named = hiddenToProbe(
			{
				places: [
					{ home: ".local/state/tideline/" },
					{ home: ".config/shoal/token" },
					{ home: ".local/state/kestrel/" },
				],
				from,
			},
			home,
		);
		const unnamed = hiddenToProbe({ places: [], from }, home);

		expect(
			{
				folder: named.folders.includes(join(home, ".local/state/tideline/")),
				file: named.paths.includes(token),
				missing: named.folders.some((folder) => folder.includes("kestrel")),
			},
			"the rows named, but the one with nothing in it",
		).toEqual({ folder: true, file: true, missing: false });
		expect(
			[...unnamed.folders, ...unnamed.paths].filter(
				(path) => path.includes("tideline") || path === token,
			),
			"a machine naming none probes neither",
		).toEqual([]);
	});

	// What the check's pass says of the machine's rows: a row probed by
	// nothing is named, so one that names the wrong place shows.
	it("tells how many rows a machine named, their file and which hold nothing to probe", () => {
		const machine = {
			places: [
				{ home: ".local/state/tideline/" },
				{ home: ".local/state/kestrel/" },
			],
			from,
		};

		expect(rowsRead(machine, home)).toEqual({
			rows: 2,
			from,
			nothing: [2],
			untold: [],
		});
	});
});

describe("the folder a strict pi starts in", () => {
	const from = "/home/someone/.config/pi/tern/config.json";
	const names: MachineHidden = {
		places: [{ home: ".local/state/tideline/" }],
		from,
	};

	/** Where it starts asked for `cwd`, and how often the workspace was asked. */
	const starting = (
		cwd: string,
		machine: MachineHidden,
		workspace = join(base, "workspace"),
	) => {
		let asked = 0;
		const folder = strictStartsIn(cwd, home, machine, () => {
			asked++;
			return workspace;
		});
		return { folder, asked };
	};

	it("holds closed, handed no list, the folder its home's config names", () => {
		const unnamed = closedPaths(home, false, false, false);
		lay(ROWS);

		expect({
			unnamed: unnamed.includes(tool),
			named: closedPaths(home, false, false, false).includes(tool),
		}).toEqual({ unnamed: false, named: true });
	});

	it("is the workspace's, for a folder lying in what the machine hides of its own", () => {
		mkdirSync(join(base, "workspace"));

		expect(starting(dirname(login), names)).toEqual({
			folder: join(base, "workspace"),
			asked: 1,
		});
	});

	it("stays where a workspace would be no better", () => {
		expect(starting(dirname(login), names, home).folder).toBeUndefined();
	});

	it("stays, the workspace never asked, where strict reads in the folder", () => {
		expect(starting(work, names)).toEqual({ folder: undefined, asked: 0 });
	});

	it("stays and doesn't throw where the machine's rows couldn't be read", () => {
		const unread = { refused: "the rows can't be told" };

		expect(starting(dirname(login), unread)).toEqual({
			folder: undefined,
			asked: 0,
		});
	});
});

describe("a copy pi's own process makes for a conversation", () => {
	const unread = () => ({ refused: "the rows can't be told" });
	const conversation = () =>
		({
			cwd: work,
			sessionManager: { getSessionId: () => "a-conversation" },
		}) as unknown as ExtensionContext;
	/** What a file tool says of a read the fence refuses. */
	const HIDDEN = "didn't run";

	beforeEach(() => vi.stubEnv("HOME", home));
	afterEach(() => vi.unstubAllEnvs());

	it.each([
		["unfenced", undefined],
		["fenced", "fence"],
	])(
		"is refused, handed no reading, for a place its home's config names, where the conversation runs %s",
		(_how, sandbox) => {
			vi.stubEnv("PI_SANDBOX", sandbox);
			const before = fenceReadRefusal(login, conversation());
			lay(ROWS);

			expect({
				before,
				named: fenceReadRefusal(login, conversation())?.includes(HIDDEN),
				plain: fenceReadRefusal(join(work, "notes.md"), conversation()),
			}).toEqual({ before: undefined, named: true, plain: undefined });
		},
	);

	it("is judged by the package's list alone where no row could be read and the conversation runs unfenced, since it is who mends the config", () => {
		vi.stubEnv("PI_SANDBOX", undefined);

		expect({
			plain: fenceReadRefusal(join(work, "notes.md"), conversation(), unread),
			named: fenceReadRefusal(login, conversation(), unread),
			key: fenceReadRefusal(
				join(home, ".ssh/id_a_made_up_key"),
				conversation(),
				unread,
			)?.includes(HIDDEN),
		}).toEqual({ plain: undefined, named: undefined, key: true });
	});

	// The mend itself: the write guard asks this of the config's own
	// path before it lets the mending write through, and a refusal
	// there would leave the machine no session able to mend the file
	// by pi's tools.
	it.each([
		["isn't JSON", () => lay(BROKEN)],
		[
			"is a link that leads nowhere",
			() => {
				const config = packageConfigPath({}, home);
				mkdirSync(dirname(config), { recursive: true });
				symlinkSync(join(home, "gone"), config);
			},
		],
	])(
		"lets an unfenced conversation at the config itself where it %s, handed no reading",
		(_how, broken) => {
			vi.stubEnv("PI_SANDBOX", undefined);
			broken();

			expect(
				fenceReadRefusal(packageConfigPath({}, home), conversation()),
			).toBeUndefined();
		},
	);

	// A row the disk contradicts, or another config home naming more,
	// refuses fenced work after the home's rows were read whole: a
	// fenced command can bring the first about, so the unfenced
	// conversation still keeps the rows that read.
	it("is still refused for a row that read, where the conversation runs unfenced and another row stops fenced work", () => {
		vi.stubEnv("PI_SANDBOX", undefined);
		mkdirSync(join(home, ".local/state/skiff/token"), { recursive: true });
		lay(
			JSON.stringify({
				sections: {
					workplace: {
						hidden: [
							{ home: ".local/state/tideline/" },
							{ home: ".local/state/skiff/token" },
						],
					},
				},
			}),
		);

		expect({
			named: fenceReadRefusal(login, conversation())?.includes(HIDDEN),
			plain: fenceReadRefusal(join(work, "notes.md"), conversation()),
		}).toEqual({ named: true, plain: undefined });
	});

	it("is refused, as its tools are, where the conversation is fenced", () => {
		vi.stubEnv("PI_SANDBOX", "fence");

		expect(
			fenceReadRefusal(join(work, "notes.md"), conversation(), unread),
		).toBe("PI_SANDBOX=fence didn't let read run: the rows can't be told");
	});
});
