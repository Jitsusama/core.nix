/**
 * pi-carry starts the stripped-source cache before node loads any of
 * the carry's TypeScript, so a start reads back what an earlier one
 * stripped: a session's move starts pi-carry on the machine it lands on
 * before its pi, and each start stripped some five hundred files.
 * Checked on any node, by the order alone; that the cache then keeps
 * anything is shown on pi's own node
 * (tests/host/engine/stripped-start.test.ts).
 */

import { execFile } from "node:child_process";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { machineIn, PI_CARRY } from "./support/carry-machines.ts";
import { recordingStart, STARTED } from "./support/recording-start.ts";

const run = promisify(execFile);

/** How long one pi-carry run may take, under a busy machine. */
const ONE_RUN = 20_000;

const made: string[] = [];
afterEach(() => removeAll(made));

describe("pi-carry", () => {
	it(
		"starts the stripped-source cache before node loads any TypeScript but its own few lines",
		async () => {
			const one = machineIn(made, "room", folder(made, "cache"));

			const { stderr } = await run(
				process.execPath,
				[
					"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
					recordingStart(),
					PI_CARRY,
					"takes",
				],
				{ env: one.env, timeout: ONE_RUN },
			);

			const lines = stderr.split("\n");
			const started = lines.indexOf(STARTED);
			expect(started, stderr).toBeGreaterThanOrEqual(0);
			expect(
				lines.slice(0, started).filter((line) => line.startsWith("loaded ")),
				"TypeScript loaded before the cache started",
			).toEqual([`loaded ${pathToFileURL(PI_CARRY).href}`]);
			// The carry itself came after, or the order above shows nothing.
			expect(
				lines
					.slice(started)
					.some((line) => line.endsWith("/scripts/carry/pi-carry.ts")),
				stderr,
			).toBe(true);
		},
		ONE_RUN,
	);
});
