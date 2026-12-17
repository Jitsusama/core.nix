/**
 * `startedHere` says whether node was started on a file or only loaded
 * it: node's own word where it has one, and otherwise the path it was
 * started on, followed through a link to where the file lies.
 */

import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { startedHere } from "../../../lib/internal/started-here.mjs";

let root: string;
let file: string;
let url: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "started-here-"));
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

describe("a program started through the link to the version in use", () => {
	/** How long a node started for a case may take, on a loaded machine. */
	const A_NODE_MS = 30_000;

	/** What a node started on `program` of the linked package did, in `root`. */
	function started(program: string, ...words: string[]) {
		const current = join(root, "current");
		symlinkSync(fileURLToPath(new URL("../../..", import.meta.url)), current);
		return spawnSync(
			process.execPath,
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				join(current, program),
				...words,
			],
			{
				cwd: root,
				encoding: "utf8",
				timeout: A_NODE_MS,
				// No repository of whatever launched the run: the folder is none.
				env: { PATH: process.env.PATH, HOME: root, GIT_CONFIG_NOSYSTEM: "1" },
			},
		);
	}

	it(
		"runs a push's hook, which refuses where it finds no repository's hooks",
		() => {
			const ran = started("lib/internal/priority/push-hooks.mjs", "pre-commit");

			// Loaded and not run it would end 0, the hook passed over.
			expect(ran.status, ran.stderr).toBe(1);
		},
		A_NODE_MS,
	);

	it(
		"runs the git an answered shell is given, which runs the real one",
		() => {
			const ran = started(
				"lib/internal/priority/fetched-git.mjs",
				"",
				"",
				"--version",
			);

			expect(ran.stdout, ran.stderr).toMatch(/^git version /u);
		},
		A_NODE_MS,
	);

	it(
		"runs the rewriting of import specifiers, which says what it rewrote",
		() => {
			const ran = started("scripts/ts-import-specifiers.ts");

			expect(ran.stdout, ran.stderr).toBe("rewrote 0 specifiers in 0 files\n");
		},
		A_NODE_MS,
	);
});
