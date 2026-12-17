/**
 * The folders a Mac's node serves its sockets in, as the system's own
 * getconf names them (lib/internal/fence/fence-node-folders.ts): the
 * road the fence and the sweep's rule take when nothing is handed in,
 * on a pretend Mac whose getconf answers from here.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";
import type { SocketDisk } from "../../../../lib/internal/fence/fence-worker-socket.ts";

type Folders =
	typeof import("../../../../lib/internal/fence/fence-node-folders.ts");
type Frees =
	typeof import("../../../../extensions/work-integration/node-word-frees.ts");
type Run = typeof import("../../../../lib/internal/fence/fence-run.ts");

/** What getconf names on this pretend Mac, and what each ask of it was handed. */
const getconf = vi.hoisted(() => ({
	cache: "",
	temporary: "",
	failing: false,
	// The environment each ask was given.
	environments: [] as unknown[],
}));

vi.mock("node:child_process", async (actual) => {
	const real = await actual<typeof import("node:child_process")>();
	return {
		...real,
		execFileSync: (...args: Parameters<typeof real.execFileSync>) => {
			const [file, argv, options] = args;
			if (file !== "/usr/bin/getconf") return real.execFileSync(...args);
			getconf.environments.push(
				options && "env" in options ? options.env : undefined,
			);
			if (getconf.failing) throw new Error("spawnSync /usr/bin/getconf EAGAIN");
			if (argv?.[0] === "DARWIN_USER_CACHE_DIR") return `${getconf.cache}/\n`;
			if (argv?.[0] === "DARWIN_USER_TEMP_DIR")
				return `${getconf.temporary}/\n`;
			throw new Error(`getconf: no such name: ${String(argv?.[0])}`);
		},
	};
});

/** A disk on which every path asked is a socket in a folder kept well. */
const sound: SocketDisk = {
	real: (path) => path,
	present: () => true,
	isSocket: () => true,
	keptByItsOwner: () => true,
};

describe("a Mac's node's folders, as getconf names them", () => {
	let account: string;
	let macNodeFolders: Folders["macNodeFolders"];
	let freesNothingFor: Frees["freesNothingFor"];
	let fenceRunText: Run["fenceRunText"];

	beforeAll(() => {
		account = realpathSync(mkdtempSync(join(tmpdir(), "node-getconf-")));
		mkdirSync(join(account, "C", "mycelium"), { recursive: true });
		mkdirSync(join(account, "T", "mycelium"), { recursive: true });
		getconf.cache = join(account, "C");
		getconf.temporary = join(account, "T");
	});

	// What getconf said is kept for good, and a miss for half a minute,
	// so each case asks a module loaded afresh.
	beforeEach(async () => {
		getconf.failing = false;
		getconf.environments.length = 0;
		vi.resetModules();
		({ macNodeFolders } = await import(
			"../../../../lib/internal/fence/fence-node-folders.ts"
		));
		({ freesNothingFor } = await import(
			"../../../../extensions/work-integration/node-word-frees.ts"
		));
		({ fenceRunText } = await import(
			"../../../../lib/internal/fence/fence-run.ts"
		));
	});

	afterEach(() => {
		vi.restoreAllMocks();
	});

	afterAll(() => {
		rmSync(account, { recursive: true, force: true });
	});

	/** A word asked on a Mac at `socket`, its kept folders the system's to name. */
	const asked = (socket: string) => ({
		reader: "/nix/store/abc-a-node-1.0/bin/mycelium",
		sockets: [socket],
		folder: "/run/a-node",
		listed: () => [],
		platform: "darwin" as const,
		disk: sound,
	});

	// A variable of the caller's could move what getconf names, so it is
	// handed none.
	it("are the two getconf names, asked with no environment", () => {
		expect(macNodeFolders("darwin")).toEqual([
			join(account, "C", "mycelium"),
			join(account, "T", "mycelium"),
		]);
		expect(getconf.environments).toEqual([{}, {}]);
	});

	it("are what the sweep's rule trusts a socket in, and nowhere else", () => {
		expect(
			freesNothingFor(asked(join(account, "C", "mycelium", "home.sock"))),
		).toBeUndefined();
		expect(
			freesNothingFor(asked(join(account, "C", "another", "home.sock"))),
		).toBe(
			`${join(account, "C", "another", "home.sock")} was asked, and it lies outside ${join(account, "C", "mycelium")} and ${join(account, "T", "mycelium")}, the folders a Mac's fence keeps a command from writing`,
		);
	});

	/** A fenced run on a Mac whose node's folders nothing hands in. */
	const running = () => {
		vi.spyOn(process, "platform", "get").mockReturnValue("darwin");
		mkdirSync(join(account, "home", "work"), { recursive: true });
		return fenceRunText(
			{ kind: "fence", folder: join(account, "home", "work"), words: ["true"] },
			{
				env: {},
				home: join(account, "home"),
				platform: "darwin",
				sandboxExec: "/usr/bin/sandbox-exec",
			},
		);
	};

	it("are what a run's fence keeps from writes", () => {
		const made = running();

		expect(made).toHaveProperty("text");
		for (const its of ["C", "T"]) {
			expect("text" in made ? made.text : "").toContain(
				`(deny file-write* (subpath "${join(account, its, "mycelium")}"))`,
			);
		}
	});

	// The sweep can't see a run that went without them, so none does.
	it("refuse a run while getconf won't answer", () => {
		getconf.failing = true;

		expect(running()).toEqual({
			refused: expect.stringContaining(
				"the fence won't start: the system didn't name the account's cache folder (getconf DARWIN_USER_CACHE_DIR)",
			),
		});
	});

	it("free nothing by the rule while getconf won't answer", () => {
		getconf.failing = true;

		expect(
			freesNothingFor(asked(join(account, "C", "mycelium", "home.sock"))),
		).toBe(
			"the system didn't name the account's cache folder (getconf DARWIN_USER_CACHE_DIR), and is asked again 30 seconds on, so which folders a Mac's fence keeps a command from writing isn't known",
		);
	});
});
