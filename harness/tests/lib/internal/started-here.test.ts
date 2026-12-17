/**
 * `startedHere` says whether node was started on a file or only loaded
 * it: node's own word where it has one, and otherwise the path it was
 * started on, followed through a link to where the file lies.
 *
 * The cases that start a real node through a link lie with the hook
 * runner's, in priority/push-hooks.test.ts, a file the process lane
 * already runs.
 */

import {
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { startedHere } from "../../../lib/internal/started-here.mjs";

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
