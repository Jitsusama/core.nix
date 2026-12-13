/**
 * The places a machine hides of its own reach every command a sandbox
 * wraps: read once for the wrap, laid as the package's own hides are,
 * and a machine whose rows can't be read runs nothing fenced, saying why
 * in the reader's own words. Every case hands in its own reader and a
 * made-up home, so none reads this machine's config or the person's
 * files.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { MachineHidden } from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { quoted } from "../../../../lib/internal/sandbox/sandbox-shell.ts";

let base: string;
let home: string;
let work: string;

/** How often the machine's rows were read. */
let reads: number;

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "machine-hides-")));
	home = join(base, "home");
	work = join(base, "work");
	reads = 0;
	for (const folder of [
		work,
		join(home, ".local/state/pi"),
		join(home, ".local/state/tideline/skiff"),
	]) {
		mkdirSync(folder, { recursive: true });
	}
});

afterEach(() => rmSync(base, { recursive: true, force: true }));

/** A made-up machine's rows: a folder of its own, and one in pi's state. */
const names = (): MachineHidden => {
	reads++;
	return {
		places: [
			{ home: ".local/state/tideline/" },
			{ home: ".local/state/pi/shoal/aside/" },
		],
		from: join(home, ".config/pi/tern/config.json"),
	};
};

/** A machine whose rows can't be read, in words the reader would say. */
const unread = (): MachineHidden => {
	reads++;
	return { refused: "the rows can't be told, so nothing fenced runs." };
};

const FENCE: Sandbox = {
	kind: "fence",
	bwrap: "/bin/bwrap",
	landrun: "/bin/landrun",
	grants: () => ({ read: [], write: [] }),
};

const STRICT: Sandbox = {
	kind: "strict",
	landrun: "/bin/landrun",
	grants: () => ({ read: [], write: [] }),
};

/**
 * The text `sandbox` runs `true` as in the work, its rows read by
 * `hidden`. No runtime folder is named, so bubblewrap's arguments are
 * in the text rather than in a file there.
 */
function wrapped(sandbox: Sandbox, hidden: () => MachineHidden): string {
	const wrap = wrapFor(
		sandbox,
		{ cwd: work, env: { PATH: "/bin" } },
		home,
		hidden,
	);
	if (!wrap) throw new Error("no wrap for the sandbox");
	return wrap("true");
}

describe("a fenced command on a machine that hides places of its own", () => {
	it("finds each emptied, as the package's own hides are", () => {
		const text = wrapped(FENCE, names);
		const tool = join(home, ".local/state/tideline");
		const aside = join(home, ".local/state/pi/shoal/aside");

		for (const folder of [tool, aside]) {
			expect(text, folder).toContain(
				["--tmpfs", folder, "--remount-ro", folder].map(quoted).join(" "),
			);
		}
	});

	it("has the one within pi's read-only state made first, so no command makes it later and is read there", () => {
		wrapped(FENCE, names);

		expect(
			existsSync(join(home, ".local/state/pi/shoal/aside")),
			"the folder is there before any command runs",
		).toBe(true);
	});

	it("is laid by one reading of the rows", () => {
		wrapped(FENCE, names);

		expect(reads).toBe(1);
	});

	it("finds neither place touched on a machine that names none", () => {
		const text = wrapped(FENCE, () => ({ places: [], from: "/nowhere" }));

		expect(text).not.toContain("tideline");
		expect(
			existsSync(join(home, ".local/state/pi/shoal")),
			"no folder is made for a place nobody named",
		).toBe(false);
	});
});

describe("a machine whose own hidden places can't be read", () => {
	it.each([
		["the fence", FENCE],
		["strict", STRICT],
	])(
		"runs no command under %s, saying why as the reader does",
		(_kind, sandbox) => {
			const text = wrapped(sandbox, unread);

			// Quoted for the shell, whose quoting splits each apostrophe.
			expect(text, "the reader's words").toContain("so nothing fenced runs.");
			expect(text, "it ends refused").toMatch(/exit 126$/);
			expect(text, "no fence is laid").not.toMatch(/\/bin\/(bwrap|landrun)/u);
		},
	);

	it("runs a command with no sandbox as it did, its rows never read", () => {
		const wrap = wrapFor(
			{ kind: "none" },
			{ cwd: work, env: { PATH: "/bin" } },
			home,
			unread,
		);

		expect({ wrap, reads }).toEqual({ wrap: undefined, reads: 0 });
	});
});
