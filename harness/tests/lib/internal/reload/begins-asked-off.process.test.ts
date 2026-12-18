/**
 * The launcher's question run off the thread, against a real program
 * on this process's PATH: how it ended and what it printed are read as
 * a launcher reads them, nothing here waits while it runs, and one that
 * doesn't end holds its asker no longer than its time.
 */

import { chmodSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	askBeginsOff,
	byNameOff,
} from "../../../../lib/internal/reload/begins-asked.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { until } from "../../../support/until.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";

const scratch = scratchFolder("begins-asked-off-");
afterEach(() => vi.unstubAllEnvs());

/** Puts a program named pi-carry first on PATH: a shell's lines, `does`. */
function programThat(does: string): void {
	const program = join(scratch(), "pi-carry");
	writeFileSync(program, `#!/bin/sh\n${does}\n`);
	chmodSync(program, 0o755);
	vi.stubEnv("PATH", `${scratch()}:${process.env.PATH}`);
}

describe("the launcher's question, put to a real program off the thread", () => {
	it("is answered the folder it printed, asked as the launcher asks it", async () => {
		const said = join(scratch(), "said");
		programThat(`echo "$*" > '${said}'\necho /trees/a-tree`);

		expect(await askBeginsOff(SESSION)).toBe("/trees/a-tree");
		expect(readFileSync(said, "utf8")).toBe(`begins --session ${SESSION}\n`);
	});

	it.each([
		["ended badly having printed a folder", "echo /trees/a-tree\nexit 3"],
		["was stopped by a signal", "echo /trees/a-tree\nkill -KILL $$"],
		["printed a folder only aside", "echo /trees/a-tree >&2"],
	])("is nothing where it %s", async (_what, does) => {
		programThat(does);

		expect(await askBeginsOff(SESSION)).toBeUndefined();
	});

	it("leaves the thread to other work while the program runs", async () => {
		programThat("sleep 0.3\necho /trees/a-tree");
		let turns = 0;
		const turning = setInterval(() => {
			turns += 1;
		}, 10);

		const answered = await askBeginsOff(SESSION).finally(() =>
			clearInterval(turning),
		);

		expect(answered).toBe("/trees/a-tree");
		// Waited on as a seat waits, no timer would have come due at all.
		expect(turns).toBeGreaterThan(0);
	});

	it("kills at its time one that heeds no ask to stop, and takes no answer", async () => {
		const pid = join(scratch(), "pid");
		// Its process is the same one through the exec, so the id holds.
		programThat(`trap '' TERM INT HUP\necho $$ > '${pid}'\nexec sleep 30`);

		// Long enough for a shell on a busy machine to have written its id.
		const ran = await byNameOff("pi-carry", [], 1_000);

		expect(ran).toEqual({ status: null, stdout: "", failed: "ETIMEDOUT" });
		const its = Number(readFileSync(pid, "utf8"));
		expect(its, "the program wrote its own id before its time").toBeGreaterThan(
			0,
		);
		await until("it is gone", () => {
			try {
				process.kill(its, 0);
				return false;
			} catch {
				// No such process: killed, and reaped.
				return true;
			}
		});
	});

	it("takes the answer of one that ended in time though the thread was held past it", async () => {
		programThat("echo /trees/a-tree");
		// Begun from an immediate, so the thread is held after node has
		// read what ended this turn and its timers come next: the ask's
		// own, due by then, fires before the program's end is read. Begun
		// from a timer the end is read first, and the case would pass with
		// no timer fired.
		await new Promise((go) => setImmediate(go));

		const asked = byNameOff("pi-carry", [], 300);
		// The thread is held, as a long turn of pi's holds it, until well
		// after the program has ended and its time has passed.
		Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1_200);

		expect(await asked).toMatchObject({
			status: 0,
			stdout: "/trees/a-tree\n",
		});
	});

	it("takes no answer past its time of one that ended leaving another holding what it printed to", async () => {
		programThat("echo /trees/a-tree\nsleep 3 &");
		const began = Date.now();

		const ran = await byNameOff("pi-carry", [], 200);

		expect(ran).toEqual({ status: null, stdout: "", failed: "ETIMEDOUT" });
		expect(Date.now() - began).toBeLessThan(3_000);
	});
});
