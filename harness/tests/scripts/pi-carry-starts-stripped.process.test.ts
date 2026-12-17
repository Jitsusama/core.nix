/**
 * pi-carry starts the stripped-source cache before node loads any of
 * the carry's TypeScript, so a start reads back what an earlier one
 * stripped: a session's move starts pi-carry on the machine it lands on
 * before its pi, and each start stripped some five hundred files.
 * Checked on any node, by the order alone; that the cache then keeps
 * anything, and a second start finds it, is shown on pi's own node
 * (tests/host/engine/stripped-start.test.ts). Asked for its help or
 * what its arrival takes, it starts no cache, since both say they read
 * none of the person's state and the cache lies in pi's.
 */

import { execFile } from "node:child_process";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { machineIn, PI_CARRY } from "./support/carry-machines.ts";
import { recordingStart, STARTED } from "./support/recording-start.ts";

const run = promisify(execFile);

/** How long one pi-carry run may take, under a busy machine. */
const ONE_RUN = 20_000;

/**
 * The entry by its path, beside an import of it never called: vitest's
 * `--changed` follows a literal `import()` without running it, so an
 * edit to the entry alone runs this file, which starts it only as a
 * path.
 */
const ENTRY = { [PI_CARRY]: () => import("../../scripts/pi-carry.ts") };
const [SCRIPT = PI_CARRY] = Object.keys(ENTRY);

/** The help's words, which the entry reads to tell whether it was asked for them. */
const HELP = join(PI_CARRY, "..", "..", "lib", "internal", "carry", "help.ts");

const made: string[] = [];
afterEach(() => removeAll(made));

/** The lines pi-carry's standard error held, asked `words` on a machine of its own under the recording hook. */
async function saidOnStderr(...words: string[]): Promise<string[]> {
	const one = machineIn(made, "room", folder(made, "cache"));
	const { stderr } = await run(
		process.execPath,
		[
			"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
			recordingStart(),
			SCRIPT,
			...words,
		],
		{ env: one.env, timeout: ONE_RUN },
	);
	return stderr.split("\n");
}

/** Whether `lines` name the carry program among what node loaded. */
function loadedTheCarry(lines: readonly string[]): boolean {
	return lines.some((line) => line.endsWith("/scripts/carry/pi-carry.ts"));
}

describe("pi-carry", () => {
	it(
		"starts the stripped-source cache before node loads any TypeScript but its own few lines and the help's",
		async () => {
			const lines = await saidOnStderr(
				"begins",
				"--session",
				"01a19111-begins",
			);

			const started = lines.indexOf(STARTED);
			expect(started, lines.join("\n")).toBeGreaterThanOrEqual(0);
			expect(
				lines.slice(0, started).filter((line) => line.startsWith("loaded ")),
				"TypeScript loaded before the cache started",
			).toEqual(
				[PI_CARRY, HELP].map((file) => `loaded ${pathToFileURL(file).href}`),
			);
			// The carry itself came after, or the order above shows nothing.
			expect(loadedTheCarry(lines.slice(started)), lines.join("\n")).toBe(true);
		},
		ONE_RUN,
	);

	it.each([[["takes"]], [["--help"]], [["settle", "not-a-quest", "-h"]]])(
		"starts no cache asked %j, which says it reads none of the person's state",
		async (words) => {
			const lines = await saidOnStderr(...words);

			expect(lines).not.toContain(STARTED);
			expect(loadedTheCarry(lines), lines.join("\n")).toBe(true);
		},
		ONE_RUN,
	);
});
