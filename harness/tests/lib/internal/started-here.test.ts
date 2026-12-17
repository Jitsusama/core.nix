/**
 * `startedHere` says whether node was started on a file or only loaded
 * it: node's own word where it has one, and otherwise the path it was
 * started on, followed through a link to where the file lies.
 *
 * The cases that start a node are why this file runs in the process
 * lane. The hook runner's and the answered git's own cases through a
 * link lie with their programs, in priority/.
 */

import { spawnSync } from "node:child_process";
import {
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { startedHere } from "../../../lib/internal/started-here.mjs";

/** Where this package lies, which a case links to as an install does. */
const PACKAGE = fileURLToPath(new URL("../../..", import.meta.url));

let root: string;
let file: string;
let url: string;

beforeEach(() => {
	// Followed, since a Mac's temporary folder lies past a link itself.
	root = realpathSync(mkdtempSync(join(tmpdir(), "started-here-")));
	file = join(root, "program.mjs");
	writeFileSync(file, "");
	url = pathToFileURL(file).href;
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("whether node was started on a file", () => {
	it("is node's own word where it has one, whatever path it was given", () => {
		expect(
			startedHere({ url, main: true }, join(root, "elsewhere.mjs")),
			"with node saying it was",
		).toBe(true);
		expect(
			startedHere({ url, main: false }, file),
			"with node saying not",
		).toBe(false);
	});

	it("is so, on a node with no word for it, by the file's own path", () => {
		expect(startedHere({ url }, file), "started on the file itself").toBe(true);
	});

	it("is so through a link to the file, and through one to its folder", () => {
		const linked = join(root, "linked.mjs");
		symlinkSync(file, linked);
		const current = join(root, "current");
		symlinkSync(root, current);

		expect(startedHere({ url }, linked), "through a link to the file").toBe(
			true,
		);
		expect(
			startedHere({ url }, join(current, "program.mjs")),
			"through a link to its folder",
		).toBe(true);
	});

	it("is not so where node was started on another file, or on none", () => {
		const other = join(root, "other.mjs");
		writeFileSync(other, "");

		expect(startedHere({ url }, other), "started on another file").toBe(false);
		expect(
			startedHere({ url }, join(root, "gone.mjs")),
			"started on a path that is no file",
		).toBe(false);
		expect(startedHere({ url }, undefined), "started on nothing").toBe(false);
	});
});

describe("a node started through the link to the version in use", () => {
	/** How long a node started for a case may take, on a loaded machine. */
	const A_NODE_MS = 30_000;

	/** What a node started on `program`, a path under the link, did. */
	function started(program: string, ...words: string[]) {
		return spawnSync(
			process.execPath,
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				join(root, "current", program),
				...words,
			],
			{
				cwd: root,
				encoding: "utf8",
				timeout: A_NODE_MS,
				env: {
					PATH: process.env.PATH,
					HOME: root,
					GIT_CONFIG_NOSYSTEM: "1",
					// No repository a temporary folder may lie in is found.
					GIT_CEILING_DIRECTORIES: dirname(root),
				},
			},
		);
	}

	it(
		"is told so by the path alone, as a node with no word of its own is",
		() => {
			// The url here is node's own, not one a case wrote for it.
			const asked = pathToFileURL(
				join(PACKAGE, "lib/internal/started-here.mjs"),
			).href;
			writeFileSync(
				join(root, "asks.mjs"),
				`import { startedHere } from ${JSON.stringify(asked)};\n` +
					"console.log(startedHere({ url: import.meta.url }, process.argv[1]));\n",
			);
			symlinkSync(root, join(root, "current"));

			const ran = started("asks.mjs");

			expect(ran.stdout, ran.stderr).toBe("true\n");
		},
		A_NODE_MS,
	);

	it(
		"runs the rewriting of import specifiers, which says what it rewrote",
		() => {
			symlinkSync(PACKAGE, join(root, "current"));

			const ran = started("scripts/ts-import-specifiers.ts");

			expect(ran.stdout, ran.stderr).toBe("rewrote 0 specifiers in 0 files\n");
		},
		A_NODE_MS,
	);

	it(
		"runs no hook for a program that only loads the hook runner",
		() => {
			const runner = pathToFileURL(
				join(PACKAGE, "lib/internal/priority/push-hooks.mjs"),
			).href;
			writeFileSync(
				join(root, "loads.mjs"),
				`await import(${JSON.stringify(runner)});\nconsole.log("loaded");\n`,
			);
			symlinkSync(root, join(root, "current"));

			// Run, the hook runner would end 1: the folder has no hooks.
			const ran = started("loads.mjs", "pre-commit");

			expect(ran.stdout, ran.stderr).toBe("loaded\n");
			expect(ran.status, ran.stderr).toBe(0);
		},
		A_NODE_MS,
	);
});
