/**
 * A strict command of a pi that is itself inside a strict run.
 *
 * A node may start a whole pi inside pi-fence's strict run, which
 * tells it `PI_SANDBOX=strict` (`fence-run-strict-told.test.ts`), so
 * the pi lays the strict profile round each command it runs. Inside
 * that run the home folder is closed, the machine's package config
 * with it, and on 16 December 2026 every command of such a pi on a
 * cloud machine was refused for the rows it couldn't read. The run it
 * is in was judged by those rows before it began, and Landlock laid
 * again only narrows, so such a pi fences its commands without them.
 * It knows where it is by what the strict rules alone hand a command.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { MachineHidden } from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import {
	STRICT_TMPDIR,
	strictCommand,
	temporaryFolders,
} from "../../../../lib/internal/sandbox/strict-rules.ts";

let base: string;
let home: string;
let work: string;

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "strict-within-strict-")));
	home = join(base, "home");
	work = join(base, "work");
	for (const folder of [home, work]) mkdirSync(folder, { recursive: true });
});

afterEach(() => rmSync(base, { recursive: true, force: true }));

/** The node's worker socket, as a machine with one serves it. */
const WORKER = "/run/mycelium/work-worker.sock";

/** What a closed home says of the machine's rows. */
const UNREAD: MachineHidden = {
	refused: "the package config of this machine is closed to this command",
};

const STRICT: Sandbox = {
	kind: "strict",
	landrun: "/bin/landrun",
	grants: () => ({ read: [], write: [] }),
};

/** What a strict run hands the command it runs, for its session `name`. */
function handed(name: string): NodeJS.ProcessEnv {
	const temporary = join(temporaryFolders(home), name);
	return { TMPDIR: temporary, [STRICT_TMPDIR]: temporary };
}

/** What a home whose config reads says where its rows refuse the run. */
const READ_AND_REFUSED: MachineHidden = {
	refused: "a row of this machine lies above a place the fence lays",
	read: [],
};

/**
 * The text a strict command of a pi started with `env` runs as, where
 * the machine says `rows` of what it hides.
 */
function wrapped(env: NodeJS.ProcessEnv, rows: MachineHidden = UNREAD): string {
	const place = {
		cwd: work,
		env: { PATH: "/bin", MYCELIUM_WORKER_SOCKET: WORKER, ...env },
	};
	const wrap = wrapFor(STRICT, place, home, () => rows);
	if (!wrap) throw new Error("no wrap for a strict sandbox");
	return wrap("true");
}

describe("a pi inside a strict run", () => {
	it("knows it by the folder the strict rules alone hand a command", () => {
		expect(
			strictCommand(home, handed("s-1")),
			"a marked folder of the sandbox's own makes a strict command",
		).toBe(true);
	});

	it("is none whose temporary folder nothing marked", () => {
		const { TMPDIR } = handed("s-1");

		expect(
			strictCommand(home, { TMPDIR }),
			"a temporary folder with no mark makes no strict command",
		).toBe(false);
	});

	it("is none whose mark names another folder than its temporary one", () => {
		const env = { ...handed("s-1"), [STRICT_TMPDIR]: join(base, "other") };

		expect(
			strictCommand(home, env),
			"a mark naming another folder makes no strict command",
		).toBe(false);
	});

	it("is none whose marked folder lies outside the sandbox's own", () => {
		const elsewhere = join(base, "tmp", "s-1");
		const env = { TMPDIR: elsewhere, [STRICT_TMPDIR]: elsewhere };

		expect(
			strictCommand(home, env),
			"a marked folder outside the sandbox's own makes no strict command",
		).toBe(false);
	});
});

describe("a strict command of a pi inside a strict run", () => {
	it("runs under landrun though the machine's rows can't be read there", () => {
		const text = wrapped(handed("s-1"));

		expect(text).toContain("'/bin/landrun'");
		expect(text).not.toContain(UNREAD.refused);
	});

	it("is let through to no worker socket, by rule or by variable", () => {
		const text = wrapped(handed("s-1"));

		expect(text).not.toContain("/run/mycelium");
		expect(text).not.toContain("MYCELIUM_WORKER_SOCKET");
	});

	it("is judged by the machine's rows where it can read them, so their refusal holds", () => {
		const text = wrapped(handed("s-1"), READ_AND_REFUSED);

		expect(text).toContain(READ_AND_REFUSED.refused);
		expect(text).not.toContain("'/bin/landrun'");
	});

	it("is refused outside one, where rows that can't be read may hide its folder", () => {
		const text = wrapped({});

		expect(text).toContain(UNREAD.refused);
		expect(text).not.toContain("'/bin/landrun'");
	});
});
