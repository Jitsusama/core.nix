/**
 * What opening a folder its owner closed to itself changes: that one
 * folder's mode, for its owner alone, and nothing reached through a
 * link, nothing of another account's and nothing under it.
 */

import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { OPEN_FILES } from "../../../../lib/internal/carry/held-folder.ts";
import { openedOwn } from "../../../../lib/internal/carry/opened-own.ts";
import { machine, removeMade } from "./support/ended.ts";

/**
 * Root reads what a folder's mode refuses, so nothing is closed to
 * it; and a folder is opened only where the system names open files.
 */
const UNMET = process.getuid?.() === 0 || OPEN_FILES === null;

afterEach(removeMade);

/** The mode bits of what lies at `path`. */
const modeOf = (path: string): number => disk.lstatSync(path).mode & 0o777;

describe.skipIf(UNMET)("a folder closed to its owner", () => {
	const account = process.getuid?.();

	/** A folder closed whole, holding a read-only one, and where it lies. */
	function closedFolder() {
		const home = disk.realpathSync(machine().home);
		const closed = join(home, "held", "closed");
		const inner = join(closed, "inner");
		disk.mkdirSync(inner, { recursive: true });
		disk.chmodSync(inner, 0o500);
		disk.chmodSync(closed, 0o000);
		return { home, closed, inner };
	}

	it("is opened to its owner, and nothing under it", () => {
		const { closed, inner } = closedFolder();

		const opened = openedOwn(closed, account);

		expect(opened, "it says it opened it").toBe(true);
		expect([closed, inner].map(modeOf)).toEqual([0o700, 0o500]);
	});

	it.each([
		["a path that reaches it through a link", "led/closed"],
		["a link to it", "link"],
	])("isn't opened by %s", (_what, by) => {
		const { home, closed } = closedFolder();
		disk.symlinkSync(join(home, "held"), join(home, "led"));
		disk.symlinkSync(closed, join(home, "link"));

		const opened = openedOwn(join(home, by), account);

		expect(opened, "it says it opened it").toBe(false);
		expect(modeOf(closed), "the folder the link leads to").toBe(0o000);
	});

	it.each([
		["for another account than its owner's", (account ?? 0) + 1, OPEN_FILES],
		["where the system names no open files", account, null],
	])("isn't opened %s", (_what, asking, open) => {
		const { closed } = closedFolder();

		const opened = openedOwn(closed, asking, open);

		expect(opened, "it says it opened it").toBe(false);
		expect(modeOf(closed), "the closed folder").toBe(0o000);
	});
});
