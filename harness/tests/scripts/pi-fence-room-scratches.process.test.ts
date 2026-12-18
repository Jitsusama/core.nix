/**
 * pi-fence on a machine laid out as a cloud room, as that room's node
 * starts it: node running the script as it stands, in a home of the
 * test's own whose config tells a room's layout, with nothing in its
 * environment saying where the hyphae's scratches lie. A room keeps
 * them in its node's cache, under the room's root, and its launchers
 * hand a run no variable for it, so the fence is held here to finding
 * them by the machine's layout: a run writes the scratch its temporary
 * folder names and no other hypha's, nor the staging beside them,
 * whatever its caller set or left out.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sandboxFor } from "../../lib/internal/sandbox/sandbox.ts";
import { ownConfigPath } from "../../lib/internal/workplace/own-config.ts";

const HARNESS = join(import.meta.dirname, "..", "..");
const SCRIPT = join(HARNESS, "scripts", "pi-fence.ts");

/** What keeps node quiet about a package that names no type. */
const QUIET = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/** How long a run is given: a fence is laid in a second or two. */
const WITHIN_MS = 30_000;

/** The hypha whose scratch a run is handed, and another's beside it. */
const MINE = "QEST-20261218-MINE00";
const OTHER = "QEST-20261218-OTHER0";

/** Whether this machine lays the agent fence for a command. */
const fenceLaid =
	process.platform === "linux" &&
	sandboxFor({ PI_SANDBOX: "fence" }).kind === "fence";

describe.skipIf(!fenceLaid)("pi-fence on a machine laid out as a room", () => {
	let top = "";
	let home = "";
	let room = "";
	/** Where the room's node keeps every hypha's scratch. */
	let scratches = "";
	/** Where the home's own cache would keep them, off a room. */
	let cached = "";

	/** Lays a home whose config tells a room rooted at `root`. */
	const tell = (root: string): void => {
		const config = ownConfigPath(home);
		mkdirSync(dirname(config), { recursive: true });
		writeFileSync(
			config,
			JSON.stringify({
				version: 1,
				sections: { workplace: { room: { root, store: "reef.git" } } },
			}),
		);
	};

	/** Lays both hyphae's scratches, and the carries' staging, in `store`. */
	const lay = (store: string): void => {
		mkdirSync(join(store, MINE, "tmp"), { recursive: true });
		mkdirSync(join(store, OTHER), { recursive: true });
		mkdirSync(join(store, ".carrying"), { recursive: true });
	};

	beforeEach(() => {
		top = realpathSync(mkdtempSync(join(tmpdir(), "pi-fence-room-")));
		home = join(top, "home");
		room = join(top, "room");
		scratches = join(
			room,
			"node",
			"cache",
			"pi",
			"agentic-harness.pi",
			"quest-workspace",
		);
		cached = join(
			home,
			".cache",
			"pi",
			"agentic-harness.pi",
			"quest-workspace",
		);
		mkdirSync(home, { recursive: true });
		// What marks a machine's disk a room's: its trees folder and its
		// bare repository's objects.
		mkdirSync(join(room, "trees"), { recursive: true });
		mkdirSync(join(room, "reef.git", "objects"), { recursive: true });
		lay(scratches);
		tell(room);
	});

	afterEach(() => {
		rmSync(top, { recursive: true, force: true });
	});

	/**
	 * Runs `script` through pi-fence in `folder`, as a caller outside pi
	 * does, with `said` alone of pi's and the cache's variables in its
	 * environment, and answers how it ended with what it said.
	 */
	const fenced = (
		folder: string,
		script: string,
		said: Record<string, string> = {},
	): { readonly status: number | null; readonly said: string } => {
		const own = Object.entries(process.env).filter(
			([name]) =>
				!name.startsWith("PI_") &&
				!name.startsWith("XDG_") &&
				name !== "TMPDIR",
		);
		const ran = spawnSync(
			"node",
			[QUIET, SCRIPT, "--kind", "fence", "--folder", folder, "--"].concat(
				"sh",
				"-c",
				script,
			),
			{
				env: { ...Object.fromEntries(own), HOME: home, ...said },
				encoding: "utf8",
				timeout: WITHIN_MS,
			},
		);
		return {
			status: ran.status,
			said: `${ran.stdout}\n${ran.stderr}\n${ran.error?.message ?? ""}`,
		};
	};

	/** Tries a new file at each of `paths`, going on past one refused. */
	const touching = (...paths: readonly string[]): string =>
		paths.map((path) => `touch ${path}`).join("; ");

	it("writes the scratch its temporary folder names and no other hypha's, with nothing said of where they lie", () => {
		// Scratches made before the room named its store, in the home's.
		lay(cached);
		const mine = join(scratches, MINE);
		const ran = fenced(
			mine,
			touching(
				join(scratches, OTHER, "probe"),
				join(scratches, ".carrying", "probe"),
				join(scratches, "probe"),
				join(cached, OTHER, "probe"),
				join(mine, "probe"),
			),
			{ TMPDIR: join(mine, "tmp") },
		);
		expect(
			existsSync(join(cached, OTHER, "probe")),
			"a scratch left in the home's cache",
		).toBe(false);
		expect(
			existsSync(join(scratches, OTHER, "probe")),
			`another hypha's scratch: ${ran.said}`,
		).toBe(false);
		expect(
			existsSync(join(scratches, ".carrying", "probe")),
			"the carries' staging",
		).toBe(false);
		expect(existsSync(join(scratches, "probe")), "their root").toBe(false);
		expect(existsSync(join(mine, "probe")), `its own: ${ran.said}`).toBe(true);
	});

	// Its temporary folder alone names the scratch a run may write, as
	// under a caller that names the store: the folder it runs in is its
	// asker's word, and a link in one would hand it another hypha's.
	it("writes no scratch where its temporary folder names none, the one its folder lies in included", () => {
		const mine = join(scratches, MINE);
		const ran = fenced(
			join(mine, "tmp"),
			touching(join(scratches, OTHER, "probe"), join(mine, "probe")),
		);
		expect(
			existsSync(join(scratches, OTHER, "probe")),
			`another hypha's scratch: ${ran.said}`,
		).toBe(false);
		expect(
			existsSync(join(mine, "probe")),
			`the one its folder lies in: ${ran.said}`,
		).toBe(false);
	});

	// The folders above the store lie in ground a fenced command writes.
	// A run that read the machine as no room once one was moved would
	// take the home's cache as its root and keep nothing of the room's.
	it("still reads the machine a room where the folders above its store were moved aside", () => {
		lay(cached);
		renameSync(dirname(scratches), join(dirname(scratches), "..", "aside"));
		const mine = join(cached, MINE);
		const ran = fenced(mine, touching(join(mine, "probe")), {
			TMPDIR: join(mine, "tmp"),
		});
		expect(
			existsSync(join(mine, "probe")),
			`a scratch in the home's cache, no root on a room: ${ran.said}`,
		).toBe(false);
	});

	it("writes no scratch of the room's where its caller says they lie elsewhere", () => {
		const elsewhere = join(top, "elsewhere");
		lay(elsewhere);
		const mine = join(elsewhere, MINE);
		const ran = fenced(
			mine,
			touching(
				join(scratches, OTHER, "probe"),
				join(scratches, MINE, "probe"),
				join(elsewhere, OTHER, "probe"),
				join(mine, "probe"),
			),
			{ TMPDIR: join(mine, "tmp"), PI_QUEST_WORKSPACES: elsewhere },
		);
		expect(
			existsSync(join(scratches, OTHER, "probe")),
			`another hypha's scratch on the room: ${ran.said}`,
		).toBe(false);
		expect(
			existsSync(join(scratches, MINE, "probe")),
			"the room's scratch of its own hypha's name",
		).toBe(false);
		expect(
			existsSync(join(elsewhere, OTHER, "probe")),
			"another hypha's scratch where its caller says",
		).toBe(false);
		expect(existsSync(join(mine, "probe")), `its own: ${ran.said}`).toBe(true);
	});

	it("reads the home's own cache as before on a machine that is no room", () => {
		// A root that holds no room's marks.
		tell(join(top, "no-room"));
		lay(cached);
		const mine = join(cached, MINE);
		const ran = fenced(
			mine,
			touching(join(cached, OTHER, "probe"), join(mine, "probe")),
			{ TMPDIR: join(mine, "tmp") },
		);
		expect(
			existsSync(join(cached, OTHER, "probe")),
			`another hypha's scratch: ${ran.said}`,
		).toBe(false);
		expect(existsSync(join(mine, "probe")), `its own: ${ran.said}`).toBe(true);
	});
});
