/**
 * The list of orchestrators the desktop once read: emptied where an
 * earlier install left one, and never made or filled again.
 */

import {
	existsSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { emptyOrchestrators } from "../../../../extensions/quest-workflow/desktop/orchestrators.ts";

let root: string;
let path: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "orchestrators-"));
	path = join(root, "orchestrators.json");
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const said = () => JSON.parse(readFileSync(path, "utf8"));

describe("the list of orchestrators an earlier install left", () => {
	it("is emptied where it lists a row, keeping its place for whoever watches it", () => {
		writeFileSync(
			path,
			JSON.stringify({
				orchestrators: [
					{ quest: "QEST-20260101-MISSON", address: "MISSON", title: "Old" },
					{ quest: "QEST-20260101-NESTED", address: "NESTED", title: "Older" },
				],
			}),
		);

		expect(emptyOrchestrators(path), "a list with rows is written").toBe(true);
		expect(said()).toEqual({ orchestrators: [] });
	});

	it("is left alone once empty, so a watcher is told nothing more", () => {
		writeFileSync(path, JSON.stringify({ orchestrators: [{ address: "A" }] }));
		emptyOrchestrators(path);
		const long = new Date("2026-01-01T00:00:00Z");
		utimesSync(path, long, long);

		expect(emptyOrchestrators(path), "an empty list is not written").toBe(
			false,
		);
		expect(statSync(path).mtimeMs, "nor touched").toBe(long.getTime());
	});

	it("is emptied where it can't be read as a list, as its readers took it", () => {
		writeFileSync(path, '{"orchestrators": [{"address": "A"');

		expect(emptyOrchestrators(path), "a torn list is written over").toBe(true);
		expect(said()).toEqual({ orchestrators: [] });
	});

	it("is not made where there is none", () => {
		expect(emptyOrchestrators(path), "nothing to empty").toBe(false);
		expect(existsSync(path), "and no file appears").toBe(false);
	});
});
