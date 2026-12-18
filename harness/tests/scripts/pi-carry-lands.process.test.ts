/**
 * `pi-carry lands` as a node runs it: node running the script as it
 * stands, the ask written to its standard input and that end closed,
 * its one line read from its standard output and its code taken. What
 * it judges is held case by case beside its code
 * (`tests/lib/internal/carry/lands.test.ts`); this holds that the form
 * is wired to it, reads what it is handed and ends as its help says.
 */

import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_MOST } from "../../lib/internal/carry/lands.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { linesOf, machineIn, PI_CARRY } from "./support/carry-machines.ts";

const QUEST = "QEST-20261218-LANDS1";
const SESSION = "01a19111-pi-carry";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A tree as an ask names one. */
const TREE = {
	path: "~/src/app",
	origin: "https://example.com/app.git",
	branch: "topic",
	head: "1".repeat(40),
};

/** What `pi-carry lands` printed and ended with, handed `ask` on its standard input. */
function lands(
	env: NodeJS.ProcessEnv,
	ask: string,
): Promise<{ code: number | null; lines: unknown[] }> {
	const words = [
		"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
		PI_CARRY,
		"lands",
		QUEST,
		"--session",
		SESSION,
	];
	return new Promise((resolve, reject) => {
		const child = spawn("node", words, {
			env,
			stdio: ["pipe", "pipe", "inherit"],
		});
		let stdout = "";
		child.stdout.on("data", (chunk) => {
			stdout += String(chunk);
		});
		child.on("error", reject);
		child.on("close", (code) => resolve({ code, lines: linesOf(stdout) }));
		// It stops reading past what an ask may hold, which breaks the pipe.
		child.stdin.on("error", () => {});
		child.stdin.end(ask);
	});
}

describe("pi-carry lands, run as a program", () => {
	it("reads an ask from its standard input, says one line and exits 1 where it would refuse a tree", async () => {
		const one = machineIn(made, "asked", folder(made, "cache"));
		mkdirSync(join(one.home, "src", "app"), { recursive: true });
		writeFileSync(join(one.home, "src", "app", "notes.txt"), "notes\n");

		const ended = await lands(
			one.env,
			JSON.stringify({ from: "kestrel", trees: [TREE] }),
		);

		expect(ended).toEqual({
			code: 1,
			lines: [
				{
					kind: "lands",
					refusals: [
						expect.stringMatching(
							/^\S+: ~\/src\/app holds something that is no git tree of its own: carry to another machine\.$/,
						),
					],
					unjudged: 0,
				},
			],
		});
	});

	it("exits 0 with an empty list and a count of none where it would refuse nothing", async () => {
		const one = machineIn(made, "asked", folder(made, "cache"));

		const ended = await lands(
			one.env,
			JSON.stringify({ from: "kestrel", trees: [TREE] }),
		);

		expect(ended).toEqual({
			code: 0,
			lines: [{ kind: "lands", refusals: [], unjudged: 0 }],
		});
	});

	it("exits 64 where it is handed more than an ask may hold, the rest unread", async () => {
		const one = machineIn(made, "asked", folder(made, "cache"));

		const ended = await lands(one.env, "x".repeat(4 * ASKED_MOST));

		expect(ended).toEqual({
			code: 64,
			lines: [
				{
					kind: "failed",
					why: expect.stringContaining(`is over ${ASKED_MOST} bytes`),
				},
			],
		});
	});
});
